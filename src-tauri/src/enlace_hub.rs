//! ADR-017: consentimiento y ciclo de vida del enlace, propiedad de Sound.
use crate::{
    autorizacion_hub::Almacen,
    error::{NsError, NsResult},
    frecuencia_compartida::RecursoFrecuencia,
    paths::Rutas,
};
#[cfg(any(target_os = "linux", windows, test))]
use nb_protocol::capability::Identifier;
use serde::Serialize;
#[cfg(any(target_os = "linux", windows, test))]
use sha2::{Digest, Sha256};
use std::fs::File;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread::JoinHandle,
};
use tokio::sync::{oneshot, watch};
use ts_rs::TS;

#[cfg(any(target_os = "linux", windows))]
mod native;

#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SolicitudHub {
    pub id: String,
    pub cambiar: bool,
    pub observar: bool,
}
#[derive(Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoEnlaceHub {
    pub disponible: bool,
    /// Esta copia la instaló y la actualiza NB Hub (ADR-015).
    pub gestionada: bool,
    /// NB Hub tiene al menos una autorización recordada y vigente (ADR-017).
    pub vinculada: bool,
    pub pendiente: Option<SolicitudHub>,
    pub recordadas: Option<u32>,
    pub revocadas: Option<u32>,
}
enum Resolution {
    #[cfg(any(target_os = "linux", windows))]
    Allow(oneshot::Sender<NsResult<()>>),
    #[cfg(any(target_os = "linux", windows))]
    Reject,
    Revoked,
}
struct Pending {
    info: SolicitudHub,
    answer: oneshot::Sender<Resolution>,
}

