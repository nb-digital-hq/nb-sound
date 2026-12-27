//! Los golpes de la batería: bombo, caja y platos, por dónde cae la energía
//! nueva de cada golpe.

use rustfft::{num_complex::Complex, FftPlanner};

use super::notas::TASA;
use super::Nota;

const N: usize = 1024;
const PASO: usize = 128;
/// Bombo, caja y charles del estándar General MIDI.
pub const BOMBO: u8 = 36;
pub const CAJA: u8 = 38;
pub const CHARLES: u8 = 42;

/// Para cada pieza, dónde está su golpe y lo cerca que pueden ir dos.
const PIEZAS: [(u8, f64, f64, f64); 3] = [
    (BOMBO, 35.0, 110.0, 0.09),
    (CAJA, 1_800.0, 5_000.0, 0.09),
    (CHARLES, 7_500.0, 10_800.0, 0.06),
];

/// Los golpes de la pista de batería en mono a 22.050 Hz.
#[must_use]
pub fn golpes(x: &[f32]) -> Vec<Nota> {
    if x.len() < N * 4 {
        return Vec::new();
    }
    let fft = FftPlanner::<f32>::new().plan_fft_forward(N);
    let ventana: Vec<f32> = (0..N)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos())
        .collect();
    let bin = |hz: f64| (hz * N as f64 / f64::from(TASA)).round() as usize;
    let mut b = vec![Complex::default(); N];
    let mut antes = vec![0f32; N / 2];
    let mut flujo: [Vec<f32>; 3] = Default::default();
    // La caja también golpea en los medios graves: la separa de un plato. Se
    // compara la energía sin comprimir, que es donde se ve quién manda.
    let (mut fondo, mut cuerpo) = (Vec::new(), Vec::new());
    let mut previa = vec![0f32; N / 2];
    for i in (0..x.len() - N).step_by(PASO) {
        for ((c, m), v) in b.iter_mut().zip(&x[i..]).zip(&ventana) {
            *c = Complex::new(m * v, 0.0);
        }
        fft.process(&mut b);
        let mag: Vec<f32> = b[..N / 2]
            .iter()
            .map(|c| (1.0 + 20.0 * c.norm()).ln())
            .collect();
        let sube = |a: f64, z: f64| {
            let (a, z) = (bin(a).max(1), bin(z));
            mag[a..=z]
                .iter()
                .zip(&antes[a..=z])
                .map(|(m, p)| (m - p).max(0.0))
                .sum::<f32>()
                / (z - a + 1) as f32
        };
        for (f, (_, a, z, _)) in flujo.iter_mut().zip(PIEZAS) {
            f.push(sube(a, z));
        }
        let empuje = |a: f64, z: f64| {
            (bin(a).max(1)..=bin(z))
                .map(|k| (b[k].norm() - previa[k]).max(0.0))
                .sum::<f32>()
        };
        fondo.push(empuje(35.0, 110.0));
        cuerpo.push(empuje(150.0, 400.0));
        for (p, c) in previa.iter_mut().zip(&b) {
            *p = c.norm();
        }
        antes = mag;
    }
    // El cuerpo típico de los golpes fuertes de la canción.
    let techo = {
        let mut v: Vec<f32> = cuerpo.windows(12).map(|w| w.iter().sum()).collect();
        v.sort_by(f32::total_cmp);
        v[(v.len() - 1) * 99 / 100]
    };
    let mut notas = Vec::new();
    let marcos_seg = f64::from(TASA) / PASO as f64;
    for (f, (tono, _, _, separa)) in flujo.iter().zip(PIEZAS) {
        let mut orden = f.clone();
        orden.sort_by(f32::total_cmp);
        let alto = orden[(orden.len() - 1) * 995 / 1000];
        let suelo = orden[orden.len() / 2];
        if alto < 0.05 {
            continue;
        }
        let ancho = (separa * marcos_seg) as usize;
        for i in 2..f.len().saturating_sub(2) {
            let v = f[i];
            let cerca = &f[i.saturating_sub(ancho)..(i + ancho).min(f.len())];
            let fuerza = (v - suelo) / (alto - suelo).max(1e-6);
            if fuerza < 0.3 || cerca.iter().any(|c| *c > v) {
                continue;
            }
            // Un bombo empuja más abajo que en el medio; una caja tiene cuerpo.
            let cerca = |v: &[f32]| {
                v[i.saturating_sub(6)..(i + 6).min(v.len())]
                    .iter()
                    .sum::<f32>()
            };
            let (abajo, medio) = (cerca(&fondo), cerca(&cuerpo));
            if (tono == BOMBO && abajo < 0.7 * medio) || (tono == CAJA && medio < techo * 0.12) {
                continue;
            }
            // El ataque está a la entrada de la ventana, no en su centro.
            let t = (i * PASO + N * 3 / 4) as f64 / f64::from(TASA);
            if notas
                .last()
                .is_some_and(|n: &Nota| n.tono == tono && t - n.inicio < separa)
            {
                continue;
            }
            notas.push(Nota {
                inicio: t,
                fin: t + 0.1,
                tono,
                fuerza: fuerza.min(1.0),
            });
        }
    }
    notas.sort_by(|a, b| a.inicio.total_cmp(&b.inicio).then(a.tono.cmp(&b.tono)));
    notas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distingue_bombo_caja_y_charles() {
        let t = TASA as usize;
        let mut x = vec![0f32; t * 5];
        let mut azar = 1u32;
        let mut ruido = || {
            azar = azar.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (azar >> 16) as f32 / 32_768.0 - 1.0
        };
        // Bombo en 1 y 3, caja en 2 y 4, charles en las contras.
        for g in 0..8 {
            let i = t / 2 + g * t / 2;
            let mut previo = 0.0;
            for j in 0..t / 8 {
                let s = j as f32 / t as f32;
                let r = ruido();
                if g % 2 == 0 {
                    x[i + j] += (std::f32::consts::TAU * 60.0 * s).sin() * (-s * 25.0).exp();
                } else {
                    x[i + j] += (r * 0.5 + (std::f32::consts::TAU * 220.0 * s).sin() * 0.5)
                        * (-s * 35.0).exp();
                }
                // Ruido derivado: solo agudos.
                if let Some(m) = x.get_mut(i + t / 4 + j) {
                    *m += (r - previo) * 0.2 * (-s * 60.0).exp();
                }
                previo = r;
            }
        }
        let n = golpes(&x);
        let de = |tono: u8| -> Vec<f64> {
            n.iter()
                .filter(|n| n.tono == tono)
                .map(|n| n.inicio)
                .collect()
        };
        let cerca = |v: &[f64], s: f64| v.iter().any(|t| (t - s).abs() < 0.03);
        assert_eq!(de(BOMBO).len(), 4, "{n:?}");
        assert_eq!(de(CAJA).len(), 4, "{n:?}");
        for g in 0..4 {
            assert!(cerca(&de(BOMBO), 0.5 + f64::from(g)), "{:?}", de(BOMBO));
            assert!(cerca(&de(CAJA), 1.0 + f64::from(g)), "{:?}", de(CAJA));
            assert!(
                cerca(&de(CHARLES), 0.75 + f64::from(g)),
                "{:?}",
                de(CHARLES)
            );
        }
    }
}
