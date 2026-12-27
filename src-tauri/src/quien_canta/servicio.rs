//! «¿Quién canta?» en segundo plano: un hilo de prioridad baja que va de una canción
//! en una por su cola (`cola_de_letra`), que sobrevive al cierre.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use ts_rs::TS;

use crate::agregados::{self, IdAgregado};
use crate::catalogo::creditos;
use crate::cola_de_letra::{self as cola, GrupoPistas, Paso, ResumenCola, Tarea, Turno};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::estudio::versiones::Versiones;
use crate::karaoke;
use crate::paths::Rutas;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EscuchandoVoces {
    #[ts(type = "number")]
    pub pista: i64,
    /// De 0 a 1.
    pub avance: f64,
}

/// La cola de «¿Quién canta?», para su consola.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ColaVoces {
    pub ahora: Option<EscuchandoVoces>,
    pub cola: ResumenCola,
    /// De cuántas canciones se sabe ya, también las de una sola voz.
    pub sabidas: u32,
    /// Cuántas tienen ya el karaoke hecho y están sin averiguar ni pedir.
    pub con_karaoke: u32,
}

/// Lo que pasó al pedir un grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PedidoVoces {
    pub entraron: u32,
    pub ya_estaban: u32,
    /// Según sus créditos, solo canta una persona.
    pub de_una_voz: u32,
}

#[derive(Clone)]
pub struct Voces {
    tx: Sender<()>,
    ahora: Arc<Mutex<Option<EscuchandoVoces>>>,
    /// La que está en curso tiene que cortarse.
    cortar: Arc<AtomicBool>,
    db: BaseDeDatos,
    rutas: Rutas,
    versiones: Versiones,
}

impl Voces {
    /// `avisar` recibe la canción que avanza y si ya acabó, bien o mal.
    pub fn arrancar(
        db: BaseDeDatos,
        rutas: Rutas,
        versiones: Versiones,
        avisar: impl Fn(i64, bool) + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let s = Self {
            tx,
            ahora: Arc::default(),
            cortar: Arc::default(),
            db,
            rutas,
            versiones,
        };
        let hilo = s.clone();
        let lanzado = std::thread::Builder::new()
            .name("quien-canta".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                let _ = cola::retomar(&hilo.db, Tarea::Voces);
                // Lo reconocido con un método anterior se rehace solo.
                if let Ok(ids) = super::anticuadas(&hilo.db) {
                    let _ = cola::pedir(&hilo.db, Tarea::Voces, &ids, "", false);
                }
                loop {
                    let listo = crate::onnx::ruta_fijada();
                    if listo {
                        while hilo.una(&avisar) {}
                        super::referencias::olvidar();
                    }
                    let espera = if listo { 60_000 } else { 250 };
                    if let Err(RecvTimeoutError::Disconnected) =
                        rx.recv_timeout(Duration::from_millis(espera))
                    {
                        return;
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar la cola de quién canta");
        }
        s
    }

    fn ahora(&self) -> Option<EscuchandoVoces> {
        *self.ahora.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn fijar(&self, a: Option<EscuchandoVoces>) {
        *self.ahora.lock().unwrap_or_else(PoisonError::into_inner) = a;
    }

    /// Sin los dos agregados la cola espera en vez de fallar entera.
    fn se_puede(&self) -> bool {
        agregados::instalado(&self.rutas, IdAgregado::Voces).is_some()
            && karaoke::modelo_instalado(&self.rutas).is_some()
    }

    fn una(&self, avisar: &dyn Fn(i64, bool)) -> bool {
        if !self.se_puede() {
            return false;
        }
        let Ok(Some(t)) = cola::siguiente(&self.db, Tarea::Voces) else {
            return false;
        };
        self.cortar.store(false, Ordering::Relaxed);
        if cola::marcar(&self.db, Tarea::Voces, &t, Paso::EnCurso, None).is_err() {
            return false;
        }
        let poner = |avance| {
            self.fijar(Some(EscuchandoVoces {
                pista: t.pista,
                avance,
            }));
            avisar(t.pista, false);
        };
        poner(0.0);
        let mut dicho = 0.0;
        let r = super::averiguar(
            &self.db,
            &self.rutas,
            &self.versiones,
            t.pista,
            true,
            &mut |a| {
                if a - dicho >= 0.01 {
                    dicho = a;
                    poner(a);
                }
                !self.cortar.load(Ordering::Relaxed)
            },
        );
        self.fijar(None);
        let fin = self.terminar(&t, r.map(|_| ()));
        avisar(t.pista, true);
        fin.is_ok()
    }

    fn terminar(&self, t: &Turno, r: NsResult<()>) -> NsResult<()> {
        match r {
            Ok(()) => cola::quitar(&self.db, Tarea::Voces, t.pista, None),
            // Pausar la devuelve a la cola; si se canceló, su fila ya no está.
            Err(NsError::Cancelled) => {
                cola::marcar(&self.db, Tarea::Voces, t, Paso::Pendiente, None)
            }
            Err(e) => {
                tracing::warn!(codigo = e.code(), "sin saber quién canta");
                cola::marcar(&self.db, Tarea::Voces, t, Paso::Fallida, Some(e.code()))
            }
        }
    }

    /// Pide un grupo. Una canción suelta va antes que todo.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`]; los de leer la playlist.
    pub fn pedir(&self, grupo: GrupoPistas) -> NsResult<PedidoVoces> {
        let mut p = PedidoVoces::default();
        let mut ids = Vec::new();
        for id in cola::pistas_de(&self.db, grupo)? {
            if super::leer(&self.db, id)?.is_some() {
                p.ya_estaban += 1;
            } else if creditos::cantantes(&self.db, id)?.len() < 2 {
                p.de_una_voz += 1;
            } else {
                ids.push(id);
            }
        }
        let suelta = matches!(grupo, GrupoPistas::Pista { .. });
        p.entraron = cola::pedir(&self.db, Tarea::Voces, &ids, "", suelta)?;
        self.despertar();
        Ok(p)
    }

    /// Quita una canción de la cola, o todas sin argumento, y corta la que esté en
    /// curso si es ella.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn cancelar(&self, pista: Option<i64>) -> NsResult<()> {
        match pista {
            Some(p) => cola::quitar(&self.db, Tarea::Voces, p, None)?,
            None => cola::vaciar(&self.db, Tarea::Voces)?,
        }
        if pista.is_none_or(|p| self.ahora().is_some_and(|a| a.pista == p)) {
            self.cortar.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn pausar(&self, si: bool) -> NsResult<()> {
        cola::pausar(&self.db, Tarea::Voces, si)?;
        if si {
            self.cortar.store(true, Ordering::Relaxed);
        }
        self.despertar();
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn reintentar(&self) -> NsResult<u32> {
        let n = cola::reintentar(&self.db, Tarea::Voces)?;
        self.despertar();
        Ok(n)
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn resumen(&self) -> NsResult<ColaVoces> {
        let (sabidas, con_karaoke) = super::cuentas(&self.db)?;
        Ok(ColaVoces {
            ahora: self.ahora(),
            cola: cola::resumen(&self.db, Tarea::Voces)?,
            sabidas,
            con_karaoke,
        })
    }

    /// Hay algo nuevo que mirar: un pedido o un agregado.
    pub fn despertar(&self) {
        let _ = self.tx.send(());
    }
}
