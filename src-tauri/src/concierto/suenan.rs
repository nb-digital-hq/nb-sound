//! Qué instrumentos suenan en una canción, para que al escenario suban solo esos.
//!
//! Con las pistas separadas basta con ver cuáles suenan. Sin ellas se oye en la mezcla:
//! una batería pone graves y golpes secos en los agudos muchas veces por segundo, y una
//! voz con un piano, no. No hace falta separar nada.

use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::musico::notas::TASA;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Suenan {
    pub bateria: bool,
    pub bajo: bool,
    /// Lo demás que no es voz: guitarras, teclados, cuerdas…
    pub otros: bool,
}

const N: usize = 1024;
const PASO: usize = 512;
/// Cuántos marcos y cuántas notas se miran a cada lado para separar golpe y nota.
const LADO: usize = 8;
/// Una pista separada suena si llega a esta parte de la mezcla: por debajo es lo que
/// se cuela de las demás.
const SE_OYE: f64 = 0.07;

fn rms(x: &[f32]) -> f64 {
    let suma: f64 = x.iter().map(|y| f64::from(*y).powi(2)).sum();
    (suma / x.len().max(1) as f64).sqrt()
}

/// Con las pistas ya separadas, en mono.
#[must_use]
pub fn en_pistas(mezcla: &[f32], bateria: &[f32], bajo: &[f32], otros: &[f32]) -> Suenan {
    let minimo = rms(mezcla) * SE_OYE;
    let suena = |x: &[f32]| rms(x) > minimo;
    Suenan {
        bateria: suena(bateria),
        bajo: suena(bajo),
        otros: suena(otros),
    }
}

/// Lo que se mide de una mezcla.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Medida {
    /// Qué parte de la energía está por debajo de 120 Hz.
    graves: f64,
    /// Golpes secos por segundo.
    golpes: f64,
    /// Cuánto de los medios es golpe y no nota.
    seco: f64,
}

fn mediana(v: &mut [f32]) -> f32 {
    let m = v.len() / 2;
    *v.select_nth_unstable_by(m, f32::total_cmp).1
}

/// Un golpe ocupa muchas frecuencias a la vez, y una nota, muchos instantes: la mediana
/// a cada lado dice cuál de los dos es.
fn medir(x: &[f32]) -> Option<Medida> {
    if x.len() < N * 40 {
        return None;
    }
    let fft = FftPlanner::<f32>::new().plan_fft_forward(N);
    let ventana: Vec<f32> = (0..N)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos())
        .collect();
    let mut b = vec![Complex::default(); N];
    let espectro: Vec<Vec<f32>> = (0..x.len() - N)
        .step_by(PASO)
        .map(|i| {
            for ((c, y), v) in b.iter_mut().zip(&x[i..]).zip(&ventana) {
                *c = Complex::new(y * v, 0.0);
            }
            fft.process(&mut b);
            b[..N / 2].iter().map(|c| c.norm()).collect()
        })
        .collect();
    let bin = |hz: f64| (hz * N as f64 / f64::from(TASA)) as usize;
    let (grave, medio, agudo) = (bin(30.0).max(1)..bin(120.0), bin(120.0), bin(1_500.0));
    let techo = bin(10_800.0).min(N / 2);
    let t = espectro.len();
    let mut todo = 0.0;
    let mut graves = 0.0;
    let (mut medios, mut secos) = (0.0, 0.0);
    let mut flujo = Vec::with_capacity(t);
    let mut cerca = Vec::with_capacity(2 * LADO + 1);
    for (i, s) in espectro.iter().enumerate() {
        let e = |k: usize| f64::from(s[k]).powi(2);
        graves += grave.clone().map(e).sum::<f64>();
        todo += (grave.start..techo).map(e).sum::<f64>();
        let marcos = i.saturating_sub(LADO)..(i + LADO + 1).min(t);
        let mut golpe = 0.0;
        // Una frecuencia de cada dos basta, y cuesta la mitad.
        for k in (medio..techo).step_by(2) {
            cerca.clear();
            cerca.extend(marcos.clone().map(|j| espectro[j][k]));
            let nota = f64::from(mediana(&mut cerca)).powi(2);
            cerca.clear();
            cerca.extend_from_slice(&s[k.saturating_sub(LADO)..(k + LADO + 1).min(N / 2)]);
            let seco = f64::from(mediana(&mut cerca)).powi(2);
            let suyo = e(k) * seco / (seco + nota + 1e-12);
            if k < agudo {
                medios += e(k);
                secos += suyo;
            } else {
                golpe += suyo;
            }
        }
        flujo.push(golpe.sqrt());
    }
    if todo <= 0.0 {
        return None;
    }
    let mut orden = flujo.clone();
    orden.sort_by(f64::total_cmp);
    let alto = orden[(t - 1) * 98 / 100] * 0.35;
    let cuantos = (2..t.saturating_sub(2))
        .filter(|&i| {
            let v = flujo[i];
            v > alto
                && v >= flujo[i - 1]
                && v > flujo[i + 1]
                && v > 1.8 * flujo[i - 2].min(flujo[i + 2])
        })
        .count();
    Some(Medida {
        graves: graves / todo,
        golpes: cuantos as f64 * f64::from(TASA) / (t * PASO) as f64,
        seco: secos / f64::max(medios, 1e-9),
    })
}

