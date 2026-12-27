//! De una receta al sonido: el mismo procesador que en directo, sin prisa.

use super::cadena::{Cadena, ModoEspacio, Procesador, TipoSala};
use super::filtros::{Biquad, Coefs};
use super::receta::{AjustePista, Receta};
use crate::error::{NsError, NsResult};
use crate::karaoke::{remuestrear, Estereo, TASA};
use crate::mashup::estiramiento::{transformar_libre, Vocoder};

/// Fundido en cada unión de una edición: 8 ms no se oyen y quitan el clic.
const UNION: usize = 353;

/// Las cuatro pistas, en el orden de [`crate::karaoke::STEMS`]: batería, bajo,
/// otros y voz.
pub type Stems = [Estereo; 4];

/// Crea la versión. `seguir` recibe el avance (0–1) y devuelve si continuar.
///
/// # Errors
///
/// [`NsError::Cancelled`]; [`NsError::InvalidInput`] si la receta pide pistas y
/// no las hay o no deja nada que sonar; los del remuestreo.
pub fn crear(
    mezcla: &Estereo,
    stems: Option<&Stems>,
    receta: &Receta,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Estereo> {
    let mut paso = |p: f64| {
        if seguir(p) {
            Ok(())
        } else {
            Err(NsError::Cancelled)
        }
    };
    let mut x = if receta.necesita_pistas() {
        pistas(mezcla, stems.ok_or(NsError::InvalidInput)?, receta)
    } else {
        mezcla.clone()
    };
    paso(0.2)?;
    let mut coro = (receta.publico > 0.0)
        .then(|| stems.map(|s| s[3].clone()))
        .flatten();
    if !receta.tramos.is_empty() {
        x = montar(&x, receta);
        coro = coro.map(|c| montar(&c, receta));
    }
    if x.0.is_empty() {
        return Err(NsError::InvalidInput);
    }
    x = al_paso(x, receta)?;
    coro = coro.map(|c| al_paso(c, receta)).transpose()?;
    paso(0.5)?;
    if let Some(c) = coro {
        publico(&mut x, &c, receta.publico);
    }
    paso(0.6)?;
    let cola = cola(&receta.cadena);
    let mut y = pasar(&x, receta.cadena.clone(), cola, &mut |p| {
        paso(0.6 + 0.38 * p).is_ok()
    })?;
    fundir(&mut y, receta);
    Ok(y)
}

/// Mezcla las cuatro pistas con sus ajustes.
fn pistas(mezcla: &Estereo, stems: &Stems, r: &Receta) -> Estereo {
    let p = &r.pistas;
    let ajustes = [&p.bateria, &p.bajo, &p.otros, &p.voz];
    let n = mezcla.0.len();
    // Lo que la separación no asignó a ninguna pista se conserva quitando de la
    // mezcla lo que cambia. Al dejar una o dos pistas ese resto sobra, y se suman
    // solo las que quedan.
    let calladas = ajustes.iter().filter(|a| a.volumen == 0.0).count();
    let mut y = if calladas >= 2 {
        (vec![0.0; n], vec![0.0; n])
    } else {
        mezcla.clone()
    };
    for (s, a) in stems.iter().zip(ajustes) {
        if calladas < 2 {
            if a.intacta() {
                continue;
            }
            for (v, s) in y.0.iter_mut().zip(&s.0) {
                *v -= s;
            }
            for (v, s) in y.1.iter_mut().zip(&s.1) {
                *v -= s;
            }
        }
        sumar(&mut y, s, a);
    }
    y
}

fn sumar(y: &mut Estereo, s: &Estereo, a: &AjustePista) {
    if a.volumen == 0.0 {
        return;
    }
    let tratada = a
        .cadena
        .as_ref()
        .filter(|c| **c != Cadena::default())
        .and_then(|c| pasar(s, c.clone(), 0, &mut |_| true).ok());
    let s = tratada.as_ref().unwrap_or(s);
    // Balance: al centro no cambia nada y hacia un lado baja el otro.
    let gi = a.volumen * (1.0 - a.paneo.max(0.0));
    let gd = a.volumen * (1.0 + a.paneo.min(0.0));
    for (v, s) in y.0.iter_mut().zip(&s.0) {
        *v += s * gi;
    }
    for (v, s) in y.1.iter_mut().zip(&s.1) {
        *v += s * gd;
    }
}

/// Une los tramos con un fundido cruzado de igual potencia en cada corte.
fn montar(x: &Estereo, r: &Receta) -> Estereo {
    let n = x.0.len();
    let en = |s: f64| ((s * f64::from(TASA)).round() as usize).min(n);
    let mut y: Estereo = (Vec::new(), Vec::new());
    let mut anterior = None;
    for t in &r.tramos {
        let (a, b) = (en(t.desde), en(t.hasta));
        if b <= a {
            continue;
        }
        let inicio = y.0.len();
        y.0.extend_from_slice(&x.0[a..b]);
        y.1.extend_from_slice(&x.1[a..b]);
        // Dos tramos seguidos en la canción se unen tal cual.
        if let Some(fin) = anterior.filter(|f| *f != a) {
            for i in 0..UNION.min(b - a).min(n - fin) {
                let f = (i as f32 + 0.5) / UNION as f32 * std::f32::consts::FRAC_PI_2;
                let (s, c) = f.sin_cos();
                y.0[inicio + i] = y.0[inicio + i] * s + x.0[fin + i] * c;
                y.1[inicio + i] = y.1[inicio + i] * s + x.1[fin + i] * c;
            }
        }
        anterior = Some(b);
        if y.0.len() as f64 > super::receta::MAX_SEGUNDOS * f64::from(TASA) {
            break;
        }
    }
    y
}

/// Velocidad, tempo y tono.
fn al_paso(x: Estereo, r: &Receta) -> NsResult<Estereo> {
    let x = if (r.velocidad - 1.0).abs() < 1e-6 {
        x
    } else {
        // Leer las muestras como si fueran de otra tasa es cambiar las vueltas.
        let origen = (r.velocidad * 100.0).round() as u32 * (TASA / 100);
        remuestrear(&x.0, &x.1, origen)?
    };
    if (r.tempo - 1.0).abs() < 1e-6 && r.semitonos == 0 {
        return Ok(x);
    }
    let mut v = Vocoder::new();
    v.conservar_formantes(
        (r.conservar_voz && r.semitonos != 0).then(|| 2f64.powf(f64::from(r.semitonos) / 12.0)),
    );
    transformar_libre(&mut v, &x.0, &x.1, r.tempo, r.semitonos)
}

/// Las muestras que la sala sigue sonando al acabar la canción.
fn cola(c: &Cadena) -> usize {
    if c.ambiente <= 0.0 {
        return 0;
    }
    let s = match c.sala {
        TipoSala::Intima | TipoSala::Estudio => 0.6,
        TipoSala::Club => 1.2,
        TipoSala::Teatro => 2.2,
        TipoSala::Estadio => 3.5,
        TipoSala::Catedral => 5.0,
    };
    (s * TASA as f32) as usize
}

/// Pasa el audio por la cadena y descuenta su retraso.
fn pasar(
    x: &Estereo,
    c: Cadena,
    cola: usize,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Estereo> {
    let mut p = Procesador::nuevo(c, TASA);
    let l = p.latencia();
    let n = x.0.len() + cola;
    let mut y = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n + l {
        if i % (TASA as usize * 5) == 0 && !seguir(i as f64 / (n + l) as f64) {
            return Err(NsError::Cancelled);
        }
        let m = match (x.0.get(i), x.1.get(i)) {
            (Some(a), Some(b)) => [*a, *b],
            _ => [0.0; 2],
        };
        let m = p.muestra(m);
        if i >= l {
            y.0.push(m[0]);
            y.1.push(m[1]);
        }
    }
    Ok(y)
}

fn fundir(y: &mut Estereo, r: &Receta) {
    let n = y.0.len();
    let en = |s: f64| ((s * f64::from(TASA)) as usize).min(n);
    let (a, b) = (en(r.fundido_entrada), en(r.fundido_salida));
    for canal in [&mut y.0, &mut y.1] {
        for (i, x) in canal.iter_mut().take(a).enumerate() {
            *x *= (i as f32 / a as f32).powi(2);
        }
        for (i, x) in canal.iter_mut().rev().take(b).enumerate() {
            *x *= (i as f32 / b as f32).powi(2);
        }
    }
}

/// Un estadio lleno: miles de voces que suben con la música y cantan con quien
/// canta. Todo se calcula aquí; no hay grabaciones de nadie.
pub(super) fn publico(x: &mut Estereo, voz: &Estereo, cantidad: f32) {
    let n = x.0.len();
    let t = TASA as f32;
    let d = f64::from(TASA);
    // El coro: la voz repetida desde muchos sitios, cada uno a su distancia y un
    // poco desafinado. Una línea que se estira y encoge desafina sin transponer.
    let mono: Vec<f32> = voz
        .0
        .iter()
        .zip(&voz.1)
        .map(|(a, b)| (a + b) * 0.5)
        .collect();
    const GENTE: usize = 14;
    let gente: [(f32, f32, f32, f32); GENTE] = std::array::from_fn(|i| {
        let u = |k: f32| ((i as f32 + 1.0) * k).fract();
        (
            // Retardo en segundos, hondura y ritmo del vaivén, y lado.
            0.018 + 0.11 * u(0.618_034),
            0.0012 + 0.0016 * u(0.414_214),
            0.11 + 0.5 * u(0.732_051),
            u(0.259_921),
        )
    });
    let mut paso_coro = [
        Biquad::nuevo(Coefs::paso_alto(260.0, 0.7, d)),
        Biquad::nuevo(Coefs::paso_bajo(3000.0, 0.7, d)),
    ];
    // El rugido: ruido con la forma de una multitud diciendo «aah».
    let mut formantes = [
        (Biquad::nuevo(Coefs::campana(620.0, 1.1, 18.0, d)), 1.0f32),
        (Biquad::nuevo(Coefs::campana(1150.0, 1.4, 15.0, d)), 1.0),
        (Biquad::nuevo(Coefs::campana(2700.0, 1.6, 9.0, d)), 1.0),
    ];
    let mut techo = [
        Biquad::nuevo(Coefs::paso_alto(280.0, 0.7, d)),
        Biquad::nuevo(Coefs::paso_bajo(3800.0, 0.6, d)),
    ];
    let mut semilla = 0x2545_f491u32;
    let mut azar = move || {
        semilla ^= semilla << 13;
        semilla ^= semilla >> 17;
        semilla ^= semilla << 5;
        semilla as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let (mut energia, mut media, mut ola) = (0.0f32, 0.05f32, 0.0f32);
    for i in 0..n {
        let seg = i as f32 / t;
        let e = x.0[i].abs().max(x.1[i].abs());
        energia += (e - energia) * (1.0 / (0.6 * t));
        media += (e - media) * (1.0 / (12.0 * t));
        // Se viene arriba cuando la canción supera su propia media, y al empezar y
        // al acabar.
        let subida = (energia / media.max(0.01) - 0.9).clamp(0.0, 1.2);
        let extremos = (1.0 - seg / 7.0)
            .max(1.0 - (n - i) as f32 / t / 8.0)
            .clamp(0.0, 1.0);
        let objetivo = 0.16 + 0.42 * subida + 0.9 * extremos;
        ola += (objetivo - ola) * (1.0 / (0.5 * t));

        let mut coro = [0.0f32; 2];
        for (retardo, hondura, ritmo, lado) in &gente {
            let baile = hondura * (std::f32::consts::TAU * ritmo * seg + lado * 9.0).sin();
            let p = i as f32 - (retardo + baile) * t;
            if p < 0.0 {
                continue;
            }
            let k = p as usize;
            let f = p - k as f32;
            let (Some(a), Some(b)) = (mono.get(k), mono.get(k + 1)) else {
                continue;
            };
            let v = a * (1.0 - f) + b * f;
            coro[0] += v * (1.0 - lado);
            coro[1] += v * lado;
        }
        let coro = paso_coro[0].par(coro);
        let coro = paso_coro[1].par(coro);
        let mut r = [azar(), azar()];
        for (f, g) in &mut formantes {
            r = f.par(r).map(|v| v * *g);
        }
        let r = techo[0].par(r);
        let r = techo[1].par(r);
        let k = cantidad * 0.0105 * ola;
        x.0[i] += coro[0] * 0.16 * cantidad + r[0] * k;
        x.1[i] += coro[1] * 0.16 * cantidad + r[1] * k;
    }
}

/// Si la receta gira alrededor de la cabeza, donde el mono no tendría sentido.
#[must_use]
pub fn solo_auriculares(r: &Receta) -> bool {
    matches!(r.cadena.espacio, ModoEspacio::Giro | ModoEspacio::Altavoces)
}

#[cfg(test)]
mod tests {
    use super::super::receta::{Estilo, Tramo};
    use super::*;

    fn tono(hz: f32, seg: f32, amp: f32) -> Vec<f32> {
        (0..(seg * TASA as f32) as usize)
            .map(|i| amp * (std::f32::consts::TAU * hz * i as f32 / TASA as f32).sin())
            .collect()
    }

    fn cancion(seg: f32) -> (Estereo, Stems) {
        let s = [90.0, 180.0, 700.0, 440.0].map(|hz| {
            let v = tono(hz, seg, 0.12);
            (v.clone(), v)
        });
        let mut m = (vec![0.0; s[0].0.len()], vec![0.0; s[0].0.len()]);
        for p in &s {
            for i in 0..m.0.len() {
                m.0[i] += p.0[i];
                m.1[i] += p.1[i];
            }
        }
        (m, s)
    }

    fn cuanto(x: &[f32], hz: f32) -> f32 {
        let (mut a, mut b) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let w = std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(TASA);
            a += f64::from(*v) * w.cos();
            b += f64::from(*v) * w.sin();
        }
        (2.0 * (a * a + b * b).sqrt() / x.len() as f64) as f32
    }

    fn hacer(r: &Receta, seg: f32) -> Estereo {
        let (m, s) = cancion(seg);
        crear(&m, Some(&s), r, &mut |_| true).unwrap()
    }

    #[test]
    fn una_receta_vacia_devuelve_la_cancion_muestra_a_muestra() {
        let (m, _) = cancion(1.0);
        let y = crear(&m, None, &Receta::default(), &mut |_| true).unwrap();
        assert_eq!(y, m);
    }

    #[test]
    fn a_cappella_deja_la_voz_e_instrumental_la_quita() {
        let a = hacer(&Receta::de(Estilo::Acapella, None), 2.0);
        assert!((cuanto(&a.0, 440.0) - 0.12).abs() < 0.005);
        assert!(cuanto(&a.0, 180.0) < 0.002);
        let i = hacer(&Receta::de(Estilo::Instrumental, None), 2.0);
        assert!(cuanto(&i.0, 440.0) < 0.002);
        assert!((cuanto(&i.0, 180.0) - 0.12).abs() < 0.005);
    }

    #[test]
    fn mas_lento_dura_mas_y_suena_mas_grave() {
        let r = Receta {
            velocidad: 0.8,
            ..Receta::default()
        };
        let y = hacer(&r, 2.0);
        assert!((y.0.len() as f32 / TASA as f32 - 2.5).abs() < 0.01);
        assert!(cuanto(&y.0, 440.0 * 0.8) > 0.11);
        assert!(cuanto(&y.0, 440.0) < 0.01);
    }

    #[test]
    fn el_tempo_no_cambia_el_tono_ni_el_tono_el_tempo() {
        let lento = Receta {
            tempo: 0.5,
            ..Receta::default()
        };
        let y = hacer(&lento, 3.0);
        assert!((y.0.len() as f32 / TASA as f32 - 6.0).abs() < 0.1);
        assert!(cuanto(&y.0[44_100..180_000], 440.0) > 0.08);
        let agudo = Receta {
            semitonos: 12,
            conservar_voz: false,
            ..Receta::default()
        };
        let y = hacer(&agudo, 3.0);
        assert!((y.0.len() as f32 / TASA as f32 - 3.0).abs() < 0.05);
        assert!(cuanto(&y.0[22_050..110_250], 880.0) > 0.08);
    }

    #[test]
    fn repetir_y_cortar_no_deja_clics() {
        let r = Receta {
            tramos: vec![
                Tramo {
                    desde: 0.0,
                    hasta: 0.5013,
                },
                Tramo {
                    desde: 1.0007,
                    hasta: 1.7,
                },
                Tramo {
                    desde: 0.2,
                    hasta: 0.4,
                },
            ],
            ..Receta::default()
        };
        let y = hacer(&r, 2.0);
        assert!((y.0.len() as f64 / f64::from(TASA) - 1.4006).abs() < 0.001);
        let salto = |v: &[f32]| v.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(salto(&y.0) < salto(&cancion(2.0).0 .0) * 1.6);
    }

    #[test]
    fn el_estadio_anade_publico_sin_tapar_la_cancion() {
        let (m, s) = cancion(12.0);
        let mut x = m.clone();
        publico(&mut x, &s[3], 0.7);
        let rms = |v: &mut dyn Iterator<Item = f32>| {
            let (mut e, mut n) = (0.0f64, 0u32);
            for a in v {
                e += f64::from(a * a);
                n += 1;
            }
            (e / f64::from(n)).sqrt()
        };
        let gente = rms(&mut x.0.iter().zip(&m.0).map(|(a, b)| a - b));
        let cancion = rms(&mut m.0.iter().copied());
        let db = 20.0 * (gente / cancion).log10();
        assert!((-20.0..-3.0).contains(&db), "{db}");
    }

    #[test]
    fn todos_los_estilos_salen_enteros_y_sin_pasarse() {
        for e in Estilo::TODOS {
            let r = Receta::de(e, Some(120.0));
            let y = hacer(&r, 3.0);
            assert!(
                y.0.len() as f64 >= 3.0 / r.paso() * f64::from(TASA) * 0.98,
                "{e:?}"
            );
            assert_eq!(y.0.len(), y.1.len());
            assert!(
                y.0.iter()
                    .chain(&y.1)
                    .all(|v| v.is_finite() && v.abs() <= 0.9),
                "{e:?}"
            );
            assert!(y.0.iter().any(|v| v.abs() > 0.02), "{e:?}");
        }
    }

    #[test]
    fn se_puede_cancelar() {
        let (m, _) = cancion(1.0);
        let r = crear(&m, None, &Receta::default(), &mut |_| false);
        assert!(matches!(r, Err(NsError::Cancelled)));
    }
}
