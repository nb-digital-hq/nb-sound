//! Integración con los módulos compartidos de NB Hub 1.1 (ADR-023).
//!
//! Sigue el contrato `integracion-suite.md` de NB Hub (`nb_suite::CONTRATO = "1.1"`):
//!
//! - **Siempre:** el buzón del tablero ([`tablero`]) con el esquema `nb.sound` y las órdenes
//!   `alternar`, `siguiente`, `anterior`, `buscar` y `abrir`; Spotlight NB (la acción `buscar`
//!   responde consultas sobre la biblioteca). Solo archivos locales en la carpeta del
//!   tablero: si NB Hub no está instalado, nadie los lee y nada sale del equipo.
//! - **Feature `suite-copias`:** copias automáticas cifradas `.nbbackup` con la Llave
//!   Soberana ([`copias`]).
//! - **Almacén único de modelos** ([`modelos`]): los agregados (karaoke, análisis, Whisper,
//!   voces del locutor) viven en `<ruta compartida>/nb.sound`. La ruta es la del contrato;
//!   se resuelve aquí sin compilar `nb-models`, que arrastra un cliente HTTP propio y
//!   rompería la puerta única de red (`net.rs`).
//! - **Mando y continuidad** ([`mando`]): NB Hub Mobile controla NB Sound a través de NB Hub
//!   (ámbito `nb.hub/continuity.media` → buzón del tablero), sin pisarse con NB Sound Mobile
//!   Connect.
//! - **Funciones entre apps** ([`puentes`]): todas apagadas de fábrica.
//!
//! NB Sound no aloja un nodo propio de NB Mesh: el vínculo de dispositivos es de NB Hub con
//! su QR único para toda la suite. Los ámbitos que pide NB Sound son los de [`ambitos`].

pub mod mando;
pub mod modelos;
pub mod presencia;
pub mod puentes;
pub mod tablero;

#[cfg(feature = "suite-copias")]
pub mod copias;

use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

/// Identificador de NB Sound en la suite.
pub const APP: &str = "nb.sound";

/// Qué módulos de NB Hub lleva esta compilación de NB Sound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ModulosSuite {
    /// Versión del contrato de integración con la que se compiló.
    pub contrato: String,
    /// Tablero y Spotlight (siempre presentes).
    pub tablero: bool,
    /// Copias automáticas cifradas `.nbbackup`.
    pub copias: bool,
    /// Almacén único de modelos de la suite.
    pub modelos: bool,
    /// Nodo propio de NB Mesh. Siempre falso: el vínculo es de NB Hub.
    pub mesh: bool,
    /// Ámbitos de NB Mesh que NB Sound pide con el QR único de NB Hub.
    pub ambitos: Vec<String>,
    /// NB Hub está presente en este equipo (deja su carpeta del tablero).
    pub hub_presente: bool,
}

/// Módulos compilados y presencia de NB Hub.
#[must_use]
pub fn modulos() -> ModulosSuite {
    ModulosSuite {
        contrato: nb_suite::CONTRATO.to_owned(),
        tablero: true,
        copias: cfg!(feature = "suite-copias") && nb_suite::modulos().copias,
        modelos: modelos::ruta_compartida().is_some(),
        mesh: false,
        ambitos: ambitos(),
        hub_presente: puentes::instalada(puentes::AppSuite::Hub),
    }
}

/// Ámbitos de NB Mesh que NB Sound puede pedir (presencia, mando y biblioteca).
#[must_use]
pub fn ambitos() -> Vec<String> {
    nb_suite::ambitos_de(APP)
        .into_iter()
        .map(|s| format!("{}/{}", s.app, s.capability))
        .collect()
}

/// Ajustes de la integración, en `datos/suite.json` (fuera de la base: son de este equipo).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AjustesSuite {
    /// Las copias automáticas se cifran como `.nbbackup` con la Llave Soberana.
    pub cifrar_copias: bool,
    /// Funciones entre apps encendidas (claves de [`puentes::Puente`]).
    pub puentes: Vec<String>,
    /// Listas vivas generadas por las funciones entre apps (clave → id de la lista).
    pub listas: std::collections::BTreeMap<String, i64>,
}

const AJUSTES: &str = "suite.json";

/// Lee los ajustes (los de fábrica, todo apagado, si no hay o no se entienden).
#[must_use]
pub fn leer_ajustes(rutas: &crate::paths::Rutas) -> AjustesSuite {
    std::fs::read(rutas.datos.join(AJUSTES))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Guarda los ajustes de forma atómica.
///
/// # Errors
///
/// [`crate::error::NsError::StorageFailure`] si no se pueden escribir.
pub fn guardar_ajustes(
    rutas: &crate::paths::Rutas,
    a: &AjustesSuite,
) -> crate::error::NsResult<()> {
    escribir_atomico(
        &rutas.datos.join(AJUSTES),
        &serde_json::to_vec(a).map_err(|_| crate::error::NsError::Internal)?,
    )
}

/// Escribe en un temporal y renombra: quien lee nunca ve un archivo a medias.
///
/// # Errors
///
/// [`crate::error::NsError::StorageFailure`] si no se puede escribir.
pub fn escribir_atomico(destino: &std::path::Path, bytes: &[u8]) -> crate::error::NsResult<()> {
    if let Some(dir) = destino.parent() {
        std::fs::create_dir_all(dir).map_err(|_| crate::error::NsError::StorageFailure)?;
    }
    let tmp = destino.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|_| crate::error::NsError::StorageFailure)?;
    std::fs::rename(&tmp, destino).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        crate::error::NsError::StorageFailure
    })
}

/// Segundos UNIX actuales.
#[must_use]
pub fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Carpeta común de la suite (`…/nb-digital`). Con [`crate::paths::TEST_DIR_ENV`] vive
/// dentro del directorio de pruebas: una instancia de pruebas nunca toca el tablero real.
#[must_use]
pub fn carpeta_suite() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(crate::paths::TEST_DIR_ENV).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p).join("nb-digital"));
    }
    nb_suite::tablero::carpeta().and_then(|t| t.parent().map(std::path::Path::to_path_buf))
}

/// Carpeta del buzón del tablero.
#[must_use]
pub fn carpeta_tablero() -> Option<PathBuf> {
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return carpeta_suite().map(|b| b.join("tablero"));
    }
    nb_suite::tablero::carpeta()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pide_presencia_mando_y_biblioteca_y_nada_mas() {
        assert_eq!(
            ambitos(),
            vec![
                "nb.hub/mesh.presence".to_owned(),
                "nb.sound/playback.remote".to_owned(),
                "nb.sound/library.sync".to_owned(),
            ]
        );
        let m = modulos();
        assert_eq!(m.contrato, "1.1");
        assert!(m.tablero && !m.mesh);
        assert_eq!(m.copias, cfg!(feature = "suite-copias"));
    }
}
