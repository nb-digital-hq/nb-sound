//! Lo que se oye en una canción: su pulso, sus acordes y las notas de cada parte.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::acordes::{self, AcordeEnTiempo, Croma, Oido, Tonalidad};
use super::notas::{self, Activacion, Modelo, Umbrales, TASA as TASA_NOTAS};
use super::partitura::{Metrica, Rejilla};
use super::{percusion, Nota, Parte};
use crate::error::{NsError, NsResult};
use crate::estudio::render::Stems;
use crate::inteligencia_musical::estructura::Estructura;
use crate::karaoke::{Estereo, TASA};
use crate::paths::Rutas;

/// Sube cuando cambia el algoritmo: lo guardado caduca.
pub const VERSION: u32 = 2;

/// Una nota guardada: inicio y fin en milisegundos, tono y fuerza de 0 a 100.
type Breve = (u32, u32, u8, u8);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Analisis {
    pub version: u32,
    /// Salió de las pistas separadas y no de la mezcla.
    pub con_pistas: bool,
    /// Lo oyó el modelo de notas.
    pub con_modelo: bool,
    pub estructura: Estructura,
    /// El compás que se oye.
    pub metrica: Metrica,
    pub tonalidad: Tonalidad,
    pub acordes: Vec<AcordeEnTiempo>,
    partes: Vec<(Parte, Vec<Breve>)>,
}

impl Analisis {
    #[must_use]
    pub fn partes(&self) -> Vec<Parte> {
        self.partes
            .iter()
            .filter(|(_, n)| !n.is_empty())
            .map(|(p, _)| *p)
            .collect()
    }

    #[must_use]
    pub fn notas(&self, parte: Parte) -> Vec<Nota> {
        self.partes
            .iter()
            .filter(|(p, _)| *p == parte)
            .flat_map(|(_, n)| n)
            .map(|(a, b, tono, f)| Nota {
                inicio: f64::from(*a) / 1000.0,
                fin: f64::from(*b) / 1000.0,
                tono: *tono,
                fuerza: f32::from(*f) / 100.0,
            })
            .collect()
    }
}

fn breves(n: &[Nota]) -> Vec<Breve> {
    let ms = |s: f64| (s.max(0.0) * 1000.0).round() as u32;
    n.iter()
        .map(|n| {
            (
                ms(n.inicio),
                ms(n.fin),
                n.tono,
                (n.fuerza.clamp(0.0, 1.0) * 100.0).round() as u8,
            )
        })
        .collect()
}

fn mono(x: &Estereo) -> NsResult<Vec<f32>> {
    let m: Vec<f32> = x.0.iter().zip(&x.1).map(|(a, b)| (a + b) * 0.5).collect();
    let (y, _) = crate::karaoke::remuestrear_a(&m, &m, TASA, TASA_NOTAS)?;
    Ok(y)
}

/// Lo que se lee de cada parte.
fn umbrales(p: Parte) -> Umbrales {
    let (ataque, sonido, grave, agudo) = match p {
        Parte::Voz => (0.6, 0.3, 43, 88),
        Parte::Bajo => (0.5, 0.3, 24, 60),
        Parte::Armonia | Parte::Bateria => (0.5, 0.32, 36, 90),
    };
    Umbrales {
        ataque,
        sonido,
        minimo: 6,
        grave,
        agudo,
    }
}

/// Lo que baja del nivel propio de una pista y ya no es ella, sino lo que se le
/// cuela de las demás: unos 22 dB.
const FONDO: f32 = 0.08;

/// Quita las notas leídas donde la pista está en silencio: ahí el modelo oye los
/// restos de los otros instrumentos.
fn sin_fantasmas(mut notas: Vec<Nota>, x: &[f32]) -> Vec<Nota> {
    let trozo = TASA_NOTAS as usize / 20;
    let nivel: Vec<f32> = x
        .chunks(trozo)
        .map(|t| (t.iter().map(|v| v * v).sum::<f32>() / t.len() as f32).sqrt())
        .collect();
    let mut orden = nivel.clone();
    orden.sort_by(f32::total_cmp);
    // Lo que suena cuando suena fuerte, sin dejarse llevar por un golpe suelto.
    let Some(alto) = orden.get(orden.len() * 95 / 100).copied() else {
        return notas;
    };
    notas.retain(|n| {
        let a = (n.inicio * 20.0) as usize;
        let b = ((n.fin * 20.0).ceil() as usize).min(nivel.len());
        nivel
            .get(a..b)
            .is_some_and(|t| t.iter().any(|v| *v > alto * FONDO))
    });
    notas
}

