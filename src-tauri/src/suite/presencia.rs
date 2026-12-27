//! Señal de instalación de NB Sound en la suite (la misma convención que el ADR-017 de
//! NB Capital): al arrancar se escribe `nb-digital/apps/nb.sound.json` con
//! `{esquema: 1, app, version, ejecutable, actualizado}`. Otra app considera instalado
//! NB Sound solo si el archivo es válido y `ejecutable` sigue existiendo en disco:
//! desinstalar borra el binario y la señal cae sola aunque el archivo quede huérfano.
//! Delega en el módulo oficial `nb_suite::presencia` del paquete compartido.

use std::path::{Path, PathBuf};

use nb_suite::presencia;

use crate::error::{NsError, NsResult};

/// Escribe la señal en `base` (la carpeta común de la suite) con `nb_suite::presencia`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede escribir; [`NsError::InvalidInput`] si el
/// ejecutable no es una ruta absoluta.
pub fn anunciar_en(base: &Path, ejecutable: PathBuf) -> NsResult<()> {
    presencia::anunciar_en(base, super::APP, env!("CARGO_PKG_VERSION"), &ejecutable).map_err(|e| {
        match e.kind() {
            std::io::ErrorKind::InvalidInput => NsError::InvalidInput,
            _ => NsError::StorageFailure,
        }
    })
}

/// Anuncia la instalación en la carpeta real (no en perfiles de prueba aislados).
pub fn anunciar() {
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return;
    }
    if let (Some(base), Ok(exe)) = (super::carpeta_suite(), std::env::current_exe()) {
        if let Err(e) = anunciar_en(&base, exe) {
            tracing::warn!(codigo = e.code(), "no se pudo anunciar la instalación");
        }
    }
}

/// ¿Hay una señal válida de `app` en `base` con su ejecutable aún en disco?
#[must_use]
pub fn senal_valida(base: &Path, app: &str) -> bool {
    presencia::leer_en(base, app).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_senal_se_escribe_y_cae_si_el_ejecutable_desaparece() {
        let base = std::env::temp_dir().join(format!("ns-presencia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let exe = base.join("nb-sound");
        std::fs::write(&exe, b"x").unwrap();
        anunciar_en(&base, exe.clone()).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(base.join("apps/nb.sound.json")).unwrap())
                .unwrap();
        assert_eq!(v["app"], "nb.sound");
        assert_eq!(v["esquema"], 1);
        assert!(senal_valida(&base, "nb.sound"));
        std::fs::remove_file(&exe).unwrap();
        assert!(!senal_valida(&base, "nb.sound"));
        assert!(!senal_valida(&base, "nb.books"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
