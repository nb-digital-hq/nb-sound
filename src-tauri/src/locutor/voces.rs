//! El catálogo de voces del locutor y la síntesis (ADR-022).
//!
//! Cada voz es un agregado opcional (ADR-006) que se descarga a la carpeta de
//! agregados, la misma de los demás modelos: un modelo VITS en ONNX (el formato
//! de las voces de Piper, licencia MIT) y su tabla de fonemas. Solo entran voces
//! cuyo **conjunto de datos** es de dominio público, CC0, Unlicense, Apache 2.0
//! o CC BY (con su atribución en `docs/legal/model-licenses.md`); se descartan
//! las de licencias no comerciales, «todos los derechos reservados» o
//! «compartir igual», aunque suenen mejor.
//!
//! En la interfaz una voz se presenta con un nombre de pila inventado y su
//! acento («Lucía · España»), nunca con el nombre de quien la grabó.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::fonemas::{self, Dialecto, Diccionario};
use crate::agregados::IdAgregado;
use crate::error::{NsError, NsResult};

/// Una voz del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voz {
    pub id: IdAgregado,
    pub dialecto: Dialecto,
    /// El hablante dentro del modelo, si tiene varios.
    pub hablante: Option<i64>,
    /// El nombre de pila con que la presenta la interfaz. Es inventado: nunca el
    /// de quien grabó el conjunto de datos.
    pub nombre: &'static str,
    pub genero: Genero,
}

/// Si la voz suena de mujer o de hombre (lo dice la ficha de cada voz).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Genero {
    Mujer,
    Hombre,
}

/// Las voces admitidas, por idioma de la interfaz.
pub const VOCES: [Voz; 17] = [
    Voz {
        id: IdAgregado::VozEsEs1,
        dialecto: Dialecto::EsEspana,
        hablante: None,
        nombre: "Martín",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEsEs2,
        dialecto: Dialecto::EsEspana,
        hablante: None,
        nombre: "Andrés",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEsEs3,
        dialecto: Dialecto::EsEspana,
        hablante: Some(1),
        nombre: "Lucía",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEsMx1,
        dialecto: Dialecto::EsAmerica,
        hablante: None,
        nombre: "Diego",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEsMx2,
        dialecto: Dialecto::EsAmerica,
        hablante: None,
        nombre: "Valeria",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEnUs1,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        nombre: "Emma",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEnUs2,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        nombre: "Henry",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEnUs3,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        nombre: "Grace",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEnUs4,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        nombre: "Jack",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEnUs5,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        nombre: "Samuel",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozEnGb1,
        dialecto: Dialecto::EnReinoUnido,
        hablante: None,
        nombre: "Olivia",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEnGb2,
        dialecto: Dialecto::EnReinoUnido,
        hablante: None,
        nombre: "Isla",
        genero: Genero::Mujer,
    },
    Voz {
        id: IdAgregado::VozEnGb3,
        dialecto: Dialecto::EnReinoUnido,
        hablante: Some(9),
        nombre: "Oliver",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozPtBr1,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        nombre: "Rafael",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozPtBr2,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        nombre: "Thiago",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozPtBr3,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        nombre: "Bruno",
        genero: Genero::Hombre,
    },
    Voz {
        id: IdAgregado::VozPtPt1,
        dialecto: Dialecto::PtPortugal,
        hablante: None,
        nombre: "Duarte",
        genero: Genero::Hombre,
    },
];

#[must_use]
pub fn voz(id: IdAgregado) -> Option<Voz> {
    VOCES.iter().copied().find(|v| v.id == id)
}

/// Las voces de un idioma (`es`, `en`, `pt`).
pub fn de_idioma(idioma: &str) -> impl Iterator<Item = Voz> + '_ {
    VOCES
        .iter()
        .copied()
        .filter(move |v| v.dialecto.idioma() == idioma)
}

/// Una voz en el catálogo tal como la ve la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VozDisponible {
    pub id: IdAgregado,
    /// `es`, `en` o `pt`.
    pub idioma: String,
    /// `ES`, `MX`, `US`, `GB`, `BR` o `PT`.
    pub region: String,
    pub nombre: String,
    pub genero: Genero,
    pub instalada: bool,
    /// La voz principal: la de las dedicatorias, los avisos y las emisoras que
    /// no eligen otra.
    pub principal: bool,
}

#[must_use]
pub fn region(d: Dialecto) -> &'static str {
    match d {
        Dialecto::EsEspana => "ES",
        Dialecto::EsAmerica => "MX",
        Dialecto::EnEeuu => "US",
        Dialecto::EnReinoUnido => "GB",
        Dialecto::PtBrasil => "BR",
        Dialecto::PtPortugal => "PT",
    }
}

