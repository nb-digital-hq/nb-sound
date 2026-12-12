//! El tempo como hipótesis, no como un número.
//!
//! **Por qué.** El estimador de [`crate::rasgos`] (el de `librosa`, con su prior
//! centrado en 120 BPM) da una autocorrelación alta en salsa aunque el tempo
//! esté mal: en el Salsa Dataset (S11) aceptaba el 90 % de los fragmentos con una
//! confianza mediana de 0,93 y acertaba el 40 %, con los errores agrupados cerca
//! de la razón 4/3 (F0001, INC-001). Una periodicidad fuerte no prueba un BPM.
//!
//! **Qué se hace.** Se puntúa una rejilla de tempos de 75 a 155 BPM con la
//! evidencia de tres envolventes de ataques (todas las bandas, graves de 30 a
//! 200 Hz y medios de 200 a 4.000 Hz): un pulso real se apoya en los graves en su
//! periodo y en el compás partido (la mitad del tempo), y en los medios en las
//! corcheas (el doble); la hipótesis que tendría graves más fuertes a 3/4 de su
//! tempo es un falso 4/3 y se penaliza. Es el estimador del laboratorio
//! (`r45_salsa_tempo_fix_lab.py`, F0005), con sus pesos, portado sin cambios:
//! en artistas retenidos pasó del 48,7 % al 76,9 % de exactitud (n = 39). En
//! Rust, con la elección de [`elegir`] y frente al estimador de NB Sound, la
//! exactitud al 4 % pasa del 69,2 % al 79,5 % en los mismos 39 fragmentos
//! retenidos y del 45,9 % al 68,2 % en los 85 de desarrollo.
//!
//! **Lo que se guarda además del tempo.** Las hipótesis alternativas, la
//! periodicidad en la elegida, el margen sobre la segunda, la relación entre las
//! dos (4/3, 3/2…) y si conviene **abstenerse**: con dos hipótesis casi
//! empatadas que no son el doble o la mitad una de otra, nadie (ni el DJ ni el
//! compositor) debe alinear por pulsos como si supiera cuál es.
//!
//! **Coste.** Unos pocos productos escalares por punto de la rejilla sobre
//! envolventes que ya existen: milisegundos por pista.

use serde::{Deserialize, Serialize};

use crate::rasgos::{Envolventes, HOP, SR};

/// Sube cuando cambia la estimación: las filas de otra versión se recalculan.
pub const VERSION: u32 = 1;
/// La rejilla de hipótesis, en BPM ya plegados.
const DESDE: f64 = 75.0;
const HASTA: f64 = 155.0;
const PASO: f64 = 0.5;
/// Dos hipótesis a menos de esta distancia relativa son la misma.
const MISMA: f64 = 0.04;

/// Una lectura posible del tempo, plegada a [78, 156).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hipotesis {
    pub bpm: f64,
    pub puntuacion: f64,
}

/// La relación entre la segunda hipótesis y la primera, si es una de las
/// confusiones conocidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relacion {
    /// 4/3 o 3/4: la confusión del prior de 120 en patrones sincopados.
    CuatroTercios,
    /// 3/2 o 2/3: subdivisión ternaria.
    TresMedios,
    Otra,
}

/// El tempo de una señal con su incertidumbre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tempo {
    /// La hipótesis elegida, plegada a [78, 156); `None` sin ataques.
    pub bpm: Option<f64>,
    /// Hasta tres, de la mejor a la peor, separadas más de un 4 %.
    pub hipotesis: Vec<Hipotesis>,
    /// Autocorrelación normalizada de la envolvente en el periodo elegido.
    pub periodicidad: f64,
    /// Ventaja relativa de la primera hipótesis sobre la segunda, de 0 a 1.
    pub margen: f64,
    pub relacion: Option<Relacion>,
    /// De 0 a 1: la probabilidad estimada de que `bpm` sea el tempo (plegado).
    pub confianza: f64,
    /// Con esta evidencia no se debe alinear por pulsos.
    pub abstenerse: bool,
}

