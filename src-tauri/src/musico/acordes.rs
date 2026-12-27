//! Los acordes de una canción, pulso a pulso, y su tonalidad.
//!
//! De cada pulso se mide cuánto hay de cada nota (croma) en la armonía y en el
//! bajo por separado. Cada acorde posible dice cuánto se parece a eso, y un
//! camino de Viterbi elige la sucesión más creíble: cambiar cuesta, y cuesta
//! menos al empezar un compás.

use std::f64::consts::TAU;

use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::notas::{Activacion, PRIMERA, TASA};

/// Cuánto hay de cada una de las doce notas, desde do.
pub type Croma = [f32; 12];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoAcorde {
    Mayor,
    Menor,
    Septima,
    MayorSeptima,
    MenorSeptima,
    Sus2,
    Sus4,
    Disminuido,
    Semidisminuido,
    DisminuidoSeptima,
    Aumentado,
}

impl TipoAcorde {
    pub const TODOS: [Self; 11] = [
        Self::Mayor,
        Self::Menor,
        Self::Septima,
        Self::MayorSeptima,
        Self::MenorSeptima,
        Self::Sus2,
        Self::Sus4,
        Self::Disminuido,
        Self::Semidisminuido,
        Self::DisminuidoSeptima,
        Self::Aumentado,
    ];

    /// Los intervalos desde la raíz, en semitonos.
    #[must_use]
    pub fn intervalos(self) -> &'static [u8] {
        match self {
            Self::Mayor => &[0, 4, 7],
            Self::Menor => &[0, 3, 7],
            Self::Septima => &[0, 4, 7, 10],
            Self::MayorSeptima => &[0, 4, 7, 11],
            Self::MenorSeptima => &[0, 3, 7, 10],
            Self::Sus2 => &[0, 2, 7],
            Self::Sus4 => &[0, 5, 7],
            Self::Disminuido => &[0, 3, 6],
            Self::Semidisminuido => &[0, 3, 6, 10],
            Self::DisminuidoSeptima => &[0, 3, 6, 9],
            Self::Aumentado => &[0, 4, 8],
        }
    }

    /// Lo raro que es en la música popular: con la misma evidencia gana el
    /// acorde sencillo.
    fn rareza(self) -> f32 {
        match self {
            Self::Mayor | Self::Menor => 0.0,
            Self::MenorSeptima => 0.035,
            Self::Septima | Self::MayorSeptima => 0.045,
            Self::Sus2 | Self::Sus4 => 0.055,
            Self::Disminuido | Self::Semidisminuido => 0.09,
            Self::DisminuidoSeptima | Self::Aumentado => 0.11,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Acorde {
    /// De 0 (do) a 11 (si).
    pub raiz: u8,
    pub tipo: TipoAcorde,
    /// La nota del bajo si no es la raíz.
    pub bajo: Option<u8>,
}

impl Acorde {
    /// El acorde unos semitonos más arriba.
    #[must_use]
    pub fn subido(self, semitonos: i32) -> Self {
        let s = |n: u8| (i32::from(n) + semitonos).rem_euclid(12) as u8;
        Self {
            raiz: s(self.raiz),
            tipo: self.tipo,
            bajo: self.bajo.map(s),
        }
    }

    #[must_use]
    pub fn valido(self) -> bool {
        self.raiz < 12 && self.bajo.is_none_or(|b| b < 12)
    }
}

/// Un acorde y cuándo suena, en segundos de la canción.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AcordeEnTiempo {
    pub inicio: f64,
    pub fin: f64,
    /// `None` donde no hay armonía.
    pub acorde: Option<Acorde>,
    /// De 0 a 1.
    pub confianza: f32,
    /// Lo puso la persona.
    #[serde(default)]
    pub corregido: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Tonalidad {
    /// De 0 (do) a 11 (si).
    pub tonica: u8,
    pub menor: bool,
}

impl Tonalidad {
    /// La tonalidad unos semitonos más arriba.
    #[must_use]
    pub fn subida(self, semitonos: i32) -> Self {
        Self {
            tonica: (i32::from(self.tonica) + semitonos).rem_euclid(12) as u8,
            ..self
        }
    }

    /// Los sostenidos de su armadura; negativo son bemoles. De −6 a 5.
    #[must_use]
    pub fn quintas(self) -> i32 {
        let mayor = (i32::from(self.tonica) + if self.menor { 3 } else { 0 }) % 12;
        // Cada quinta suma siete semitonos: el inverso de 7 módulo 12 es 7.
        let q = mayor * 7 % 12;
        if q > 5 {
            q - 12
        } else {
            q
        }
    }
}

const N: usize = 8192;
const PASO: usize = 2048;

/// Cuánto se desvía la canción del la de 440 Hz, en semitonos (−0,5 a 0,5).
#[must_use]
pub fn afinacion(x: &[f32]) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    // Un marco de cada cuatro sobra para medirlo.
    espectros(x, PASO * 4, |_, m| {
        for i in 40..(m.len() / 4) {
            let (a, b, c) = (f64::from(m[i - 1]), f64::from(m[i]), f64::from(m[i + 1]));
            if b <= a || b <= c || b < 1e-3 {
                continue;
            }
            let d = 0.5 * (a - c) / (a - 2.0 * b + c);
            let hz = (i as f64 + d) * f64::from(TASA) / N as f64;
            let p = 12.0 * (hz / 440.0).log2();
            re += b * (TAU * p).cos();
            im += b * (TAU * p).sin();
        }
    });
    im.atan2(re) / TAU
}

fn espectros(x: &[f32], paso: usize, mut f: impl FnMut(f64, &[f32])) {
    let fft = FftPlanner::<f32>::new().plan_fft_forward(N);
    let v: Vec<f32> = (0..N)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos())
        .collect();
    let mut b = vec![Complex::default(); N];
    let mut mag = vec![0f32; N / 2];
    let mut i = 0;
    while i < x.len() {
        for (j, c) in b.iter_mut().enumerate() {
            // La ventana se centra en su instante.
            let m = (i + j).checked_sub(N / 2).and_then(|k| x.get(k));
            *c = Complex::new(m.copied().unwrap_or(0.0) * v[j], 0.0);
        }
        fft.process(&mut b);
        for (m, c) in mag.iter_mut().zip(&b) {
            *m = c.norm() * 4.0 / N as f32;
        }
        f(i as f64 / f64::from(TASA), &mag);
        i += paso;
    }
}