#[derive(Deserialize)]
struct Configuracion {
    audio: Audio,
    phoneme_id_map: HashMap<String, Vec<i64>>,
    #[serde(default)]
    inference: Inferencia,
}

#[derive(Deserialize)]
struct Audio {
    sample_rate: u32,
}

#[derive(Deserialize)]
struct Inferencia {
    #[serde(default = "ruido")]
    noise_scale: f32,
    #[serde(default = "uno")]
    length_scale: f32,
    #[serde(default = "ruido_w")]
    noise_w: f32,
}

fn ruido() -> f32 {
    0.667
}
fn uno() -> f32 {
    1.0
}
fn ruido_w() -> f32 {
    0.8
}

impl Default for Inferencia {
    fn default() -> Self {
        Self {
            noise_scale: ruido(),
            length_scale: uno(),
            noise_w: ruido_w(),
        }
    }
}

/// Los archivos de una voz instalada, con sus nombres fijos.
pub const MODELO: &str = "voz.onnx";
pub const TABLA: &str = "voz.onnx.json";
pub const DICCIONARIO: &str = "cmudict.dict";

/// Una voz cargada y lista para hablar.
pub struct Sintetizador {
    pub voz: Voz,
    sesion: Mutex<ort::session::Session>,
    tabla: HashMap<String, Vec<i64>>,
    pub tasa: u32,
    inferencia: Inferencia,
    con_hablante: bool,
    diccionario: Option<Diccionario>,
}

impl Sintetizador {
    /// Carga la voz de su carpeta.
    ///
    /// # Errors
    ///
    /// [`NsError::AddonRequired`] si no está instalada y
    /// [`NsError::ComponentUnavailable`] si no se puede cargar.
    pub fn cargar(voz: Voz, carpeta: &Path) -> NsResult<Self> {
        if !carpeta.join(MODELO).is_file() {
            return Err(NsError::AddonRequired);
        }
        let conf: Configuracion = serde_json::from_slice(
            &std::fs::read(carpeta.join(TABLA)).map_err(|_| NsError::ComponentUnavailable)?,
        )
        .map_err(|_| NsError::ComponentUnavailable)?;
        let sesion = ort::session::Session::builder(crate::onnx::entorno()?)
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_execution_providers(crate::onnx::proveedores(ort::ep::CPU::default().build()))
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_threads(crate::onnx::hilos_de_fondo(2))
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_op_spinning(false)
            .map_err(|_| NsError::ComponentUnavailable)?
            .commit_from_file(carpeta.join(MODELO))
            .map_err(|_| NsError::ComponentUnavailable)?;
        let con_hablante = sesion.inputs().iter().any(|i| i.name() == "sid");
        let diccionario = if voz.dialecto.idioma() == "en" {
            std::fs::read_to_string(carpeta.join(DICCIONARIO))
                .ok()
                .map(|t| Diccionario::leer(&t))
        } else {
            None
        };
        Ok(Self {
            voz,
            sesion: Mutex::new(sesion),
            tabla: conf.phoneme_id_map,
            tasa: conf.audio.sample_rate.max(8_000),
            inferencia: conf.inference,
            con_hablante,
            diccionario,
        })
    }

    /// Los fonemas de un texto (ya con los números en letra).
    #[must_use]
    pub fn fonemas(&self, texto: &str) -> String {
        fonemas::fonemas(texto, self.voz.dialecto, self.diccionario.as_ref())
    }

