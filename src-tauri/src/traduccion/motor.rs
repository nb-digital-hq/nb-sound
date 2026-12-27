//! Un modelo de traducción codificador-decodificador en ONNX Runtime, el mismo
//! motor que corre Whisper (sin Python ni otro runtime).
//!
//! Sirve igual para Marian (Opus-MT) y para T5 (MADLAD-400): las dos
//! exportaciones de Optimum tienen un codificador y un decodificador "fusionado"
//! (con y sin caché en el mismo grafo). Las dimensiones de la caché se leen de la
//! configuración de cada modelo, con los nombres de una u otra familia.
//!
//! Se decodifica con búsqueda voraz: para frases de una línea de canción da lo
//! mismo que la búsqueda en haz y cuesta la cuarta parte. Se corta la repetición
//! en bucle (el fallo típico de los modelos pequeños con estribillos) y se limita
//! la longitud a la del original con holgura.

use std::path::Path;

use ort::session::Session;
use ort::value::{DynValue, Tensor};
use serde::Deserialize;

use super::tokenizador::Unigram;
use crate::error::{NsError, NsResult};

/// Las entradas de la caché del decodificador, por nombre.
type Cache = Vec<(String, DynValue)>;

#[derive(Deserialize)]
struct Config {
    decoder_start_token_id: Option<u32>,
    eos_token_id: Option<u32>,
    pad_token_id: Option<u32>,
    // Marian
    decoder_layers: Option<usize>,
    decoder_attention_heads: Option<usize>,
    d_model: Option<usize>,
    // T5
    num_decoder_layers: Option<usize>,
    num_heads: Option<usize>,
    d_kv: Option<usize>,
}

pub struct Motor {
    codificador: Session,
    decodificador: Session,
    pub tok: Unigram,
    capas: usize,
    cabezas: usize,
    dim_cabeza: usize,
    inicio: u32,
    fin: u32,
    relleno: u32,
    /// Si el codificador pide la máscara de atención (Marian y T5 la piden).
    con_mascara: bool,
}

/// `suelto` descomprime una sola vez, al cargar, la tabla de palabras con la que el
/// decodificador elige la siguiente. Sin eso, ONNX Runtime la descomprime entera en
/// cada palabra: cuatro quintas partes del tiempo. Cuesta unos 300 MB en Marian; en
/// MADLAD-400 pasaría de 1 GB, así que ahí no se hace.
fn sesion(ruta: &Path, hilos: usize, suelto: bool) -> NsResult<Session> {
    let entorno = crate::onnx::entorno()?;
    let fallo = |_| {
        tracing::error!("no se pudo preparar el modelo de traducción");
        NsError::ComponentUnavailable
    };
    Session::builder(entorno)
        .map_err(|_| NsError::ComponentUnavailable)?
        .with_execution_providers(crate::onnx::proveedores(
            ort::ep::CPU::default().with_arena_allocator(false).build(),
        ))
        .map_err(fallo)?
        .with_intra_threads(hilos)
        .map_err(fallo)?
        .with_intra_op_spinning(false)
        .map_err(fallo)?
        .with_inter_op_spinning(false)
        .map_err(fallo)?
        .with_quant_qdq(!suelto)
        .map_err(fallo)?
        .commit_from_file(ruta)
        .map_err(|_| NsError::ComponentUnavailable)
}

/// Los archivos de un modelo dentro de la carpeta de su agregado, con el prefijo
/// que los distingue cuando hay varios modelos en la misma carpeta.
pub struct Archivos<'a> {
    pub carpeta: &'a Path,
    pub prefijo: &'a str,
}

impl Archivos<'_> {
    fn ruta(&self, nombre: &str) -> std::path::PathBuf {
        self.carpeta.join(format!("{}{nombre}", self.prefijo))
    }
}

pub const CODIFICADOR: &str = "encoder_model_quantized.onnx";
pub const DECODIFICADOR: &str = "decoder_model_merged_quantized.onnx";
pub const TOKENIZADOR: &str = "tokenizer.json";
pub const CONFIG: &str = "config.json";