/// Analiza una canción. Con sus pistas y el modelo salen los acordes y las cuatro
/// partes; con lo que falte, lo que se pueda.
///
/// # Errors
///
/// [`NsError::Cancelled`] si `seguir` devuelve `false`; [`NsError::Internal`] si
/// la inferencia falla.
pub fn analizar(
    mezcla: &Estereo,
    pistas: Option<&Stems>,
    mut modelo: Option<&mut Modelo>,
    estructura: Estructura,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Analisis> {
    let mut paso = |p: f64| {
        if seguir(p) {
            Ok(())
        } else {
            Err(NsError::Cancelled)
        }
    };
    paso(0.0)?;
    // Batería, bajo, otros y voz, en ese orden.
    let armonia = mono(pistas.map_or(mezcla, |s| &s[2]))?;
    let bajo = pistas.map(|s| mono(&s[1])).transpose()?;
    let voz = match (&pistas, &modelo) {
        (Some(s), Some(_)) => Some(mono(&s[3])?),
        _ => None,
    };
    let desafinado = acordes::afinacion(&armonia);
    paso(0.08)?;

    let mut oye = |x: &[f32], desde: f64, hasta: f64| -> NsResult<Option<Activacion>> {
        modelo
            .as_deref_mut()
            .map(|m| {
                m.escuchar(x, desafinado, &mut |p| {
                    paso(desde + (hasta - desde) * p).is_ok()
                })
            })
            .transpose()
    };
    let a_armonia = oye(&armonia, 0.08, 0.38)?;
    let a_bajo = match &bajo {
        Some(b) => oye(b, 0.38, 0.62)?,
        None => None,
    };
    let a_voz = match &voz {
        Some(v) => oye(v, 0.62, 0.86)?,
        None => None,
    };

    let leer = |t: &[f64]| -> (Vec<Croma>, Vec<Croma>) {
        let grave = bajo.as_ref().unwrap_or(&armonia);
        let dsp_alto = acordes::cromas(&armonia, t, desafinado, 48, 88);
        let dsp_bajo = acordes::cromas(grave, t, desafinado, 28, 52);
        let notas_de = |a: Option<&Activacion>, desde, hasta| {
            a.map(|a| acordes::cromas_de_notas(a, t, desde, hasta))
        };
        let junta = |d: Vec<Croma>, n: Option<Vec<Croma>>| match n {
            Some(n) => acordes::mezclar(&[(&d, 1.0), (&n, 1.0)]),
            None => d,
        };
        (
            junta(dsp_alto, notas_de(a_armonia.as_ref(), 48, 88)),
            junta(
                dsp_bajo,
                notas_de(a_bajo.as_ref().or(a_armonia.as_ref()), 28, 52),
            ),
        )
    };
    let fase = Rejilla::fase(&estructura);
    let (por_compas, primero) = if estructura.pulsos.len() > 16 {
        let (alto, bajo) = leer(&estructura.pulsos);
        acordes::medir_compas(
            &estructura.pulsos,
            &alto,
            &bajo,
            fase,
            estructura.confianza_compas,
        )
    } else {
        (4, 0)
    };
    let metrica = Metrica {
        por_compas: por_compas as u8,
        corrido: ((primero + por_compas - fase % por_compas) % por_compas) as u8,
        ..Metrica::default()
    };
    paso(0.92)?;
    let r = Rejilla::nueva(&estructura, metrica);
    let (alto, grave) = leer(&r.pulsos);
    let (mut acordes, tonalidad) = acordes::reconocer(&Oido {
        pulsos: &r.pulsos,
        alto: &alto,
        bajo: &grave,
        lugar: &|i| i % r.por_compas,
        por_compas: r.por_compas,
    });
    // La rejilla sobra por los dos lados de la canción.
    for a in &mut acordes {
        a.inicio = a.inicio.max(0.0);
        a.fin = a.fin.min(estructura.duracion);
    }
    acordes.retain(|a| a.fin - a.inicio > 0.02);

    let mut partes = Vec::new();
    if let Some(a) = &a_voz {
        let n = notas::decodificar(a, umbrales(Parte::Voz));
        let n = sin_fantasmas(n, voz.as_deref().unwrap_or_default());
        partes.push((Parte::Voz, breves(&notas::una_a_una(&n, 0.08))));
    }
    if let Some(a) = &a_armonia {
        let mut n = notas::decodificar(a, umbrales(Parte::Armonia));
        // De la mezcla entera, solo lo que se oye claro: es una primera lectura.
        let clara = if pistas.is_some() { 0.3 } else { 0.42 };
        n.retain(|n| n.fuerza >= clara);
        partes.push((Parte::Armonia, breves(&n)));
        if pistas.is_none() {
            let mut n = notas::decodificar(a, umbrales(Parte::Bajo));
            n.retain(|n| n.tono <= 50);
            partes.push((Parte::Bajo, breves(&notas::una_a_una(&n, 0.08))));
            partes.push((Parte::Bateria, breves(&percusion::golpes(&mono(mezcla)?))));
        }
    }
    if let Some(a) = &a_bajo {
        let n = notas::decodificar(a, umbrales(Parte::Bajo));
        let n = sin_fantasmas(n, bajo.as_deref().unwrap_or_default());
        partes.push((Parte::Bajo, breves(&notas::una_a_una(&n, 0.08))));
    }
    if let Some(s) = pistas {
        partes.push((Parte::Bateria, breves(&percusion::golpes(&mono(&s[0])?))));
    }
    paso(1.0)?;
    Ok(Analisis {
        version: VERSION,
        con_pistas: pistas.is_some(),
        con_modelo: a_armonia.is_some(),
        estructura,
        metrica,
        tonalidad,
        acordes,
        partes,
    })
}

/// La carpeta de lo analizado. Es caché: se rehace sola.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> PathBuf {
    rutas.cache.join("musico")
}