pub struct Servicio {
    pending: Mutex<Option<Pending>>,
    store: OnceLock<Arc<Almacen>>,
    available: AtomicBool,
    managed: AtomicBool,
    shutdown: watch::Sender<bool>,
    thread: Mutex<Option<JoinHandle<()>>>,
}
impl Servicio {
    pub fn nuevo() -> Arc<Self> {
        let (shutdown, _) = watch::channel(false);
        Arc::new(Self {
            pending: Mutex::new(None),
            store: OnceLock::new(),
            available: AtomicBool::new(false),
            managed: AtomicBool::new(false),
            shutdown,
            thread: Mutex::new(None),
        })
    }
    pub fn marcar_gestionada(&self, gestionada: bool) {
        self.managed.store(gestionada, Ordering::Release);
    }
    pub fn iniciar(
        self: &Arc<Self>,
        app: tauri::AppHandle,
        rutas: Rutas,
        resource: RecursoFrecuencia,
    ) {
        #[cfg(any(target_os = "linux", windows))]
        {
            let service = Arc::clone(self);
            let thread = std::thread::Builder::new()
                .name("hub-local".into())
                .spawn(move || {
                    if let Err(error) =
                        native::run(Arc::clone(&service), app.clone(), rutas, resource)
                    {
                        tracing::warn!(
                            codigo = error.code(),
                            "el enlace local de Hub no está disponible"
                        );
                    }
                    service.available.store(false, Ordering::Release);
                    service.cancel_pending(Resolution::Reject);
                    notificar(&app);
                });
            if let Ok(thread) = thread {
                if let Ok(mut slot) = self.thread.lock() {
                    *slot = Some(thread);
                }
            }
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        let _ = (app, rutas, resource);
    }
    /// Prepara política antes del puerto heredado; un error de política nunca lo habilita.
    pub fn preparar(&self, rutas: &Rutas, resource: &RecursoFrecuencia) -> NsResult<()> {
        #[cfg(any(target_os = "linux", windows))]
        {
            let key = resource
                .read()
                .map_err(|_| NsError::ComponentUnavailable)?
                .key
                .clone();
            self.store
                .set(Arc::new(Almacen::abrir(
                    &rutas.datos.join("autorizaciones-hub.sqlite3"),
                    key,
                )?))
                .map_err(|_| NsError::Internal)?;
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        let _ = (rutas, resource);
        Ok(())
    }
    pub fn bloqueo_heredado(&self) -> NsResult<Option<watch::Receiver<bool>>> {
        #[cfg(any(target_os = "linux", windows))]
        {
            self.store
                .get()
                .map(|store| Some(store.bloqueo_heredado()))
                .ok_or(NsError::ComponentUnavailable)
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            Ok(None)
        }
    }
    fn cancel_pending(&self, resolution: Resolution) {
        if let Ok(mut slot) = self.pending.lock() {
            if let Some(pending) = slot.take() {
                let _ = pending.answer.send(resolution);
            }
        }
    }
    pub fn estado(&self) -> NsResult<EstadoEnlaceHub> {
        let counts = self.store.get().map(|store| store.resumen()).transpose()?;
        Ok(EstadoEnlaceHub {
            disponible: self.available.load(Ordering::Acquire),
            gestionada: self.managed.load(Ordering::Acquire),
            vinculada: counts.is_some_and(|(recordadas, _)| recordadas > 0),
            pendiente: self
                .pending
                .lock()
                .map_err(|_| NsError::Internal)?
                .as_ref()
                .map(|pending| pending.info.clone()),
            recordadas: counts.map(|(recordadas, _)| recordadas),
            revocadas: counts.map(|(_, revocadas)| revocadas),
        })
    }
    #[cfg(any(target_os = "linux", windows))]
    pub async fn responder(&self, id: &str, accept: bool) -> NsResult<()> {
        let pending = {
            let mut slot = self.pending.lock().map_err(|_| NsError::Internal)?;
            if slot.as_ref().is_none_or(|pending| pending.info.id != id) {
                return Err(NsError::Cancelled);
            }
            slot.take().ok_or(NsError::Cancelled)?
        };
        if !accept {
            return pending
                .answer
                .send(Resolution::Reject)
                .map_err(|_| NsError::Cancelled);
        }
        let (ack, received) = oneshot::channel();
        pending
            .answer
            .send(Resolution::Allow(ack))
            .map_err(|_| NsError::Cancelled)?;
        tokio::time::timeout(std::time::Duration::from_secs(60), received)
            .await
            .map_err(|_| NsError::Cancelled)?
            .map_err(|_| NsError::Cancelled)?
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    pub async fn responder(&self, _id: &str, _accept: bool) -> NsResult<()> {
        Err(NsError::ComponentUnavailable)
    }
    pub fn revocar(&self) -> NsResult<()> {
        self.store
            .get()
            .ok_or(NsError::ComponentUnavailable)?
            .revocar_todas()?;
        self.cancel_pending(Resolution::Revoked);
        Ok(())
    }
    pub fn permitir_solicitudes(&self) -> NsResult<()> {
        self.store
            .get()
            .ok_or(NsError::ComponentUnavailable)?
            .permitir_nuevas_solicitudes()
    }
    pub fn detener(&self) {
        self.shutdown.send_replace(true);
    }
    pub fn unir(&self) {
        self.detener();
        if let Ok(mut slot) = self.thread.lock() {
            if let Some(thread) = slot.take() {
                let _ = thread.join();
            }
        }
    }
}

pub fn notificar(app: &tauri::AppHandle) {
    use tauri::Emitter;
    let _ = app.emit("hub:cambio", ());
}

/// Bloqueo portátil adquirido antes de abrir la biblioteca; no depende del anuncio.
pub struct Instancia {
    _lock: File,
}
pub fn adquirir_instancia(rutas: &Rutas) -> NsResult<Option<Instancia>> {
    let lock = crate::autorizacion_hub::private_file(&rutas.datos.join("instance.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(Instancia { _lock: lock })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(_) => Err(NsError::StorageFailure),
    }
}
pub fn activar_instancia(rutas: &Rutas) {
    #[cfg(any(target_os = "linux", windows))]
    native::activate(rutas);
    #[cfg(not(any(target_os = "linux", windows)))]
    let _ = rutas;
}

/// Identificador estable del perfil portable sobre Linux, macOS y Windows.
#[cfg(any(target_os = "linux", windows, test))]
pub(crate) fn profile(rutas: &Rutas) -> NsResult<Identifier> {
    let path = rutas
        .datos
        .canonicalize()
        .map_err(|_| NsError::StorageFailure)?;
    format!("{:x}", Sha256::digest(bytes_perfil(path.as_os_str())))
        .try_into()
        .map_err(|_| NsError::Internal)
}

/// Unix conserva los bytes originales; cambiar su codificación invalidaría perfiles existentes.
#[cfg(unix)]
#[cfg(any(target_os = "linux", test))]
fn bytes_perfil(path: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_bytes().to_vec()
}

/// UTF-16LE preserva incluso rutas que no pueden representarse en UTF-8.
#[cfg(windows)]
fn bytes_perfil(path: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.encode_wide().flat_map(u16::to_le_bytes).collect()
}

#[cfg(test)]
mod pruebas_perfil {
    use super::*;

    #[test]
    fn perfil_canonico_e_instancia_unica_comparten_identidad_portatil() {
        let base = std::env::temp_dir().join(format!(
            "ns-perfil-{}",
            String::from(nb_protocol::local::new_session().unwrap())
        ));
        std::fs::create_dir(&base).unwrap();
        let rutas = Rutas {
            datos: base.clone(),
            cache: base.join("cache"),
            registros: base.join("registros"),
            agregados: base.join("agregados"),
        };
        let primera = adquirir_instancia(&rutas).unwrap().unwrap();
        assert!(adquirir_instancia(&rutas).unwrap().is_none());
        let esperado = format!(
            "{:x}",
            Sha256::digest(bytes_perfil(base.canonicalize().unwrap().as_os_str()))
        );
        assert_eq!(String::from(profile(&rutas).unwrap()), esperado);
        let alias = Rutas {
            datos: base.join("."),
            cache: rutas.cache.clone(),
            registros: rutas.registros.clone(),
            agregados: rutas.agregados(),
        };
        assert_eq!(profile(&rutas).unwrap(), profile(&alias).unwrap());
        drop(primera);
        let segunda = adquirir_instancia(&rutas).unwrap().unwrap();
        drop(segunda);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn codificacion_del_perfil_es_estable_y_sin_perdida() {
        let path = std::ffi::OsStr::new("música");
        #[cfg(unix)]
        assert_eq!(bytes_perfil(path), "música".as_bytes());
        #[cfg(windows)]
        assert_eq!(
            bytes_perfil(path),
            "música"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>()
        );
        assert_ne!(
            Sha256::digest(bytes_perfil(path)),
            Sha256::digest(bytes_perfil(std::ffi::OsStr::new("musica")))
        );
    }
}