impl Motor {
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si falta un archivo o no tiene la forma
    /// esperada.
    pub fn cargar(a: &Archivos<'_>, hilos: usize) -> NsResult<Self> {
        let config: Config = serde_json::from_str(
            &std::fs::read_to_string(a.ruta(CONFIG)).map_err(|_| NsError::ComponentUnavailable)?,
        )
        .map_err(|_| NsError::ComponentUnavailable)?;
        let tok = Unigram::desde_json(
            &std::fs::read_to_string(a.ruta(TOKENIZADOR))
                .map_err(|_| NsError::ComponentUnavailable)?,
        )?;
        let capas = config
            .decoder_layers
            .or(config.num_decoder_layers)
            .ok_or(NsError::ComponentUnavailable)?;
        let cabezas = config
            .decoder_attention_heads
            .or(config.num_heads)
            .filter(|c| *c > 0)
            .ok_or(NsError::ComponentUnavailable)?;
        let dim_cabeza = config
            .d_kv
            .or_else(|| config.d_model.map(|d| d / cabezas))
            .ok_or(NsError::ComponentUnavailable)?;
        let relleno = config.pad_token_id.unwrap_or(0);
        let codificador = sesion(&a.ruta(CODIFICADOR), hilos, false)?;
        let marian = config.decoder_layers.is_some();
        let decodificador = sesion(&a.ruta(DECODIFICADOR), hilos, marian)?;
        let con_mascara = codificador
            .inputs()
            .iter()
            .any(|i| i.name() == "attention_mask");
        Ok(Self {
            codificador,
            decodificador,
            capas,
            cabezas,
            dim_cabeza,
            inicio: config.decoder_start_token_id.unwrap_or(relleno),
            fin: config.eos_token_id.unwrap_or(0),
            relleno,
            con_mascara,
            tok,
        })
    }

    /// Traduce una frase ya tokenizada (sin el fin, que se añade aquí). `prefijo`
    /// son los ids que van delante (la etiqueta de idioma de destino).
    ///
    /// # Errors
    ///
    /// [`NsError::Internal`] si la inferencia falla.
    pub fn traducir_ids(&mut self, prefijo: &[u32], ids: &[u32]) -> NsResult<Vec<u32>> {
        let mut entrada: Vec<i64> = prefijo
            .iter()
            .chain(ids.iter().take(400))
            .map(|i| i64::from(*i))
            .collect();
        entrada.push(i64::from(self.fin));
        let n = entrada.len();
        let ids_t = Tensor::from_array(([1usize, n], entrada)).map_err(|_| NsError::Internal)?;
        let mascara = vec![1i64; n];
        let estado = {
            let mut entradas: Vec<(
                std::borrow::Cow<'_, str>,
                ort::session::SessionInputValue<'_>,
            )> = vec![("input_ids".into(), ids_t.into())];
            if self.con_mascara {
                let m = Tensor::from_array(([1usize, n], mascara.clone()))
                    .map_err(|_| NsError::Internal)?;
                entradas.push(("attention_mask".into(), m.into()));
            }
            let mut salidas = self
                .codificador
                .run(entradas)
                .map_err(|_| NsError::Internal)?;
            salidas
                .remove("last_hidden_state")
                .ok_or(NsError::Internal)?
        };
        let mascara_cod =
            Tensor::from_array(([1usize, n], mascara)).map_err(|_| NsError::Internal)?;
        let tope = (n * 2 + 8).min(256);
        let mut salida: Vec<u32> = Vec::new();
        let mut cache = self.cache_vacia()?;
        let mut ultimo = self.inicio;
        for paso in 0..tope {
            let (logits, siguiente) = self.paso(ultimo, &estado, &mascara_cod, cache, paso > 0)?;
            cache = siguiente;
            let mut mejor = (f32::NEG_INFINITY, self.fin);
            for (i, l) in logits.iter().enumerate() {
                let id = i as u32;
                // El relleno no se genera nunca (es el `bad_words_ids` de Marian).
                if id == self.relleno && self.relleno != self.fin {
                    continue;
                }
                if *l > mejor.0 {
                    mejor = (*l, id);
                }
            }
            let id = mejor.1;
            if id == self.fin {
                break;
            }
            salida.push(id);
            ultimo = id;
            if let Some(tramo) = bucle(&salida).filter(|_| salida.len() > n) {
                // De lo repetido queda una vez, salvo que el original ya repita así.
                if !(1..=ids.len()).any(|h| bucle(&ids[..h]).is_some()) {
                    salida.truncate(salida.len() - tramo * 3);
                }
                break;
            }
        }
        Ok(salida)
    }

    /// Los ids que hay que omitir al pasar a texto.
    #[must_use]
    pub fn especiales(&self) -> [u32; 3] {
        [self.inicio, self.fin, self.relleno]
    }

    fn cache_vacia(&self) -> NsResult<Cache> {
        let mut v = Vec::with_capacity(self.capas * 4);
        for capa in 0..self.capas {
            for parte in [
                "decoder.key",
                "decoder.value",
                "encoder.key",
                "encoder.value",
            ] {
                let t = Tensor::<f32>::from_array((
                    [1usize, self.cabezas, 0, self.dim_cabeza],
                    Vec::<f32>::new(),
                ))
                .map_err(|_| NsError::Internal)?;
                v.push((format!("past_key_values.{capa}.{parte}"), t.into_dyn()));
            }
        }
        Ok(v)
    }

