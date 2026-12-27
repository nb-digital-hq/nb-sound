//! Quién manda en la reproducción: el escritorio, NB Sound Mobile Connect o NB Hub.
//!
//! Hay dos caminos remotos y los dos acaban en el mismo buzón del reproductor:
//!
//! - **NB Sound Mobile Connect** (`WS /api/v1/control`, ADR-005): el emparejamiento propio
//!   de NB Sound, con cola, letras y biblioteca.
//! - **NB Hub** (contrato `continuidad.md`): NB Hub Mobile manda `media_control` por el ámbito
//!   `nb.hub/continuity.media`; NB Hub lo traduce a una orden del buzón del tablero
//!   (`alternar`, `siguiente`, `anterior`, `buscar {ms}`) que NB Sound valida y ejecuta.
//!
//! Para que no choquen:
//!
//! 1. **Un mismo gesto no se aplica dos veces.** Con las dos apps instaladas en el mismo
//!    teléfono, una pulsación en la notificación multimedia puede llegar por los dos
//!    caminos. Un gesto que conmuta (`alternar`, `siguiente`, `anterior`) que llega por un
//!    camino distinto dentro de [`VENTANA_ECO`] después del mismo gesto se descarta: es el
//!    eco de la misma pulsación. `buscar` no conmuta: gana el último.
//! 2. **Se publica quién manda.** `datos.mando` del tablero dice qué camino dio la última
//!    orden en los últimos [`VIGENCIA`]; NB Hub Mobile puede mostrar «Controlado desde
//!    NB Sound Mobile» en lugar de competir.
//! 3. **El escritorio siempre puede.** Lo que se toca en la ventana, la bandeja o las teclas
//!    multimedia nunca se descarta.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::reproductor::Orden;

/// Eco de una misma pulsación por los dos caminos.
pub const VENTANA_ECO: Duration = Duration::from_millis(900);

/// Cuánto dura la indicación de quién manda.
pub const VIGENCIA: Duration = Duration::from_secs(30);

/// Por dónde llegó una orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    Escritorio,
    SoundMobile,
    Hub,
}

impl Origen {
    /// Cómo se publica en `datos.mando`.
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Escritorio => "escritorio",
            Self::SoundMobile => "nb-sound-mobile",
            Self::Hub => "nb-hub",
        }
    }
}

/// Un gesto de mando a distancia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesto {
    Alternar,
    Siguiente,
    Anterior,
    Buscar,
}

impl Gesto {
    fn conmuta(self) -> bool {
        !matches!(self, Self::Buscar)
    }

    /// El gesto de una orden del reproductor, si lo es.
    #[must_use]
    pub fn de(o: &Orden) -> Option<Self> {
        match o {
            Orden::PausarReanudar => Some(Self::Alternar),
            Orden::Siguiente => Some(Self::Siguiente),
            Orden::Anterior => Some(Self::Anterior),
            Orden::Buscar(_) => Some(Self::Buscar),
            _ => None,
        }
    }
}

/// El árbitro. Uno por proceso.
#[derive(Debug, Default)]
pub struct Mando {
    ultimo: Mutex<Option<(Origen, Gesto, Instant)>>,
}

impl Mando {
    /// Decide si una orden se aplica y, si sí, la apunta.
    pub fn admitir(&self, origen: Origen, gesto: Option<Gesto>, ahora: Instant) -> bool {
        let Some(g) = gesto else {
            return true;
        };
        let mut u = self.ultimo.lock().unwrap_or_else(PoisonError::into_inner);
        let eco = origen != Origen::Escritorio
            && g.conmuta()
            && u.is_some_and(|(o, gu, t)| {
                o != origen
                    && o != Origen::Escritorio
                    && gu == g
                    && ahora.saturating_duration_since(t) < VENTANA_ECO
            });
        if eco {
            return false;
        }
        *u = Some((origen, g, ahora));
        true
    }

    /// Quién dio la última orden remota, si fue hace poco.
    #[must_use]
    pub fn quien(&self, ahora: Instant) -> Option<&'static str> {
        self.ultimo
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .filter(|(_, _, t)| ahora.saturating_duration_since(*t) < VIGENCIA)
            .map(|(o, _, _)| o.clave())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_misma_pulsacion_por_los_dos_caminos_se_aplica_una_vez() {
        let m = Mando::default();
        let t = Instant::now();
        assert!(m.admitir(Origen::SoundMobile, Some(Gesto::Alternar), t));
        assert!(!m.admitir(
            Origen::Hub,
            Some(Gesto::Alternar),
            t + Duration::from_millis(300)
        ));
        // Pasada la ventana, es otra pulsación.
        assert!(m.admitir(
            Origen::Hub,
            Some(Gesto::Alternar),
            t + Duration::from_secs(2)
        ));
        assert_eq!(m.quien(t + Duration::from_secs(3)), Some("nb-hub"));
        assert_eq!(m.quien(t + Duration::from_secs(60)), None);
    }

    #[test]
    fn buscar_no_es_eco_y_el_escritorio_nunca_se_descarta() {
        let m = Mando::default();
        let t = Instant::now();
        assert!(m.admitir(Origen::Hub, Some(Gesto::Buscar), t));
        assert!(m.admitir(
            Origen::SoundMobile,
            Some(Gesto::Buscar),
            t + Duration::from_millis(10)
        ));
        assert!(m.admitir(Origen::Hub, Some(Gesto::Siguiente), t));
        assert!(m.admitir(
            Origen::Escritorio,
            Some(Gesto::Siguiente),
            t + Duration::from_millis(10)
        ));
        // Un gesto distinto nunca es eco.
        assert!(m.admitir(
            Origen::SoundMobile,
            Some(Gesto::Anterior),
            t + Duration::from_millis(20)
        ));
        assert!(m.admitir(Origen::Hub, None, t));
    }
}