/// El croma medio de cada intervalo `[t[i], t[i + 1])`, entre dos teclas MIDI.
/// Se descuentan los armónicos de las notas más graves, que si no parecen
/// notas del acorde.
#[must_use]
pub fn cromas(x: &[f32], t: &[f64], afinacion: f64, grave: u8, aguda: u8) -> Vec<Croma> {
    let n = t.len().saturating_sub(1);
    let mut suma = vec![[0f32; 12]; n];
    let mut cuantos = vec![0u32; n];
    let teclas = usize::from(aguda - grave) + 1;
    let centro = |k: usize| {
        440.0 * 2f64.powf((f64::from(grave) + k as f64 - 69.0 + afinacion) / 12.0) * N as f64
            / f64::from(TASA)
    };
    let zonas: Vec<(usize, usize)> = (0..teclas)
        .map(|k| {
            let c = centro(k);
            let a = (c * 2f64.powf(-0.35 / 12.0)).round() as usize;
            let b = (c * 2f64.powf(0.35 / 12.0)).round() as usize;
            (a.max(1), b.max(a.max(1)).min(N / 2 - 1))
        })
        .collect();
    let mut s = vec![0f32; teclas];
    espectros(x, PASO, |seg, m| {
        let Some(i) = t.partition_point(|v| *v <= seg).checked_sub(1) else {
            return;
        };
        if i >= n {
            return;
        }
        for (v, (a, b)) in s.iter_mut().zip(&zonas) {
            *v = m[*a..=*b].iter().fold(0f32, |m, x| m.max(*x)).sqrt();
        }
        for k in 0..teclas {
            let v = s[k];
            for (d, g) in [(12, 0.5), (19, 0.4), (24, 0.3), (28, 0.25), (31, 0.2)] {
                if let Some(x) = s.get_mut(k + d) {
                    *x = (*x - v * g).max(0.0);
                }
            }
        }
        cuantos[i] += 1;
        for k in 0..teclas {
            let a = k.saturating_sub(6);
            let b = (k + 7).min(teclas);
            let media = s[a..b].iter().sum::<f32>() / (b - a) as f32;
            suma[i][(usize::from(grave) + k) % 12] += (s[k] - media).max(0.0);
        }
    });
    for (c, n) in suma.iter_mut().zip(cuantos) {
        for v in c.iter_mut() {
            *v /= n.max(1) as f32;
        }
    }
    // Un pulso más corto que el paso puede quedarse sin marco propio.
    for i in 1..n {
        if suma[i].iter().all(|v| *v == 0.0) && t[i + 1] - t[i] < 0.2 {
            suma[i] = suma[i - 1];
        }
    }
    suma
}