fn juzgar(m: Medida) -> Suenan {
    // Los límites salen de medir ciento y pico canciones: con batería, los graves pasan
    // del 13 % casi siempre; con un piano o una guitarra solos, no llegan al 9 %.
    let bateria = m.graves >= 0.1 && m.golpes >= 1.1 || m.golpes >= 3.0 && m.seco >= 0.25;
    Suenan {
        bateria,
        bajo: if bateria {
            m.graves >= 0.05
        } else {
            m.graves >= 0.15
        },
        // Sin nada por debajo de las voces, lo más probable es que solo haya voces.
        otros: m.graves >= 0.005,
    }
}

/// De la mezcla en mono a 22.050 Hz. Si es demasiado corta para saberlo, todo suena.
#[must_use]
pub fn en_mezcla(x: &[f32]) -> Suenan {
    medir(x).map_or(
        Suenan {
            bateria: true,
            bajo: true,
            otros: true,
        },
        juzgar,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn onda(hz: f32, amp: impl Fn(f32) -> f32) -> Vec<f32> {
        (0..TASA as usize * 20)
            .map(|i| {
                let s = i as f32 / TASA as f32;
                amp(s) * (std::f32::consts::TAU * hz * s).sin()
            })
            .collect()
    }

    fn suma(v: &[&[f32]]) -> Vec<f32> {
        (0..v[0].len())
            .map(|i| v.iter().map(|x| x[i]).sum())
            .collect()
    }

    /// Un bombo y una caja a 120.
    fn bateria() -> Vec<f32> {
        let mut azar = 7u32;
        let ruido: Vec<f32> = (0..TASA as usize * 20)
            .map(|i| {
                azar = azar.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let s = (i as f32 / TASA as f32) % 0.5;
                (azar >> 16) as f32 / 32_768.0 * 0.3 * (-s * 45.0).exp()
            })
            .collect();
        suma(&[&onda(60.0, |s| 0.7 * (-(s % 0.5) * 14.0).exp()), &ruido])
    }

    #[test]
    fn se_oye_la_bateria_en_la_mezcla() {
        let voces = suma(&[&onda(440.0, |_| 0.2), &onda(660.0, |_| 0.15)]);
        let solas = en_mezcla(&voces);
        assert!(!solas.bateria && !solas.bajo && !solas.otros, "{solas:?}");
        let con = en_mezcla(&suma(&[&voces, &bateria()]));
        assert!(con.bateria && con.bajo && con.otros, "{con:?}");
        // Un piano llega abajo, pero no golpea.
        let piano = en_mezcla(&suma(&[&voces, &onda(100.0, |_| 0.05)]));
        assert!(!piano.bateria && !piano.bajo && piano.otros, "{piano:?}");
    }

    #[test]
    fn en_las_pistas_no_cuenta_lo_que_se_cuela() {
        let voz = onda(440.0, |_| 0.3);
        let cuela = onda(200.0, |_| 0.004);
        let bajo = onda(80.0, |_| 0.1);
        let s = en_pistas(&suma(&[&voz, &cuela, &bajo]), &cuela, &bajo, &cuela);
        assert_eq!((s.bateria, s.bajo, s.otros), (false, true, false));
    }

    #[test]
    fn con_poco_que_oir_suena_todo() {
        assert!(en_mezcla(&[0.0; 100]).bateria);
        assert!(en_mezcla(&vec![0.0; N * 50]).otros);
    }
}
