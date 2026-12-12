//! Whisper en ONNX Runtime: transcribir con marcas por palabra y alinear un texto
//! conocido contra el audio.
//!
//! Los modelos son las exportaciones `*_timestamped` de onnx-community: un
//! codificador y un decodificador "fusionado" (con y sin caché en el mismo
//! grafo) que además de los logits devuelve la **atención cruzada** de cada capa.
//! Las marcas por palabra salen de ahí, con el método de la implementación de
//! referencia: las cabezas de alineación que el propio modelo declara, normalizadas
//! y filtradas, y un DTW entre tokens y posiciones de 20 ms. No se reparte nada
//! a partes iguales: cada palabra cae donde el modelo la oye.
//!
//! **Alinear** un texto que ya existe es la misma pasada, pero con los tokens de
//! ese texto forzados en lugar de los que el modelo elegiría: el modelo "lee" la
//! letra contra el audio y la atención dice dónde está cada palabra. La
//! probabilidad que da a cada token forzado mide cuánto se cree esa lectura.
//!
//! Todo corre en el hilo de quien llama, que en la aplicación es el de la cola de
//! letras, con prioridad baja (`prioridad.rs`). Nada de esto toca el hilo de
//! audio ni el de la interfaz.

use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use ort::value::{DynValue, Tensor};
use serde::Deserialize;

use super::mel::{self, Extractor};
use super::tokenizador::Tokenizador;
use crate::error::{NsError, NsResult};

/// Una palabra con su tiempo, en segundos desde el principio del audio que se
/// le pasó, y la confianza del modelo en ella (0 a 1).
#[derive(Debug, Clone, PartialEq)]
pub struct PalabraOida {
    pub texto: String,
    pub inicio: f64,
    pub fin: f64,
    pub confianza: f32,
}

/// Lo que se oyó en una ventana: sus palabras, y si el modelo cree que no había
/// voz.
#[derive(Debug, Clone, Default)]
pub struct Transcripcion {
    pub palabras: Vec<PalabraOida>,
    /// El idioma que detectó, por su código (`es`, `en`…).
    pub idioma: Option<String>,
    /// Ventanas sin voz de las analizadas.
    pub ventanas_sin_voz: u32,
    pub ventanas: u32,
}

#[derive(Deserialize)]
struct Config {
    num_mel_bins: usize,
    decoder_layers: usize,
    decoder_attention_heads: usize,
    d_model: usize,
}

#[derive(Deserialize)]
struct ConfigGeneracion {
    alignment_heads: Vec<(usize, usize)>,
    lang_to_id: HashMap<String, u32>,
    #[serde(default)]
    suppress_tokens: Vec<u32>,
    #[serde(default)]
    begin_suppress_tokens: Vec<u32>,
    no_timestamps_token_id: u32,
    eos_token_id: u32,
    decoder_start_token_id: u32,
}

/// Los nombres de los archivos dentro del agregado.
///
/// El codificador va en fp32 y el decodificador cuantizado a int8: medido con
/// Tiny sobre la misma frase, el codificador cuantizado cambiaba palabras
/// ("lyric synchronization" por "information from the public") y erraba el
/// idioma, mientras que el decodificador cuantizado no cambiaba ninguna y ocupa
/// la cuarta parte.
pub const CODIFICADOR: &str = "encoder_model.onnx";
pub const DECODIFICADOR: &str = "decoder_model_merged_quantized.onnx";

/// Tokens de texto como mucho por ventana: la mitad del contexto del
/// decodificador (448), como la implementación de referencia.
const MAX_TOKENS_VENTANA: usize = 224;
/// Por encima de esta probabilidad de "sin voz", con una transcripción poco
/// creíble, la ventana se da por instrumental (umbral de referencia).
const UMBRAL_SIN_VOZ: f32 = 0.6;
const UMBRAL_LOGPROB: f32 = -1.0;

pub struct Modelo {
    codificador: Session,
    decodificador: Session,
    tok: Tokenizador,
    mel: Extractor,
    capas: usize,
    cabezas: usize,
    dim_cabeza: usize,
    alineacion: Vec<(usize, usize)>,
    idiomas: HashMap<String, u32>,
    suprimir: Vec<u32>,
    suprimir_inicio: Vec<u32>,
    sot: u32,
    eot: u32,
    transcribir: u32,
    sin_marcas: u32,
    marca0: u32,
    sin_voz: Option<u32>,
}