    /// Un paso: los logits del siguiente token y la caché siguiente. En la rama
    /// con caché el grafo devuelve vacías las claves del codificador (no cambian):
    /// se conservan las del primer paso.
    fn paso(
        &mut self,
        id: u32,
        estado: &DynValue,
        mascara: &Tensor<i64>,
        cache: Cache,
        con_cache: bool,
    ) -> NsResult<(Vec<f32>, Cache)> {
        let entrada = Tensor::from_array(([1usize, 1], vec![i64::from(id)]))
            .map_err(|_| NsError::Internal)?;
        let rama =
            Tensor::from_array(([1usize], vec![con_cache])).map_err(|_| NsError::Internal)?;
        let mut entradas: Vec<(
            std::borrow::Cow<'_, str>,
            ort::session::SessionInputValue<'_>,
        )> = vec![
            ("input_ids".into(), entrada.into()),
            ("encoder_hidden_states".into(), estado.into()),
            ("encoder_attention_mask".into(), mascara.into()),
            ("use_cache_branch".into(), rama.into()),
        ];
        let (codif, decod): (Vec<_>, Vec<_>) = cache
            .into_iter()
            .partition(|(n, _)| n.contains(".encoder."));
        for (nombre, valor) in &codif {
            entradas.push((nombre.as_str().into(), valor.into()));
        }
        for (nombre, valor) in decod {
            entradas.push((nombre.into(), valor.into()));
        }
        let mut salidas = self
            .decodificador
            .run(entradas)
            .map_err(|_| NsError::Internal)?;
        let logits = salidas.remove("logits").ok_or(NsError::Internal)?;
        let (forma, datos) = logits
            .try_extract_tensor::<f32>()
            .map_err(|_| NsError::Internal)?;
        let vocab = *forma.last().ok_or(NsError::Internal)? as usize;
        let ult = datos[datos.len().saturating_sub(vocab)..].to_vec();
        let mut siguiente = Vec::with_capacity(self.capas * 4);
        for capa in 0..self.capas {
            for parte in ["decoder.key", "decoder.value"] {
                let v = salidas
                    .remove(format!("present.{capa}.{parte}"))
                    .ok_or(NsError::Internal)?;
                siguiente.push((format!("past_key_values.{capa}.{parte}"), v));
            }
            if !con_cache {
                for parte in ["encoder.key", "encoder.value"] {
                    let v = salidas
                        .remove(format!("present.{capa}.{parte}"))
                        .ok_or(NsError::Internal)?;
                    siguiente.push((format!("past_key_values.{capa}.{parte}"), v));
                }
            }
        }
        drop(salidas);
        if con_cache {
            siguiente.extend(codif);
        }
        Ok((ult, siguiente))
    }
}

/// Si la salida se ha metido en un bucle, cuánto mide lo que repite: el mismo tramo
/// de 1 a 8 tokens, cuatro veces seguidas al final.
fn bucle(s: &[u32]) -> Option<usize> {
    (1..=8).find(|&k| {
        s.len() >= k * 4 && {
            let cola = &s[s.len() - k..];
            (1..4).all(|r| &s[s.len() - k * (r + 1)..s.len() - k * r] == cola)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::bucle;

    /// Con los modelos de verdad: `NB_ORT` (la biblioteca de ONNX Runtime) y
    /// `NB_MARIAN` (una carpeta con un Opus-MT ROMANCE→en exportado a ONNX).
    /// `cargo test --lib traduce_con_un_modelo_real -- --ignored`.
    #[test]
    #[ignore = "necesita ONNX Runtime y un modelo descargado"]
    fn traduce_con_un_modelo_real() {
        let ort = std::env::var("NB_ORT").expect("NB_ORT");
        let carpeta = std::path::PathBuf::from(std::env::var("NB_MARIAN").expect("NB_MARIAN"));
        crate::onnx::fijar_ruta(std::path::Path::new(&ort));
        let mut m = super::Motor::cargar(
            &super::Archivos {
                carpeta: &carpeta,
                prefijo: "",
            },
            2,
        )
        .expect("carga");
        let ids = m.tok.codificar("Quiero bailar contigo esta noche");
        let salida = m.traducir_ids(&[], &ids).expect("traduce");
        let texto = m.tok.decodificar(&salida, &m.especiales());
        eprintln!("{texto}");
        assert!(texto.to_lowercase().contains("dance"), "{texto}");
    }

    #[test]
    fn detecta_la_repeticion_en_bucle_y_no_la_normal() {
        assert_eq!(bucle(&[5, 5, 5, 5]), Some(1));
        assert_eq!(bucle(&[9, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3]), Some(3));
        assert_eq!(bucle(&[1, 2, 3, 1, 2, 3, 4]), None);
        assert_eq!(bucle(&[7, 7, 7]), None);
    }
}
