//! Las luces del concierto que llegan a los teléfonos de la fiesta.
//!
//! La escena decide el color y el gesto; el teléfono lleva el compás por su
//! cuenta, y por eso se le dice cuánto lleva el pulso y no a qué hora fue.

use std::time::Instant;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum GestoLuz {
    /// Encendida y quieta, como una linterna en alto.
    Linterna,
    /// Late con la canción.
    Pulso,
    /// Destella: el momento más alto.
    Destello,
    /// A oscuras, esperando.
    Apagada,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LucesConcierto {
    pub gesto: GestoLuz,
    /// Dos colores `#rrggbb` que se alternan entre el público.
    pub color: String,
    pub otro_color: String,
    /// Lo que dura un pulso, en segundos.
    pub pulso_seg: f64,
    /// Segundos que lleva el pulso en curso.
    pub lleva_seg: f64,
}

impl LucesConcierto {
    #[must_use]
    pub fn valida(&self) -> bool {
        [&self.color, &self.otro_color]
            .iter()
            .all(|c| super::banda::color(c))
            && (0.2..=4.0).contains(&self.pulso_seg)
            && (0.0..=self.pulso_seg).contains(&self.lleva_seg)
    }

    /// Las mismas, un rato después de `desde`.
    #[must_use]
    pub fn ahora(&self, desde: Instant) -> Self {
        Self {
            lleva_seg: (self.lleva_seg + desde.elapsed().as_secs_f64()) % self.pulso_seg,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn el_pulso_sigue_corriendo_mientras_nadie_pregunta() {
        let l = LucesConcierto {
            gesto: GestoLuz::Pulso,
            color: "#ff0000".into(),
            otro_color: "#00ff00".into(),
            pulso_seg: 0.5,
            lleva_seg: 0.1,
        };
        assert!(l.valida());
        let a = l.ahora(
            Instant::now()
                .checked_sub(Duration::from_millis(600))
                .unwrap(),
        );
        assert!((a.lleva_seg - 0.2).abs() < 0.05, "{}", a.lleva_seg);
        assert!(!LucesConcierto {
            color: "red".into(),
            ..l
        }
        .valida());
    }
}
