//! NB Studio (ADR-025): mejorar el sonido en directo, crear versiones de una
//! canción y editarla por pistas. Solo toca el audio de NB Sound.
//!
//! * [`cadena`]: los ajustes y el procesador, el mismo en directo y al guardar.
//! * [`control`]: el sonido puesto, los guardados y los medidores.
//! * [`espacio`] y [`sala`]: el sonido alrededor de la cabeza y los ambientes.
//! * [`receta`] y [`render`]: qué cambia en una versión y cómo se crea.
//! * [`versiones`]: la cola y su sitio en la biblioteca.
//! * [`mesa`]: la canción abierta en el editor, que se oye mientras se cambia.
//! * [`exportar`]: el archivo que se guarda fuera de la biblioteca.
//! * [`reglas`] y [`salida`]: el sonido que se pone solo por género y por salida.
//! * [`vivo`]: la cadena sobre lo que suena.
//! * [`filtros`]: las piezas pequeñas.

pub mod cadena;
pub mod control;
pub mod espacio;
pub mod exportar;
pub mod filtros;
pub mod mesa;
pub mod receta;
pub mod reglas;
pub mod render;
pub mod sala;
pub mod salida;
#[cfg(target_os = "linux")]
mod salida_linux;
pub mod versiones;
pub mod vivo;
