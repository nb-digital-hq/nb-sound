//! Repartir una canción entre las voces que la cantan.
//!
//! Un modelo pequeño da la huella de voz de cada segundo, y aquí se agrupan los que
//! se parecen. Lo que sale son «voz 1» y «voz 2»; de quién es cada una lo mira
//! [`super::referencias`]. Cuántas hay lo dicen los créditos, porque el sonido solo no basta: la misma persona a media
//! voz y a pleno pulmón parecen dos.

use rustfft::num_complex::Complex32;
use rustfft::FftPlanner;

pub const TASA: u32 = 16_000;
/// Voces que se intentan distinguir. Cota.
pub const MAX_VOCES: usize = 6;
/// Bandas de la entrada del modelo.
pub const BANDAS: usize = 80;
const VENTANA: usize = 400;
const SALTO: usize = 160;
const N_FFT: usize = 512;
/// Tramas de un segundo.
const SEGUNDO: usize = TASA as usize / SALTO;
/// Cada segundo se mira con uno más a cada lado: con menos, la huella baila.
const ALREDEDOR: usize = SEGUNDO * 3 / 2;
/// Tramas con voz que hacen falta en la ventana, y en su segundo.
const MIN_TRAMAS: usize = 100;
const MIN_CENTRO: usize = 20;
/// La pista de la voz arrastra restos de los instrumentos: por debajo de esto
/// respecto de lo más fuerte no se mira.
const SUELO: f32 = 6.0;
/// Agrupar depende de por dónde se empieza: se prueba varias veces.
const INTENTOS: u64 = 8;
/// Lo que cuesta cambiar de voz de un segundo al siguiente.
const CAMBIO: f32 = 0.12;

#[derive(Debug, Clone, PartialEq)]
pub struct Reparto {
    /// La voz de cada segundo, de más a menos presente; `None` si no canta nadie.
    pub segundos: Vec<Option<usize>>,
    pub voces: usize,
    /// De 0 a 1: lo distintas que son las dos voces más parecidas.
    pub confianza: f32,
    /// Cómo suena cada voz, en el mismo orden. No se guarda.
    pub huellas: Vec<Vec<f32>>,
}

/// Las 80 bandas que espera el modelo, como las calcula Kaldi: sin continua, con
/// preénfasis, ventana de Povey y escala mel de HTK.
#[must_use]
pub fn bandas(audio: &[f32]) -> Vec<[f32; BANDAS]> {
    let fft = FftPlanner::new().plan_fft_forward(N_FFT);
    let ventana: Vec<f32> = (0..VENTANA)
        .map(|i| {
            let x = std::f32::consts::TAU * i as f32 / (VENTANA - 1) as f32;
            (0.5 - 0.5 * x.cos()).powf(0.85)
        })
        .collect();
    let mel = |hz: f32| 1127.0 * (1.0 + hz / 700.0).ln();
    let (min, max) = (mel(20.0), mel(TASA as f32 / 2.0));
    let ancho = (max - min) / (BANDAS + 1) as f32;
    let de_cada: Vec<f32> = (0..N_FFT / 2)
        .map(|k| (mel(k as f32 * TASA as f32 / N_FFT as f32) - min) / ancho)
        .collect();
    let tramas = (audio.len() + SALTO).saturating_sub(VENTANA) / SALTO;
    let mut buf = vec![Complex32::default(); N_FFT];
    let mut salida = Vec::with_capacity(tramas);
    for t in 0..tramas {
        let x = &audio[t * SALTO..t * SALTO + VENTANA];
        let media = x.iter().sum::<f32>() / VENTANA as f32;
        buf.fill(Complex32::default());
        for i in 0..VENTANA {
            let antes = x[i.saturating_sub(1)] - media;
            buf[i].re = ((x[i] - media) - 0.97 * antes) * ventana[i];
        }
        fft.process(&mut buf);
        let mut b = [0f32; BANDAS];
        for (k, pos) in de_cada.iter().enumerate() {
            // Cada punto cae en dos triángulos vecinos.
            let e = buf[k].norm_sqr();
            let n = pos.floor();
            let sube = pos - n;
            if (0.0..BANDAS as f32).contains(&n) {
                b[n as usize] += e * sube;
            }
            if (1.0..=BANDAS as f32).contains(&n) {
                b[n as usize - 1] += e * (1.0 - sube);
            }
        }
        salida.push(b.map(|v| v.max(1e-10).ln()));
    }
    salida
}

