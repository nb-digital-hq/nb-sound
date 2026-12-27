//! De notas en segundos a figuras en compases.
//!
//! Cada pulso se parte en doce: ahí caben semicorcheas (3) y tresillos (4). Cada
//! pulso elige si es binario o ternario según dónde caen sus ataques. Un
//! pentagrama lleva una sola voz: una nota dura, como mucho, hasta la siguiente,
//! que es como se lee mejor una transcripción.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::acordes::Tonalidad;
use super::{Nota, Parte};
use crate::inteligencia_musical::estructura::Estructura;

/// Partes de un pulso.
pub const PULSO: u16 = 12;
/// Compases de una canción como mucho.
pub const MAX_COMPASES: usize = 1_500;
/// Notas a la vez en un ataque.
pub const MAX_TONOS: usize = 8;
/// Ataques de un compás como mucho.
pub const MAX_EVENTOS: usize = 84;

/// Cómo se cuentan los pulsos. Lo corrige la persona si el oído falla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Metrica {
    /// De 2 a 7.
    pub por_compas: u8,
    /// Pulsos que se corre el primer tiempo.
    pub corrido: u8,
    pub tempo: LecturaTempo,
}

/// La misma canción se puede contar al doble o a la mitad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum LecturaTempo {
    Normal,
    Doble,
    Mitad,
    /// Un pulso por cada uno y medio: una balada en 12/8 contada a dos.
    DosTercios,
}

impl Default for Metrica {
    fn default() -> Self {
        Self {
            por_compas: 4,
            corrido: 0,
            tempo: LecturaTempo::Normal,
        }
    }
}

impl Metrica {
    #[must_use]
    pub fn valida(self) -> bool {
        (2..=7).contains(&self.por_compas) && self.corrido < self.por_compas
    }
}

/// Los pulsos de la canción entera, que empiezan y acaban en compás.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rejilla {
    pub pulsos: Vec<f64>,
    pub por_compas: usize,
}

impl Rejilla {
    #[must_use]
    pub fn nueva(e: &Estructura, m: Metrica) -> Self {
        let mut p = e.pulsos.clone();
        p.dedup_by(|b, a| *b - *a < 0.05);
        let mut fase = 0;
        if p.len() < 8 {
            // Sin pulso no hay rejilla que medir: una de reserva, a su tempo o a 120.
            let paso = 60.0 / e.bpm.unwrap_or(120.0);
            let n = (e.duracion / paso).ceil() as usize + 1;
            p = (0..n.max(8)).map(|i| i as f64 * paso).collect();
        } else {
            fase = Self::fase(e);
        }
        match m.tempo {
            LecturaTempo::Normal => {}
            LecturaTempo::Doble => {
                p = p
                    .windows(2)
                    .flat_map(|w| [w[0], (w[0] + w[1]) / 2.0])
                    .chain(p.last().copied())
                    .collect();
                fase *= 2;
            }
            LecturaTempo::Mitad => {
                p = p.into_iter().skip(fase % 2).step_by(2).collect();
                fase /= 2;
            }
            LecturaTempo::DosTercios => {
                // Desde el primer tiempo hacia los dos lados, a pasos de 1,5.
                let desde = (fase as f64).rem_euclid(1.5);
                let en = |x: f64| {
                    let i = (x as usize).min(p.len() - 2);
                    p[i] + (p[i + 1] - p[i]) * (x - i as f64)
                };
                let n = ((p.len() - 1) as f64 - desde) / 1.5;
                p = (0..=n as usize)
                    .map(|k| en(desde + k as f64 * 1.5))
                    .collect();
                fase = (fase as f64 / 1.5) as usize;
            }
        }
        let n = usize::from(m.por_compas);
        let mut fase = (fase + usize::from(m.corrido)) % n;
        // Hacia atrás hasta el principio y hacia delante hasta el final.
        let paso = |a: &[f64]| {
            let k = a.len().min(9) - 1;
            ((a[k] - a[0]) / k as f64).max(0.15)
        };
        let antes = paso(&p);
        let mut delante = Vec::new();
        let mut t = p[0];
        while t > 0.02 || fase != 0 {
            t -= antes;
            delante.push(t);
            // Un pulso más por delante corre el primer tiempo un lugar.
            fase = (fase + 1) % n;
        }
        delante.reverse();
        delante.append(&mut p);
        let mut p = delante;
        let despues = paso(&p[p.len().saturating_sub(9)..]);
        while p.last().is_some_and(|t| *t < e.duracion - 0.02) || (p.len() - 1) % n != 0 {
            let t = p[p.len() - 1] + despues;
            p.push(t);
        }
        p.truncate(MAX_COMPASES * n + 1);
        Self {
            pulsos: p,
            por_compas: n,
        }
    }