fn sesion(ruta: &Path, hilos: usize) -> NsResult<Session> {
    let entorno = crate::onnx::entorno()?;
    let fallo = |_| {
        tracing::error!("no se pudo preparar el modelo de letras");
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
        .commit_from_file(ruta)
        .map_err(|_| NsError::ComponentUnavailable)
}

fn leer<T: for<'de> Deserialize<'de>>(ruta: &Path) -> NsResult<T> {
    let texto = std::fs::read_to_string(ruta).map_err(|_| NsError::ComponentUnavailable)?;
    serde_json::from_str(&texto).map_err(|_| NsError::ComponentUnavailable)
}

fn softmax_log(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let suma: f32 = logits.iter().map(|l| (l - max).exp()).sum();
    let ln = suma.ln() + max;
    logits.iter().map(|l| l - ln).collect()
}

fn argmax(v: &[f32]) -> u32 {
    v.iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(i, _)| i as u32)
}

/// La caché del decodificador entre pasos: los `present.*` de un paso son los
/// `past_key_values.*` del siguiente.
struct Cache(Vec<(String, DynValue)>);

/// Logits, tamaño del vocabulario, atención de alineación y la caché siguiente.
type Paso = (Vec<f32>, usize, Vec<Vec<f32>>, Cache);

impl Modelo {
    /// Carga el modelo de una carpeta de agregado.
    ///
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si falta un archivo, ONNX Runtime no
    /// carga o el modelo no tiene la forma esperada.
    pub fn cargar(carpeta: &Path, hilos: usize) -> NsResult<Self> {
        let config: Config = leer(&carpeta.join("config.json"))?;
        let gen: ConfigGeneracion = leer(&carpeta.join("generation_config.json"))?;
        let tok = Tokenizador::desde_json(
            &std::fs::read_to_string(carpeta.join("tokenizer.json"))
                .map_err(|_| NsError::ComponentUnavailable)?,
        )?;
        let transcribir = tok
            .especial("<|transcribe|>")
            .ok_or(NsError::ComponentUnavailable)?;
        let sin_voz = tok
            .especial("<|nospeech|>")
            .or_else(|| tok.especial("<|nocaptions|>"));
        let codificador = sesion(&carpeta.join(CODIFICADOR), hilos)?;
        let decodificador = sesion(&carpeta.join(DECODIFICADOR), hilos)?;
        if config.decoder_attention_heads == 0 {
            return Err(NsError::ComponentUnavailable);
        }
        Ok(Self {
            codificador,
            decodificador,
            mel: Extractor::nuevo(config.num_mel_bins),
            capas: config.decoder_layers,
            cabezas: config.decoder_attention_heads,
            dim_cabeza: config.d_model / config.decoder_attention_heads,
            alineacion: gen.alignment_heads,
            idiomas: gen.lang_to_id,
            suprimir: gen.suppress_tokens,
            suprimir_inicio: gen.begin_suppress_tokens,
            sot: gen.decoder_start_token_id,
            eot: gen.eos_token_id,
            transcribir,
            sin_marcas: gen.no_timestamps_token_id,
            marca0: gen.no_timestamps_token_id + 1,
            sin_voz,
            tok,
        })
    }

    #[must_use]
    pub fn tokenizador(&self) -> &Tokenizador {
        &self.tok
    }

    /// El estado oculto del codificador para una ventana de 30 s.
    fn codificar(&mut self, audio: &[f32]) -> NsResult<DynValue> {
        let bandas = self.mel.bandas();
        let feats = self.mel.ventana(audio);
        let entrada = Tensor::from_array(([1usize, bandas, mel::COLUMNAS], feats))
            .map_err(|_| NsError::Internal)?;
        let mut salidas = self
            .codificador
            .run(ort::inputs!["input_features" => entrada])
            .map_err(|_| NsError::Internal)?;
        salidas.remove("last_hidden_state").ok_or(NsError::Internal)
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
        Ok(Cache(v))
    }