    /// Dice un texto. `ritmo` multiplica la duración (1 normal, 0,9 más rápido).
    /// Devuelve muestras mono a [`Sintetizador::tasa`].
    ///
    /// # Errors
    ///
    /// [`NsError::Internal`] si el modelo falla.
    pub fn decir(&self, texto: &str, ritmo: f32) -> NsResult<Vec<f32>> {
        let idioma = self.voz.dialecto.idioma();
        let texto = super::numeros::expandir(&super::texto::preparar(texto, idioma), idioma);
        let mut salida = Vec::new();
        // Frase a frase: frases largas degradan la prosodia de estos modelos.
        for frase in frases(&texto) {
            let ids = fonemas::identificadores(&self.fonemas(&frase), &self.tabla);
            if ids.len() <= 3 {
                continue;
            }
            let n = ids.len();
            let entrada = ort::value::Tensor::from_array(([1usize, n], ids))
                .map_err(|_| NsError::Internal)?;
            let largo = ort::value::Tensor::from_array(([1usize], vec![n as i64]))
                .map_err(|_| NsError::Internal)?;
            let escalas = ort::value::Tensor::from_array((
                [3usize],
                vec![
                    self.inferencia.noise_scale,
                    self.inferencia.length_scale * ritmo.clamp(0.7, 1.4),
                    self.inferencia.noise_w,
                ],
            ))
            .map_err(|_| NsError::Internal)?;
            let mut entradas: Vec<(
                std::borrow::Cow<'_, str>,
                ort::session::SessionInputValue<'_>,
            )> = vec![
                ("input".into(), entrada.into()),
                ("input_lengths".into(), largo.into()),
                ("scales".into(), escalas.into()),
            ];
            if self.con_hablante {
                let sid = ort::value::Tensor::from_array((
                    [1usize],
                    vec![self.voz.hablante.unwrap_or(0)],
                ))
                .map_err(|_| NsError::Internal)?;
                entradas.push(("sid".into(), sid.into()));
            }
            let mut sesion = self
                .sesion
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let salidas = sesion.run(entradas).map_err(|_| NsError::Internal)?;
            let (_, audio) = salidas[0]
                .try_extract_tensor::<f32>()
                .map_err(|_| NsError::Internal)?;
            // Sin el silencio que el modelo deja en los bordes de cada frase: sumado
            // a la pausa daba huecos de más de medio segundo (medido en la prueba
            // de escucha, `escucha.rs`). Entre frases, una pausa natural fija.
            salida.extend_from_slice(recortar_silencio(audio, self.tasa));
            salida.extend(std::iter::repeat_n(0.0, self.tasa as usize * 28 / 100));
        }
        // Sin la pausa tras la última frase.
        let pausa = self.tasa as usize * 28 / 100;
        if salida.len() > pausa {
            salida.truncate(salida.len() - pausa);
        }
        normalizar(&mut salida);
        Ok(salida)
    }
}

/// Quita el silencio de los bordes, con un margen de 30 ms para no comerse el
/// ataque ni la caída de la voz.
fn recortar_silencio(m: &[f32], tasa: u32) -> &[f32] {
    const UMBRAL: f32 = 0.01;
    let margen = tasa as usize * 3 / 100;
    let (Some(a), Some(b)) = (
        m.iter().position(|x| x.abs() > UMBRAL),
        m.iter().rposition(|x| x.abs() > UMBRAL),
    ) else {
        return m;
    };
    &m[a.saturating_sub(margen)..(b + margen + 1).min(m.len())]
}

/// Parte un texto en frases por su puntuación final.
#[must_use]
pub fn frases(texto: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut actual = String::new();
    for c in texto.chars() {
        actual.push(c);
        if matches!(c, '.' | '?' | '!') {
            let t = actual.trim().to_owned();
            if !t.is_empty() {
                v.push(t);
            }
            actual.clear();
        }
    }
    let t = actual.trim().to_owned();
    if !t.is_empty() {
        v.push(t);
    }
    v
}

/// El nivel eficaz al que se lleva la voz: unos −16 dBFS, lo bastante para
/// entenderse por encima de la música normalizada a −14 LUFS y atenuada por el
/// locutor (antes se llevaba el pico a −3 dBFS y la voz quedaba muy baja).
const VOZ_RMS_OBJETIVO: f32 = 0.158;
/// Desde aquí los picos se redondean en vez de recortarse.
const RODILLA: f32 = 0.8;
/// El techo del limitador suave.
const TECHO: f32 = 0.97;