    #[must_use]
    pub fn compases(&self) -> usize {
        self.pulsos.len().saturating_sub(1) / self.por_compas
    }

    /// Los pulsos de la estructura sin tocar y el lugar del primer tiempo.
    #[must_use]
    pub fn fase(e: &Estructura) -> usize {
        e.compases
            .first()
            .map_or(0, |c| e.pulsos.partition_point(|t| *t < c - 0.05))
    }

    /// El inicio de cada compás y el final del último.
    #[must_use]
    pub fn inicios(&self) -> Vec<f64> {
        self.pulsos
            .iter()
            .copied()
            .step_by(self.por_compas)
            .collect()
    }

    /// El pulso y qué parte de él ha pasado.
    fn lugar(&self, seg: f64) -> (usize, f64) {
        let ultimo = self.pulsos.len().saturating_sub(2);
        let i = self
            .pulsos
            .partition_point(|p| *p <= seg)
            .saturating_sub(1)
            .min(ultimo);
        let (a, b) = (self.pulsos[i], self.pulsos[i + 1]);
        (i, ((seg - a) / (b - a)).clamp(0.0, 1.0))
    }

    /// El instante de un lugar contado en partes de pulso desde el principio.
    #[must_use]
    pub fn instante(&self, parte: u32) -> f64 {
        let i = ((parte / u32::from(PULSO)) as usize).min(self.pulsos.len().saturating_sub(2));
        let f = f64::from(parte) / f64::from(PULSO) - i as f64;
        self.pulsos[i] + (self.pulsos[i + 1] - self.pulsos[i]) * f
    }
}

/// Un ataque dentro de su compás, en partes de pulso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Evento {
    pub paso: u16,
    pub dura: u16,
    /// En MIDI, de grave a agudo. Cota: [`MAX_TONOS`].
    pub tonos: Vec<u8>,
    /// Sigue sonando en el compás siguiente.
    pub ligado: bool,
}

/// Una nota escrita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Tono {
    pub midi: u8,
    /// De 0 (do) a 6 (si).
    pub letra: u8,
    pub alteracion: i8,
    pub octava: i8,
    /// Cuerda (1 es la más aguda) y traste, si se pidió tablatura.
    pub cuerda: Option<u8>,
    pub traste: Option<u8>,
}

/// Una figura o un silencio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Figura {
    pub paso: u16,
    /// Sus partes de pulso.
    pub dura: u16,
    /// 1 redonda, 2 blanca, 4 negra, 8 corchea, 16 semicorchea.
    pub valor: u8,
    pub puntillo: bool,
    pub tresillo: bool,
    /// Vacía es un silencio. Cota: [`MAX_TONOS`].
    pub tonos: Vec<Tono>,
    /// Ligada a la figura siguiente.
    pub ligada: bool,
    /// La sílaba que se canta.
    pub palabra: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CompasNotado {
    /// Uno, o dos en la armonía (mano derecha e izquierda). Cota: dos, de
    /// [`MAX_EVENTOS`] figuras.
    pub pentagramas: Vec<Vec<Figura>>,
    /// Lo mismo sin partir en figuras, para corregirlo. Cota: [`MAX_EVENTOS`].
    pub eventos: Vec<Evento>,
    /// De 0 a 1. Por debajo de la mitad se enseña como dudoso.
    pub confianza: f32,
    /// Lo escribió la persona.
    pub corregido: bool,
}

/// Lo que oye una parte, ya en compases y sin escribir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompasOido {
    pub eventos: Vec<Evento>,
    pub confianza: f32,
}