/// Lleva un tempo a [78, 156): el doble y la mitad son la misma rejilla.
#[must_use]
pub fn plegar(mut bpm: f64) -> f64 {
    if bpm <= 0.0 || !bpm.is_finite() {
        return bpm;
    }
    while bpm < 78.0 {
        bpm *= 2.0;
    }
    while bpm >= 156.0 {
        bpm /= 2.0;
    }
    bpm
}

/// Autocorrelación de la envolvente centrada, normalizada por la de retardo
/// cero, en el periodo de `bpm` (el mejor de los tres retardos enteros
/// vecinos). Es `acf_at_bpm` del laboratorio.
#[must_use]
pub fn autocorrelacion(env: &[f64], bpm: f64) -> f64 {
    if env.len() < 4 || bpm <= 0.0 {
        return 0.0;
    }
    let media = env.iter().sum::<f64>() / env.len() as f64;
    let cero: f64 = env.iter().map(|v| (v - media).powi(2)).sum();
    if cero <= 1e-12 {
        return 0.0;
    }
    let base = (SR / HOP as f64 * 60.0 / bpm).round() as usize;
    (base.saturating_sub(1)..=base + 1)
        .filter(|l| *l > 0 && *l < env.len())
        .map(|l| {
            env.iter()
                .zip(&env[l..])
                .map(|(a, b)| (a - media) * (b - media))
                .sum::<f64>()
                / cero
        })
        .fold(-1.0, f64::max)
}

fn relacion(a: f64, b: f64) -> Relacion {
    let r = (b / a).max(a / b);
    if (r / (4.0 / 3.0) - 1.0).abs() < 0.03 {
        Relacion::CuatroTercios
    } else if (r / 1.5 - 1.0).abs() < 0.03 {
        Relacion::TresMedios
    } else {
        Relacion::Otra
    }
}

/// La puntuación multibanda de una hipótesis (la de F0005, con sus pesos).
fn puntuar(e: &Envolventes, b: f64) -> f64 {
    let s_full = autocorrelacion(&e.media, b);
    let s_low = autocorrelacion(&e.graves, b);
    let s_half_low = autocorrelacion(&e.graves, b * 0.5);
    let s_2x_mid = autocorrelacion(&e.medios, b * 2.0);
    let s_075_low = autocorrelacion(&e.graves, b * 0.75);
    0.45 * s_full + 0.35 * s_low + 0.25 * s_half_low + 0.20 * s_2x_mid
        - 0.35 * (s_075_low - s_low).max(0.0)
}

/// La confianza a partir de la periodicidad y del margen. Es una logística con
/// coeficientes de partida, no ajustados: en S11 su error de Brier fue 0,198 en
/// la partición de desarrollo (n = 85) y 0,145 en la retenida por artista
/// (n = 39), con una confianza media de 0,67 frente a una exactitud de 0,68 y
/// 0,79 (`pruebas::el_benchmark_de_salsa_se_reproduce`). Fuera de la salsa no
/// hay verdad de referencia en el repositorio: se trata como estimación y se
/// recalibra cuando la haya.
fn calibrar(periodicidad: f64, margen: f64, ambigua: bool) -> f64 {
    let z = -1.1 + 3.2 * periodicidad + 6.0 * margen - if ambigua { 0.8 } else { 0.0 };
    1.0 / (1.0 + (-z).exp())
}

/// Margen por debajo del cual dos hipótesis de una confusión conocida se
/// consideran empatadas.
const EMPATE: f64 = 0.06;

