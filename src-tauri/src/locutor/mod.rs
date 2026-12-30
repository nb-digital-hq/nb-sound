//! El locutor de la radio (ADR-022): voces locales descargables, guiones
//! deterministas a partir de la biblioteca y clips cacheados en disco.

#[cfg(test)]
mod escucha;
pub mod extranjero;
pub mod fonemas;
pub mod guiones;
mod libro;
pub mod numeros;
pub mod presentador;
mod ritmo;
pub mod servicio;
pub mod texto;
pub mod voces;
