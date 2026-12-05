//! El espectrograma log-mel que espera Whisper.
//!
//! Reproduce el extractor de referencia (`WhisperFeatureExtractor`): 16 kHz,
//! ventana de Hann periódica de 400 muestras, salto de 160 (10 ms), 80 bandas
//! mel de escala y normalización Slaney, logaritmo en base 10 con un suelo de
//! 8 unidades bajo el máximo de la ventana y el reescalado `(x + 4) / 4`. Una
//! ventana son 30 s: 3000 columnas, que el codificador reduce a 1500 posiciones
//! de 20 ms. Con otro extractor el modelo oye algo distinto de lo que se entrenó
//! y la transcripción se degrada sin dar error, así que cada constante es la del
//! original y las pruebas fijan sus propiedades.

use std::sync::Arc;

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

pub const TASA: u32 = 16_000;
pub const N_FFT: usize = 400;
pub const SALTO: usize = 160;
/// Muestras de una ventana del modelo: 30 s.
pub const MUESTRAS_VENTANA: usize = 30 * TASA as usize;
/// Columnas de una ventana.
pub const COLUMNAS: usize = MUESTRAS_VENTANA / SALTO;
/// Segundos que dura una posición del codificador (dos columnas).
pub const SEG_POR_POSICION: f64 = 0.02;

pub struct Extractor {
    bandas: usize,
    filtros: Vec<f32>,
    ventana: Vec<f32>,
    fft: Arc<dyn Fft<f32>>,
}

fn hz_a_mel(hz: f64) -> f64 {
    // Escala de Slaney: lineal hasta 1 kHz y logarítmica por encima.
    const F_SP: f64 = 200.0 / 3.0;
    const MIN_LOG_HZ: f64 = 1000.0;
    let min_log_mel = MIN_LOG_HZ / F_SP;
    let paso = (6.4f64).ln() / 27.0;
    if hz >= MIN_LOG_HZ {
        min_log_mel + (hz / MIN_LOG_HZ).ln() / paso
    } else {
        hz / F_SP
    }
}

fn mel_a_hz(mel: f64) -> f64 {
    const F_SP: f64 = 200.0 / 3.0;
    const MIN_LOG_HZ: f64 = 1000.0;
    let min_log_mel = MIN_LOG_HZ / F_SP;
    let paso = (6.4f64).ln() / 27.0;
    if mel >= min_log_mel {
        MIN_LOG_HZ * (paso * (mel - min_log_mel)).exp()
    } else {
        mel * F_SP
    }
}

/// El banco de filtros triangulares `bandas × (N_FFT/2 + 1)`, como
/// `librosa.filters.mel(sr=16000, n_fft=400, n_mels=bandas)`.
fn banco(bandas: usize) -> Vec<f32> {
    let bins = N_FFT / 2 + 1;
    let fft_hz: Vec<f64> = (0..bins)
        .map(|i| i as f64 * f64::from(TASA) / N_FFT as f64)
        .collect();
    let (min, max) = (hz_a_mel(0.0), hz_a_mel(f64::from(TASA) / 2.0));
    let puntos: Vec<f64> = (0..bandas + 2)
        .map(|i| mel_a_hz(min + (max - min) * i as f64 / (bandas + 1) as f64))
        .collect();
    let mut f = vec![0f32; bandas * bins];
    for b in 0..bandas {
        let (izq, centro, der) = (puntos[b], puntos[b + 1], puntos[b + 2]);
        // Normalización de Slaney: cada triángulo con el mismo área.
        let norma = 2.0 / (der - izq);
        for (k, &hz) in fft_hz.iter().enumerate() {
            let sube = (hz - izq) / (centro - izq);
            let baja = (der - hz) / (der - centro);
            let v = sube.min(baja).max(0.0) * norma;
            f[b * bins + k] = v as f32;
        }
    }
    f
}

impl Extractor {
    #[must_use]
    pub fn nuevo(bandas: usize) -> Self {
        let ventana = (0..N_FFT)
            .map(|n| {
                let x = std::f64::consts::TAU * n as f64 / N_FFT as f64;
                (0.5 - 0.5 * x.cos()) as f32
            })
            .collect();
        Self {
            bandas,
            filtros: banco(bandas),
            ventana,
            fft: FftPlanner::new().plan_fft_forward(N_FFT),
        }
    }

