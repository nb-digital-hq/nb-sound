//! La traducción local de letras: cada verso se traduce en el equipo, desde su
//! propio idioma, al que se elija (de fábrica, el de la interfaz).
//!
//! * [`deteccion`] decide el idioma de cada línea (`lingua`).
//! * [`tokenizador`] y [`motor`] corren los modelos (ONNX Runtime, como Whisper).
//! * [`modelos`] dice qué motor se usa y qué agregados necesita.
//! * [`almacen`] guarda lo traducido, una traducción por idioma.
//! * [`servicio`] es la cola en segundo plano.

pub mod almacen;
pub mod deteccion;
pub mod modelos;
pub mod motor;
pub mod servicio;
pub mod tokenizador;