/// El tempo que se usa. El de la biblioteca (`base`), que tiene más
/// resolución, salvo en el error que el multibanda corrige: que la lectura de la
/// biblioteca esté a 4/3 o a 3/2 del multibanda (la confusión de los patrones
/// sincopados, F0001). Cualquier otro desacuerdo se resuelve a favor de la
/// biblioteca: en una biblioteca real de 200 canciones de muchos géneros, tomar
/// siempre el multibanda cambiaba el tempo de una de cada cuatro (24,5 %) sin una
/// referencia que dijera cuál de los dos acierta; con esta regla, el 16,5 %, todas
/// en la relación que la investigación documenta.
#[must_use]
pub fn elegir(base: Option<f64>, t: &Tempo) -> Option<f64> {
    match (base.filter(|b| *b > 0.0).map(plegar), t.bpm) {
        (Some(b), Some(m)) if relacion(b, m) == Relacion::Otra => Some(b),
        (Some(b), Some(m)) if (b / m - 1.0).abs() < MISMA => Some(b),
        (_, Some(m)) => Some(m),
        (b, None) => b,
    }
}

/// Estima el tempo de unas envolventes.
#[must_use]
pub fn estimar(e: &Envolventes) -> Tempo {
    let hay = e.media.iter().any(|v| *v > 0.0);
    if !hay {
        return Tempo {
            bpm: None,
            hipotesis: Vec::new(),
            periodicidad: 0.0,
            margen: 0.0,
            relacion: None,
            confianza: 0.0,
            abstenerse: true,
        };
    }
    let pasos = ((HASTA - DESDE) / PASO).round() as usize;
    let mut rejilla: Vec<Hipotesis> = (0..=pasos)
        .map(|k| {
            let bpm = DESDE + k as f64 * PASO;
            Hipotesis {
                bpm,
                puntuacion: puntuar(e, bpm),
            }
        })
        .collect();
    // De mayor a menor; en un empate, el tempo más lento, como el `sort`
    // inverso del laboratorio con su rejilla ascendente.
    rejilla.sort_by(|a, b| {
        b.puntuacion
            .total_cmp(&a.puntuacion)
            .then(b.bpm.total_cmp(&a.bpm))
    });
    // La autocorrelación se toma en retardos enteros: varias hipótesis vecinas
    // caen en los mismos retardos y empatan. De la meseta del máximo se toma
    // el centro, no un extremo.
    let cima = rejilla[0];
    let meseta: Vec<f64> = rejilla
        .iter()
        .filter(|h| {
            (h.puntuacion - cima.puntuacion).abs() < 1e-9 && (h.bpm / cima.bpm - 1.0).abs() < 0.06
        })
        .map(|h| h.bpm)
        .collect();
    rejilla[0].bpm = meseta.iter().sum::<f64>() / meseta.len() as f64;
    let mut hipotesis: Vec<Hipotesis> = Vec::with_capacity(3);
    for h in rejilla {
        let h = Hipotesis {
            bpm: plegar(h.bpm),
            puntuacion: h.puntuacion,
        };
        let distinta = hipotesis
            .iter()
            .all(|x| (h.bpm / x.bpm - 1.0).abs() > MISMA);
        if distinta {
            hipotesis.push(h);
            if hipotesis.len() == 3 {
                break;
            }
        }
    }
    let primera = hipotesis[0];
    let periodicidad = autocorrelacion(&e.media, primera.bpm).max(0.0);
    let (margen, rel) = match hipotesis.get(1) {
        Some(s) if primera.puntuacion > 1e-9 => (
            ((primera.puntuacion - s.puntuacion) / primera.puntuacion).clamp(0.0, 1.0),
            Some(relacion(primera.bpm, s.bpm)),
        ),
        _ => (1.0, None),
    };
    let ambigua =
        margen < EMPATE && matches!(rel, Some(Relacion::CuatroTercios | Relacion::TresMedios));
    let confianza = calibrar(periodicidad, margen, ambigua);
    Tempo {
        bpm: Some(primera.bpm),
        hipotesis,
        periodicidad,
        margen,
        relacion: rel,
        confianza,
        abstenerse: ambigua && periodicidad < 0.35,
    }
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use crate::rasgos::{banco_mel, envolventes_por_banda, espectrograma, N_FFT};
    use rustfft::FftPlanner;
    use std::f32::consts::TAU;

    pub(crate) fn envolventes(y: &[f32]) -> Envolventes {
        let mut plan = FftPlanner::<f64>::new();
        let pot = espectrograma(y, &plan.plan_fft_forward(N_FFT));
        envolventes_por_banda(&pot, &banco_mel())
    }

    /// Bombo grave en cada pulso y caja aguda en las corcheas.
    fn cuatro_por_cuatro(bpm: f64, segundos: f64) -> Vec<f32> {
        let sr = SR as f32;
        let n = (segundos * SR) as usize;
        let periodo = 60.0 / bpm;
        let mut y = vec![0.0f32; n];
        let mut k = 0;
        loop {
            let t0 = k as f64 * periodo / 2.0;
            let i0 = (t0 * SR) as usize;
            if i0 >= n {
                break;
            }
            for j in 0..((0.08 * SR) as usize).min(n - i0) {
                let t = j as f32 / sr;
                let mut v = 0.25 * (-t * 50.0).exp() * (TAU * 3000.0 * t).sin();
                if k % 2 == 0 {
                    v += 0.8 * (-t * 20.0).exp() * (TAU * 60.0 * t).sin();
                }
                y[i0 + j] += v;
            }
            k += 1;
        }
        y
    }

    #[test]
    fn un_cuatro_por_cuatro_da_su_tempo_con_confianza() {
        for bpm in [96.0, 110.0, 124.0, 140.0] {
            let t = estimar(&envolventes(&cuatro_por_cuatro(bpm, 30.0)));
            let b = t.bpm.unwrap();
            assert!((b / bpm - 1.0).abs() < 0.04, "{bpm}: {b}");
            assert!(t.confianza > 0.6, "{bpm}: {t:?}");
            assert!(!t.abstenerse, "{bpm}");
        }
    }

    #[test]
    fn el_silencio_se_abstiene_sin_tempo() {
        let t = estimar(&envolventes(&vec![0.0; 22_050 * 5]));
        assert_eq!(t.bpm, None);
        assert!(t.abstenerse);
    }

    #[test]
    fn las_hipotesis_estan_separadas_y_plegadas() {
        let t = estimar(&envolventes(&cuatro_por_cuatro(120.0, 20.0)));
        for (i, a) in t.hipotesis.iter().enumerate() {
            assert!((78.0..156.0).contains(&a.bpm), "{a:?}");
            for b in &t.hipotesis[i + 1..] {
                assert!(
                    (b.bpm / a.bpm - 1.0).abs() > MISMA || (a.bpm / b.bpm - 1.0).abs() > MISMA,
                    "{:?}",
                    t.hipotesis
                );
                assert!(a.puntuacion >= b.puntuacion);
            }
        }
    }

    #[test]
    fn las_confusiones_conocidas_se_reconocen() {
        assert_eq!(relacion(90.0, 120.0), Relacion::CuatroTercios);
        assert_eq!(relacion(120.0, 90.0), Relacion::CuatroTercios);
        assert_eq!(relacion(100.0, 150.0), Relacion::TresMedios);
        assert_eq!(relacion(100.0, 110.0), Relacion::Otra);
    }

    /// El benchmark de F0005 sobre el audio de S11, que no está en el
    /// repositorio (licencia de estudio): `NS_CORPUS_SALSA` apunta a un TSV con
    /// ruta, BPM de referencia y partición por artista. Sin él, se salta.
    #[test]
    fn el_benchmark_de_salsa_se_reproduce() {
        let Ok(lista) = std::env::var("NS_CORPUS_SALSA") else {
            return;
        };
        let texto = std::fs::read_to_string(lista).expect("lista");
        let mut filas = Vec::new();
        for linea in texto.lines() {
            let c: Vec<&str> = linea.split('\t').collect();
            let y = crate::rasgos::cargar_mono(std::path::Path::new(c[0]), None).expect("audio");
            let e = envolventes(&y);
            let referencia = plegar(c[1].parse::<f64>().unwrap());
            let t = estimar(&e);
            let base = plegar(crate::rasgos::tempo(&e.mediana));
            let acierta = |b: f64| (b / referencia - 1.0).abs() <= 0.04;
            let elegido = elegir(Some(base), &t).is_some_and(acierta);
            filas.push((c[2] == "holdout", acierta(base), elegido, t));
        }
        for holdout in [false, true] {
            let sub: Vec<_> = filas.iter().filter(|f| f.0 == holdout).collect();
            let n = sub.len() as f64;
            let base = sub.iter().filter(|f| f.1).count() as f64 / n;
            let nuevo = sub.iter().filter(|f| f.2).count() as f64 / n;
            let aceptadas: Vec<_> = sub.iter().filter(|f| !f.3.abstenerse).collect();
            let exactas = aceptadas.iter().filter(|f| f.2).count() as f64;
            // Calibración: confianza media frente a exactitud observada.
            let conf = sub.iter().map(|f| f.3.confianza).sum::<f64>() / n;
            let brier = sub
                .iter()
                .map(|f| (f.3.confianza - f64::from(u8::from(f.2))).powi(2))
                .sum::<f64>()
                / n;
            eprintln!(
                "S11 {}: n={} base={base:.4} multibanda={nuevo:.4} aceptadas={} exactas_aceptadas={:.4} confianza_media={conf:.3} brier={brier:.3}",
                if holdout { "holdout" } else { "dev" },
                sub.len(),
                aceptadas.len(),
                exactas / aceptadas.len().max(1) as f64
            );
            for f in &sub {
                eprintln!(
                    "  {} {} p={:.3} m={:.3} r={:?} c={:.3}",
                    u8::from(f.2),
                    u8::from(f.1),
                    f.3.periodicidad,
                    f.3.margen,
                    f.3.relacion,
                    f.3.confianza
                );
            }
            assert!(nuevo > base, "la mejora no se reproduce");
        }
    }

    /// Fuera de la salsa no hay verdad de referencia en el repositorio: con la
    /// biblioteca real (`NS_CORPUS_MUSICA`, solo lectura) se mide cuántas veces
    /// el multibanda contradice al estimador de antes sin ser su doble o su mitad,
    /// que es lo único que la elección cambia, y cuánto tarda por pista. Sin la
    /// variable, se salta. No escribe nada.
    #[test]
    #[ignore = "necesita NS_CORPUS_MUSICA"]
    fn en_otros_generos_el_multibanda_cambia_poco_y_tarda_poco() {
        let Some(dir) = std::env::var_os("NS_CORPUS_MUSICA") else {
            return;
        };
        let mut archivos = Vec::new();
        let mut pendientes = vec![std::path::PathBuf::from(dir)];
        while let Some(d) = pendientes.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    pendientes.push(p);
                } else if p
                    .extension()
                    .is_some_and(|x| x == "mp3" || x == "flac" || x == "m4a")
                {
                    archivos.push(p);
                }
            }
        }
        archivos.sort();
        let paso = (archivos.len() / 200).max(1);
        let (mut n, mut cambian, mut abstiene) = (0usize, 0usize, 0usize);
        let mut tiempo = 0.0f64;
        for a in archivos.iter().step_by(paso).take(200) {
            let Ok(y) = crate::rasgos::cargar_mono(a, Some(90.0)) else {
                continue;
            };
            if y.len() < 22_050 * 10 {
                continue;
            }
            let t0 = std::time::Instant::now();
            let e = envolventes(&y);
            let base = plegar(crate::rasgos::tempo(&e.mediana));
            let t = estimar(&e);
            tiempo += t0.elapsed().as_secs_f64();
            n += 1;
            if elegir(Some(base), &t).is_some_and(|b| (b / base - 1.0).abs() > MISMA) {
                cambian += 1;
            }
            abstiene += usize::from(t.abstenerse);
        }
        eprintln!(
            "biblioteca: n={n} cambia_el_tempo={cambian} ({:.1} %) abstencion={abstiene} ms_por_pista={:.1}",
            100.0 * cambian as f64 / n.max(1) as f64,
            1000.0 * tiempo / n.max(1) as f64
        );
    }
}