/// El croma de cada intervalo según las notas que oyó el modelo.
#[must_use]
pub fn cromas_de_notas(a: &Activacion, t: &[f64], grave: u8, aguda: u8) -> Vec<Croma> {
    t.windows(2)
        .map(|v| {
            let mut c = [0f32; 12];
            for (k, x) in a.media(v[0], v[1]).iter().enumerate() {
                let midi = PRIMERA + k as u8;
                // El modelo nunca da cero: lo flojo es fondo.
                if (grave..=aguda).contains(&midi) && *x > 0.08 {
                    c[usize::from(midi % 12)] += x;
                }
            }
            c
        })
        .collect()
}

/// Suma dos lecturas del mismo sonido, cada una con su peso y a la misma escala.
#[must_use]
pub fn mezclar(partes: &[(&[Croma], f32)]) -> Vec<Croma> {
    let n = partes.iter().map(|(c, _)| c.len()).min().unwrap_or(0);
    let mut r = vec![[0f32; 12]; n];
    for (c, peso) in partes {
        let mut m: Vec<f32> = c.iter().map(|c| c.iter().sum()).collect();
        m.sort_by(f32::total_cmp);
        let escala = m.get(m.len() * 3 / 4).copied().unwrap_or(0.0);
        if escala <= 0.0 {
            continue;
        }
        for (r, c) in r.iter_mut().zip(*c) {
            for (r, v) in r.iter_mut().zip(c) {
                *r += v / escala * peso;
            }
        }
    }
    r
}

fn norma(c: &Croma) -> f32 {
    c.iter().map(|v| v * v).sum::<f32>().sqrt()
}

const ESTADOS: usize = 12 * 11 + 1;
const NADA: usize = ESTADOS - 1;
/// Lo que pesa el parecido frente a lo que cuesta cambiar.
const FIRMEZA: f32 = 14.0;
/// Por debajo de este parecido no hay acorde.
const PARECIDO_NADA: f32 = 0.58;

fn de_estado(e: usize) -> Option<(u8, TipoAcorde)> {
    (e < NADA).then(|| ((e / 11) as u8, TipoAcorde::TODOS[e % 11]))
}

