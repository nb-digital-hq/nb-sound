//! El archivo que se guarda fuera de la biblioteca: la canción editada, con sus
//! etiquetas y su portada.
//!
//! FLAC y WAV no pierden nada; Opus ocupa mucho menos y es el único con pérdida
//! (ADR-025).

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::audio::flac::EscritorFlac;
use crate::audio::opus::TASA_OPUS;
use crate::copia_dispositivo::{incrustar_en_copia, PistaParaCopia};
use crate::error::{NsError, NsResult};
use crate::karaoke::{escribir_wav, remuestrear_a, Estereo, TASA};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Formato {
    Flac,
    Wav,
    Opus,
}

impl Formato {
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Opus => "opus",
        }
    }
}

/// Las etiquetas de la canción exportada.
pub struct Datos {
    pub titulo: String,
    pub artista: String,
    pub anio: Option<i32>,
    pub portada: Option<(Vec<u8>, &'static str)>,
}

/// Escribe el archivo. Aparece entero o no aparece.
///
/// # Errors
///
/// [`NsError::StorageFailure`]; [`NsError::Internal`] si no se puede codificar.
pub fn escribir(destino: &Path, x: &Estereo, formato: Formato, datos: &Datos) -> NsResult<()> {
    let carpeta = destino.parent().ok_or(NsError::InvalidInput)?;
    // Con su extensión, para que las etiquetas sepan qué archivo es.
    let parcial = carpeta.join(format!(
        ".nb-sound-{}.{}",
        std::process::id(),
        formato.extension()
    ));
    let r = (|| {
        match formato {
            Formato::Wav => {
                escribir_wav(&parcial, &x.0, &x.1)?;
            }
            Formato::Flac => {
                let mut e = EscritorFlac::crear(&parcial, TASA)?;
                for (a, b) in x.0.chunks(65_536).zip(x.1.chunks(65_536)) {
                    e.escribir(a, b)?;
                }
                e.terminar()?;
            }
            Formato::Opus => {
                let (a, b) = remuestrear_a(&x.0, &x.1, TASA, TASA_OPUS)?;
                crate::audio::opus::escribir(&parcial, &a, &b)?;
            }
        }
        let p = PistaParaCopia {
            titulo: datos.titulo.clone(),
            artista: datos.artista.clone(),
            anio: datos.anio,
            ..PistaParaCopia::default()
        };
        let portada = datos.portada.as_ref().map(|(b, m)| (b.as_slice(), *m));
        incrustar_en_copia(&parcial, &p, portada);
        std::fs::rename(&parcial, destino).map_err(|_| NsError::StorageFailure)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&parcial);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use lofty::file::TaggedFileExt as _;
    use lofty::tag::Accessor as _;

    #[test]
    fn los_tres_formatos_se_leen_y_llevan_sus_etiquetas() {
        let dir = std::env::temp_dir().join(format!("nb-exportar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let v: Vec<f32> = (0..TASA).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        let x = (v.clone(), v);
        let datos = Datos {
            titulo: "Prueba (Lo-fi)".into(),
            artista: "Alguien".into(),
            anio: Some(2001),
            portada: Some((vec![0xff, 0xd8, 0xff, 0xe0], "image/jpeg")),
        };
        for f in [Formato::Flac, Formato::Wav, Formato::Opus] {
            let r = dir.join(format!("x.{}", f.extension()));
            escribir(&r, &x, f, &datos).unwrap();
            let leido = crate::karaoke::cargar(&r).unwrap();
            assert_eq!(leido.0.len(), TASA as usize, "{f:?}");
            // Opus pierde, pero ni corre la señal de sitio ni cambia su nivel.
            let margen = if f == Formato::Opus { 0.03 } else { 1e-3 };
            for i in (1000..40_000).step_by(997) {
                assert!((leido.0[i] - x.0[i]).abs() < margen, "{f:?} en {i}");
            }
            // Buscar cae en el mismo sitio en todos.
            let mut d = crate::audio::decodificador::Decodificador::abrir(&r, 0.0).unwrap();
            d.buscar_frame(u64::from(d.tasa) / 2).unwrap();
            let mut trozo = Vec::new();
            d.leer(&mut trozo, 1).unwrap();
            assert!(
                (trozo[0].left - x.0[TASA as usize / 2]).abs() < margen,
                "{f:?}"
            );
            let t = lofty::read_from_path(&r).unwrap();
            let t = t.primary_tag().or_else(|| t.first_tag()).unwrap();
            assert_eq!(t.title().as_deref(), Some("Prueba (Lo-fi)"));
            assert_eq!(t.artist().as_deref(), Some("Alguien"));
            assert_eq!(t.picture_count(), 1);
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
