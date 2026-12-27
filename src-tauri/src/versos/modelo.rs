//! Vectores multilingües: la misma idea en español, inglés o portugués queda cerca.
//!
//! El modelo es un codificador de frases con vocabulario XLM-R en ONNX int8. El
//! vector es la media de los tokens, normalizada, así que el producto escalar de
//! dos vectores es su coseno.

use std::path::Path;

use crate::error::{NsError, NsResult};
use crate::traduccion::tokenizador::Unigram;

pub const DIMENSION: usize = 384;
/// Una estrofa cabe de sobra; más allá solo hay letras mal partidas.
const MAX_TOKENS: usize = 128;
/// Textos por pasada. Más grande no acelera en CPU y ocupa memoria.
pub const LOTE: usize = 16;

pub struct Modelo {
    sesion: ort::session::Session,
    tokenizador: Unigram,
    inicio: i64,
    fin: i64,
    relleno: i64,
    con_tipos: bool,
}

impl Modelo {
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si falta el modelo, su tokenizador u ONNX
    /// Runtime.
    pub fn abrir(dir: &Path, hilos: usize) -> NsResult<Self> {
        let json = std::fs::read_to_string(dir.join("tokenizer.json"))
            .map_err(|_| NsError::ComponentUnavailable)?;
        let tokenizador = Unigram::desde_json(&json)?;
        let id = |p: &str| {
            tokenizador
                .id(p)
                .map(i64::from)
                .ok_or(NsError::ComponentUnavailable)
        };
        let (inicio, fin, relleno) = (id("<s>")?, id("</s>")?, id("<pad>")?);
        let sesion = ort::session::Session::builder(crate::onnx::entorno()?)
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_threads(hilos.max(1))
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_op_spinning(false)
            .map_err(|_| NsError::ComponentUnavailable)?
            .commit_from_file(dir.join("model.onnx"))
            .map_err(|_| NsError::ComponentUnavailable)?;
        let con_tipos = sesion.inputs().iter().any(|i| i.name() == "token_type_ids");
        Ok(Self {
            sesion,
            tokenizador,
            inicio,
            fin,
            relleno,
            con_tipos,
        })
    }

    /// Los vectores de unos textos, en su orden y de norma uno.
    ///
    /// # Errors
    ///
    /// [`NsError::Internal`] si la inferencia falla.
    pub fn vectores(&mut self, textos: &[&str]) -> NsResult<Vec<Vec<f32>>> {
        let mut salida = Vec::with_capacity(textos.len());
        for lote in textos.chunks(LOTE) {
            self.lote(lote, &mut salida)?;
        }
        Ok(salida)
    }

    fn lote(&mut self, textos: &[&str], salida: &mut Vec<Vec<f32>>) -> NsResult<()> {
        let filas: Vec<Vec<i64>> = textos
            .iter()
            .map(|t| {
                let mut f = vec![self.inicio];
                f.extend(
                    self.tokenizador
                        .codificar(t)
                        .into_iter()
                        .take(MAX_TOKENS - 2)
                        .map(i64::from),
                );
                f.push(self.fin);
                f
            })
            .collect();
        let ancho = filas.iter().map(Vec::len).max().unwrap_or(0);
        let n = filas.len();
        let mut ids = vec![self.relleno; n * ancho];
        let mut mascara = vec![0i64; n * ancho];
        for (i, f) in filas.iter().enumerate() {
            ids[i * ancho..i * ancho + f.len()].copy_from_slice(f);
            mascara[i * ancho..i * ancho + f.len()].fill(1);
        }
        let tensor = |v: Vec<i64>| {
            ort::value::Tensor::from_array(([n, ancho], v)).map_err(|_| NsError::Internal)
        };
        let mut entradas: Vec<(
            std::borrow::Cow<'_, str>,
            ort::session::SessionInputValue<'_>,
        )> = vec![
            ("input_ids".into(), tensor(ids)?.into()),
            ("attention_mask".into(), tensor(mascara)?.into()),
        ];
        if self.con_tipos {
            entradas.push(("token_type_ids".into(), tensor(vec![0; n * ancho])?.into()));
        }
        let salidas = self.sesion.run(entradas).map_err(|_| NsError::Internal)?;
        let (_, datos) = salidas[0]
            .try_extract_tensor::<f32>()
            .map_err(|_| NsError::Internal)?;
        if datos.len() != n * ancho * DIMENSION {
            return Err(NsError::Internal);
        }
        for (i, f) in filas.iter().enumerate() {
            let mut v = vec![0f32; DIMENSION];
            for t in 0..f.len() {
                let d = &datos[(i * ancho + t) * DIMENSION..][..DIMENSION];
                for (a, b) in v.iter_mut().zip(d) {
                    *a += b;
                }
            }
            normalizar(&mut v);
            salida.push(v);
        }
        Ok(())
    }
}