/// Cuánto se parece un pulso a cada acorde.
fn parecidos(alto: &Croma, bajo: &Croma, volumen: f32, tono: Option<Tonalidad>) -> [f32; ESTADOS] {
    let mut r = [0f32; ESTADOS];
    let n = norma(alto);
    r[NADA] = PARECIDO_NADA;
    if n <= 1e-6 || volumen < 0.08 {
        r[NADA] = 1.2;
        return r;
    }
    let nb = bajo.iter().fold(0f32, |m, v| m.max(*v));
    for (e, v) in r.iter_mut().enumerate().take(NADA) {
        let Some((raiz, tipo)) = de_estado(e) else {
            continue;
        };
        let nota = |i: u8| usize::from((raiz + i) % 12);
        let (mut punto, mut cuadrado) = (0.0, 0.0);
        for (k, i) in tipo.intervalos().iter().enumerate() {
            let peso = [1.0f32, 1.0, 0.85, 0.75][k];
            punto += alto[nota(*i)] * peso;
            cuadrado += peso * peso;
        }
        *v = punto / (n * f32::sqrt(cuadrado)) - tipo.rareza();
        if nb > 1e-6 {
            let otra = tipo.intervalos()[1..]
                .iter()
                .fold(0f32, |m, i| m.max(bajo[nota(*i)]));
            *v += 0.16 * (bajo[nota(0)].max(0.55 * otra) / nb);
        }
        if let Some(t) = tono {
            let grado = |i: u8| (raiz + i + 12 - t.tonica) % 12;
            let escala: &[u8] = if t.menor {
                // La sensible del menor armónico también es de casa.
                &[0, 2, 3, 5, 7, 8, 10, 11]
            } else {
                &[0, 2, 4, 5, 7, 9, 11]
            };
            let fuera = tipo
                .intervalos()
                .iter()
                .filter(|i| !escala.contains(&grado(**i)))
                .count();
            *v -= 0.025 * fuera as f32;
        }
    }
    r
}

/// Lo que se sabe de la canción antes de buscar sus acordes.
pub struct Oido<'a> {
    /// Los pulsos y el final: un acorde por intervalo.
    pub pulsos: &'a [f64],
    /// El croma de la armonía y el del bajo en cada pulso.
    pub alto: &'a [Croma],
    pub bajo: &'a [Croma],
    /// El lugar de cada pulso en su compás, y cuántos tiene el compás.
    pub lugar: &'a dyn Fn(usize) -> usize,
    pub por_compas: usize,
}

/// Los acordes más creíbles de la canción y su tonalidad.
#[must_use]
pub fn reconocer(o: &Oido) -> (Vec<AcordeEnTiempo>, Tonalidad) {
    let n = o
        .alto
        .len()
        .min(o.bajo.len())
        .min(o.pulsos.len().saturating_sub(1));
    let mut total: Croma = [0.0; 12];
    for c in &o.alto[..n] {
        let m = norma(c).max(1e-6);
        for (t, v) in total.iter_mut().zip(c) {
            *t += v / m;
        }
    }
    // Primero sin saber la tonalidad; con los acordes que salen se decide, y la
    // segunda vuelta desempata con ella.
    let previa = camino(o, n, None);
    let tono = tonalidad(&total, &previa);
    let mut acordes = camino(o, n, Some(tono));
    for a in &mut acordes {
        poner_bajo(a, o);
    }
    (acordes, tono)
}

/// Cuántos pulsos tiene el compás y cuál es el primero, según dónde cambian los
/// acordes: casi siempre lo hacen al empezar un compás. `fase` y `confianza` son
/// el primer tiempo que oyó el análisis de la estructura y cuánto se fía de él.
#[must_use]
pub fn medir_compas(
    pulsos: &[f64],
    alto: &[Croma],
    bajo: &[Croma],
    fase: usize,
    confianza: f64,
) -> (usize, usize) {
    let n = alto
        .len()
        .min(bajo.len())
        .min(pulsos.len().saturating_sub(1));
    let o = Oido {
        pulsos,
        alto,
        bajo,
        // Sin compás todavía: cambiar cuesta lo mismo en cualquier pulso.
        lugar: &|_| 0,
        por_compas: 1,
    };
    let cambios: Vec<usize> = camino(&o, n, None)
        .iter()
        .skip(1)
        .filter(|a| a.acorde.is_some())
        .map(|a| pulsos.partition_point(|p| *p < a.inicio - 1e-6))
        .collect();
    if cambios.len() < 8 {
        return (4, fase % 4);
    }
    // Cuántas veces más de lo que tocaría por azar cambian en ese lugar.
    let ventaja = |m: usize, f: usize| {
        let k = cambios.iter().filter(|i| **i % m == f % m).count();
        (k * m) as f64 / cambios.len() as f64
    };
    let mejor = |m: usize| {
        (0..m)
            .map(|f| {
                let previo = if m == 4 && f == fase % 4 {
                    confianza
                } else {
                    0.0
                };
                (ventaja(m, f) + previo.min(1.0), f)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0.0, 0))
    };
    let (cuatro, tres) = (mejor(4), mejor(3));
    if tres.0 > 1.7 && tres.0 > cuatro.0 * 1.25 && cambios.len() >= 16 {
        (3, tres.1)
    } else {
        (4, cuatro.1)
    }
}