/// Lleva la voz a un nivel eficaz fijo (midiendo solo los tramos con voz, no los
/// silencios) y redondea los picos que se pasen: las voces salen con niveles muy
/// distintos y todas deben oírse igual de claras.
pub(crate) fn normalizar(muestras: &mut [f32]) {
    const VENTANA: usize = 480;
    // Por debajo de −45 dBFS es silencio o respiración: no cuenta.
    const PUERTA: f32 = 0.0056 * 0.0056;
    let mut energia = 0.0f64;
    let mut n = 0usize;
    for v in muestras.chunks(VENTANA) {
        let e = v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32;
        if e > PUERTA {
            energia += f64::from(e) * v.len() as f64;
            n += v.len();
        }
    }
    if n == 0 {
        return;
    }
    let rms = (energia / n as f64).sqrt() as f32;
    let g = (VOZ_RMS_OBJETIVO / rms).clamp(0.1, 30.0);
    let margen = TECHO - RODILLA;
    for x in muestras {
        let y = *x * g;
        let a = y.abs();
        *x = if a <= RODILLA {
            y
        } else {
            y.signum() * (RODILLA + margen * ((a - RODILLA) / margen).tanh())
        };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_idioma_de_la_interfaz_tiene_voces() {
        for idioma in ["es", "en", "pt"] {
            assert!(de_idioma(idioma).count() >= 4, "{idioma}");
        }
    }

    #[test]
    fn las_frases_se_cortan_en_su_puntuacion() {
        assert_eq!(
            frases("Hola. ¿Qué tal? Bien"),
            vec!["Hola.", "¿Qué tal?", "Bien"]
        );
    }

    #[test]
    fn recortar_silencio_deja_la_voz_con_su_margen() {
        let mut m = vec![0.0f32; 1000];
        m.extend(std::iter::repeat_n(0.5, 100));
        m.extend(vec![0.0; 1000]);
        let r = recortar_silencio(&m, 1000);
        assert_eq!(r.len(), 100 + 2 * 30);
        assert!(recortar_silencio(&[0.0; 10], 1000).len() == 10);
    }

    #[test]
    fn normalizar_lleva_la_voz_a_su_nivel_sin_recortar() {
        // Una «voz» baja: un seno a −30 dBFS de pico con silencios.
        let mut v: Vec<f32> = (0..48_000)
            .map(|i| {
                if (i / 4_800) % 2 == 0 {
                    0.0316 * (i as f32 * 0.05).sin()
                } else {
                    0.0
                }
            })
            .collect();
        normalizar(&mut v);
        let con_voz: Vec<f32> = v.chunks(4_800).step_by(2).flatten().copied().collect();
        let rms = (con_voz.iter().map(|x| x * x).sum::<f32>() / con_voz.len() as f32).sqrt();
        assert!((rms - VOZ_RMS_OBJETIVO).abs() < 0.02, "{rms}");
        assert!(v.iter().all(|x| x.abs() <= TECHO));
        // Una muy alta no pasa del techo.
        let mut alta = vec![0.99f32, -0.99, 0.5, 0.9];
        normalizar(&mut alta);
        assert!(alta.iter().all(|x| x.abs() <= TECHO));
        // El silencio se queda en silencio.
        let mut s = vec![0.0f32; 1_000];
        normalizar(&mut s);
        assert!(s.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn cada_voz_tiene_nombre_propio_distinto() {
        let mut n: Vec<&str> = VOCES.iter().map(|v| v.nombre).collect();
        n.sort_unstable();
        n.dedup();
        assert_eq!(n.len(), VOCES.len());
    }

    /// Con una voz descargada en `NS_VOZ_PRUEBA` (carpeta con `voz.onnx` y
    /// `voz.onnx.json`) y ONNX Runtime en `NS_ORT`, sintetiza de verdad.
    #[test]
    fn una_voz_real_dice_una_frase() {
        let (Some(dir), Some(ort)) = (
            std::env::var_os("NS_VOZ_PRUEBA"),
            std::env::var_os("NS_ORT"),
        ) else {
            return;
        };
        crate::onnx::fijar_ruta(Path::new(&ort));
        let s = Sintetizador::cargar(VOCES[0], Path::new(&dir)).unwrap();
        let audio = s
            .decir("Hola, esto es NB Sound. Son las 10 y 30.", 1.0)
            .unwrap();
        assert!(audio.len() > s.tasa as usize);
        if let Some(salida) = std::env::var_os("NS_VOZ_SALIDA") {
            let muestras: Vec<i16> = audio.iter().map(|x| (x * 32767.0) as i16).collect();
            let mut v = Vec::new();
            let datos = (muestras.len() * 2) as u32;
            v.extend_from_slice(b"RIFF");
            v.extend_from_slice(&(36 + datos).to_le_bytes());
            v.extend_from_slice(b"WAVEfmt ");
            v.extend_from_slice(&16u32.to_le_bytes());
            v.extend_from_slice(&1u16.to_le_bytes());
            v.extend_from_slice(&1u16.to_le_bytes());
            v.extend_from_slice(&s.tasa.to_le_bytes());
            v.extend_from_slice(&(s.tasa * 2).to_le_bytes());
            v.extend_from_slice(&2u16.to_le_bytes());
            v.extend_from_slice(&16u16.to_le_bytes());
            v.extend_from_slice(b"data");
            v.extend_from_slice(&datos.to_le_bytes());
            for m in muestras {
                v.extend_from_slice(&m.to_le_bytes());
            }
            std::fs::write(salida, v).unwrap();
        }
    }
}
