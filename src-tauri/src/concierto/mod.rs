//! Concierto virtual (ADR-027): la biblioteca como un concierto en vivo.
//!
//! * [`cartel`]: qué canciones suenan y en qué orden, de uno o varios artistas.
//! * [`guion`]: qué pasa en cada canción (golpes, energía de cada pista, coros),
//!   que es lo que mueve a la banda, las luces y el público.
//! * [`publico`]: el público que se oye, calculado en directo, y [`palmas`], sus manos.
//! * [`banda`]: el aspecto de los músicos de cada artista.
//! * [`aire`], [`caras`], [`partes`] y [`rostro`]: los rasgos de cada cantante, de una foto
//!   donde se le vea la cara.
//! * [`luces`]: las que llegan a los teléfonos de la fiesta.
//! * [`servicio`]: lo que prepara las canciones mientras el concierto avanza.
//!
//! El concierto en marcha es un modo del reproductor (`reproductor/concierto.rs`),
//! como la radio: la cola de la persona espera y vuelve al salir.

pub mod acuerdo;
pub mod aire;
pub mod banda;
pub mod caracter;
pub mod caras;
pub mod cartel;
pub mod guion;
pub mod luces;
pub mod palmas;
pub mod partes;
pub mod publico;
pub mod rostro;
pub mod servicio;
pub mod suenan;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{NsError, NsResult};
use crate::estudio::cadena::{BandaEq, Cadena, TipoBanda, TipoSala};

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la base del concierto");
        NsError::StorageFailure
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Escenario {
    Club,
    Teatro,
    Estadio,
}

/// Cómo se ve el concierto. Se elige al crearlo y no cambia hasta que termina.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub enum VistaConcierto {
    /// Un mundo dibujado en píxeles.
    #[serde(rename = "2d")]
    Dibujada,
    #[serde(rename = "3d")]
    EnRelieve,
}

impl Escenario {
    /// Cómo suena estar allí: la misma sala que en Studio.
    #[must_use]
    pub fn acustica(self) -> Cadena {
        let (sala, ambiente, graves, agudos_db) = match self {
            Self::Club => (TipoSala::Club, 0.2, 0.3, -1.0),
            Self::Teatro => (TipoSala::Teatro, 0.26, 0.15, -1.5),
            Self::Estadio => (TipoSala::Estadio, 0.36, 0.3, -3.0),
        };
        Cadena {
            sala,
            ambiente,
            graves,
            bandas: vec![BandaEq {
                tipo: TipoBanda::EstanteAlto,
                hz: 5500.0,
                db: agudos_db,
                q: 0.7,
                activa: true,
            }],
            ..Cadena::default()
        }
    }

    /// Cuánta gente cabe, de 0 a 1.
    #[must_use]
    pub fn aforo(self) -> f32 {
        match self {
            Self::Club => 0.3,
            Self::Teatro => 0.6,
            Self::Estadio => 1.0,
        }
    }
}
