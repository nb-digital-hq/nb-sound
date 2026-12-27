//! El tokenizador Unigram (SentencePiece) de los modelos de traducción, leído del
//! `tokenizer.json` que acompaña a cada modelo.
//!
//! Marian (Opus-MT) y T5 (MADLAD-400) usan el mismo algoritmo: cada palabra lleva
//! delante el carácter `▁` y se parte en las piezas del vocabulario que, sumadas
//! sus puntuaciones, dan la segmentación más probable (Viterbi). Se implementa
//! aquí en lugar de traer el crate `tokenizers`, que arrastra `onig` (C) y
//! decenas de dependencias para una sola función que cabe en este archivo.

use std::collections::HashMap;

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::error::{NsError, NsResult};

const META: char = '\u{2581}';
/// Lo que penaliza un carácter que ninguna pieza cubre, por debajo de la peor
/// pieza: el valor de SentencePiece.
const PENALIZACION_DESCONOCIDA: f64 = 10.0;

#[derive(Deserialize)]
struct Archivo {
    model: ModeloJson,
}

#[derive(Deserialize)]
struct ModeloJson {
    #[serde(rename = "type")]
    tipo: String,
    vocab: Vec<(String, f64)>,
    unk_id: Option<u32>,
    #[serde(default)]
    byte_fallback: bool,
}

pub struct Unigram {
    piezas: Vec<String>,
    indice: HashMap<String, (u32, f64)>,
    largo_maximo: usize,
    desconocida: u32,
    puntuacion_desconocida: f64,
    bytes: bool,
}

impl Unigram {
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si no es un `tokenizer.json` Unigram.
    pub fn desde_json(texto: &str) -> NsResult<Self> {
        let a: Archivo = serde_json::from_str(texto).map_err(|_| NsError::ComponentUnavailable)?;
        if a.model.tipo != "Unigram" || a.model.vocab.is_empty() {
            return Err(NsError::ComponentUnavailable);
        }
        let mut indice = HashMap::with_capacity(a.model.vocab.len());
        let mut largo_maximo = 1;
        let mut peor = 0.0f64;
        let mut piezas = Vec::with_capacity(a.model.vocab.len());
        for (i, (pieza, puntuacion)) in a.model.vocab.into_iter().enumerate() {
            let id = u32::try_from(i).map_err(|_| NsError::ComponentUnavailable)?;
            largo_maximo = largo_maximo.max(pieza.chars().count());
            peor = peor.min(puntuacion);
            indice.entry(pieza.clone()).or_insert((id, puntuacion));
            piezas.push(pieza);
        }
        Ok(Self {
            piezas,
            indice,
            largo_maximo,
            desconocida: a.model.unk_id.unwrap_or(0),
            puntuacion_desconocida: peor - PENALIZACION_DESCONOCIDA,
            bytes: a.model.byte_fallback,
        })
    }

    /// El id de una pieza exacta (`</s>`, `>>pt<<`, `<2es>`…).
    #[must_use]
    pub fn id(&self, pieza: &str) -> Option<u32> {
        self.indice.get(pieza).map(|x| x.0)
    }

    #[must_use]
    pub fn vocabulario(&self) -> usize {
        self.piezas.len()
    }

    /// Los ids de un texto, sin especiales: NFKC, espacios colapsados y `▁`
    /// delante de cada palabra.
    #[must_use]
    pub fn codificar(&self, texto: &str) -> Vec<u32> {
        let normal: String = texto.nfkc().collect();
        let mut ids = Vec::new();
        for palabra in normal.split_whitespace() {
            let con_meta: Vec<char> = std::iter::once(META).chain(palabra.chars()).collect();
            self.viterbi(&con_meta, &mut ids);
        }
        ids
    }