    /// Un paso del decodificador. Devuelve los logits de cada posición de `ids`
    /// (`ids.len() × vocabulario`), la atención cruzada de las cabezas de
    /// alineación (`cabeza × ids.len() × 1500`) y la caché siguiente.
    fn paso(
        &mut self,
        ids: &[u32],
        estado: &DynValue,
        cache: Cache,
        con_cache: bool,
    ) -> NsResult<Paso> {
        let n = ids.len();
        let entrada = Tensor::from_array((
            [1usize, n],
            ids.iter().map(|i| i64::from(*i)).collect::<Vec<_>>(),
        ))
        .map_err(|_| NsError::Internal)?;
        let rama =
            Tensor::from_array(([1usize], vec![con_cache])).map_err(|_| NsError::Internal)?;
        let mut entradas: Vec<(
            std::borrow::Cow<'_, str>,
            ort::session::SessionInputValue<'_>,
        )> = vec![
            ("input_ids".into(), entrada.into()),
            ("encoder_hidden_states".into(), estado.into()),
            ("use_cache_branch".into(), rama.into()),
        ];
        // En la rama con caché, el grafo devuelve vacías las claves y valores del
        // codificador (no cambian entre pasos): las del primer paso se conservan y
        // se pasan por referencia.
        let (codif, decod): (Vec<_>, Vec<_>) = cache
            .0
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
        let logits = datos.to_vec();
        let mut atencion = Vec::with_capacity(self.alineacion.len());
        for &(capa, cabeza) in &self.alineacion {
            let a = salidas
                .get(format!("cross_attentions.{capa}"))
                .ok_or(NsError::Internal)?;
            let (forma, datos) = a
                .try_extract_tensor::<f32>()
                .map_err(|_| NsError::Internal)?;
            // [1, cabezas, n, posiciones]
            let (filas, cols) = (forma[2] as usize, forma[3] as usize);
            let base = cabeza * filas * cols;
            atencion.push(datos[base..base + filas * cols].to_vec());
        }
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
        Ok((logits, vocab, atencion, Cache(siguiente)))
    }

    /// El idioma más probable de una ventana, si no se indicó.
    fn detectar_idioma(&mut self, estado: &DynValue) -> NsResult<(String, u32)> {
        let cache = self.cache_vacia()?;
        let (logits, vocab, _, _) = self.paso(&[self.sot], estado, cache, false)?;
        let ult = &logits[logits.len() - vocab..];
        let (codigo, id) = self
            .idiomas
            .iter()
            .max_by(|a, b| ult[*a.1 as usize].total_cmp(&ult[*b.1 as usize]))
            .ok_or(NsError::Internal)?;
        Ok((
            codigo
                .trim_start_matches("<|")
                .trim_end_matches("|>")
                .to_owned(),
            *id,
        ))
    }

    fn id_idioma(&self, codigo: &str) -> Option<u32> {
        self.idiomas.get(&format!("<|{codigo}|>")).copied()
    }

