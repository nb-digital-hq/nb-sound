//! Modo músico (ADR-026): los acordes, las notas y la partitura de una canción,
//! y la práctica con ella.
//!
//! * [`acordes`]: qué acorde suena en cada pulso, y la tonalidad.
//! * [`notas`]: las notas de cada instrumento, con un modelo opcional.
//! * [`percusion`]: los golpes de la batería.
//! * [`partitura`]: de notas en segundos a figuras en compases.
//! * [`tablatura`]: en qué cuerda y traste se toca cada nota.
//! * [`analisis`]: lo que se oye en una canción y cómo se guarda.
//! * [`hoja`]: lo calculado más lo corregido, listo para enseñarse.
//! * [`servicio`]: la cola que lo prepara en segundo plano.
//! * [`musicxml`] y [`midi`]: los archivos que se exportan, y [`pdf`] para
//!   las páginas ya dibujadas.
//!
//! Todo se calcula en el equipo a partir del audio y se guarda en la caché. Lo
//! que la persona corrige es suyo: vive en la base y manda sobre lo calculado.

pub mod acordes;
pub mod analisis;
pub mod hoja;
pub mod midi;
pub mod musicxml;
pub mod notas;
pub mod partitura;
pub mod pdf;
pub mod percusion;
pub mod servicio;
pub mod tablatura;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Una nota que suena, en segundos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub inicio: f64,
    pub fin: f64,
    /// Número MIDI.
    pub tono: u8,
    /// De 0 a 1: lo claro que se oye.
    pub fuerza: f32,
}

/// Lo que se puede leer y practicar por separado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Parte {
    Voz,
    /// Guitarras, teclados y lo demás que lleva la armonía.
    Armonia,
    Bajo,
    Bateria,
}

impl Parte {
    pub const TODAS: [Self; 4] = [Self::Voz, Self::Armonia, Self::Bajo, Self::Bateria];
}