fn camino(o: &Oido, n: usize, tono: Option<Tonalidad>) -> Vec<AcordeEnTiempo> {
    if n == 0 {
        return Vec::new();
    }
    let mut volumen: Vec<f32> = o.alto[..n].iter().map(norma).collect();
    let mut orden = volumen.clone();
    orden.sort_by(f32::total_cmp);
    let tope = orden[(n - 1) * 9 / 10].max(1e-6);
    for v in &mut volumen {
        *v /= tope;
    }
    let p: Vec<[f32; ESTADOS]> = (0..n)
        .map(|i| parecidos(&o.alto[i], &o.bajo[i], volumen[i], tono))
        .collect();
    let mut viene = vec![[0u8; ESTADOS]; n];
    let mut suma = p[0].map(|v| v * FIRMEZA);
    for i in 1..n {
        let lugar = (o.lugar)(i);
        let coste = if lugar == 0 {
            1.0
        } else if o.por_compas == 4 && lugar == 2 {
            1.9
        } else {
            3.2
        };
        let mejor = (0..ESTADOS)
            .max_by(|a, b| suma[*a].total_cmp(&suma[*b]))
            .unwrap_or(NADA);
        let cambio = suma[mejor] - coste;
        let mut nueva = [0f32; ESTADOS];
        for e in 0..ESTADOS {
            let (de, s) = if suma[e] >= cambio {
                (e, suma[e])
            } else {
                (mejor, cambio)
            };
            viene[i][e] = de as u8;
            nueva[e] = s + p[i][e] * FIRMEZA;
        }
        suma = nueva;
    }
    let mut e = (0..ESTADOS)
        .max_by(|a, b| suma[*a].total_cmp(&suma[*b]))
        .unwrap_or(NADA);
    let mut estados = vec![e; n];
    for i in (1..n).rev() {
        e = usize::from(viene[i][e]);
        estados[i - 1] = e;
    }
    let mut r: Vec<AcordeEnTiempo> = Vec::new();
    let mut desde = 0;
    for i in 1..=n {
        if i < n && estados[i] == estados[desde] {
            continue;
        }
        let e = estados[desde];
        // Lo seguro que es: cuánto le saca al mejor acorde de otra raíz.
        let media = |x: usize| p[desde..i].iter().map(|v| v[x]).sum::<f32>() / (i - desde) as f32;
        let mia = media(e);
        let rival = (0..ESTADOS)
            .filter(|x| *x == NADA || e == NADA || x / 11 != e / 11)
            .filter(|x| *x != e)
            .map(media)
            .fold(0f32, f32::max);
        let confianza = if e == NADA {
            1.0
        } else {
            let gana = ((mia - rival) / 0.22 + 0.35).clamp(0.0, 1.0);
            let encaja = ((mia - 0.6) / 0.35).clamp(0.0, 1.0);
            (gana * encaja).sqrt()
        };
        r.push(AcordeEnTiempo {
            inicio: o.pulsos[desde],
            fin: o.pulsos[i],
            acorde: de_estado(e).map(|(raiz, tipo)| Acorde {
                raiz,
                tipo,
                bajo: None,
            }),
            confianza,
            corregido: false,
        });
        desde = i;
    }
    r
}

