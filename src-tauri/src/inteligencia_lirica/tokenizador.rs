//! El tokenizador de Whisper: BPE a nivel de byte, leído del `tokenizer.json`
//! que viaja en el agregado.
//!
//! Hace falta en los dos sentidos: **decodificar** lo que transcribe el modelo y
//! **codificar** una letra que ya existe para alinearla palabra a palabra
//! (forzar al decodificador a "leer" ese texto y mirar dónde atiende). Se
//! implementa aquí en lugar de añadir el crate `tokenizers`: solo hace falta
//! BPE de byte con la pretokenización de GPT-2, unas doscientas líneas frente a
//! una dependencia con su propio árbol (onig, rayon, esaxx) que la política de
//! dependencias tendría que justificar.

use std::collections::HashMap;

use regex::Regex;
use serde::Deserialize;

use crate::error::{NsError, NsResult};

#[derive(Deserialize)]
struct Archivo {
    model: Modelo,
    #[serde(default)]
    added_tokens: Vec<TokenExtra>,
}

#[derive(Deserialize)]
struct Modelo {
    vocab: HashMap<String, u32>,
    merges: Vec<Fusion>,
}

/// Las fusiones vienen como `"a b"` en los archivos antiguos y como `["a", "b"]`
/// en los nuevos.
#[derive(Deserialize)]
#[serde(untagged)]
enum Fusion {
    Texto(String),
    Par(String, String),
}

#[derive(Deserialize)]
struct TokenExtra {
    id: u32,
    content: String,
}

pub struct Tokenizador {
    a_id: HashMap<String, u32>,
    de_id: Vec<String>,
    rangos: HashMap<(String, String), u32>,
    byte_a_car: [char; 256],
    car_a_byte: HashMap<char, u8>,
    patron: Regex,
}

/// La tabla de GPT-2 que asigna a cada byte un carácter imprimible.
fn tabla_bytes() -> [char; 256] {
    let mut tabla = ['\0'; 256];
    let mut extra = 0u32;
    for b in 0..=255u32 {
        let imprimible = (u32::from(b'!')..=u32::from(b'~')).contains(&b)
            || (0xA1..=0xAC).contains(&b)
            || (0xAE..=0xFF).contains(&b);
        tabla[b as usize] = if imprimible {
            char::from_u32(b).unwrap_or('\0')
        } else {
            let c = char::from_u32(256 + extra).unwrap_or('\0');
            extra += 1;
            c
        };
    }
    tabla
}