/// Lleva las notas a la rejilla.
#[must_use]
pub fn cuantizar(notas: &[Nota], r: &Rejilla, parte: Parte, pulso: f32) -> Vec<CompasOido> {
    let n = r.compases();
    let compas = u32::from(PULSO) * r.por_compas as u32;
    let total = compas * n as u32;
    let mut lugares: Vec<(usize, f64)> = notas.iter().map(|x| r.lugar(x.inicio)).collect();
    // Lo que casi es el pulso siguiente, lo es.
    for l in &mut lugares {
        if l.1 > 0.9 {
            *l = (l.0 + 1, 0.0);
        }
    }
    let mut tresillo = vec![false; r.pulsos.len() + 1];
    let mut i = 0;
    while i < lugares.len() {
        let p = lugares[i].0;
        let j = i + lugares[i..].iter().take_while(|l| l.0 == p).count();
        let error = |k: f64| {
            lugares[i..j]
                .iter()
                .map(|(_, f)| (f - (f * k).round() / k).abs())
                .sum::<f64>()
                / (j - i) as f64
        };
        let ternario = lugares[i..j]
            .iter()
            .any(|(_, f)| (f - 1.0 / 3.0).abs() < 0.06 || (f - 2.0 / 3.0).abs() < 0.06);
        tresillo[p] = ternario && error(3.0) < 0.55 * error(4.0);
        i = j.max(i + 1);
    }
    let ajustar = |p: usize, f: f64| -> (u32, u32) {
        let k = if tresillo[p.min(tresillo.len() - 1)] {
            3
        } else {
            4
        };
        let paso = u32::from(PULSO) / k;
        (
            p as u32 * u32::from(PULSO) + (f * f64::from(k)).round() as u32 * paso,
            paso,
        )
    };
    struct Ataque {
        en: u32,
        fin: u32,
        tonos: Vec<(u8, f32)>,
        error: f64,
    }
    let mut ataques: Vec<Ataque> = Vec::new();
    for (x, (p, f)) in notas.iter().zip(&lugares) {
        let (en, paso) = ajustar(*p, *f);
        let (q, g) = r.lugar(x.fin);
        let fin = if parte == Parte::Bateria {
            en + paso
        } else {
            ajustar(q, g).0.max(en + paso)
        };
        if en >= total {
            continue;
        }
        let error = (f * f64::from(PULSO) - (f64::from(en) - *p as f64 * f64::from(PULSO))).abs();
        match ataques.iter_mut().rev().take(6).find(|a| a.en == en) {
            Some(a) => {
                a.fin = a.fin.max(fin);
                a.error = a.error.max(error);
                match a.tonos.iter_mut().find(|t| t.0 == x.tono) {
                    Some(t) => t.1 = t.1.max(x.fuerza),
                    None => a.tonos.push((x.tono, x.fuerza)),
                }
            }
            None => ataques.push(Ataque {
                en,
                fin,
                tonos: vec![(x.tono, x.fuerza)],
                error,
            }),
        }
    }
    ataques.sort_by_key(|a| a.en);
    let mut salida: Vec<CompasOido> = (0..n)
        .map(|_| CompasOido {
            eventos: Vec::new(),
            confianza: 1.0,
        })
        .collect();
    let mut dudas = vec![(0.0f32, 0u32); n];
    for i in 0..ataques.len() {
        let tope = ataques.get(i + 1).map_or(total, |a| a.en);
        let a = &mut ataques[i];
        a.fin = a.fin.min(tope).min(total);
        // Un silencio más corto que una corchea es respirar, no callar.
        if tope - a.fin <= 6 && (parte != Parte::Bateria || tope - a.en <= 12) {
            a.fin = tope;
        }
        a.tonos.sort_by(|x, y| y.1.total_cmp(&x.1));
        a.tonos.truncate(MAX_TONOS);
        let fuerza = a.tonos.iter().map(|t| t.1).sum::<f32>() / a.tonos.len() as f32;
        let mut tonos: Vec<u8> = a.tonos.iter().map(|t| t.0).collect();
        tonos.sort_unstable();
        let suyo = (a.en / compas) as usize;
        let claro = ((fuerza - 0.2) / 0.35).clamp(0.0, 1.0);
        let justo = (1.0 - a.error as f32 / 2.2).clamp(0.0, 1.0);
        dudas[suyo].0 += claro * 0.6 + justo * 0.4;
        dudas[suyo].1 += 1;
        let mut en = a.en;
        while en < a.fin {
            let c = en / compas;
            let fin = a.fin.min((c + 1) * compas);
            let e = &mut salida[c as usize].eventos;
            if e.len() < MAX_EVENTOS {
                e.push(Evento {
                    paso: (en - c * compas) as u16,
                    dura: (fin - en) as u16,
                    tonos: tonos.clone(),
                    ligado: fin < a.fin,
                });
            }
            en = fin;
        }
    }
    for (s, (suma, k)) in salida.iter_mut().zip(dudas) {
        if k > 0 {
            s.confianza = (suma / k as f32) * (0.55 + 0.45 * pulso.clamp(0.0, 1.0));
        }
    }
    salida
}