/// Apunta la inversión si en el bajo manda otra nota del acorde.
fn poner_bajo(a: &mut AcordeEnTiempo, o: &Oido) {
    let Some(x) = &mut a.acorde else { return };
    let mut b = [0f32; 12];
    for (c, t) in o.bajo.iter().zip(o.pulsos) {
        if *t >= a.inicio - 1e-6 && *t < a.fin - 1e-6 {
            for (b, v) in b.iter_mut().zip(c) {
                *b += v;
            }
        }
    }
    let total: f32 = b.iter().sum();
    let raiz = b[usize::from(x.raiz)];
    let otra = x.tipo.intervalos()[1..]
        .iter()
        .map(|i| (x.raiz + i) % 12)
        .max_by(|p, q| b[usize::from(*p)].total_cmp(&b[usize::from(*q)]));
    if let Some(n) = otra {
        let v = b[usize::from(n)];
        if v > 0.45 * total && v > 2.5 * raiz {
            x.bajo = Some(n);
        }
    }
}

/// La tonalidad: el perfil de las notas (Krumhansl y Kessler) más lo que dicen
/// los acordes, que distinguen mejor un tono mayor de su relativo menor.
fn tonalidad(total: &Croma, acordes: &[AcordeEnTiempo]) -> Tonalidad {
    const MAYOR: [f64; 12] = [
        6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
    ];
    const MENOR: [f64; 12] = [
        6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
    ];
    let correlacion = |perfil: &[f64; 12], t: usize| {
        let x: Vec<f64> = (0..12).map(|i| f64::from(total[(i + t) % 12])).collect();
        let (mx, mp) = (
            x.iter().sum::<f64>() / 12.0,
            perfil.iter().sum::<f64>() / 12.0,
        );
        let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
        for (v, p) in x.iter().zip(perfil) {
            a += (v - mx) * (p - mp);
            b += (v - mx).powi(2);
            c += (p - mp).powi(2);
        }
        a / (b * c).sqrt().max(1e-9)
    };
    let dura: f64 = acordes
        .iter()
        .filter(|a| a.acorde.is_some())
        .map(|a| a.fin - a.inicio)
        .sum();
    let mejor = (0..24)
        .map(|k| {
            let (t, menor) = (k % 12, k >= 12);
            let c = correlacion(if menor { &MENOR } else { &MAYOR }, t);
            let encaja: f64 = acordes
                .iter()
                .filter_map(|a| a.acorde.map(|x| (x, a.fin - a.inicio)))
                .map(|(x, d)| {
                    let grado = (usize::from(x.raiz) + 12 - t) % 12;
                    let tercera_menor = x.tipo.intervalos().contains(&3);
                    let peso = match (menor, grado, tercera_menor) {
                        (false, 0, false) | (true, 0, true) => 1.0,
                        (false, 5 | 7, false) => 0.7,
                        (false, 2 | 4 | 9, true) => 0.55,
                        (true, 5 | 7, _) => 0.6,
                        (true, 3 | 8 | 10, false) => 0.55,
                        _ => 0.0,
                    };
                    peso * d
                })
                .sum();
            (c + 1.2 * encaja / dura.max(1.0), k)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0, |(_, k)| k);
    Tonalidad {
        tonica: (mejor % 12) as u8,
        menor: mejor >= 12,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acorde(raiz: u8, tipo: TipoAcorde) -> Acorde {
        Acorde {
            raiz,
            tipo,
            bajo: None,
        }
    }

    /// Acordes con armónicos, como una cuerda, un compás cada uno a 120.
    fn tocar(acordes: &[(Acorde, u8)], desafinado: f64) -> (Vec<f32>, Vec<f32>, Vec<f64>) {
        let t = TASA as usize;
        let n = t * 2 * acordes.len();
        let (mut alto, mut bajo) = (vec![0f32; n], vec![0f32; n]);
        let nota = |x: &mut [f32], midi: u8, i: usize| {
            let hz = 440.0 * 2f64.powf((f64::from(midi) - 69.0 + desafinado) / 12.0);
            for j in 0..t * 2 {
                let s = j as f64 / t as f64;
                for h in 1..6 {
                    let g = 0.1 / h as f64 * (-s * 0.8).exp();
                    x[i + j] += (TAU * hz * h as f64 * s).sin() as f32 * g as f32;
                }
            }
        };
        for (k, (a, b)) in acordes.iter().enumerate() {
            for i in a.tipo.intervalos() {
                nota(&mut alto, 60 + (a.raiz + i) % 12, k * t * 2);
            }
            nota(&mut bajo, 36 + b, k * t * 2);
        }
        let pulsos = (0..=acordes.len() * 4).map(|i| i as f64 * 0.5).collect();
        (alto, bajo, pulsos)
    }

    fn oir(acordes: &[(Acorde, u8)], desafinado: f64) -> (Vec<AcordeEnTiempo>, Tonalidad) {
        let (a, b, t) = tocar(acordes, desafinado);
        let af = afinacion(&a);
        assert!((af - desafinado).abs() < 0.05, "afinación {af}");
        let alto = cromas(&a, &t, af, 48, 88);
        let bajo = cromas(&b, &t, af, 28, 55);
        reconocer(&Oido {
            pulsos: &t,
            alto: &alto,
            bajo: &bajo,
            lugar: &|i| i % 4,
            por_compas: 4,
        })
    }

    #[test]
    fn reconoce_una_vuelta_con_septimas_inversiones_y_afinacion_corrida() {
        use TipoAcorde::*;
        let suena = [
            (acorde(0, Mayor), 0),
            (acorde(9, Menor), 9),
            (acorde(2, MenorSeptima), 2),
            (acorde(7, Septima), 7),
            (acorde(0, MayorSeptima), 0),
            (acorde(5, Mayor), 9),
            (acorde(7, Sus4), 7),
            (acorde(0, Mayor), 0),
        ];
        for d in [0.0, 0.3, -0.25] {
            let (r, tono) = oir(&suena, d);
            assert_eq!(
                tono,
                Tonalidad {
                    tonica: 0,
                    menor: false
                }
            );
            assert_eq!(r.len(), suena.len(), "{r:#?}");
            for (r, (a, b)) in r.iter().zip(&suena) {
                let x = r.acorde.unwrap();
                assert_eq!((x.raiz, x.tipo), (a.raiz, a.tipo));
                assert_eq!(x.bajo, (*b != a.raiz).then_some(*b));
                assert!(r.confianza > 0.4, "{r:?}");
            }
        }
    }

    #[test]
    fn el_silencio_no_tiene_acorde() {
        let t: Vec<f64> = (0..9).map(|i| f64::from(i) * 0.5).collect();
        let c = cromas(&vec![0.0; TASA as usize * 4], &t, 0.0, 48, 88);
        let (r, _) = reconocer(&Oido {
            pulsos: &t,
            alto: &c,
            bajo: &c,
            lugar: &|i| i % 4,
            por_compas: 4,
        });
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].acorde, None);
    }

    #[test]
    fn las_armaduras_son_las_de_siempre() {
        let q = |tonica, menor| Tonalidad { tonica, menor }.quintas();
        assert_eq!(q(0, false), 0);
        assert_eq!(q(7, false), 1);
        assert_eq!(q(5, false), -1);
        assert_eq!(q(9, true), 0);
        assert_eq!(q(4, true), 1);
        assert_eq!(q(6, false), -6);
        assert_eq!(q(11, false), 5);
        for t in 0..12 {
            assert!((-6..=5).contains(&q(t, true)));
        }
    }
}