    /// Aplica las reglas de las marcas de tiempo de la implementación de
    /// referencia sobre los logits del siguiente token.
    fn reglas(&self, logits: &mut [f32], generados: &[u32], max_marca: Option<u32>) {
        let inf = f32::NEG_INFINITY;
        for &s in &self.suprimir {
            if let Some(l) = logits.get_mut(s as usize) {
                *l = inf;
            }
        }
        // Ningún especial salvo el fin y las marcas.
        for l in &mut logits[(self.eot as usize + 1)..(self.marca0 as usize)] {
            *l = inf;
        }
        if generados.is_empty() {
            for &s in &self.suprimir_inicio {
                if let Some(l) = logits.get_mut(s as usize) {
                    *l = inf;
                }
            }
            // La primera es una marca, y no más tarde de un segundo.
            for l in &mut logits[..self.marca0 as usize] {
                *l = inf;
            }
            let tope = self.marca0 as usize + 50;
            for l in logits.iter_mut().skip(tope + 1) {
                *l = inf;
            }
            return;
        }
        let es_marca = |t: u32| t >= self.marca0;
        let ultima = generados.last().is_some_and(|t| es_marca(*t));
        let penultima = generados.len() < 2 || es_marca(generados[generados.len() - 2]);
        if ultima {
            if penultima {
                for l in &mut logits[self.marca0 as usize..] {
                    *l = inf;
                }
            } else {
                for l in &mut logits[..self.eot as usize] {
                    *l = inf;
                }
            }
        }
        if let Some(previa) = generados.iter().rev().find(|t| es_marca(**t)) {
            // Las marcas no retroceden; tras un fin de segmento, avanzan.
            let desde = if ultima && !penultima {
                *previa
            } else {
                previa + 1
            };
            let tope = (desde as usize).min(logits.len());
            for l in &mut logits[self.marca0 as usize..tope] {
                *l = inf;
            }
        }
        if let Some(m) = max_marca {
            for l in logits.iter_mut().skip(m as usize + 1) {
                *l = inf;
            }
        }
        let lp = softmax_log(logits);
        let marcas = lp[self.marca0 as usize..]
            .iter()
            .fold(f32::NEG_INFINITY, |a, b| {
                if b.is_finite() {
                    ln_suma(a, *b)
                } else {
                    a
                }
            });
        let texto = lp[..self.marca0 as usize]
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        if marcas > texto {
            for l in &mut logits[..self.marca0 as usize] {
                *l = inf;
            }
        }
    }

    /// Decodifica una ventana. Devuelve los tokens generados (con marcas), la
    /// probabilidad de "sin voz" y el logprob medio.
    fn decodificar(
        &mut self,
        estado: &DynValue,
        idioma: u32,
        segundos: f64,
    ) -> NsResult<(Vec<u32>, f32, f32)> {
        let prompt = [self.sot, idioma, self.transcribir];
        let mut cache = self.cache_vacia()?;
        let mut entrada: Vec<u32> = prompt.to_vec();
        let mut generados = Vec::new();
        let mut suma_lp = 0f32;
        let mut sin_voz = 0f32;
        // La última marca posible es el final del audio de esta ventana.
        let max_marca = self.marca0 + (segundos / mel::SEG_POR_POSICION).round() as u32;
        for i in 0..MAX_TOKENS_VENTANA {
            let (logits, vocab, _, siguiente) = self.paso(&entrada, estado, cache, i > 0)?;
            cache = siguiente;
            if i == 0 {
                if let Some(nv) = self.sin_voz {
                    let primera = softmax_log(&logits[..vocab]);
                    sin_voz = primera[nv as usize].exp();
                }
            }
            let mut ult = logits[logits.len() - vocab..].to_vec();
            let lp_crudo = softmax_log(&ult);
            self.reglas(&mut ult, &generados, Some(max_marca));
            let t = argmax(&ult);
            suma_lp += lp_crudo[t as usize];
            if t == self.eot {
                break;
            }
            generados.push(t);
            entrada = vec![t];
            if repite(&generados) {
                break;
            }
        }
        let n = generados.len().max(1) as f32;
        Ok((generados, sin_voz, suma_lp / n))
    }

    /// Fuerza `texto` (tokens sin especiales) contra una ventana y devuelve, por
    /// token, su posición de inicio en segundos y su probabilidad. `posiciones`
    /// son las del audio real de la ventana (no el relleno).
    fn forzar(
        &mut self,
        estado: &DynValue,
        idioma: u32,
        texto: &[u32],
        posiciones: usize,
    ) -> NsResult<(Vec<f64>, Vec<f32>)> {
        let mut ids = vec![self.sot, idioma, self.transcribir, self.sin_marcas];
        let prefijo = 3;
        ids.extend_from_slice(texto);
        ids.push(self.eot);
        let cache = self.cache_vacia()?;
        let (logits, vocab, atencion, _) = self.paso(&ids, estado, cache, false)?;
        // La probabilidad de cada token forzado, leída en la posición anterior.
        let mut probs = Vec::with_capacity(texto.len());
        for (k, t) in texto.iter().enumerate() {
            let pos = prefijo + k; // la fila que predice texto[k]
            let fila = &logits[pos * vocab..(pos + 1) * vocab];
            probs.push(softmax_log(fila)[*t as usize].exp());
        }
        let filas = ids.len();
        let cols = posiciones.clamp(1, mel::COLUMNAS / 2);
        let matriz = matriz_alineacion(&atencion, filas, mel::COLUMNAS / 2, cols);
        // Como la referencia: desde la fila de `sin_marcas` hasta antes del fin.
        let recorte: Vec<f32> = matriz[prefijo * cols..(filas - 1) * cols].to_vec();
        let (texto_i, tiempo_i) = dtw(&recorte, filas - 1 - prefijo, cols);
        let mut saltos = Vec::with_capacity(filas);
        let mut anterior = None;
        for (ti, tj) in texto_i.iter().zip(&tiempo_i) {
            if anterior != Some(*ti) {
                saltos.push(*tj as f64 * mel::SEG_POR_POSICION);
                anterior = Some(*ti);
            }
        }
        Ok((saltos, probs))
    }