    #[must_use]
    pub fn bandas(&self) -> usize {
        self.bandas
    }

    /// Las características de una ventana: `audio` a 16 kHz, rellenado con
    /// silencio o recortado a 30 s. Devuelve `bandas × COLUMNAS` en orden de
    /// filas, que es la forma `[1, bandas, 3000]` del codificador.
    #[must_use]
    pub fn ventana(&self, audio: &[f32]) -> Vec<f32> {
        let mut senal = vec![0f32; MUESTRAS_VENTANA];
        let n = audio.len().min(MUESTRAS_VENTANA);
        senal[..n].copy_from_slice(&audio[..n]);
        // `center=True` con relleno reflejado de N_FFT/2 a cada lado.
        let mitad = N_FFT / 2;
        let mut rellena = Vec::with_capacity(MUESTRAS_VENTANA + N_FFT);
        rellena.extend((1..=mitad).rev().map(|i| senal[i]));
        rellena.extend_from_slice(&senal);
        rellena.extend((0..mitad).map(|i| senal[MUESTRAS_VENTANA - 2 - i]));
        let bins = N_FFT / 2 + 1;
        let mut potencia = vec![0f32; bins];
        let mut buf = vec![Complex32::new(0.0, 0.0); N_FFT];
        let mut salida = vec![0f32; self.bandas * COLUMNAS];
        // El extractor de referencia calcula COLUMNAS + 1 tramas y descarta la
        // última: aquí directamente no se calcula.
        for c in 0..COLUMNAS {
            let inicio = c * SALTO;
            for (i, z) in buf.iter_mut().enumerate() {
                *z = Complex32::new(rellena[inicio + i] * self.ventana[i], 0.0);
            }
            self.fft.process(&mut buf);
            for (p, z) in potencia.iter_mut().zip(&buf) {
                *p = z.norm_sqr();
            }
            for b in 0..self.bandas {
                let fila = &self.filtros[b * bins..(b + 1) * bins];
                let e: f32 = fila.iter().zip(&potencia).map(|(f, p)| f * p).sum();
                salida[b * COLUMNAS + c] = e.max(1e-10).log10();
            }
        }
        let max = salida.iter().copied().fold(f32::MIN, f32::max);
        for v in &mut salida {
            *v = ((*v).max(max - 8.0) + 4.0) / 4.0;
        }
        salida
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_escala_mel_ida_y_vuelta_es_la_identidad() {
        for hz in [0.0, 300.0, 999.0, 1000.0, 4000.0, 8000.0] {
            assert!((mel_a_hz(hz_a_mel(hz)) - hz).abs() < 1e-6, "{hz}");
        }
    }

    #[test]
    fn el_banco_cubre_el_espectro_sin_filtros_vacios() {
        let f = banco(80);
        let bins = N_FFT / 2 + 1;
        for b in 0..80 {
            assert!(
                f[b * bins..(b + 1) * bins].iter().any(|v| *v > 0.0),
                "la banda {b} está vacía"
            );
        }
    }

    #[test]
    fn un_tono_se_ve_en_su_banda_y_el_silencio_queda_en_el_suelo() {
        let e = Extractor::nuevo(80);
        let audio: Vec<f32> = (0..TASA as usize * 2)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / TASA as f32).sin() * 0.5)
            .collect();
        let m = e.ventana(&audio);
        assert_eq!(m.len(), 80 * COLUMNAS);
        let columna = |c: usize| (0..80).map(|b| m[b * COLUMNAS + c]).collect::<Vec<_>>();
        let con_tono = columna(100);
        let pico = con_tono
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        // 440 Hz son 6,6 mel de Slaney; las 82 esquinas se reparten cada 0,55
        // mel hasta 8 kHz (45,2 mel): el triángulo con el centro más cerca es el 11.
        assert!((10..=12).contains(&pico), "pico en {pico}");
        let silencio = columna(2500);
        let suelo = silencio.iter().copied().fold(f32::MAX, f32::min);
        assert!(silencio.iter().all(|v| (*v - suelo).abs() < 1e-6));
        // El suelo está 8 unidades (2 tras reescalar) bajo el máximo.
        let max = m.iter().copied().fold(f32::MIN, f32::max);
        assert!((max - suelo - 2.0).abs() < 1e-4);
    }
}