/// Deja un vector con norma uno; el nulo se queda como está.
pub fn normalizar(v: &mut [f32]) {
    let norma = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norma > 0.0 {
        for x in v {
            *x /= norma;
        }
    }
}

#[must_use]
pub fn producto(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mide un modelo con letras reales: `NS_ONNX`, `NS_VERSOS_MODELO` (carpeta),
    /// `NS_VERSOS_LETRAS` (un JSON con `[[id, [versos…]], …]`) y
    /// `NS_VERSOS_CONSULTAS` (una por línea). Solo imprime identificadores y notas.
    #[test]
    #[ignore = "necesita un modelo y letras fuera del repositorio"]
    fn banco_de_modelos() {
        let var = |n: &str| std::env::var(n).expect(n);
        crate::onnx::fijar_ruta(Path::new(&var("NS_ONNX")));
        let mut m = Modelo::abrir(Path::new(&var("NS_VERSOS_MODELO")), 4).unwrap();
        let datos: Vec<(i64, Vec<String>)> =
            serde_json::from_slice(&std::fs::read(var("NS_VERSOS_LETRAS")).unwrap()).unwrap();
        let mut dueno = Vec::new();
        let mut textos = Vec::new();
        for (id, l) in &datos {
            let l: Vec<crate::versos::indice::Verso> = l
                .iter()
                .map(|t| crate::versos::indice::Verso {
                    texto: t.clone(),
                    inicio_ms: None,
                    traduccion: None,
                })
                .collect();
            for (i, t) in crate::versos::indice::estrofas(&l) {
                textos.push(t);
                dueno.push((*id, i));
            }
        }
        let refs: Vec<&str> = textos.iter().map(String::as_str).collect();
        let t0 = std::time::Instant::now();
        let v = m.vectores(&refs).unwrap();
        println!(
            "{} estrofas en {:.1} s",
            v.len(),
            t0.elapsed().as_secs_f32()
        );
        // La nota media y la desviación de cada tema: los valores de `CORRIENTE`.
        let temario = crate::versos::temas::Temario::nuevo(&mut m).unwrap();
        let mut notas: Vec<[f32; 14]> = Vec::new();
        let mut i = 0;
        while i < v.len() {
            let fin = i + dueno[i..].iter().take_while(|d| d.0 == dueno[i].0).count();
            let c: Vec<i8> = v[i..fin]
                .iter()
                .flat_map(|x| crate::versos::indice::comprimir(x))
                .map(|x| x as i8)
                .collect();
            notas.push(temario.notas(&c));
            println!("NOTAS {} {:?}", dueno[i].0, notas[notas.len() - 1]);
            i = fin;
        }
        for q in std::fs::read_to_string(var("NS_VERSOS_CONSULTAS"))
            .unwrap()
            .lines()
        {
            let qv = m.vectores(&[q]).unwrap().remove(0);
            let mut r: Vec<(f32, usize)> = v
                .iter()
                .enumerate()
                .map(|(i, x)| (producto(&qv, x), i))
                .collect();
            r.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("\n## {q}  (mediana {:.3})", r[r.len() / 2].0);
            let mut vistas = std::collections::HashSet::new();
            for (s, i) in r {
                if vistas.insert(dueno[i].0) {
                    println!("  {s:.3} #{}", dueno[i].0);
                }
                if vistas.len() == 10 {
                    break;
                }
            }
        }
    }
}