    /// Une los tokens en palabras con sus tiempos. `saltos[k]` es el inicio del
    /// token `k` (desplazado uno: el índice 0 es la fila de `sin_marcas`).
    fn palabras(
        &self,
        texto: &[u32],
        saltos: &[f64],
        probs: &[f32],
        desplazamiento: f64,
        idioma: &str,
    ) -> Vec<PalabraOida> {
        let grupos = agrupar(&self.tok, texto, idioma);
        let mut salida = Vec::with_capacity(grupos.len());
        let mut k = 0usize;
        for (palabra, n) in grupos {
            let inicio = saltos.get(k).copied().unwrap_or(0.0);
            let fin = saltos.get(k + n).copied().unwrap_or(inicio);
            let confianza = if n == 0 {
                0.0
            } else {
                probs[k..(k + n).min(probs.len())].iter().sum::<f32>() / n as f32
            };
            k += n;
            let texto = palabra.trim().to_owned();
            if texto.is_empty() || texto.chars().all(|c| !c.is_alphanumeric()) {
                // La puntuación suelta se pega a la palabra anterior.
                if let Some(p) = salida.last_mut() {
                    let p: &mut PalabraOida = p;
                    p.texto.push_str(&texto);
                }
                continue;
            }
            salida.push(PalabraOida {
                texto,
                inicio: desplazamiento + inicio,
                fin: desplazamiento + fin.max(inicio),
                confianza,
            });
        }
        salida
    }

