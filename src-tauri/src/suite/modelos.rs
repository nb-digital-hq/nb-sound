//! Agregados en el almacén único de modelos de la suite (contrato `integracion-suite.md`,
//! «Modelos de IA compartidos»; ADR-023).
//!
//! Todos los modelos de la suite viven en la ruta compartida por usuario que administra
//! NB Hub. Los de NB Sound (karaoke, análisis, texto del DJ, aceleración, Whisper y las voces
//! del locutor) van en su subcarpeta `nb.sound`, con el mismo formato de siempre: un
//! agregado por subcarpeta con su `agregado.json` (ADR-006).
//!
//! **Migración.** El contrato de modelos de NB Hub (`modelos-ia.md`) prohíbe mover o borrar
//! en silencio lo que se descargó por separado, así que:
//!
//! - Si la carpeta propia (`datos/agregados`) no tiene ningún agregado instalado, NB Sound
//!   adopta el almacén único desde el arranque: no hay nada que mover.
//! - Si tiene agregados, siguen funcionando donde están. Ajustes ofrece «Mover al almacén de
//!   la suite»; al aceptarlo se programa la migración y se aplica en el siguiente arranque,
//!   antes de que ningún servicio abra un modelo (igual que restaurar una copia).
//! - Migrar nunca sobrescribe: si el destino ya tiene ese agregado, se conserva el de la
//!   suite y el propio se deja apartado en su sitio. Si mover no es posible (otro disco,
//!   permisos), se copia, se comprueba el tamaño y solo entonces se borra el original; si
//!   algo falla, ese agregado sigue en la carpeta propia y NB Sound la sigue usando.
//!
//! La ruta compartida se resuelve aquí con las mismas reglas que
//! `nb_models::ruta_compartida` (incluido `NB_MODELS_DIR`): compilar `nb-models` traería su
//! cliente HTTP y rompería la puerta única de red de NB Sound.

use std::path::{Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;

use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

/// Marca de la migración pendiente, en la carpeta de datos.
const PENDIENTE: &str = "migrar-agregados.pendiente";

/// La marca de un agregado instalado (ADR-006).
const MARCA: &str = "agregado.json";

/// Carpeta compartida de modelos de la suite para el usuario actual.
#[must_use]
pub fn ruta_compartida() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("NB_MODELS_DIR").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    if let Some(p) = std::env::var_os(crate::paths::TEST_DIR_ENV).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p).join("nb-digital").join("models"));
    }
    plataforma()
}

#[cfg(windows)]
fn plataforma() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|b| PathBuf::from(b).join("NB Digital").join("models"))
}

#[cfg(target_os = "macos")]
fn plataforma() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join("Library")
            .join("Application Support")
            .join("NB Digital")
            .join("models")
    })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn plataforma() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .map(|b| b.join("nb-digital").join("models"))
}

/// La subcarpeta de NB Sound en el almacén único.
#[must_use]
pub fn carpeta_compartida() -> Option<PathBuf> {
    ruta_compartida().map(|r| r.join(super::APP))
}

/// Los agregados instalados en una carpeta (sus subcarpetas con `agregado.json`).
fn instalados_en(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|it| {
            it.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| !n.starts_with('.'))
                        && p.join(MARCA).is_file()
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Lo que ve Ajustes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoModelos {
    /// El sistema expone la ruta compartida.
    pub disponible: bool,
    /// NB Sound usa ya el almacén único.
    pub en_almacen: bool,
    /// Agregados que siguen en la carpeta propia.
    pub propios: u32,
    /// La migración está programada para el siguiente arranque.
    pub pendiente: bool,
    /// Lo que pasó en la última migración, si la hubo en este arranque.
    pub ultima: Option<ResumenMigracion>,
}

/// Resultado de una migración.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ResumenMigracion {
    pub movidos: u32,
    /// Ya estaban en el almacén (instalados por otra app o por NB Hub).
    pub ya_estaban: u32,
    pub fallidos: u32,
}

static ULTIMA: std::sync::Mutex<Option<ResumenMigracion>> = std::sync::Mutex::new(None);

/// Estado para Ajustes.
#[must_use]
pub fn estado(rutas: &Rutas) -> EstadoModelos {
    let compartida = carpeta_compartida();
    EstadoModelos {
        disponible: compartida.is_some(),
        en_almacen: compartida.is_some_and(|c| rutas.agregados() == c),
        propios: u32::try_from(instalados_en(&rutas.agregados_propios()).len()).unwrap_or(u32::MAX),
        pendiente: rutas.datos.join(PENDIENTE).is_file(),
        ultima: ULTIMA
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone(),
    }
}

/// Programa la migración para el siguiente arranque (lo pide la persona en Ajustes).
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si el sistema no expone la ruta compartida;
/// [`NsError::StorageFailure`] si no se puede dejar la marca.
pub fn programar(rutas: &Rutas) -> NsResult<()> {
    if carpeta_compartida().is_none() {
        return Err(NsError::ComponentUnavailable);
    }
    std::fs::write(rutas.datos.join(PENDIENTE), b"1").map_err(|_| NsError::StorageFailure)
}