/// Escribe una nota en su tonalidad: sol sostenido en la mayor, la bemol en fa
/// menor.
#[must_use]
pub fn escribir(midi: u8, t: Tonalidad) -> Tono {
    let q = t.quintas();
    let desde = q - if t.menor { 3 } else { 4 };
    let quinta = i32::from(midi) * 7 % 12;
    let f = desde + (quinta - desde).rem_euclid(12);
    let alteracion = (f + 1).div_euclid(7);
    Tono {
        midi,
        letra: (f * 4).rem_euclid(7) as u8,
        alteracion: alteracion as i8,
        octava: ((i32::from(midi) - alteracion).div_euclid(12) - 1) as i8,
        cuerda: None,
        traste: None,
    }
}

/// Si los ataques de un compás caben en él, en orden y sin pisarse.
#[must_use]
pub fn valido(eventos: &[Evento], por_compas: usize) -> bool {
    let total = por_compas * usize::from(PULSO);
    let mut en = 0;
    eventos.len() <= MAX_EVENTOS
        && eventos.iter().all(|e| {
            let (a, b) = (
                usize::from(e.paso),
                usize::from(e.paso) + usize::from(e.dura),
            );
            let bien = a >= en
                && e.dura > 0
                && b <= total
                && (1..=MAX_TONOS).contains(&e.tonos.len())
                && e.tonos.iter().all(|t| (12..=120).contains(t))
                && (e.paso % 3 == 0 || e.paso % 4 == 0)
                && (b % 3 == 0 || b % 4 == 0);
            en = b;
            bien
        })
}

const VALORES: [(u16, u8, bool); 8] = [
    (48, 1, false),
    (36, 2, true),
    (24, 2, false),
    (18, 4, true),
    (12, 4, false),
    (9, 8, true),
    (6, 8, false),
    (3, 16, false),
];

/// Parte `[a, b)` en figuras que se leen: ninguna esconde un pulso.
fn partir(mut a: u16, b: u16, ternario: &[bool]) -> Vec<(u16, u16, u8, bool, bool)> {
    let mut r = Vec::new();
    while a < b {
        let p = usize::from(a / PULSO);
        let dentro = a % PULSO;
        let fin = (p as u16 + 1) * PULSO;
        let (dura, valor, puntillo, tres) =
            if ternario.get(p) == Some(&true) && (dentro != 0 || b < fin) {
                let d = b.min(fin) - a;
                // Dentro de un tresillo solo caben uno o dos tercios.
                let d = if d >= 8 { 8 } else { 4.min(d) };
                (d, if d == 8 { 4 } else { 8 }, false, true)
            } else {
                let queda = b - a;
                let (d, v, s) = VALORES
                    .into_iter()
                    .find(|(d, _, _)| {
                        let sale = a + d;
                        let en_ternario = !sale.is_multiple_of(PULSO)
                            && ternario.get(usize::from(sale / PULSO)) == Some(&true);
                        *d <= queda
                            && !en_ternario
                            && match (d, dentro) {
                                (48, _) => a.is_multiple_of(48),
                                (36, _) => a.is_multiple_of(48) || a % 48 == 12,
                                (24, _) => dentro == 0,
                                (18, _) => a.is_multiple_of(24),
                                (12, 0) => true,
                                // Una síncopa de corchea se lee bien si no tapa la mitad.
                                (12, 6) => a % 24 == 6,
                                (12, _) => false,
                                (9, x) => x == 0 || x == 3,
                                (6, x) => x == 0 || x == 6 || x == 3,
                                _ => true,
                            }
                    })
                    .unwrap_or((queda.min(3), 16, false));
                (d, v, s, false)
            };
        r.push((a, dura, valor, puntillo, tres));
        a += dura;
    }
    r
}

