//! La letra preparada: líneas y palabras con sus tiempos, y su procedencia.
//!
//! Se guarda en `letras_tiempos.lineas` como JSON compacto (un arreglo de
//! arreglos, sin nombres de campo): una canción de cuatro minutos con 300
//! palabras ocupa unos 9 KB, y es lo que viaja al móvil.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::letras::LineaLetra;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PalabraTemporizada {
    pub texto: String,
    /// `None` si no se pudo situar con fiabilidad: el texto se conserva y no se
    /// inventa un tiempo.
    pub inicio_ms: Option<u32>,
    pub fin_ms: Option<u32>,
    /// De 0 a 1, si el modelo la dio.
    pub confianza: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LineaTemporizada {
    pub inicio_ms: Option<u32>,
    pub fin_ms: Option<u32>,
    /// Cota: las palabras de una línea, como mucho [`MAX_PALABRAS_LINEA`].
    pub palabras: Vec<PalabraTemporizada>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Granularidad {
    Linea,
    Palabra,
}

impl Granularidad {
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Linea => "linea",
            Self::Palabra => "palabra",
        }
    }

    #[must_use]
    pub fn desde_clave(c: &str) -> Option<Self> {
        match c {
            "linea" => Some(Self::Linea),
            "palabra" => Some(Self::Palabra),
            _ => None,
        }
    }
}

/// De dónde salió el texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum OrigenTexto {
    /// Un proveedor de letras o las etiquetas del archivo.
    Proveedor,
    /// Se transcribió del audio en el equipo.
    Transcripcion,
    /// Lo escribió o corrigió la persona.
    Usuario,
}

/// De dónde salieron los tiempos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum OrigenTiempos {
    /// El LRC del proveedor, por línea.
    Proveedor,
    /// Una letra sin tiempos, alineada contra el audio.
    Alineada,
    /// Una letra por línea, refinada palabra a palabra.
    Refinada,
    /// Los de la transcripción.
    Transcrita,
    /// Corregidos a mano.
    Usuario,
}

macro_rules! claves {
    ($t:ty { $($v:ident => $c:literal),+ $(,)? }) => {
        impl $t {
            #[must_use]
            pub fn clave(self) -> &'static str {
                match self { $(Self::$v => $c),+ }
            }
            #[must_use]
            pub fn desde_clave(c: &str) -> Option<Self> {
                match c { $($c => Some(Self::$v),)+ _ => None }
            }
        }
    };
}

claves!(OrigenTexto { Proveedor => "proveedor", Transcripcion => "transcripcion", Usuario => "usuario" });
claves!(OrigenTiempos {
    Proveedor => "proveedor",
    Alineada => "alineada",
    Refinada => "refinada",
    Transcrita => "transcrita",
    Usuario => "usuario",
});

/// Una letra preparada en el equipo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LetraPreparada {
    pub granularidad: Granularidad,
    /// Cota: las líneas de una canción, como mucho [`MAX_LINEAS`].
    pub lineas: Vec<LineaTemporizada>,
    pub texto_origen: OrigenTexto,
    pub tiempos_origen: OrigenTiempos,
    /// El modelo que la preparó (`tiny`, `base`, `small`, `medium`).
    pub modelo: Option<String>,
    pub confianza: Option<f32>,
    pub corregida: bool,
    pub idioma: Option<String>,
}

/// Límites que protegen la base, el puente y el móvil de una letra absurda.
pub const MAX_LINEAS: usize = 2_000;
pub const MAX_PALABRAS_LINEA: usize = 200;
pub const MAX_CARACTERES_PALABRA: usize = 64;

type FilaPalabra = (String, Option<u32>, Option<u32>, Option<f32>);
type FilaLinea = (Option<u32>, Option<u32>, Vec<FilaPalabra>);