/// Anula una migración programada.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la marca no se puede quitar.
pub fn cancelar(rutas: &Rutas) -> NsResult<()> {
    match std::fs::remove_file(rutas.datos.join(PENDIENTE)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(NsError::StorageFailure),
    }
}

fn tamano(p: &Path) -> u64 {
    if p.is_dir() {
        std::fs::read_dir(p)
            .map(|it| it.flatten().map(|e| tamano(&e.path())).sum())
            .unwrap_or(0)
    } else {
        std::fs::metadata(p).map_or(0, |m| m.len())
    }
}

fn copiar(origen: &Path, destino: &Path) -> std::io::Result<()> {
    if origen.is_dir() {
        std::fs::create_dir_all(destino)?;
        for e in std::fs::read_dir(origen)? {
            let e = e?;
            copiar(&e.path(), &destino.join(e.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(origen, destino).map(|_| ())
    }
}

/// Mueve un agregado sin sobrescribir. `Some(true)` movido, `Some(false)` ya estaba,
/// `None` falló (el original sigue en su sitio).
fn mover(origen: &Path, destino: &Path) -> Option<bool> {
    if destino.exists() {
        return Some(false);
    }
    if std::fs::rename(origen, destino).is_ok() {
        return Some(true);
    }
    // Otro disco: copia a un temporal junto al destino, comprueba y renombra.
    let nombre = destino.file_name()?.to_string_lossy().into_owned();
    let temporal = destino.with_file_name(format!(".migrando-{nombre}"));
    let _ = std::fs::remove_dir_all(&temporal);
    let ok = copiar(origen, &temporal).is_ok()
        && tamano(&temporal) == tamano(origen)
        && std::fs::rename(&temporal, destino).is_ok();
    if !ok {
        let _ = std::fs::remove_dir_all(&temporal);
        return None;
    }
    let _ = std::fs::remove_dir_all(origen);
    Some(true)
}

/// Mueve los agregados de `propia` a `compartida`.
pub fn migrar(propia: &Path, compartida: &Path) -> ResumenMigracion {
    let mut r = ResumenMigracion::default();
    let pendientes = instalados_en(propia);
    if pendientes.is_empty() {
        return r;
    }
    if std::fs::create_dir_all(compartida).is_err() {
        r.fallidos = u32::try_from(pendientes.len()).unwrap_or(u32::MAX);
        return r;
    }
    for origen in pendientes {
        let Some(nombre) = origen.file_name() else {
            continue;
        };
        match mover(&origen, &compartida.join(nombre)) {
            Some(true) => r.movidos += 1,
            Some(false) => r.ya_estaban += 1,
            None => r.fallidos += 1,
        }
    }
    r
}

/// Decide en el arranque dónde viven los agregados y aplica la migración programada.
/// Se llama antes de clonar las rutas para ningún servicio.
pub fn adoptar(rutas: &mut Rutas) {
    let Some(compartida) = carpeta_compartida() else {
        return;
    };
    let propia = rutas.agregados_propios();
    if rutas.datos.join(PENDIENTE).is_file() {
        let r = migrar(&propia, &compartida);
        tracing::info!(
            movidos = r.movidos,
            ya_estaban = r.ya_estaban,
            fallidos = r.fallidos,
            "agregados llevados al almacén de la suite"
        );
        *ULTIMA
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(r);
        let _ = std::fs::remove_file(rutas.datos.join(PENDIENTE));
    }
    // Con algo instalado aún en la carpeta propia (no se pidió moverlo, o falló), se sigue
    // usando: nunca se descarga dos veces ni se pierde un modelo.
    if instalados_en(&propia).is_empty() && std::fs::create_dir_all(&compartida).is_ok() {
        rutas.usar_agregados_en(compartida);
    }
}

// --- ResolveModel: los bytes que NB Hub ya tiene ------------------------------------

/// El id con el que NB Sound pide un archivo de un agregado al almacén de NB Hub
/// (`ResolveModel`, contrato `modelos-ia.md`): `nb.sound/<agregado>/<archivo>`, o
/// `nb.sound/<agregado>` para un agregado de un solo paquete.
#[must_use]
pub fn id_de_modelo(agregado: &str, archivo: Option<&str>) -> String {
    match archivo {
        Some(a) => format!("{}/{agregado}/{a}", super::APP),
        None => format!("{}/{agregado}", super::APP),
    }
}

/// Acepta una referencia de NB Hub solo si son **los mismos bytes** que fija el
/// catálogo de NB Sound: mismo id, tamaño y SHA-256, y una ruta absoluta. Si no,
/// NB Sound descarga como siempre (y vuelve a verificar lo que copie).
#[must_use]
pub fn aceptar_referencia(
    r: &nb_protocol::infrastructure::ModelReference,
    id: &str,
    bytes: u64,
    sha256: &str,
) -> Option<PathBuf> {
    let ruta = PathBuf::from(&r.path);
    (r.model_id == id
        && r.bytes == bytes
        && r.sha256.eq_ignore_ascii_case(sha256)
        && ruta.is_absolute())
    .then_some(ruta)
}

/// Pregunta a NB Hub por un modelo. `None` si NB Hub no está, no vinculó NB Sound,
/// no concede `ResolveModel` para ese id o no lo tiene: entonces queda el gestor
/// local. No usa la red (es el canal local de apps), así que no pasa por la puerta
/// de privacidad; la descarga de respaldo sí.
#[must_use]
pub fn resolver_de_hub(id: &str, bytes: u64, sha256: &str) -> Option<PathBuf> {
    #[cfg(feature = "suite-copias")]
    {
        // Un perfil de pruebas aislado nunca toma nada del NB Hub real.
        if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
            return None;
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .ok()?;
        let r = rt.block_on(async {
            let mut sesion = nb_suite::acceso::conectar(super::APP).await.ok()?;
            sesion
                .call(nb_protocol::Operation::ResolveModel {
                    model_id: id.to_owned(),
                })
                .await
                .ok()
        })?;
        match r {
            nb_protocol::ResultData::ModelReference(m) => aceptar_referencia(&m, id, bytes, sha256),
            _ => None,
        }
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        let _ = (id, bytes, sha256);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agregado(dir: &Path, nombre: &str, contenido: &str) {
        let d = dir.join(nombre);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(MARCA), contenido).unwrap();
        std::fs::write(d.join("modelo.onnx"), b"0123456789").unwrap();
    }

    #[test]
    fn una_referencia_de_hub_solo_vale_con_los_mismos_bytes() {
        let id = id_de_modelo("whisper-small", Some("modelo.onnx"));
        assert_eq!(id, "nb.sound/whisper-small/modelo.onnx");
        let sha = "ab".repeat(32);
        let ruta = std::env::temp_dir().join("m.onnx");
        let buena = nb_protocol::infrastructure::ModelReference {
            model_id: id.clone(),
            path: ruta.to_string_lossy().into_owned(),
            bytes: 10,
            sha256: sha.to_uppercase(),
            lease_seconds: 60,
        };
        assert_eq!(aceptar_referencia(&buena, &id, 10, &sha), Some(ruta));
        let otro_tamano = nb_protocol::infrastructure::ModelReference {
            bytes: 11,
            ..buena.clone()
        };
        assert_eq!(aceptar_referencia(&otro_tamano, &id, 10, &sha), None);
        let otro_hash = nb_protocol::infrastructure::ModelReference {
            sha256: "cd".repeat(32),
            ..buena.clone()
        };
        assert_eq!(aceptar_referencia(&otro_hash, &id, 10, &sha), None);
        let otro_id = nb_protocol::infrastructure::ModelReference {
            model_id: "nb.books/x".into(),
            ..buena.clone()
        };
        assert_eq!(aceptar_referencia(&otro_id, &id, 10, &sha), None);
        let relativa = nb_protocol::infrastructure::ModelReference {
            path: "m.onnx".into(),
            ..buena
        };
        assert_eq!(aceptar_referencia(&relativa, &id, 10, &sha), None);
    }

    #[test]
    fn migrar_mueve_sin_sobrescribir_y_deja_lo_que_ya_estaba() {
        let base = std::env::temp_dir().join(format!("ns-suite-modelos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (propia, compartida) = (base.join("propia"), base.join("compartida"));
        agregado(&propia, "voz-es-es-1", "propia");
        agregado(&propia, "karaoke", "propia");
        agregado(&compartida, "karaoke", "suite");
        // Una descarga a medias no es un agregado.
        std::fs::create_dir_all(propia.join(".descargas")).unwrap();
        let r = migrar(&propia, &compartida);
        assert_eq!(
            r,
            ResumenMigracion {
                movidos: 1,
                ya_estaban: 1,
                fallidos: 0
            }
        );
        assert!(compartida.join("voz-es-es-1").join("modelo.onnx").is_file());
        assert_eq!(
            std::fs::read_to_string(compartida.join("karaoke").join(MARCA)).unwrap(),
            "suite"
        );
        // El de la suite no se pisó y el propio sigue en su sitio.
        assert!(propia.join("karaoke").join(MARCA).is_file());
        assert!(propia.join(".descargas").is_dir());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sin_nada_que_mover_vacia_no_hace_nada() {
        let base = std::env::temp_dir().join(format!("ns-suite-vacia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(
            migrar(&base.join("no-existe"), &base.join("c")),
            ResumenMigracion::default()
        );
        assert!(!base.join("c").exists());
    }
}