    fn viterbi(&self, c: &[char], salida: &mut Vec<u32>) {
        let n = c.len();
        // mejor[i]: (puntuación, inicio de la última pieza, id) hasta la posición i.
        let mut mejor: Vec<(f64, usize, u32)> = vec![(f64::NEG_INFINITY, 0, 0); n + 1];
        mejor[0].0 = 0.0;
        let mut trozo = String::new();
        for i in 0..n {
            let base = mejor[i].0;
            if base == f64::NEG_INFINITY {
                continue;
            }
            let mut cubierto = false;
            trozo.clear();
            for j in i..n.min(i + self.largo_maximo) {
                trozo.push(c[j]);
                if let Some(&(id, p)) = self.indice.get(trozo.as_str()) {
                    cubierto |= j == i;
                    let s = base + p;
                    if s > mejor[j + 1].0 {
                        mejor[j + 1] = (s, i, id);
                    }
                }
            }
            if !cubierto {
                let s = base + self.puntuacion_desconocida;
                if s > mejor[i + 1].0 {
                    mejor[i + 1] = (s, i, u32::MAX);
                }
            }
        }
        let mut piezas = Vec::new();
        let mut fin = n;
        while fin > 0 {
            let (_, inicio, id) = mejor[fin];
            piezas.push((inicio, fin, id));
            fin = inicio;
        }
        for (inicio, fin, id) in piezas.into_iter().rev() {
            if id != u32::MAX {
                salida.push(id);
                continue;
            }
            // Un carácter sin pieza: sus bytes si el modelo los tiene, si no la
            // desconocida (una sola por tramo, como SentencePiece).
            let texto: String = c[inicio..fin].iter().collect();
            let por_bytes: Option<Vec<u32>> = self.bytes.then(|| {
                texto
                    .bytes()
                    .filter_map(|b| self.id(&format!("<0x{b:02X}>")))
                    .collect()
            });
            match por_bytes {
                Some(b) if b.len() == texto.len() => salida.extend(b),
                _ => {
                    if salida.last() != Some(&self.desconocida) {
                        salida.push(self.desconocida);
                    }
                }
            }
        }
    }

    /// El texto de unos ids, sin los especiales que se indiquen.
    #[must_use]
    pub fn decodificar(&self, ids: &[u32], omitir: &[u32]) -> String {
        let mut bytes = Vec::new();
        for &id in ids {
            if omitir.contains(&id) {
                continue;
            }
            let Some(p) = self.piezas.get(id as usize) else {
                continue;
            };
            if p.starts_with(">>") && p.ends_with("<<") {
                continue;
            }
            if let Some(b) = p
                .strip_prefix("<0x")
                .and_then(|x| x.strip_suffix('>'))
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                bytes.push(b);
                continue;
            }
            bytes.extend_from_slice(p.replace(META, " ").as_bytes());
        }
        limpiar(&String::from_utf8_lossy(&bytes))
    }
}

/// Lo que `clean_up_tokenization_spaces` hace en la referencia: sin espacio
/// delante de la puntuación ni de las contracciones inglesas.
fn limpiar(s: &str) -> String {
    let mut t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for (de, a) in [
        (" .", "."),
        (" ?", "?"),
        (" !", "!"),
        (" ,", ","),
        (" ' ", "'"),
        (" n't", "n't"),
        (" 'm", "'m"),
        (" 's", "'s"),
        (" 've", "'ve"),
        (" 're", "'re"),
    ] {
        t = t.replace(de, a);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok() -> Unigram {
        let json = r#"{"model":{"type":"Unigram","unk_id":1,"vocab":[
            ["</s>",0.0],["<unk>",0.0],["\u2581",-2.0],["\u2581hola",-3.0],["\u2581ho",-4.0],
            ["la",-4.0],["\u2581mundo",-3.5],[",",-2.5],[">>pt<<",-100.0],["\u2581a",-5.0]]}}"#;
        Unigram::desde_json(json).unwrap()
    }

    #[test]
    fn viterbi_elige_la_segmentacion_mas_probable() {
        let t = tok();
        // "▁hola" (-3) gana a "▁ho"+"la" (-8).
        assert_eq!(t.codificar("hola  mundo"), vec![3, 6]);
    }

    #[test]
    fn un_caracter_sin_pieza_es_una_sola_desconocida() {
        let t = tok();
        assert_eq!(t.codificar("hola ☃☃"), vec![3, 2, 1]);
    }

    #[test]
    fn decodificar_quita_especiales_y_espacios_ante_la_puntuacion() {
        let t = tok();
        assert_eq!(t.decodificar(&[8, 3, 7, 6, 0], &[0]), "hola, mundo");
        assert_eq!(t.id(">>pt<<"), Some(8));
    }
}