/// El JSON compacto que se guarda.
///
/// # Errors
///
/// Nunca en la práctica: serializar tipos simples no falla.
pub fn a_json(lineas: &[LineaTemporizada]) -> serde_json::Result<String> {
    let filas: Vec<FilaLinea> = lineas
        .iter()
        .map(|l| {
            (
                l.inicio_ms,
                l.fin_ms,
                l.palabras
                    .iter()
                    .map(|p| {
                        (
                            p.texto.clone(),
                            p.inicio_ms,
                            p.fin_ms,
                            p.confianza.map(|c| (c * 1000.0).round() / 1000.0),
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    serde_json::to_string(&filas)
}

/// # Errors
///
/// Si el JSON no tiene la forma compacta.
pub fn desde_json(texto: &str) -> serde_json::Result<Vec<LineaTemporizada>> {
    let filas: Vec<FilaLinea> = serde_json::from_str(texto)?;
    Ok(filas
        .into_iter()
        .map(|(inicio_ms, fin_ms, ps)| LineaTemporizada {
            inicio_ms,
            fin_ms,
            palabras: ps
                .into_iter()
                .map(|(texto, inicio_ms, fin_ms, confianza)| PalabraTemporizada {
                    texto,
                    inicio_ms,
                    fin_ms,
                    confianza,
                })
                .collect(),
        })
        .collect())
}

/// Las líneas de un LRC del proveedor, sin tiempos por palabra. El fin de cada
/// línea es el inicio de la siguiente.
#[must_use]
pub fn desde_lrc(lrc: &[LineaLetra], duracion_ms: u32) -> Vec<LineaTemporizada> {
    let mut salida = Vec::with_capacity(lrc.len());
    for (i, l) in lrc.iter().enumerate() {
        if l.texto.is_empty() {
            continue;
        }
        let fin = lrc.get(i + 1).map_or(duracion_ms, |s| s.ms).max(l.ms);
        salida.push(LineaTemporizada {
            inicio_ms: Some(l.ms),
            fin_ms: Some(fin),
            palabras: super::texto::palabras(&l.texto)
                .map(|p| PalabraTemporizada {
                    texto: p.to_owned(),
                    inicio_ms: None,
                    fin_ms: None,
                    confianza: None,
                })
                .collect(),
        });
    }
    salida
}

/// Deja una letra en condiciones de guardarse: dentro de los límites, con los
/// tiempos dentro de la canción, el fin nunca antes del inicio y las palabras
/// en orden (una palabra que retrocede pierde su tiempo en lugar de romper el
/// orden). Devuelve si quedó algún tiempo por palabra.
pub fn sanear(lineas: &mut Vec<LineaTemporizada>, duracion_ms: u32) -> bool {
    lineas.truncate(MAX_LINEAS);
    let mut ultimo = 0u32;
    let mut alguna = false;
    for l in lineas.iter_mut() {
        l.palabras.truncate(MAX_PALABRAS_LINEA);
        for p in &mut l.palabras {
            if p.texto.chars().count() > MAX_CARACTERES_PALABRA {
                p.texto = p.texto.chars().take(MAX_CARACTERES_PALABRA).collect();
            }
            match (p.inicio_ms, p.fin_ms) {
                (Some(i), f) if i >= ultimo && i <= duracion_ms => {
                    let f = f.unwrap_or(i).clamp(i, duracion_ms);
                    p.fin_ms = Some(f);
                    ultimo = i;
                    alguna = true;
                }
                _ => {
                    p.inicio_ms = None;
                    p.fin_ms = None;
                }
            }
            if let Some(c) = p.confianza {
                p.confianza = Some(c.clamp(0.0, 1.0));
            }
        }
        // La línea abarca sus palabras con tiempo, si las tiene.
        let ini = l.palabras.iter().find_map(|p| p.inicio_ms);
        let fin = l.palabras.iter().rev().find_map(|p| p.fin_ms);
        if ini.is_some() {
            l.inicio_ms = ini;
            l.fin_ms = fin;
        }
        if let (Some(i), Some(f)) = (l.inicio_ms, l.fin_ms) {
            l.fin_ms = Some(f.max(i).min(duracion_ms));
        }
    }
    lineas.retain(|l| !l.palabras.is_empty());
    alguna
}

/// El texto plano de una letra preparada, línea a línea.
#[must_use]
pub fn texto_plano(lineas: &[LineaTemporizada]) -> String {
    lineas
        .iter()
        .map(|l| {
            l.palabras
                .iter()
                .map(|p| p.texto.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str, i: Option<u32>, f: Option<u32>) -> PalabraTemporizada {
        PalabraTemporizada {
            texto: t.into(),
            inicio_ms: i,
            fin_ms: f,
            confianza: Some(0.5),
        }
    }

    #[test]
    fn el_json_compacto_va_y_vuelve() {
        let l = vec![LineaTemporizada {
            inicio_ms: Some(1000),
            fin_ms: Some(2000),
            palabras: vec![p("hola", Some(1000), Some(1400)), p("mundo", None, None)],
        }];
        let j = a_json(&l).unwrap();
        assert!(!j.contains("texto"), "sin nombres de campo: {j}");
        assert_eq!(desde_json(&j).unwrap(), l);
    }

    #[test]
    fn sanear_quita_tiempos_que_retroceden_o_se_salen_de_la_cancion() {
        let mut l = vec![LineaTemporizada {
            inicio_ms: None,
            fin_ms: None,
            palabras: vec![
                p("a", Some(5000), Some(4000)),
                p("b", Some(3000), Some(3500)),
                p("c", Some(9000), Some(99_000)),
                p("d", Some(200_000), None),
            ],
        }];
        assert!(sanear(&mut l, 60_000));
        let ps = &l[0].palabras;
        assert_eq!((ps[0].inicio_ms, ps[0].fin_ms), (Some(5000), Some(5000)));
        assert_eq!(ps[1].inicio_ms, None, "retrocede: sin tiempo");
        assert_eq!(ps[2].fin_ms, Some(60_000));
        assert_eq!(ps[3].inicio_ms, None, "fuera de la canción");
        assert_eq!((l[0].inicio_ms, l[0].fin_ms), (Some(5000), Some(60_000)));
    }

    #[test]
    fn un_lrc_se_convierte_en_lineas_sin_tiempos_por_palabra() {
        let lrc = vec![
            LineaLetra {
                ms: 1000,
                texto: "uno dos".into(),
            },
            LineaLetra {
                ms: 3000,
                texto: String::new(),
            },
            LineaLetra {
                ms: 5000,
                texto: "tres".into(),
            },
        ];
        let l = desde_lrc(&lrc, 9000);
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].inicio_ms, l[0].fin_ms), (Some(1000), Some(3000)));
        assert_eq!(l[1].fin_ms, Some(9000));
        assert!(l[0].palabras.iter().all(|p| p.inicio_ms.is_none()));
    }
}