impl Tokenizador {
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si el archivo no es un tokenizador BPE.
    pub fn desde_json(texto: &str) -> NsResult<Self> {
        let a: Archivo = serde_json::from_str(texto).map_err(|_| NsError::ComponentUnavailable)?;
        let mut a_id = a.model.vocab;
        for t in a.added_tokens {
            a_id.insert(t.content, t.id);
        }
        let maximo = a_id.values().copied().max().unwrap_or(0) as usize;
        let mut de_id = vec![String::new(); maximo + 1];
        for (t, id) in &a_id {
            de_id[*id as usize].clone_from(t);
        }
        let rangos = a
            .model
            .merges
            .into_iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let (x, y) = match f {
                    Fusion::Texto(s) => {
                        let (x, y) = s.split_once(' ')?;
                        (x.to_owned(), y.to_owned())
                    }
                    Fusion::Par(x, y) => (x, y),
                };
                Some(((x, y), i as u32))
            })
            .collect();
        let byte_a_car = tabla_bytes();
        let car_a_byte = byte_a_car
            .iter()
            .enumerate()
            .map(|(b, c)| (*c, b as u8))
            .collect();
        // La pretokenización de GPT-2 sin la anticipación `\s+(?!\S)`, que el
        // crate `regex` no admite: aquí solo se codifican letras con espacios
        // simples entre palabras, y ahí las dos dan lo mismo.
        let patron =
            Regex::new(r"'s|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+")
                .map_err(|_| NsError::Internal)?;
        Ok(Self {
            a_id,
            de_id,
            rangos,
            byte_a_car,
            car_a_byte,
            patron,
        })
    }

    /// El id de un token especial como `<|es|>`.
    #[must_use]
    pub fn especial(&self, texto: &str) -> Option<u32> {
        self.a_id.get(texto).copied()
    }

    #[must_use]
    pub fn texto_de(&self, id: u32) -> Option<&str> {
        self.de_id.get(id as usize).map(String::as_str)
    }

    fn bpe(&self, pieza: &str) -> Vec<String> {
        let mut partes: Vec<String> = pieza.chars().map(String::from).collect();
        loop {
            let mejor = partes
                .windows(2)
                .enumerate()
                .filter_map(|(i, w)| {
                    self.rangos
                        .get(&(w[0].clone(), w[1].clone()))
                        .map(|r| (*r, i))
                })
                .min();
            let Some((_, i)) = mejor else {
                return partes;
            };
            let unida = format!("{}{}", partes[i], partes[i + 1]);
            partes.splice(i..=i + 1, [unida]);
        }
    }

    /// Los tokens de un texto, sin especiales.
    #[must_use]
    pub fn codificar(&self, texto: &str) -> Vec<u32> {
        let mut ids = Vec::new();
        for m in self.patron.find_iter(texto) {
            let pieza: String = m
                .as_str()
                .bytes()
                .map(|b| self.byte_a_car[b as usize])
                .collect();
            for parte in self.bpe(&pieza) {
                if let Some(id) = self.a_id.get(&parte) {
                    ids.push(*id);
                }
            }
        }
        ids
    }

    /// Los bytes de un token. Un token puede ser medio carácter UTF-8: quien
    /// junta tokens junta bytes, no textos.
    #[must_use]
    pub fn bytes_de(&self, id: u32) -> Vec<u8> {
        self.texto_de(id)
            .map(|t| {
                t.chars()
                    .filter_map(|c| self.car_a_byte.get(&c).copied())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[must_use]
    pub fn decodificar(&self, ids: &[u32]) -> String {
        let bytes: Vec<u8> = ids.iter().flat_map(|i| self.bytes_de(*i)).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un tokenizador mínimo con la forma del real: tokens de byte, unas fusiones
    /// y un especial.
    fn minimo() -> Tokenizador {
        let t = tabla_bytes();
        let mut vocab = serde_json::Map::new();
        for (i, c) in t.iter().enumerate() {
            vocab.insert(c.to_string(), (i as u32).into());
        }
        let espacio = t[b' ' as usize];
        let hola = format!("{espacio}h");
        for (i, tok) in [hola.clone(), format!("{hola}o"), "la".into()]
            .iter()
            .enumerate()
        {
            vocab.insert(tok.clone(), (256 + i as u32).into());
        }
        let json = serde_json::json!({
            "model": {
                "vocab": vocab,
                "merges": [format!("{espacio} h"), [hola, "o".to_owned()], "l a"],
            },
            "added_tokens": [{ "id": 500, "content": "<|es|>" }],
        });
        Tokenizador::desde_json(&json.to_string()).unwrap()
    }

    #[test]
    fn codificar_y_decodificar_devuelven_el_texto_tal_cual() {
        let t = minimo();
        for texto in [" hola", " canción ñandú", " 1999, ¿sí?", " 雨"] {
            assert_eq!(t.decodificar(&t.codificar(texto)), texto);
        }
    }

    #[test]
    fn las_fusiones_se_aplican_por_rango() {
        let t = minimo();
        assert_eq!(t.codificar(" hola"), vec![257, 258]);
        assert_eq!(t.especial("<|es|>"), Some(500));
    }

    #[test]
    fn la_tabla_de_bytes_es_biyectiva() {
        let t = tabla_bytes();
        let unicos: std::collections::HashSet<char> = t.iter().copied().collect();
        assert_eq!(unicos.len(), 256);
    }
}