/// Cuánto se parecen dos huellas, de -1 a 1.
#[must_use]
pub fn por(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn unitario(mut v: Vec<f32>) -> Vec<f32> {
    let n = por(&v, &v).sqrt().max(1e-9);
    v.iter_mut().for_each(|x| *x /= n);
    v
}

/// Las tramas con voz alrededor de cada segundo, sin su media, que es como las
/// espera el modelo.
fn recortes(voz: &[f32]) -> Vec<Option<Vec<f32>>> {
    let todas = bandas(voz);
    let fuerza: Vec<f32> = todas
        .iter()
        .map(|t| t.iter().sum::<f32>() / BANDAS as f32)
        .collect();
    let mut orden = fuerza.clone();
    orden.sort_by(f32::total_cmp);
    let techo = orden.get(orden.len() * 95 / 100).copied().unwrap_or(0.0);
    let canta = |t: &usize| fuerza[*t] > techo - SUELO;
    (0..todas.len() / SEGUNDO)
        .map(|s| {
            let centro = s * SEGUNDO + SEGUNDO / 2;
            let (a, b) = (
                centro.saturating_sub(ALREDEDOR),
                (centro + ALREDEDOR).min(todas.len()),
            );
            let con: Vec<&[f32; BANDAS]> = (a..b).filter(canta).map(|t| &todas[t]).collect();
            let suyas = (s * SEGUNDO..(s + 1) * SEGUNDO).filter(canta).count();
            if con.len() < MIN_TRAMAS || suyas < MIN_CENTRO {
                return None;
            }
            let mut media = [0f32; BANDAS];
            for t in &con {
                for (m, v) in media.iter_mut().zip(*t) {
                    *m += v / con.len() as f32;
                }
            }
            Some(
                con.iter()
                    .flat_map(|t| t.iter().zip(media).map(|(v, m)| v - m))
                    .collect(),
            )
        })
        .collect()
}

/// A qué centro se parece más.
fn cercano(h: &[f32], c: &[Vec<f32>]) -> usize {
    (0..c.len())
        .max_by(|a, b| por(h, &c[*a]).total_cmp(&por(h, &c[*b])))
        .unwrap_or(0)
}

/// El centro de cada grupo; el que se queda sin nadie no se mueve.
fn recentrar(v: &[&Vec<f32>], de: &[usize], c: &mut [Vec<f32>]) {
    for (g, centro) in c.iter_mut().enumerate() {
        let mut suma = vec![0f32; centro.len()];
        let mut hay = false;
        for (h, _) in v.iter().zip(de).filter(|(_, d)| **d == g) {
            suma.iter_mut().zip(h.iter()).for_each(|(x, y)| *x += y);
            hay = true;
        }
        if hay {
            *centro = unitario(suma);
        }
    }
}

/// `k` centros por k-medias en la esfera, el mejor de varios comienzos. Siempre los
/// mismos para la misma canción.
fn centros(v: &[&Vec<f32>], k: usize) -> Vec<Vec<f32>> {
    let mut mejor = (f32::MIN, Vec::new());
    for intento in 0..INTENTOS {
        let mut n = intento.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut azar = || {
            n ^= n << 13;
            n ^= n >> 7;
            n ^= n << 17;
            (n >> 40) as f32 / (1u64 << 24) as f32
        };
        let primero = ((azar() * v.len() as f32) as usize).min(v.len() - 1);
        let mut c = vec![v[primero].clone()];
        while c.len() < k {
            // El siguiente, lejos de los que ya hay.
            let lejos: Vec<f32> = v
                .iter()
                .map(|h| (1.0 - por(h, &c[cercano(h, &c)])).max(0.0).powi(2))
                .collect();
            let mut queda = azar() * lejos.iter().sum::<f32>();
            let i = lejos
                .iter()
                .position(|d| {
                    queda -= d;
                    queda <= 0.0
                })
                .unwrap_or(v.len() - 1);
            c.push(v[i].clone());
        }
        for _ in 0..12 {
            let de: Vec<usize> = v.iter().map(|h| cercano(h, &c)).collect();
            recentrar(v, &de, &mut c);
        }
        let total: f32 = v.iter().map(|h| por(h, &c[cercano(h, &c)])).sum();
        if total > mejor.0 {
            mejor = (total, c);
        }
    }
    mejor.1
}

/// La sucesión de voces más creíble: la que más se parece en cada segundo, sin
/// saltar de una a otra por poca cosa.
fn camino(huellas: &[Option<Vec<f32>>], c: &[Vec<f32>]) -> Vec<usize> {
    let k = c.len();
    let mayor = |t: &[f32]| (0..k).max_by(|a, b| t[*a].total_cmp(&t[*b])).unwrap_or(0);
    let mut total = vec![0f32; k];
    let mut atras: Vec<Vec<usize>> = Vec::with_capacity(huellas.len());
    for h in huellas {
        let mejor = mayor(&total);
        // Tras un silencio puede entrar cualquiera.
        let cuesta = if h.is_some() { CAMBIO } else { 0.0 };
        let viene: Vec<usize> = (0..k)
            .map(|v| {
                if total[v] >= total[mejor] - cuesta {
                    v
                } else {
                    mejor
                }
            })
            .collect();
        total = (0..k)
            .map(|v| {
                total[viene[v]] - if viene[v] == v { 0.0 } else { cuesta }
                    + h.as_ref().map_or(0.0, |h| por(h, &c[v]))
            })
            .collect();
        atras.push(viene);
    }
    let mut v = mayor(&total);
    let mut de = vec![0; huellas.len()];
    for i in (0..huellas.len()).rev() {
        de[i] = v;
        v = atras[i][v];
    }
    de
}

/// Reparte la canción entre `voces`. `voz` va a [`TASA`] en un canal y `modelo` da
/// la huella de unas tramas de [`BANDAS`] valores.
///
/// # Errors
///
/// Los del modelo.
pub fn repartir<E>(
    voz: &[f32],
    voces: usize,
    mut modelo: impl FnMut(&[f32]) -> Result<Vec<f32>, E>,
) -> Result<Reparto, E> {
    let huellas = recortes(voz)
        .into_iter()
        .map(|r| r.map(|r| modelo(&r).map(unitario)).transpose())
        .collect::<Result<Vec<_>, E>>()?;
    let v: Vec<&Vec<f32>> = huellas.iter().flatten().collect();
    let k = voces.min(MAX_VOCES);
    if k < 2 || v.len() < k * 4 {
        return Ok(Reparto {
            segundos: huellas.iter().map(|h| h.as_ref().map(|_| 0)).collect(),
            voces: 1,
            confianza: 1.0,
            huellas: media(v).into_iter().collect(),
        });
    }
    let c = centros(&v, k);
    let de = camino(&huellas, &c);
    let mut cuantos: Vec<(usize, usize)> = (0..k)
        .map(|g| {
            let n = huellas
                .iter()
                .zip(&de)
                .filter(|(h, d)| h.is_some() && **d == g);
            (n.count(), g)
        })
        .collect();
    cuantos.sort_by_key(|x| std::cmp::Reverse(x.0));
    let puesto = |g: usize| cuantos.iter().position(|x| x.1 == g).unwrap_or(0);
    let mut parecido = -1f32;
    for i in 0..k {
        for j in i + 1..k {
            parecido = parecido.max(por(&c[i], &c[j]));
        }
    }
    let suenan = cuantos
        .iter()
        .filter_map(|(_, g)| {
            let suyas = huellas.iter().zip(&de).filter(|(_, d)| *d == g);
            media(suyas.filter_map(|(h, _)| h.as_ref()))
        })
        .collect();
    Ok(Reparto {
        segundos: huellas
            .iter()
            .zip(&de)
            .map(|(h, d)| h.as_ref().map(|_| puesto(*d)))
            .collect(),
        voces: cuantos.iter().filter(|x| x.0 > 0).count(),
        confianza: (1.0 - parecido).clamp(0.0, 1.0),
        huellas: suenan,
    })
}

/// La huella que resume varias; ninguna si no hay de dónde sacarla.
pub fn media<'a>(huellas: impl IntoIterator<Item = &'a Vec<f32>>) -> Option<Vec<f32>> {
    let mut suma: Vec<f32> = Vec::new();
    for h in huellas {
        suma.resize(h.len(), 0.0);
        suma.iter_mut().zip(h).for_each(|(x, y)| *x += y);
    }
    (!suma.is_empty()).then(|| unitario(suma))
}

