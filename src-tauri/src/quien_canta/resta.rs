//! La voz de una canción cuyo karaoke ya está hecho: la mezcla menos su instrumental.
//! Separarla otra vez son minutos; restar, un momento.
//!
//! Los karaokes antiguos se guardaron en MP3, que añade silencio al principio: antes
//! de restar se busca cuánto se corren uno del otro.

use rustfft::num_complex::Complex32;
use rustfft::FftPlanner;

use crate::karaoke::Estereo;

/// Lo que se compara para alinear: unos seis segundos.
const TRAMO: usize = 1 << 18;
/// Lo más que se corre un MP3, con holgura.
const MAX_DESFASE: usize = 8_192;
/// Por debajo de este parecido no son la misma canción.
const PARECIDO: f32 = 0.3;
/// Una muestra de más estropea los agudos: sin una ventaja clara, no se corre nada.
const VENTAJA: f32 = 1.002;
/// Donde no canta nadie, la resta tiene que quedarse casi en nada. Medido el 2026-12-27
/// con 101 canciones: entre 16 y 64 dB por debajo de la mezcla.
const RESTO_MAX: f32 = 0.1;
/// Una décima de segundo.
const CORTE: usize = 4_410;

fn mono((izq, der): &Estereo) -> Vec<f32> {
    izq.iter().zip(der).map(|(a, b)| (a + b) * 0.5).collect()
}

fn energia(x: &[f32]) -> f32 {
    x.iter().map(|v| v * v).sum()
}

/// Cuántas muestras va `b` por detrás de `a` y cuánto se parecen, de 0 a 1.
fn desfase(a: &[f32], b: &[f32]) -> (isize, f32) {
    let n = TRAMO * 2;
    let mut plan = FftPlanner::new();
    let (ida, vuelta) = (plan.plan_fft_forward(n), plan.plan_fft_inverse(n));
    let espectro = |x: &[f32]| {
        let mut v: Vec<Complex32> = x.iter().map(|r| Complex32::new(*r, 0.0)).collect();
        v.resize(n, Complex32::default());
        ida.process(&mut v);
        v
    };
    let mut c: Vec<Complex32> = espectro(b)
        .iter()
        .zip(&espectro(a))
        .map(|(x, y)| x * y.conj())
        .collect();
    vuelta.process(&mut c);
    let tope = MAX_DESFASE as isize;
    let en = |k: isize| c[k.rem_euclid(n as isize) as usize].re;
    let mejor = (-tope..=tope)
        .max_by(|x, y| en(*x).total_cmp(&en(*y)))
        .unwrap_or(0);
    let mejor = if en(mejor) > en(0) * VENTAJA {
        mejor
    } else {
        0
    };
    let norma = (energia(a) * energia(b)).sqrt().max(1e-9);
    (mejor, en(mejor) / n as f32 / norma)
}

/// El tramo con más sonido del instrumental: en un silencio no hay qué alinear.
fn tramo(x: &[f32]) -> usize {
    (0..x.len().saturating_sub(TRAMO))
        .step_by(TRAMO)
        .max_by(|a, b| energia(&x[*a..a + TRAMO]).total_cmp(&energia(&x[*b..b + TRAMO])))
        .unwrap_or(0)
}

/// La voz en mono. `None` si el instrumental no es de esta mezcla.
#[must_use]
pub fn voz(mezcla: &Estereo, instrumental: &Estereo) -> Option<Vec<f32>> {
    let (m, i) = (mono(mezcla), mono(instrumental));
    let (corto, largo) = (m.len().min(i.len()), m.len().max(i.len()));
    if corto < TRAMO || largo - corto > MAX_DESFASE {
        return None;
    }
    let desde = tramo(&i[..corto]);
    let hasta = desde + TRAMO;
    let (corrido, parecido) = desfase(&m[desde..hasta], &i[desde..hasta]);
    if parecido < PARECIDO {
        return None;
    }
    let v: Vec<f32> = m
        .iter()
        .enumerate()
        .map(|(k, x)| {
            let j = k.checked_add_signed(corrido).and_then(|j| i.get(j));
            x - j.copied().unwrap_or(0.0)
        })
        .collect();
    se_cancela(&m, &v).then_some(v)
}

/// Si en los momentos más vacíos de voz la música desaparece de verdad.
fn se_cancela(mezcla: &[f32], voz: &[f32]) -> bool {
    let mut restos: Vec<f32> = mezcla
        .as_chunks::<CORTE>()
        .0
        .iter()
        .zip(voz.as_chunks::<CORTE>().0)
        .map(|(m, v)| (energia(m), energia(v)))
        .filter(|(m, _)| *m > CORTE as f32 * 1e-5)
        .map(|(m, v)| v / m)
        .collect();
    restos.sort_by(f32::total_cmp);
    restos
        .get(restos.len() * 3 / 100)
        .is_some_and(|r| *r < RESTO_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ruido(n: usize, semilla: u32) -> Vec<f32> {
        let mut x = semilla;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (x >> 16) as f32 / 65_536.0 - 0.5
            })
            .collect()
    }

    fn doble(x: &[f32]) -> Estereo {
        (x.to_vec(), x.to_vec())
    }

    #[test]
    fn devuelve_la_voz_aunque_el_karaoke_vaya_corrido() {
        let n = TRAMO + 40_000;
        let musica = ruido(n, 7);
        let mut voz_real = ruido(n, 99);
        voz_real[60_000..100_000].fill(0.0);
        let mezcla: Vec<f32> = musica.iter().zip(&voz_real).map(|(a, b)| a + b).collect();
        for silencio in [0, 1_105, 2_257] {
            let mut ins = vec![0.0; silencio];
            ins.extend_from_slice(&musica);
            let v = voz(&doble(&mezcla), &doble(&ins)).unwrap();
            let error: Vec<f32> = v.iter().zip(&voz_real).map(|(a, b)| a - b).collect();
            assert!(energia(&error) < energia(&voz_real) * 1e-6, "{silencio}");
        }
    }

    #[test]
    fn si_la_musica_no_se_cancela_no_vale() {
        let n = TRAMO + 40_000;
        let musica = ruido(n, 7);
        // El mismo tema en otra toma: se parece, pero al restar queda música.
        let otra: Vec<f32> = musica
            .iter()
            .zip(ruido(n, 5))
            .map(|(a, b)| a + b * 0.8)
            .collect();
        assert_eq!(voz(&doble(&musica), &doble(&otra)), None);
    }

    #[test]
    fn el_karaoke_de_otra_cancion_no_sirve() {
        let n = TRAMO + 40_000;
        let otra = doble(&ruido(n, 3));
        assert_eq!(voz(&doble(&ruido(n, 7)), &otra), None);
        assert_eq!(voz(&doble(&ruido(n * 2, 7)), &otra), None);
    }
}