    /// Transcribe audio mono a 16 kHz. Con `idioma`, no lo detecta.
    ///
    /// # Errors
    ///
    /// [`NsError::Internal`] si una inferencia falla; [`NsError::Cancelled`] si
    /// `seguir` devuelve falso entre ventanas.
    pub fn transcribir(
        &mut self,
        audio: &[f32],
        idioma: Option<&str>,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<Transcripcion> {
        let mut t = Transcripcion::default();
        let tasa = f64::from(mel::TASA);
        let mut inicio = 0usize;
        let mut codigo_idioma: Option<(String, u32)> =
            idioma.and_then(|c| self.id_idioma(c).map(|id| (c.to_owned(), id)));
        while inicio + (tasa * 0.5) as usize <= audio.len() {
            if !seguir(inicio as f64 / audio.len().max(1) as f64) {
                return Err(NsError::Cancelled);
            }
            let fin = (inicio + mel::MUESTRAS_VENTANA).min(audio.len());
            let trozo = &audio[inicio..fin];
            let segundos = trozo.len() as f64 / tasa;
            let estado = self.codificar(trozo)?;
            if codigo_idioma.is_none() {
                codigo_idioma = Some(self.detectar_idioma(&estado)?);
            }
            let (codigo, id) = codigo_idioma.clone().ok_or(NsError::Internal)?;
            let (tokens, sin_voz, lp) = self.decodificar(&estado, id, segundos)?;
            t.ventanas += 1;
            let texto: Vec<u32> = tokens.iter().copied().filter(|x| *x < self.eot).collect();
            if (sin_voz > UMBRAL_SIN_VOZ && lp < UMBRAL_LOGPROB) || texto.is_empty() {
                t.ventanas_sin_voz += 1;
                inicio += mel::MUESTRAS_VENTANA;
                continue;
            }
            // Las marcas dicen hasta dónde se transcribió: si la ventana acaba con
            // un segmento cerrado (dos marcas seguidas), se sigue desde ahí para no
            // cortar una frase entre dos ventanas.
            let marcas: Vec<(usize, u32)> = tokens
                .iter()
                .enumerate()
                .filter(|(_, x)| **x >= self.marca0)
                .map(|(i, x)| (i, *x))
                .collect();
            let cerrada = tokens.len() >= 2
                && tokens[tokens.len() - 1] >= self.marca0
                && tokens[tokens.len() - 2] >= self.marca0;
            let avance = if fin < audio.len() && cerrada {
                let ultima = marcas.last().map_or(0, |(_, m)| m - self.marca0) as usize;
                (ultima * 320).clamp(mel::TASA as usize, mel::MUESTRAS_VENTANA)
            } else {
                mel::MUESTRAS_VENTANA
            };
            // Solo el texto que cae antes del avance, alineado contra la ventana.
            let hasta = if avance < mel::MUESTRAS_VENTANA {
                marcas.iter().rev().nth(1).map_or(tokens.len(), |(i, _)| *i)
            } else {
                tokens.len()
            };
            let texto: Vec<u32> = tokens[..hasta]
                .iter()
                .copied()
                .filter(|x| *x < self.eot)
                .collect();
            if !texto.is_empty() {
                let posiciones = trozo.len() / (mel::SALTO * 2);
                let (saltos, probs) = self.forzar(&estado, id, &texto, posiciones)?;
                let desplazamiento = inicio as f64 / tasa;
                let mut ps = self.palabras(&texto, &saltos, &probs, desplazamiento, &codigo);
                t.palabras.append(&mut ps);
            }
            t.idioma = Some(codigo);
            inicio += avance;
        }
        Ok(t)
    }

    /// Alinea `texto` contra un tramo de audio (mono, 16 kHz, hasta 30 s) que
    /// empieza en `desplazamiento` segundos. Devuelve una palabra por cada palabra
    /// de `texto`, en orden, o `None` si el texto no cabe en una ventana.
    ///
    /// # Errors
    ///
    /// [`NsError::Internal`] si la inferencia falla.
    pub fn alinear(
        &mut self,
        tramo: &[f32],
        desplazamiento: f64,
        texto: &str,
        idioma: Option<&str>,
    ) -> NsResult<Option<Vec<PalabraOida>>> {
        let tramo = &tramo[..tramo.len().min(mel::MUESTRAS_VENTANA)];
        let estado = self.codificar(tramo)?;
        let (codigo, id) = match idioma.and_then(|c| self.id_idioma(c).map(|id| (c.to_owned(), id)))
        {
            Some(x) => x,
            None => self.detectar_idioma(&estado)?,
        };
        let tokens = self.tok.codificar(&format!(" {}", texto.trim()));
        if tokens.is_empty() || tokens.len() + 5 > 448 {
            return Ok(None);
        }
        let posiciones = tramo.len() / (mel::SALTO * 2);
        let (saltos, probs) = self.forzar(&estado, id, &tokens, posiciones)?;
        Ok(Some(self.palabras(
            &tokens,
            &saltos,
            &probs,
            desplazamiento,
            &codigo,
        )))
    }
}

fn ln_suma(a: f32, b: f32) -> f32 {
    if a == f32::NEG_INFINITY {
        return b;
    }
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

/// Un bucle de alucinación: los últimos 8 tokens repetidos tres veces seguidas.
fn repite(t: &[u32]) -> bool {
    const N: usize = 8;
    if t.len() < N * 3 {
        return false;
    }
    let c = &t[t.len() - N..];
    c == &t[t.len() - 2 * N..t.len() - N] && c == &t[t.len() - 3 * N..t.len() - 2 * N]
}

/// Idiomas sin espacios entre palabras: cada carácter es una unidad.
fn sin_espacios(idioma: &str) -> bool {
    matches!(idioma, "zh" | "ja" | "th" | "lo" | "my" | "yue")
}

/// Agrupa tokens en palabras: (texto, cuántos tokens). Un token puede ser medio
/// carácter, así que se juntan bytes hasta tener UTF-8 válido.
fn agrupar(tok: &Tokenizador, ids: &[u32], idioma: &str) -> Vec<(String, usize)> {
    let mut unidades: Vec<(String, usize)> = Vec::new();
    let mut bytes = Vec::new();
    let mut n = 0;
    for id in ids {
        bytes.extend(tok.bytes_de(*id));
        n += 1;
        if let Ok(s) = std::str::from_utf8(&bytes) {
            unidades.push((s.to_owned(), n));
            bytes.clear();
            n = 0;
        }
    }
    if n > 0 {
        unidades.push((String::from_utf8_lossy(&bytes).into_owned(), n));
    }
    if sin_espacios(idioma) {
        return unidades;
    }
    let mut palabras: Vec<(String, usize)> = Vec::new();
    for (s, n) in unidades {
        let nueva = s.starts_with(' ') || palabras.is_empty();
        let puntuacion = s.trim().chars().all(|c| !c.is_alphanumeric());
        if nueva || (puntuacion && !s.trim().is_empty() && !matches!(s.trim(), "'" | "’")) {
            palabras.push((s, n));
        } else if let Some(p) = palabras.last_mut() {
            p.0.push_str(&s);
            p.1 += n;
        }
    }
    palabras
}

/// La media de las cabezas de alineación tras normalizar cada una por posición
/// (media 0, desviación 1 a lo largo de los tokens) y pasarle una mediana de 7,
/// como la referencia. `filas × cols`, recortada al audio real.
fn matriz_alineacion(atencion: &[Vec<f32>], filas: usize, total: usize, cols: usize) -> Vec<f32> {
    let mut media = vec![0f32; filas * cols];
    for cabeza in atencion {
        let mut m = vec![0f32; filas * cols];
        for f in 0..filas {
            m[f * cols..(f + 1) * cols].copy_from_slice(&cabeza[f * total..f * total + cols]);
        }
        for c in 0..cols {
            let col: Vec<f32> = (0..filas).map(|f| m[f * cols + c]).collect();
            let mu = col.iter().sum::<f32>() / filas as f32;
            let var = col.iter().map(|x| (x - mu) * (x - mu)).sum::<f32>() / filas as f32;
            let sd = var.sqrt().max(1e-6);
            for f in 0..filas {
                m[f * cols + c] = (m[f * cols + c] - mu) / sd;
            }
        }
        for f in 0..filas {
            let fila = mediana(&m[f * cols..(f + 1) * cols], 7);
            for (c, v) in fila.into_iter().enumerate() {
                media[f * cols + c] += v;
            }
        }
    }
    let n = atencion.len().max(1) as f32;
    for v in &mut media {
        *v /= n;
    }
    media
}

/// Filtro de mediana con relleno reflejado.
fn mediana(x: &[f32], ancho: usize) -> Vec<f32> {
    let r = ancho / 2;
    let n = x.len();
    if n <= r {
        return x.to_vec();
    }
    let at = |i: isize| -> f32 {
        let j = if i < 0 {
            (-i) as usize
        } else if i as usize >= n {
            2 * (n - 1) - i as usize
        } else {
            i as usize
        };
        x[j.min(n - 1)]
    };
    let mut v = vec![0f32; ancho];
    (0..n)
        .map(|i| {
            for (k, s) in v.iter_mut().enumerate() {
                *s = at(i as isize + k as isize - r as isize);
            }
            v.sort_by(f32::total_cmp);
            v[r]
        })
        .collect()
}

/// DTW sobre `-x` (`filas × cols`): el camino de mínimo coste desde la esquina
/// superior izquierda a la inferior derecha. Devuelve los índices de fila y
/// columna del camino, en orden.
pub(crate) fn dtw(x: &[f32], filas: usize, cols: usize) -> (Vec<usize>, Vec<usize>) {
    let (n, m) = (filas, cols);
    let mut coste = vec![f32::INFINITY; (n + 1) * (m + 1)];
    let mut traza = vec![0u8; (n + 1) * (m + 1)];
    coste[0] = 0.0;
    let ix = |i: usize, j: usize| i * (m + 1) + j;
    for j in 1..=m {
        for i in 1..=n {
            let c0 = coste[ix(i - 1, j - 1)];
            let c1 = coste[ix(i - 1, j)];
            let c2 = coste[ix(i, j - 1)];
            let (c, t) = if c0 < c1 && c0 < c2 {
                (c0, 0)
            } else if c1 < c0 && c1 < c2 {
                (c1, 1)
            } else {
                (c2, 2)
            };
            coste[ix(i, j)] = -x[(i - 1) * m + (j - 1)] + c;
            traza[ix(i, j)] = t;
        }
    }
    for j in 0..=m {
        traza[ix(0, j)] = 2;
    }
    for i in 0..=n {
        traza[ix(i, 0)] = 1;
    }
    let (mut i, mut j) = (n, m);
    let mut camino = Vec::with_capacity(n + m);
    while i > 0 || j > 0 {
        camino.push((i.saturating_sub(1), j.saturating_sub(1)));
        match traza[ix(i, j)] {
            0 => {
                i -= 1;
                j -= 1;
            }
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    camino.reverse();
    camino.into_iter().unzip()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_dtw_sigue_la_diagonal_de_mas_atencion() {
        // 3 tokens × 6 posiciones: el token k atiende a las posiciones 2k y 2k+1.
        let mut x = vec![-1f32; 18];
        for k in 0..3 {
            x[k * 6 + 2 * k] = 1.0;
            x[k * 6 + 2 * k + 1] = 1.0;
        }
        let (f, c) = dtw(&x, 3, 6);
        let mut primera = [usize::MAX; 3];
        for (fi, ci) in f.iter().zip(&c) {
            if primera[*fi] == usize::MAX {
                primera[*fi] = *ci;
            }
        }
        assert_eq!(primera, [0, 2, 4]);
        assert!(f.windows(2).all(|w| w[0] <= w[1]), "monótono en tokens");
        assert!(c.windows(2).all(|w| w[0] <= w[1]), "monótono en tiempo");
    }

    #[test]
    fn la_mediana_quita_picos_aislados() {
        let x = [0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0];
        assert!(mediana(&x, 7).iter().all(|v| *v == 0.0));
    }

    #[test]
    fn un_bucle_de_alucinacion_se_detecta() {
        let mut t: Vec<u32> = (0..8).collect();
        t.extend(0..8);
        assert!(!repite(&t));
        t.extend(0..8);
        assert!(repite(&t));
    }

    /// Con un modelo real (`NS_MODELO_WHISPER`, carpeta del agregado) y ONNX
    /// Runtime en `binarios/`: transcribe voz sintética (`NS_VOZ_PRUEBA`, un WAV
    /// de `espeak-ng -v en-us -s 140` con la frase de `FRASE`) y alinea su texto.
    /// Sin ellos se salta.
    #[test]
    fn transcribe_y_alinea_voz_real() {
        const FRASE: &str = "Hello, this is a test of lyric synchronization for the music player. Every word should find its place.";
        let (Ok(carpeta), Ok(voz)) = (
            std::env::var("NS_MODELO_WHISPER"),
            std::env::var("NS_VOZ_PRUEBA"),
        ) else {
            return;
        };
        let lib = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("binarios")
            .join(crate::onnx::nombre_biblioteca());
        crate::onnx::fijar_ruta(&lib);
        let mut m = Modelo::cargar(Path::new(&carpeta), 2).unwrap();
        let audio = crate::audio::remuestreo::mono(Path::new(&voz), mel::TASA, 0.0, 60.0).unwrap();
        let t = m.transcribir(&audio, None, &mut |_| true).unwrap();
        eprintln!("{:?} {:?}", t.idioma, t.palabras);
        assert_eq!(t.idioma.as_deref(), Some("en"));
        assert!(t.palabras.len() >= 12, "{:?}", t.palabras);
        assert!(t.palabras.windows(2).all(|w| w[0].inicio <= w[1].inicio));
        let a = m.alinear(&audio, 0.0, FRASE, Some("en")).unwrap().unwrap();
        eprintln!("{a:?}");
        assert_eq!(a.len(), FRASE.split_whitespace().count());
        assert!(a.windows(2).all(|w| w[0].inicio <= w[1].inicio));
        let dur = audio.len() as f64 / f64::from(mel::TASA);
        assert!(a.last().unwrap().fin <= dur + 0.1);
        assert!(a[0].inicio < 1.0);
    }
}