/// Cómo suena quien canta en unos segundos concretos de una canción.
///
/// # Errors
///
/// Los del modelo.
pub fn huella_en<E>(
    audio: &[f32],
    segundos: &[usize],
    mut modelo: impl FnMut(&[f32]) -> Result<Vec<f32>, E>,
) -> Result<Option<Vec<f32>>, E> {
    let r = recortes(audio);
    let h = segundos
        .iter()
        .filter_map(|s| r.get(*s)?.as_ref())
        .map(|t| modelo(t).map(unitario))
        .collect::<Result<Vec<_>, E>>()?;
    Ok(media(&h))
}

/// Quién canta entre dos momentos: quien más segundos tiene, y también quien canta
/// al menos un tercio de la línea.
#[must_use]
pub fn de_linea(r: &Reparto, desde: f64, hasta: f64) -> Vec<usize> {
    let mut n = vec![0f64; r.voces.max(1)];
    let (a, b) = (desde.max(0.0), hasta.max(desde + 0.1));
    for s in a as usize..=(b as usize) {
        if let Some(Some(v)) = r.segundos.get(s) {
            let cubre = (b.min(s as f64 + 1.0) - a.max(s as f64)).max(0.0);
            if let Some(x) = n.get_mut(*v) {
                *x += cubre;
            }
        }
    }
    let total: f64 = n.iter().sum();
    let mut quienes: Vec<usize> = (0..n.len())
        .filter(|v| total > 0.0 && n[*v] >= total / 3.0)
        .collect();
    quienes.sort_by(|x, y| n[*y].total_cmp(&n[*x]));
    quienes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un modelo de mentira: la huella es la energía de cada banda.
    fn modelo(t: &[f32]) -> Result<Vec<f32>, ()> {
        let mut h = vec![0f32; BANDAS];
        for f in t.as_chunks::<BANDAS>().0 {
            h.iter_mut().zip(f).for_each(|(x, y)| *x += y.abs());
        }
        Ok(h)
    }

    /// Dos «voces» por turnos de cinco segundos: suenan los mismos dos tonos, y
    /// cada una hace vibrar el suyo. La media no las distingue; el modelo no la ve.
    fn turnos() -> Vec<f32> {
        (0..TASA as usize * 40)
            .map(|i| {
                let t = i as f32 / TASA as f32;
                let segunda = (t / 5.0) as usize % 2 == 1;
                let vibra = 1.0 + 0.8 * (t * 31.0).sin();
                let (grave, agudo) = if segunda { (1.0, vibra) } else { (vibra, 1.0) };
                let tono = |f: f32| (std::f32::consts::TAU * f * t).sin();
                0.1 * (tono(500.0) * grave + tono(3000.0) * agudo)
            })
            .collect()
    }

    #[test]
    fn dos_voces_por_turnos_quedan_en_su_sitio() {
        let r = repartir(&turnos(), 2, modelo).unwrap();
        assert_eq!(r.voces, 2);
        let (a, b) = (r.segundos[2].unwrap(), r.segundos[7].unwrap());
        assert_ne!(a, b);
        for (s, v) in r.segundos.iter().enumerate() {
            // En el segundo del cambio suenan las dos.
            if (1..=3).contains(&(s % 5)) {
                assert_eq!(
                    *v,
                    Some(if (s / 5) % 2 == 0 { a } else { b }),
                    "segundo {s}"
                );
            }
        }
        assert_eq!(de_linea(&r, 1.0, 4.0), [a]);
        assert_eq!(de_linea(&r, 6.0, 9.0), [b]);
        assert_eq!(de_linea(&r, 100.0, 104.0), Vec::<usize>::new());
    }

    #[test]
    fn con_una_persona_en_los_creditos_no_se_inventan_mas() {
        let r = repartir(&turnos(), 1, modelo).unwrap();
        assert_eq!(r.voces, 1);
        assert!(r.segundos.iter().flatten().all(|v| *v == 0));
    }
}