/// Escribe un pentagrama. `tonos` elige qué notas de cada ataque le tocan.
#[must_use]
pub fn figuras(
    eventos: &[Evento],
    por_compas: usize,
    tono: Tonalidad,
    elegir: &dyn Fn(&Evento) -> Vec<u8>,
) -> Vec<Figura> {
    let total = por_compas as u16 * PULSO;
    let mut ternario = vec![false; por_compas];
    let mias: Vec<(u16, u16, Vec<u8>, bool)> = eventos
        .iter()
        .map(|e| (e.paso, e.paso + e.dura, elegir(e), e.ligado))
        .filter(|e| !e.2.is_empty())
        .collect();
    for (a, b, _, _) in &mias {
        for x in [*a, *b] {
            if x % 3 != 0 {
                if let Some(t) = ternario.get_mut(usize::from(x / PULSO)) {
                    *t = true;
                }
            }
        }
    }
    if mias.is_empty() {
        return vec![Figura {
            paso: 0,
            dura: total,
            valor: 1,
            puntillo: false,
            tresillo: false,
            tonos: Vec::new(),
            ligada: false,
            palabra: None,
        }];
    }
    let mut r = Vec::new();
    let mut poner = |a: u16, b: u16, tonos: &[u8], ligado: bool| {
        let partes = partir(a, b, &ternario);
        let n = partes.len();
        for (i, (paso, dura, valor, puntillo, tresillo)) in partes.into_iter().enumerate() {
            r.push(Figura {
                paso,
                dura,
                valor,
                puntillo,
                tresillo,
                tonos: tonos.iter().map(|t| escribir(*t, tono)).collect(),
                ligada: !tonos.is_empty() && (i + 1 < n || ligado),
                palabra: None,
            });
        }
    };
    let mut en = 0;
    for (i, (a, b, tonos, ligado)) in mias.iter().enumerate() {
        if *a > en {
            poner(en, *a, &[], false);
        }
        // En una mano sola la nota llega hasta la siguiente suya.
        let b = mias.get(i + 1).map_or(*b, |s| (*b).min(s.0));
        poner(*a, b, tonos, *ligado && b == total);
        en = b;
    }
    if en < total {
        poner(en, total, &[], false);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::musico::acordes::Tonalidad;

    const DO: Tonalidad = Tonalidad {
        tonica: 0,
        menor: false,
    };

    fn rejilla() -> Rejilla {
        Rejilla {
            pulsos: (0..=16).map(|i| f64::from(i) * 0.5).collect(),
            por_compas: 4,
        }
    }

    fn nota(pulso: f64, dura: f64, tono: u8) -> Nota {
        Nota {
            inicio: pulso * 0.5,
            fin: (pulso + dura) * 0.5,
            tono,
            fuerza: 0.8,
        }
    }

    fn todas(e: &Evento) -> Vec<u8> {
        e.tonos.clone()
    }

    #[test]
    fn cada_compas_suma_justo_lo_que_dura() {
        let mut azar = 7u32;
        for por_compas in 2..=7u16 {
            for _ in 0..300 {
                let total = por_compas * PULSO;
                let mut en = 0;
                let mut e = Vec::new();
                while en < total {
                    azar = azar.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let p = (azar >> 20) as u16;
                    let paso = if en % 12 == 0 && p.is_multiple_of(5) {
                        4
                    } else if en % 3 == 0 {
                        3
                    } else {
                        4
                    };
                    let a = en + paso * (p % 3);
                    let mut b = a + paso * (1 + p / 3 % 7);
                    if !b.is_multiple_of(12) && b / 12 != a / 12 {
                        b = b / 12 * 12;
                    }
                    let b = b.min(total);
                    if b <= a {
                        break;
                    }
                    e.push(Evento {
                        paso: a,
                        dura: b - a,
                        tonos: vec![60],
                        ligado: false,
                    });
                    en = b;
                }
                let f = figuras(&e, por_compas.into(), DO, &todas);
                let mut espera = 0;
                for x in &f {
                    assert_eq!(x.paso, espera, "{e:?}\n{f:?}");
                    espera += x.dura;
                    if x.valor == 1 && x.tonos.is_empty() && f.len() == 1 {
                        continue;
                    }
                    let base = match (x.valor, x.tresillo) {
                        (1, false) => 48,
                        (2, false) => 24,
                        (4, false) => 12,
                        (8, false) => 6,
                        (16, false) => 3,
                        (4, true) => 8,
                        (8, true) => 4,
                        _ => panic!("{x:?}"),
                    };
                    assert_eq!(
                        x.dura,
                        base + if x.puntillo { base / 2 } else { 0 },
                        "{e:?} {x:?}"
                    );
                }
                assert_eq!(espera, total);
            }
        }
    }

    #[test]
    fn cuantiza_corcheas_tresillos_y_ligaduras_entre_compases() {
        let n = [
            nota(0.02, 0.45, 60),
            nota(0.49, 0.5, 62),
            nota(1.01, 0.3, 64),
            nota(1.33, 0.3, 65),
            nota(1.67, 0.3, 67),
            nota(3.0, 2.0, 72),
        ];
        let c = cuantizar(&n, &rejilla(), Parte::Voz, 1.0);
        assert_eq!(c.len(), 4);
        let e = &c[0].eventos;
        assert_eq!(
            e.iter().map(|e| (e.paso, e.dura)).collect::<Vec<_>>(),
            [(0, 6), (6, 6), (12, 4), (16, 4), (20, 4), (36, 12)]
        );
        assert!(e[5].ligado);
        assert_eq!((c[1].eventos[0].paso, c[1].eventos[0].dura), (0, 12));
        assert!(c[0].confianza > 0.8);
        let f = figuras(e, 4, DO, &todas);
        assert_eq!(f.iter().filter(|x| x.tresillo).count(), 3);
        assert!(f.last().unwrap().ligada);
        assert!(valido(e, 4));
        assert!(!valido(e, 3));
    }

    #[test]
    fn las_notas_se_escriben_segun_la_tonalidad() {
        let t = |tonica, menor| Tonalidad { tonica, menor };
        let n = |m, k| {
            let x = escribir(m, k);
            (x.letra, x.alteracion, x.octava)
        };
        assert_eq!(n(60, DO), (0, 0, 4));
        assert_eq!(n(66, t(7, false)), (3, 1, 4)); // fa sostenido
        assert_eq!(n(70, t(5, false)), (6, -1, 4)); // si bemol
        assert_eq!(n(68, t(9, true)), (4, 1, 4)); // la sensible de la menor
        assert_eq!(n(71, t(6, false)), (0, -1, 5)); // do bemol, en su octava
        assert_eq!(n(61, t(8, false)), (1, -1, 4)); // re bemol
        for m in 21..109 {
            for k in 0..24 {
                let x = escribir(m, t(k % 12, k >= 12));
                let base = [0, 2, 4, 5, 7, 9, 11][usize::from(x.letra)];
                let vuelve = (i32::from(x.octava) + 1) * 12 + base + i32::from(x.alteracion);
                assert_eq!(vuelve, i32::from(m));
                assert!(x.alteracion.abs() <= 2);
            }
        }
    }

    #[test]
    fn la_rejilla_cubre_la_cancion_y_respeta_el_primer_tiempo() {
        let mut e: Estructura = serde_json::from_value(serde_json::json!({
            "version": 3, "duracion": 30.0, "bpm": 120.0, "confianza_pulso": 1.0,
            "pulsos": [], "compases": [], "confianza_compas": 1.0,
            "energia": [], "croma": [], "voz": null, "secciones": []
        }))
        .unwrap();
        e.pulsos = (0..50).map(|i| 1.2 + f64::from(i) * 0.5).collect();
        e.compases = (0..12).map(|i| 2.2 + f64::from(i) * 2.0).collect();
        for (metrica, dentro) in [
            (Metrica::default(), 2.2),
            (
                Metrica {
                    corrido: 1,
                    ..Metrica::default()
                },
                2.7,
            ),
            (
                Metrica {
                    por_compas: 3,
                    ..Metrica::default()
                },
                2.2,
            ),
            (
                Metrica {
                    tempo: LecturaTempo::Doble,
                    ..Metrica::default()
                },
                2.2,
            ),
            (
                Metrica {
                    tempo: LecturaTempo::Mitad,
                    ..Metrica::default()
                },
                2.2,
            ),
            (
                Metrica {
                    tempo: LecturaTempo::DosTercios,
                    ..Metrica::default()
                },
                2.2,
            ),
        ] {
            let r = Rejilla::nueva(&e, metrica);
            assert!(r.pulsos[0] <= 0.02 && *r.pulsos.last().unwrap() >= 29.9);
            assert_eq!((r.pulsos.len() - 1) % r.por_compas, 0);
            assert!(r.pulsos.windows(2).all(|p| p[1] > p[0]));
            assert!(
                r.inicios().iter().any(|t| (t - dentro).abs() < 1e-6),
                "{metrica:?} {:?}",
                r.inicios()
            );
        }
    }
}
