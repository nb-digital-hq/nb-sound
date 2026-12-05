//! La inteligencia lírica (ADR-020): letras que se generan, se sincronizan y se
//! refinan palabra a palabra en el equipo, a partir del audio original.
//!
//! * [`whisper`] corre los modelos (ONNX Runtime, sin Python) y da palabras con
//!   tiempo; [`mel`] y [`tokenizador`] son su entrada y su salida.
//! * [`alineacion`] y [`texto`] alinean una letra conocida con lo que se oye.
//! * [`preparar`] son las tres operaciones (generar, sincronizar, refinar).
//! * [`almacen`] guarda lo preparado sin pisar lo que la persona corrigió.
//! * [`servicio`] es la cola de la consola de Letras.
//! * [`modelos`] dice qué modelo está activo.
//!
//! No depende del karaoke: no usa su agregado, ni sus instrumentales, ni
//! Demucs. La única referencia acústica es el archivo original.

pub mod alineacion;
pub mod almacen;
pub mod mel;
pub mod modelo;
pub mod modelos;
pub mod preparar;
pub mod servicio;
pub mod texto;
pub mod tokenizador;
pub mod whisper;
