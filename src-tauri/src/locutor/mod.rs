//! El locutor de la radio (ADR-022): voces locales descargables, guiones
//! deterministas a partir de la biblioteca y clips cacheados en disco.

#[cfg(test)]
mod escucha;
pub mod extranjero;
pub mod fonemas;
pub mod guiones;
pub mod numeros;
pub mod presentador;
pub mod servicio;
pub mod texto;
pub mod voces;