fn archivo(rutas: &Rutas, sha: &str) -> PathBuf {
    carpeta(rutas).join(format!("{sha}.json"))
}

/// Lo guardado de un archivo de audio, si sigue valiendo.
#[must_use]
pub fn leer(rutas: &Rutas, sha: &str) -> Option<Analisis> {
    let datos = std::fs::read(archivo(rutas, sha)).ok()?;
    serde_json::from_slice::<Analisis>(&datos)
        .ok()
        .filter(|a| a.version == VERSION)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede escribir.
pub fn guardar(rutas: &Rutas, sha: &str, a: &Analisis) -> NsResult<()> {
    let destino = archivo(rutas, sha);
    let datos = serde_json::to_vec(a).map_err(|_| NsError::Internal)?;
    let escribir = |d: &Path| {
        std::fs::create_dir_all(carpeta(rutas))?;
        let parcial = d.with_extension("parcial");
        std::fs::write(&parcial, datos)?;
        std::fs::rename(parcial, d)
    };
    escribir(&destino).map_err(|_| NsError::StorageFailure)
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use crate::musico::acordes::{Acorde, TipoAcorde};

    /// Ocho compases a 120 en do, con la vuelta do, la menor, fa y sol.
    pub fn ejemplo() -> Analisis {
        let vuelta = [
            (0, TipoAcorde::Mayor),
            (9, TipoAcorde::Menor),
            (5, TipoAcorde::Mayor),
            (7, TipoAcorde::Mayor),
        ];
        let estructura = serde_json::from_value(serde_json::json!({
            "version": 3, "duracion": 16.0, "bpm": 120.0, "confianza_pulso": 1.0,
            "pulsos": (0..32).map(|i| f64::from(i) * 0.5).collect::<Vec<_>>(),
            "compases": (0..8).map(|i| f64::from(i) * 2.0).collect::<Vec<_>>(),
            "confianza_compas": 1.0, "energia": [], "croma": [], "voz": null, "secciones": []
        }))
        .unwrap();
        let n = |i: i32, dura: f64, tono: u8| Nota {
            inicio: f64::from(i) * 0.5,
            fin: f64::from(i) * 0.5 + dura,
            tono,
            fuerza: 0.8,
        };
        Analisis {
            version: VERSION,
            con_pistas: true,
            con_modelo: true,
            estructura,
            metrica: Metrica::default(),
            tonalidad: Tonalidad {
                tonica: 0,
                menor: false,
            },
            acordes: (0..8)
                .map(|i| {
                    let (raiz, tipo) = vuelta[i % 4];
                    AcordeEnTiempo {
                        inicio: i as f64 * 2.0,
                        fin: i as f64 * 2.0 + 2.0,
                        acorde: Some(Acorde {
                            raiz,
                            tipo,
                            bajo: None,
                        }),
                        confianza: 0.9,
                        corregido: false,
                    }
                })
                .collect(),
            partes: vec![
                (
                    Parte::Voz,
                    breves(
                        &(0..32)
                            .map(|i| n(i, 0.5, 60 + (i % 8) as u8))
                            .collect::<Vec<_>>(),
                    ),
                ),
                (
                    Parte::Armonia,
                    breves(
                        &(0..8)
                            .flat_map(|i| [48, 60, 64, 67].map(|t| n(i * 4, 2.0, t)))
                            .collect::<Vec<_>>(),
                    ),
                ),
                (
                    Parte::Bajo,
                    breves(&(0..16).map(|i| n(i * 2, 1.0, 36)).collect::<Vec<_>>()),
                ),
                (
                    Parte::Bateria,
                    breves(
                        &(0..32)
                            .map(|i| n(i, 0.1, 36 + (i % 2) as u8 * 2))
                            .collect::<Vec<_>>(),
                    ),
                ),
            ],
        }
    }

    #[test]
    fn lo_guardado_vuelve_igual_y_otra_version_no_vale() {
        let dir = std::env::temp_dir().join(format!("nb-musico-{}", std::process::id()));
        let rutas = Rutas::bajo(&dir).unwrap();
        let mut a = ejemplo();
        guardar(&rutas, "abc", &a).unwrap();
        assert_eq!(leer(&rutas, "abc"), Some(a.clone()));
        assert_eq!(leer(&rutas, "otra"), None);
        a.version = VERSION + 1;
        guardar(&rutas, "abc", &a).unwrap();
        assert_eq!(leer(&rutas, "abc"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn donde_la_pista_calla_no_hay_notas() {
        let t = TASA_NOTAS as usize;
        let x: Vec<f32> = (0..t * 4)
            .map(|i| if i < t * 2 { 0.01 } else { 0.4 })
            .collect();
        let n = |inicio, fin| Nota {
            inicio,
            fin,
            tono: 60,
            fuerza: 0.9,
        };
        assert_eq!(
            sin_fantasmas(vec![n(0.5, 1.0), n(2.5, 3.0)], &x),
            [n(2.5, 3.0)]
        );
        // Sin audio con qué comparar no se quita nada.
        assert_eq!(sin_fantasmas(vec![n(0.0, 1.0)], &[]).len(), 1);
    }

    #[test]
    fn sin_modelo_ni_pistas_salen_los_acordes_y_se_puede_cancelar() {
        let t = TASA as usize;
        let mut v = vec![0f32; t * 16];
        for (i, m) in v.iter_mut().enumerate() {
            let s = i as f32 / TASA as f32;
            let notas: [f32; 3] = if ((s / 2.0) as u32).is_multiple_of(2) {
                [261.63, 329.63, 392.0]
            } else {
                [349.23, 440.0, 523.25]
            };
            *m = notas
                .iter()
                .map(|h| (h * s * std::f32::consts::TAU).sin() * 0.1)
                .sum();
        }
        let x = (v.clone(), v);
        let e = ejemplo().estructura;
        let a = analizar(&x, None, None, e.clone(), &mut |_| true).unwrap();
        assert!(!a.con_pistas && !a.con_modelo && a.partes().is_empty());
        let raices: Vec<u8> = a
            .acordes
            .iter()
            .filter_map(|a| a.acorde.map(|x| x.raiz))
            .collect();
        assert_eq!(raices, [0, 5, 0, 5, 0, 5, 0, 5]);
        assert!(matches!(
            analizar(&x, None, None, e, &mut |p| p < 0.5),
            Err(NsError::Cancelled)
        ));
    }
}
