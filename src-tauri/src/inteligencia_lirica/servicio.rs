//! La cola de preparación de letras y su hilo.
//!
//! Es la consola de Letras por dentro: lo que se pide entra en
//! `letras_preparacion` y un hilo de prioridad baja lo prepara de una en una con
//! el modelo activo. Nada entra solo: importar música no pide nada, y cambiar de
//! modelo tampoco regenera lo hecho.
//!
//! * **Sobrevive al cierre:** lo pendiente sigue pendiente; lo que estaba a medias
//!   vuelve a empezar (una inferencia no se puede reanudar por la mitad) y lo ya
//!   terminado no se toca.
//! * **Pausar** detiene la cola entre canciones y devuelve la que estaba en curso
//!   a pendiente. **Cancelar** quita de la cola; si es la que se está preparando,
//!   la interrumpe sin tocar lo que hubiera guardado de antes.
//! * El modelo se carga al empezar y se libera tras un minuto sin trabajo: no
//!   ocupa memoria mientras no se use.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::almacen::{self, Nueva};
use super::modelo::{self, OrigenTexto, OrigenTiempos};
use super::modelos::{self, ModeloWhisper};
use super::preparar::{self, Oido, Preparada};
use super::whisper::Modelo;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;
use crate::reproductor::persistencia;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Operacion {
    /// Lo que corresponda según lo que haya: refinar, sincronizar o generar.
    Auto,
    Generar,
    Sincronizar,
    Refinar,
    /// Rehacer con el modelo activo aunque ya esté preparada (y aunque esté
    /// corregida: lo pide la persona).
    Regenerar,
}

impl Operacion {
    fn clave(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Generar => "generar",
            Self::Sincronizar => "sincronizar",
            Self::Refinar => "refinar",
            Self::Regenerar => "regenerar",
        }
    }

    pub(crate) fn desde_clave(c: &str) -> Self {
        match c {
            "generar" => Self::Generar,
            "sincronizar" => Self::Sincronizar,
            "refinar" => Self::Refinar,
            "regenerar" => Self::Regenerar,
            _ => Self::Auto,
        }
    }
}

/// Lo que ve la consola de lo que se está preparando.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PreparandoLetra {
    #[ts(type = "number")]
    pub pista: i64,
    pub fraccion: f64,
}

fn escribir(db: &BaseDeDatos, sql: &str, p: impl rusqlite::Params) -> NsResult<usize> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let n = tx.execute(sql, p).map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    Ok(n)
}

const PEDIR: &str =
    "INSERT INTO letras_preparacion (pista_id, operacion, estado) VALUES (?1, ?2, 'pendiente')
     ON CONFLICT (pista_id) DO UPDATE SET operacion = excluded.operacion, estado = 'pendiente',
         error = NULL, intentos = 0, solicitada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
     WHERE letras_preparacion.estado <> 'preparando'
       AND (excluded.operacion <> 'auto' OR letras_preparacion.estado IN ('fallida', 'pausada'))";

/// Pide preparar unas pistas. Una pedida con `auto` que ya está lista o es
/// instrumental no vuelve a la cola; con otra operación, sí.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn pedir(db: &BaseDeDatos, pistas: &[i64], op: Operacion) -> NsResult<u32> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let mut n = 0;
    for p in pistas {
        n += tx
            .execute(PEDIR, params![p, op.clave()])
            .map_err(|_| NsError::StorageFailure)?;
    }
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Las favoritas sin letra preparada.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn pedir_favoritas(db: &BaseDeDatos) -> NsResult<u32> {
    pedir_consulta(db, "p.favorita = 1")
}

/// Toda la biblioteca: solo por una acción explícita de la consola.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn pedir_biblioteca(db: &BaseDeDatos) -> NsResult<u32> {
    pedir_consulta(db, "1 = 1")
}

fn pedir_consulta(db: &BaseDeDatos, filtro: &'static str) -> NsResult<u32> {
    let sql = format!(
        "INSERT INTO letras_preparacion (pista_id, operacion, estado)
         SELECT p.id, 'auto', 'pendiente' FROM pistas p
          WHERE {filtro} AND p.estado = 'biblioteca'
            AND NOT EXISTS (SELECT 1 FROM letras_preparacion l WHERE l.pista_id = p.id)
            AND NOT EXISTS (SELECT 1 FROM letras_tiempos t WHERE t.pista_id = p.id
                             AND t.granularidad = 'palabra')"
    );
    escribir(db, &sql, []).map(|n| u32::try_from(n).unwrap_or(u32::MAX))
}

