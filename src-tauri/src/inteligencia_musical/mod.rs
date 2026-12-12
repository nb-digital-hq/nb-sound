//! La inteligencia musical que comparten el DJ Privado y DJ Mashups.
//!
//! Los dos DJ hacen cosas distintas (uno interpreta una sesión en tiempo real,
//! el otro compone fuera de línea), pero necesitan entender la música de la
//! misma manera: si el análisis del DJ dijera un tempo y el del compositor otro,
//! la misma canción sonaría bien en un sitio y mal en el otro. Aquí vive lo
//! común, sin dependencias de ninguno de los dos:
//!
//! * [`tempo`]: el tempo como hipótesis con su incertidumbre y su abstención.
//! * [`estructura`]: pulsos, compases, secciones jerárquicas, energía, croma,
//!   groove y voz por compás, con la confianza de cada nivel. Se calcula una vez
//!   por archivo y versión y la usan la biblioteca, el DJ y los mashups.
//! * [`puntos`]: dónde se puede entrar, salir o resolver en una pista, y dónde
//!   no conviene cortar.
//! * [`priors`]: lo que la investigación observó en práctica real de DJ
//!   (gramáticas de secciones, solapes por subgénero, proximidad de los cues a
//!   las fronteras), como distribuciones de referencia con su procedencia.
//! * [`utilidad`]: la suma explicada de términos con la que se comparan
//!   alternativas.
//!
//! Los dos planificadores siguen separados: [`crate::dj`] para las sesiones y
//! [`crate::mashup`] para la composición. El compositor nunca corre en el hilo
//! de la reproducción.

pub mod estructura;
pub mod pendientes;
pub mod priors;
pub mod puntos;
pub mod tempo;
pub mod utilidad;
