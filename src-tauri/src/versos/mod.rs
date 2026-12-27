//! El buscador por lo que dicen las letras.
//!
//! * [`modelo`]: vectores multilingües de un texto (ONNX, agregado opcional).
//! * [`indice`]: los versos y sus vectores, en una base propia de la caché.
//! * [`servicio`]: el hilo que mantiene el índice al día y las búsquedas.
//! * [`temas`]: de qué habla cada canción.
//!
//! El índice es derivado: se rehace solo desde las letras. Por eso vive en la
//! caché y no en la base de la biblioteca (ADR-004), no viaja en la copia de
//! seguridad y borrarlo nunca pierde nada de la persona.

pub mod indice;
pub mod modelo;
pub mod servicio;
pub mod temas;