/// Rehace en lote todo lo preparado con un modelo (p. ej. todo lo de `tiny`
/// con el modelo activo). A diferencia de [`pedir_biblioteca`], entran también
/// las que ya están por palabra: precisamente esas son las que se quieren
/// mejorar. Lo corregido por la persona no entra: rehacerlo pisaría su trabajo,
/// y ella lo rehace a mano si quiere. Devuelve cuántas entraron.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn pedir_modelo(db: &BaseDeDatos, modelo: ModeloWhisper) -> NsResult<u32> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let ids: Vec<i64> = {
        let mut s = tx
            .prepare(
                "SELECT t.pista_id FROM letras_tiempos t JOIN pistas p ON p.id = t.pista_id
                  WHERE t.modelo = ?1 AND t.corregida = 0 AND p.estado = 'biblioteca'",
            )
            .map_err(|_| NsError::StorageFailure)?;
        let v = s
            .query_map([modelo.clave()], |f| f.get(0))
            .map_err(|_| NsError::StorageFailure)?
            .collect::<rusqlite::Result<_>>()
            .map_err(|_| NsError::StorageFailure)?;
        v
    };
    let mut n = 0;
    for p in ids {
        n += tx
            .execute(PEDIR, params![p, Operacion::Regenerar.clave()])
            .map_err(|_| NsError::StorageFailure)?;
    }
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Cuántas letras preparadas hay de cada modelo, en el orden del catálogo y
/// sin los que no tienen ninguna. Lo hecho o corregido a mano no cuenta: ya no
/// es de ningún modelo.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn por_modelo(conn: &rusqlite::Connection) -> NsResult<Vec<(ModeloWhisper, u32)>> {
    let mut s = conn
        .prepare("SELECT count(*) FROM letras_tiempos WHERE modelo = ?1 AND corregida = 0")
        .map_err(|_| NsError::StorageFailure)?;
    let mut v = Vec::new();
    for m in ModeloWhisper::TODOS {
        let n: u32 = s
            .query_row([m.clave()], |f| f.get(0))
            .map_err(|_| NsError::StorageFailure)?;
        if n > 0 {
            v.push((m, n));
        }
    }
    Ok(v)
}

/// Las pistas de una playlist.
///
/// # Errors
///
/// Los de leer la playlist; [`NsError::StorageFailure`] si la escritura falla.
pub fn pedir_playlist(db: &BaseDeDatos, playlist: i64) -> NsResult<u32> {
    let ids = crate::playlists::ids(db, playlist)?;
    pedir(db, &ids, Operacion::Auto)
}

/// Quita de la cola: una pista o todo lo pendiente.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn cancelar(db: &BaseDeDatos, pista: Option<i64>) -> NsResult<()> {
    match pista {
        Some(p) => escribir(
            db,
            "DELETE FROM letras_preparacion WHERE pista_id = ?1
               AND estado IN ('pendiente', 'preparando', 'pausada', 'fallida')",
            [p],
        )?,
        None => escribir(
            db,
            "DELETE FROM letras_preparacion WHERE estado IN ('pendiente', 'preparando', 'pausada')",
            [],
        )?,
    };
    Ok(())
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn reintentar_fallidas(db: &BaseDeDatos) -> NsResult<u32> {
    escribir(
        db,
        "UPDATE letras_preparacion SET estado = 'pendiente', error = NULL, intentos = 0,
             solicitada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE estado = 'fallida'",
        [],
    )
    .map(|n| u32::try_from(n).unwrap_or(u32::MAX))
}

/// Lo cortado por un cierre vuelve a pendiente.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn retomar(db: &BaseDeDatos) -> NsResult<()> {
    escribir(
        db,
        "UPDATE letras_preparacion SET estado = 'pendiente' WHERE estado = 'preparando'",
        [],
    )
    .map(|_| ())
}

const PAUSADA: &str = "letras_pausada";

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn pausada(db: &BaseDeDatos) -> NsResult<bool> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, PAUSADA)?
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

fn fijar_pausada(db: &BaseDeDatos, si: bool) -> NsResult<()> {
    escribir(
        db,
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![PAUSADA, if si { "true" } else { "false" }],
    )
    .map(|_| ())
}

struct Trabajo {
    pista: i64,
    operacion: Operacion,
    ruta: PathBuf,
    duracion_seg: f64,
}

fn siguiente(db: &BaseDeDatos) -> NsResult<Option<Trabajo>> {
    let conn = db.conexion()?;
    let musica = persistencia::carpeta_musica(&conn)?;
    let fila: Option<(i64, String, String, Option<f64>)> = conn
        .query_row(
            "SELECT l.pista_id, l.operacion, p.ruta, p.duracion_seg
               FROM letras_preparacion l JOIN pistas p ON p.id = l.pista_id
              WHERE l.estado = 'pendiente' ORDER BY l.solicitada_en, l.pista_id LIMIT 1",
            [],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(fila.map(|(pista, op, ruta, dur)| {
        let r = PathBuf::from(ruta);
        Trabajo {
            pista,
            operacion: Operacion::desde_clave(&op),
            ruta: match &musica {
                Some(m) if r.is_relative() => m.join(r),
                _ => r,
            },
            duracion_seg: dur.unwrap_or(0.0),
        }
    }))
}

/// Lo que hay para una pista antes de prepararla.
struct Partida {
    lrc: Vec<crate::letras::LineaLetra>,
    plana: Vec<String>,
    idioma: Option<String>,
    preparada: Option<modelo::LetraPreparada>,
}

fn partida(db: &BaseDeDatos, pista: i64) -> NsResult<Partida> {
    let conn = db.conexion()?;
    let (planas, sincronizadas, idioma): (Option<String>, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT planas, sincronizadas, idioma FROM letras WHERE pista_id = ?1",
            [pista],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .unwrap_or((None, None, None));
    let normal = crate::letras::normalizar(planas.as_deref(), sincronizadas.as_deref());
    // El idioma de los proveedores viene en formatos variados: solo se usa si es
    // un código de dos letras que el modelo conozca.
    let idioma = idioma
        .map(|i| i.trim().to_ascii_lowercase())
        .filter(|i| i.len() == 2 && i.chars().all(|c| c.is_ascii_lowercase()));
    Ok(Partida {
        lrc: normal.sincronizada,
        plana: normal.plana,
        idioma,
        preparada: almacen::leer(&conn, pista)?,
    })
}

/// Si lo preparado lleva el texto de la persona.
fn del_usuario(p: &Partida) -> bool {
    p.preparada
        .as_ref()
        .is_some_and(|l| l.texto_origen == OrigenTexto::Usuario)
}

/// Qué hacer con una pista: la operación efectiva, o `None` si ya está.
fn decidir(op: Operacion, p: &Partida) -> Option<Operacion> {
    let palabra = p
        .preparada
        .as_ref()
        .is_some_and(|l| l.granularidad == modelo::Granularidad::Palabra);
    let corregida = p.preparada.as_ref().is_some_and(|l| l.corregida);
    // El texto que escribió o pegó la persona manda sobre el del proveedor y el
    // transcrito: rehacer vuelve a situar sus palabras, no lo cambia.
    let del_usuario = del_usuario(p);
    let hay_lrc = !p.lrc.iter().all(|l| l.texto.is_empty());
    let hay_texto = hay_lrc || !p.plana.is_empty() || p.preparada.is_some();
    match op {
        Operacion::Auto if palabra || corregida => None,
        Operacion::Regenerar if del_usuario => Some(Operacion::Sincronizar),
        Operacion::Auto | Operacion::Regenerar => Some(if hay_lrc {
            Operacion::Refinar
        } else if hay_texto
            && !matches!(
                p.preparada.as_ref().map(|l| l.texto_origen),
                Some(OrigenTexto::Transcripcion)
            )
        {
            Operacion::Sincronizar
        } else {
            Operacion::Generar
        }),
        Operacion::Refinar if !hay_lrc && p.preparada.is_none() => None,
        Operacion::Sincronizar if !hay_texto => None,
        otra => Some(otra),
    }
}

/// Prepara una pista con un modelo. Solo escribe al terminar: un fallo o una
/// cancelación dejan lo de antes tal cual.
fn procesar(
    db: &BaseDeDatos,
    oido: &mut dyn Oido,
    modelo: ModeloWhisper,
    t: &Trabajo,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Resultado> {
    let p = partida(db, t.pista)?;
    let Some(op) = decidir(t.operacion, &p) else {
        return Ok(Resultado::YaEstaba);
    };
    // Situar en el audio el texto de la persona no pisa su corrección: la
    // completa. Por eso se guarda aunque lo preparado esté corregido.
    let sobre_corregida = t.operacion == Operacion::Regenerar
        || (del_usuario(&p) && matches!(op, Operacion::Sincronizar | Operacion::Refinar));
    // Siempre el archivo original, decodificado aquí, sin ganancia ni efectos.
    let audio = crate::audio::remuestreo::mono(
        &t.ruta,
        super::mel::TASA,
        0.0,
        t.duracion_seg.max(1.0) + 1.0,
    )?;
    let dur_ms = (audio.len() as f64 / preparar::TASA as f64 * 1000.0) as u32;
    let idioma = p.idioma.as_deref();
    let (preparada, texto_origen, tiempos_origen) = match op {
        Operacion::Refinar => {
            let lineas = if !del_usuario(&p) && p.lrc.iter().any(|l| !l.texto.is_empty()) {
                modelo::desde_lrc(&p.lrc, dur_ms)
            } else {
                p.preparada
                    .as_ref()
                    .map(|l| l.lineas.clone())
                    .unwrap_or_default()
            };
            let origen = p
                .preparada
                .as_ref()
                .map_or(OrigenTexto::Proveedor, |l| l.texto_origen);
            (
                preparar::refinar(oido, &audio, lineas, idioma, seguir)?,
                origen,
                OrigenTiempos::Refinada,
            )
        }
        Operacion::Sincronizar => {
            let (lineas, origen) = match &p.preparada {
                Some(l) if !p.plana.is_empty() || l.texto_origen == OrigenTexto::Usuario => (
                    preparar::desde_plana(
                        &modelo::texto_plano(&l.lineas)
                            .lines()
                            .map(str::to_owned)
                            .collect::<Vec<_>>(),
                    ),
                    l.texto_origen,
                ),
                _ if !p.plana.is_empty() => {
                    (preparar::desde_plana(&p.plana), OrigenTexto::Proveedor)
                }
                _ => (
                    preparar::desde_plana(
                        &p.lrc.iter().map(|l| l.texto.clone()).collect::<Vec<_>>(),
                    ),
                    OrigenTexto::Proveedor,
                ),
            };
            (
                preparar::sincronizar(oido, &audio, lineas, idioma, seguir)?,
                origen,
                OrigenTiempos::Alineada,
            )
        }
        _ => (
            preparar::generar(oido, &audio, idioma, seguir)?,
            OrigenTexto::Transcripcion,
            OrigenTiempos::Transcrita,
        ),
    };
    match preparada {
        Preparada::Instrumental => Ok(Resultado::Instrumental),
        Preparada::Letra {
            lineas,
            confianza,
            idioma,
        } => {
            let guardada = almacen::guardar(
                db,
                t.pista,
                Nueva {
                    lineas,
                    texto_origen,
                    tiempos_origen,
                    modelo: Some((modelo.clave().to_owned(), modelo.version().to_owned())),
                    confianza: Some(confianza),
                    idioma,
                },
                sobre_corregida,
            )?;
            Ok(if guardada {
                Resultado::Lista
            } else {
                Resultado::YaEstaba
            })
        }
    }
}

enum Resultado {
    Lista,
    Instrumental,
    YaEstaba,
}

/// Un modelo cargado y cuándo se usó por última vez.
struct Cargado {
    modelo: ModeloWhisper,
    oido: Modelo,
}

#[derive(Clone)]
pub struct Letras {
    tx: Sender<()>,
    estado: Arc<Mutex<Option<PreparandoLetra>>>,
    /// La pista cuya preparación hay que interrumpir (0: ninguna).
    interrumpir: Arc<AtomicI64>,
    interrumpir_todo: Arc<AtomicBool>,
}

impl Letras {
    /// Arranca el hilo. `avisar` se llama con cada cambio que la consola deba
    /// ver; con `Some(pista)` cuando una pista queda lista.
    pub fn arrancar(
        db: BaseDeDatos,
        rutas: Rutas,
        avisar: impl Fn(Option<i64>) + Send + 'static,
    ) -> Self {
        let (tx, rx): (Sender<()>, Receiver<()>) = mpsc::channel();
        let estado = Arc::new(Mutex::new(None));
        let interrumpir = Arc::new(AtomicI64::new(0));
        let interrumpir_todo = Arc::new(AtomicBool::new(false));
        let s = Self {
            tx,
            estado: Arc::clone(&estado),
            interrumpir: Arc::clone(&interrumpir),
            interrumpir_todo: Arc::clone(&interrumpir_todo),
        };
        let hilo = s.clone();
        let lanzado = std::thread::Builder::new()
            .name("letras".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                let _ = retomar(&db);
                let mut cargado: Option<Cargado> = None;
                loop {
                    if !crate::onnx::ruta_fijada() {
                        std::thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                    let turno = crate::karaoke::turno_si_falta_memoria();
                    let hubo = hilo.una(&db, &rutas, &mut cargado, &avisar);
                    // Quien espera el turno necesita la memoria de este modelo.
                    if turno.as_ref().is_some_and(crate::karaoke::Turno::esperan) {
                        cargado = None;
                    }
                    drop(turno);
                    match hubo {
                        Ok(true) => continue,
                        Ok(false) => {}
                        Err(e) => tracing::error!(codigo = e.code(), "falló la cola de letras"),
                    }
                    // Sin trabajo: tras un minuto el modelo se libera.
                    match rx.recv_timeout(Duration::from_secs(60)) {
                        Ok(()) => {}
                        Err(RecvTimeoutError::Timeout) => cargado = None,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar la cola de letras");
        }
        s
    }

    fn una(
        &self,
        db: &BaseDeDatos,
        rutas: &Rutas,
        cargado: &mut Option<Cargado>,
        avisar: &dyn Fn(Option<i64>),
    ) -> NsResult<bool> {
        if pausada(db)? {
            return Ok(false);
        }
        let Some((modelo, carpeta)) = modelos::activo(db, rutas)? else {
            *cargado = None;
            return Ok(false);
        };
        let Some(t) = siguiente(db)? else {
            return Ok(false);
        };
        if cargado.as_ref().is_none_or(|c| c.modelo != modelo) {
            *cargado = None;
            match Modelo::cargar(&carpeta, modelo.hilos()) {
                Ok(oido) => *cargado = Some(Cargado { modelo, oido }),
                Err(e) => {
                    tracing::warn!(codigo = e.code(), "no se pudo cargar el modelo de letras");
                    return Ok(false);
                }
            }
        }
        let Some(c) = cargado.as_mut() else {
            return Ok(false);
        };
        escribir(
            db,
            "UPDATE letras_preparacion SET estado = 'preparando', intentos = intentos + 1,
                 modelo = ?2 WHERE pista_id = ?1",
            params![t.pista, modelo.clave()],
        )?;
        self.interrumpir.store(0, Ordering::Relaxed);
        self.interrumpir_todo.store(false, Ordering::Relaxed);
        self.fijar(Some(PreparandoLetra {
            pista: t.pista,
            fraccion: 0.0,
        }));
        avisar(None);
        let mut ultimo = 0.0;
        let resultado = procesar(db, &mut c.oido, modelo, &t, &mut |f| {
            if f - ultimo >= 0.01 {
                ultimo = f;
                self.fijar(Some(PreparandoLetra {
                    pista: t.pista,
                    fraccion: f,
                }));
                avisar(None);
            }
            self.interrumpir.load(Ordering::Relaxed) != t.pista
                && !self.interrumpir_todo.load(Ordering::Relaxed)
        });
        self.fijar(None);
        let lista = matches!(resultado, Ok(Resultado::Lista));
        match resultado {
            Ok(Resultado::Lista | Resultado::YaEstaba) => escribir(
                db,
                "UPDATE letras_preparacion SET estado = 'lista', error = NULL,
                     terminada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE pista_id = ?1",
                [t.pista],
            )?,
            Ok(Resultado::Instrumental) => escribir(
                db,
                "UPDATE letras_preparacion SET estado = 'instrumental', error = NULL,
                     terminada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE pista_id = ?1",
                [t.pista],
            )?,
            Err(NsError::Cancelled) => {
                // Pausar devuelve la canción a pendiente; cancelar ya la quitó.
                escribir(
                    db,
                    "UPDATE letras_preparacion SET estado = 'pendiente' WHERE pista_id = ?1
                       AND estado = 'preparando'",
                    [t.pista],
                )?
            }
            Err(error) => {
                tracing::warn!(codigo = error.code(), "no se pudo preparar una letra");
                escribir(
                    db,
                    "UPDATE letras_preparacion SET estado = 'fallida', error = ?2,
                         terminada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE pista_id = ?1",
                    params![t.pista, error.code()],
                )?
            }
        };
        avisar(lista.then_some(t.pista));
        Ok(true)
    }

    fn fijar(&self, p: Option<PreparandoLetra>) {
        *self.estado.lock().unwrap_or_else(PoisonError::into_inner) = p;
    }

    pub fn despertar(&self) {
        let _ = self.tx.send(());
    }

    #[must_use]
    pub fn preparando(&self) -> Option<PreparandoLetra> {
        *self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cancela una pista (o todo lo pendiente) e interrumpe la que esté en curso
    /// si es ella.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn cancelar(&self, db: &BaseDeDatos, pista: Option<i64>) -> NsResult<()> {
        cancelar(db, pista)?;
        match pista {
            Some(p) => self.interrumpir.store(p, Ordering::Relaxed),
            None => self.interrumpir_todo.store(true, Ordering::Relaxed),
        }
        self.despertar();
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn pausar(&self, db: &BaseDeDatos, si: bool) -> NsResult<()> {
        fijar_pausada(db, si)?;
        if si {
            self.interrumpir_todo.store(true, Ordering::Relaxed);
        }
        self.despertar();
        Ok(())
    }
}

/// La carpeta del modelo activo, si lo hay: para que Ajustes diga si se puede
/// preparar.
#[must_use]
pub fn hay_modelo(db: &BaseDeDatos, rutas: &Rutas) -> bool {
    modelos::activo(db, rutas).ok().flatten().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inteligencia_lirica::preparar::pruebas::{cancion, Falso};

    fn base() -> (BaseDeDatos, std::path::PathBuf) {
        let db = BaseDeDatos::en_memoria().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "ns-letras-cola-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in ["a", "b"] {
            let _ = crate::audio::pruebas::wav(
                &dir.join(format!("{n}.wav")),
                44_100,
                44_100 * 20,
                |i, _| (i as f32 * 0.01).sin() * 0.1,
            );
        }
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO pistas (id, titulo, ruta, duracion_seg, favorita) VALUES (1, 't', ?1, 20.0, 1),
                     (2, 'u', ?2, 20.0, 0)",
                [dir.join("a.wav").to_string_lossy(), dir.join("b.wav").to_string_lossy()],
            )
            .unwrap();
        (db, dir)
    }

    fn trabajo(db: &BaseDeDatos) -> Trabajo {
        siguiente(db).unwrap().expect("hay trabajo")
    }

    #[test]
    fn generar_guarda_la_letra_sin_karaoke_ni_instrumental() {
        let (db, dir) = base();
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let t = trabajo(&db);
        assert_eq!(t.operacion, Operacion::Auto);
        let mut f = Falso {
            verdad: vec![],
            oye: cancion("hola que tal estas hoy amigo", 2.0, 0.4),
            alineados: vec![],
            sin_voz: false,
        };
        let r = procesar(&db, &mut f, ModeloWhisper::Tiny, &t, &mut |_| true).unwrap();
        assert!(matches!(r, Resultado::Lista));
        let l = almacen::de_pista(&db, 1).unwrap().unwrap();
        assert_eq!(l.texto_origen, OrigenTexto::Transcripcion);
        assert_eq!(l.modelo.as_deref(), Some("tiny"));
        assert_eq!(l.granularidad, modelo::Granularidad::Palabra);
        let n: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT count(*) FROM stems", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 0, "no pide nada al karaoke");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn una_letra_existente_se_sincroniza_conservando_su_texto() {
        let (db, dir) = base();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO letras (pista_id, planas) VALUES (1, 'uno dos tres\ncuatro cinco')",
            )
            .unwrap();
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let verdad = cancion("uno dos tres cuatro cinco", 3.0, 0.5);
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: verdad,
            alineados: vec![],
            sin_voz: false,
        };
        procesar(&db, &mut f, ModeloWhisper::Base, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        let l = almacen::de_pista(&db, 1).unwrap().unwrap();
        assert_eq!(l.texto_origen, OrigenTexto::Proveedor);
        assert_eq!(l.tiempos_origen, OrigenTiempos::Alineada);
        assert_eq!(modelo::texto_plano(&l.lineas), "uno dos tres\ncuatro cinco");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn una_regeneracion_que_falla_o_se_cancela_conserva_lo_anterior() {
        let (db, dir) = base();
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let mut f = Falso {
            verdad: vec![],
            oye: cancion("hola que tal estas hoy amigo", 2.0, 0.4),
            alineados: vec![],
            sin_voz: false,
        };
        procesar(&db, &mut f, ModeloWhisper::Tiny, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        let antes = almacen::de_pista(&db, 1).unwrap().unwrap();
        pedir(&db, &[1], Operacion::Regenerar).unwrap();
        let t = trabajo(&db);
        assert_eq!(t.operacion, Operacion::Regenerar);
        let r = procesar(&db, &mut f, ModeloWhisper::Small, &t, &mut |_| false);
        assert!(matches!(r, Err(NsError::Cancelled)));
        assert_eq!(almacen::de_pista(&db, 1).unwrap().unwrap(), antes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_letra_pegada_se_situa_por_palabra_sin_cambiar_su_texto() {
        let (db, dir) = base();
        // Lo transcribió mal el modelo; la persona pega la buena en texto plano.
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let mut mal = Falso {
            verdad: vec![],
            oye: cancion("hola que tal estas hoy amigo", 2.0, 0.4),
            alineados: vec![],
            sin_voz: false,
        };
        procesar(
            &db,
            &mut mal,
            ModeloWhisper::Tiny,
            &trabajo(&db),
            &mut |_| true,
        )
        .unwrap();
        escribir(&db, "DELETE FROM letras_preparacion", []).unwrap();
        let con_tiempos = almacen::pegar_texto(
            &db,
            1,
            "uno dos tres\ncuatro cinco",
            almacen::FormatoLetra::Plana,
        )
        .unwrap();
        assert!(!con_tiempos);
        pedir(&db, &[1], Operacion::Sincronizar).unwrap();
        let verdad = cancion("uno dos tres cuatro cinco", 3.0, 0.5);
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: verdad,
            alineados: vec![],
            sin_voz: false,
        };
        let r = procesar(&db, &mut f, ModeloWhisper::Base, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        assert!(
            matches!(r, Resultado::Lista),
            "lo pegado no bloquea su propia sincronización"
        );
        let l = almacen::de_pista(&db, 1).unwrap().unwrap();
        assert_eq!(l.texto_origen, OrigenTexto::Usuario);
        assert_eq!(l.granularidad, modelo::Granularidad::Palabra);
        assert_eq!(modelo::texto_plano(&l.lineas), "uno dos tres\ncuatro cinco");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rehacer_por_modelo_incluye_las_de_palabra_y_respeta_las_corregidas() {
        let (db, dir) = base();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO letras_tiempos (pista_id, granularidad, lineas, texto_origen,
                     tiempos_origen, modelo, modelo_version, analisis_version, corregida, duracion_ms)
                 VALUES (1, 'palabra', '[]', 'transcripcion', 'transcrita', 'tiny', '1', 1, 0, 20000),
                        (2, 'linea', '[]', 'transcripcion', 'transcrita', 'tiny', '1', 1, 1, 20000);",
            )
            .unwrap();
        let conteo = por_modelo(&db.conexion().unwrap()).unwrap();
        assert_eq!(conteo, vec![(ModeloWhisper::Tiny, 1)]);
        assert_eq!(pedir_modelo(&db, ModeloWhisper::Small).unwrap(), 0);
        assert_eq!(pedir_modelo(&db, ModeloWhisper::Tiny).unwrap(), 1);
        let t = trabajo(&db);
        assert_eq!((t.pista, t.operacion), (1, Operacion::Regenerar));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rehacer_una_letra_de_la_persona_la_resitua_y_no_la_cambia() {
        let (db, dir) = base();
        // Aunque el proveedor tenga su LRC, manda el texto de la persona.
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO letras (pista_id, sincronizadas) VALUES (1, '[00:01.00]otra letra distinta')",
            )
            .unwrap();
        almacen::pegar_texto(&db, 1, "uno dos tres", almacen::FormatoLetra::Plana).unwrap();
        let p = partida(&db, 1).unwrap();
        assert_eq!(
            decidir(Operacion::Regenerar, &p),
            Some(Operacion::Sincronizar)
        );
        let lrc = "[00:03.00]uno dos tres\n[00:08.00]cuatro cinco";
        assert!(almacen::pegar_texto(&db, 1, lrc, almacen::FormatoLetra::Lrc).unwrap());
        pedir(&db, &[1], Operacion::Refinar).unwrap();
        let verdad = cancion("uno dos tres cuatro cinco", 3.0, 0.5);
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: verdad,
            alineados: vec![],
            sin_voz: false,
        };
        procesar(&db, &mut f, ModeloWhisper::Base, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        let l = almacen::de_pista(&db, 1).unwrap().unwrap();
        assert_eq!(l.texto_origen, OrigenTexto::Usuario);
        assert_eq!(modelo::texto_plano(&l.lineas), "uno dos tres\ncuatro cinco");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auto_no_repite_lo_preparado_ni_lo_corregido() {
        let (db, dir) = base();
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let mut f = Falso {
            verdad: vec![],
            oye: cancion("hola que tal estas hoy amigo", 2.0, 0.4),
            alineados: vec![],
            sin_voz: false,
        };
        procesar(&db, &mut f, ModeloWhisper::Tiny, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        escribir(&db, "UPDATE letras_preparacion SET estado = 'lista'", []).unwrap();
        assert_eq!(
            pedir(&db, &[1], Operacion::Auto).unwrap(),
            0,
            "ya lista: no vuelve"
        );
        assert_eq!(
            pedir_favoritas(&db).unwrap(),
            0,
            "ya tiene letra por palabra"
        );
        assert_eq!(pedir(&db, &[1], Operacion::Regenerar).unwrap(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn un_cierre_a_mitad_devuelve_la_cancion_a_la_cola_y_conserva_el_resto() {
        let (db, dir) = base();
        pedir(&db, &[1, 2], Operacion::Auto).unwrap();
        escribir(
            &db,
            "UPDATE letras_preparacion SET estado = 'preparando' WHERE pista_id = 1",
            [],
        )
        .unwrap();
        escribir(
            &db,
            "UPDATE letras_preparacion SET estado = 'lista' WHERE pista_id = 2",
            [],
        )
        .unwrap();
        retomar(&db).unwrap();
        let estados: Vec<String> = db
            .conexion()
            .unwrap()
            .prepare("SELECT estado FROM letras_preparacion ORDER BY pista_id")
            .unwrap()
            .query_map([], |f| f.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(estados, ["pendiente", "lista"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelar_quita_de_la_cola_y_reintentar_devuelve_las_fallidas() {
        let (db, dir) = base();
        pedir(&db, &[1, 2], Operacion::Auto).unwrap();
        cancelar(&db, Some(1)).unwrap();
        escribir(
            &db,
            "UPDATE letras_preparacion SET estado = 'fallida' WHERE pista_id = 2",
            [],
        )
        .unwrap();
        assert_eq!(reintentar_fallidas(&db).unwrap(), 1);
        assert_eq!(trabajo(&db).pista, 2);
        cancelar(&db, None).unwrap();
        assert!(siguiente(&db).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn una_cancion_sin_voz_queda_como_instrumental() {
        let (db, dir) = base();
        pedir(&db, &[1], Operacion::Auto).unwrap();
        let mut f = Falso {
            verdad: vec![],
            oye: vec![],
            alineados: vec![],
            sin_voz: true,
        };
        let r = procesar(&db, &mut f, ModeloWhisper::Tiny, &trabajo(&db), &mut |_| {
            true
        })
        .unwrap();
        assert!(matches!(r, Resultado::Instrumental));
        assert!(
            almacen::de_pista(&db, 1).unwrap().is_none(),
            "no se inventa una letra"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
