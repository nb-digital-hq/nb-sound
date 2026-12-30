//! Las sesiones del DJ en la base: altas, lecturas, cambios y bajas sobre `dj_sesiones`, `dj_sesion_pistas`, `dj_eventos`, `dj_preferencias` y
//! `dj_en_curso` (V6). Los estados, los tipos de evento y los JSON tienen una
//! forma fija, para que las sesiones guardadas se lean siempre igual.
//!
//! **Lo pedido, lo entendido y lo visible (V14).** El pedido (`peticion`) son
//! las palabras del usuario y no cambia nunca; la intención (`intencion`) es
//! cómo lo entendió el DJ; el título y la descripción son lo que se ve, y el
//! usuario los cambia sin regenerar nada. La playlist que se guarda de una
//! sesión es su actuación: el DJ la mantiene igual que la sesión (abre su
//! permiso de escritura en la misma transacción) y el usuario solo cambia su
//! nombre y su descripción.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use super::constructor::Bloque;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "fallo en las sesiones del DJ");
        NsError::StorageFailure
    })
}

/// `SesionDjRow`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sesion {
    pub id: i64,
    pub peticion: String,
    pub intencion: String,
    pub objetivo_minutos: u32,
    pub estado: String,
    pub motor_version: String,
    pub semilla: Option<i64>,
    pub resumen: String,
    pub playlist_id: Option<i64>,
    pub creada_en: String,
    pub terminada_en: Option<String>,
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    /// Sube con cada cambio de contenido.
    pub revision: i64,
}

impl Sesion {
    /// El título que se ve: el guardado o, en una sesión de antes de V14, uno
    /// automático a partir de su intención (sin escribirlo: el registro antiguo
    /// se queda como estaba).
    #[must_use]
    pub fn titulo_visible(&self) -> String {
        if let Some(t) = self.titulo.as_deref().filter(|t| !t.trim().is_empty()) {
            return t.to_owned();
        }
        let i: super::intencion::Intencion =
            serde_json::from_str(&self.intencion).unwrap_or_default();
        titulo_de(&i, self.semilla.unwrap_or(self.id))
    }
}

/// Un título para una sesión a partir de cómo se entendió el pedido: la
/// actividad o el ambiente que más pesa, el género y la curva de energía.
#[must_use]
pub fn titulo_de(i: &super::intencion::Intencion, semilla: i64) -> String {
    let dominante = |m: &super::ontologia::Mapa| -> Option<String> {
        m.iter()
            .filter(|(_, v)| *v > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k.clone())
    };
    let eje = dominante(&i.axes);
    let genero = dominante(&i.generos);
    let energia = i
        .axes
        .iter()
        .find(|(k, _)| k == "energy")
        .map(|(_, v)| (0.5 + v).clamp(0.0, 1.0));
    crate::titulos::titulo(&crate::titulos::Rasgos {
        energia,
        genero: genero.as_deref(),
        eje: eje.as_deref(),
        curva: Some(i.curva_energia.as_str()),
        canciones: None,
        semilla,
    })
}

const COLUMNAS: &str =
    "id, peticion, intencion, objetivo_minutos, estado, motor_version, semilla, \
                        resumen, playlist_id, creada_en, terminada_en, titulo, descripcion, revision";

fn sesion(f: &rusqlite::Row<'_>) -> rusqlite::Result<Sesion> {
    Ok(Sesion {
        id: f.get(0)?,
        peticion: f.get(1)?,
        intencion: f.get(2)?,
        objetivo_minutos: f.get(3)?,
        estado: f.get(4)?,
        motor_version: f.get(5)?,
        semilla: f.get(6)?,
        resumen: f.get(7)?,
        playlist_id: f.get(8)?,
        creada_en: f.get(9)?,
        terminada_en: f.get(10)?,
        titulo: f.get(11)?,
        descripcion: f.get(12)?,
        revision: f.get(13)?,
    })
}

/// El título automático, salvo que el usuario haya puesto el suyo.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn titular(db: &BaseDeDatos, id: i64, titulo: &str) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "UPDATE dj_sesiones SET titulo = ?2 WHERE id = ?1 AND titulo_propio = 0",
        params![id, titulo],
    ))?;
    bd(tx.commit())
}

/// Si otra sesión ya se llama así.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn titulo_usado(db: &BaseDeDatos, titulo: &str, salvo: i64) -> NsResult<bool> {
    bd(db.conexion()?.query_row(
        "SELECT EXISTS (SELECT 1 FROM dj_sesiones WHERE titulo = ?1 AND id <> ?2)",
        params![titulo, salvo],
        |f| f.get(0),
    ))
}

/// Cambia el título visible y la descripción, y los de su playlist si la
/// tiene. El pedido y la intención no se tocan: no se regenera nada.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con un título vacío o una sesión que no existe;
/// [`NsError::NameTaken`] si su playlist chocaría con otra;
/// [`NsError::StorageFailure`].
pub fn renombrar(
    db: &BaseDeDatos,
    id: i64,
    titulo: &str,
    descripcion: Option<&str>,
) -> NsResult<()> {
    let titulo: String = titulo.trim().chars().take(120).collect();
    if titulo.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let descripcion = descripcion.map(str::trim).filter(|d| !d.is_empty());
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let n = bd(tx.execute(
        "UPDATE dj_sesiones SET titulo = ?2, titulo_propio = 1, descripcion = ?3,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1",
        params![id, titulo, descripcion],
    ))?;
    if n == 0 {
        return Err(NsError::InvalidInput);
    }
    let ocupado: bool = bd(tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM playlists WHERE nombre = ?2 COLLATE NOCASE
                        AND (dj_sesion_id IS NULL OR dj_sesion_id <> ?1))",
        params![id, titulo],
        |f| f.get(0),
    ))?;
    let tiene: bool = bd(tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM playlists WHERE dj_sesion_id = ?1)",
        [id],
        |f| f.get(0),
    ))?;
    if tiene && ocupado {
        return Err(NsError::NameTaken);
    }
    bd(tx.execute(
        "UPDATE playlists SET nombre = ?2, descripcion = ?3,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE dj_sesion_id = ?1",
        params![id, titulo, descripcion],
    ))?;
    bd(tx.commit())
}

/// Deja la playlist de la sesión con sus pistas en su orden y sube la
/// revisión, dentro de `tx` y con el permiso del DJ abierto solo mientras
/// tanto. Sin playlist, solo sube la revisión.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub(crate) fn sincronizar_playlist_en(tx: &rusqlite::Transaction<'_>, sesion: i64) -> NsResult<()> {
    let playlist: Option<i64> = bd(tx
        .query_row(
            "SELECT id FROM playlists WHERE dj_sesion_id = ?1",
            [sesion],
            |f| f.get(0),
        )
        .optional())?;
    bd(tx.execute(
        "UPDATE dj_sesiones SET revision = revision + 1,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
        [sesion],
    ))?;
    let Some(playlist) = playlist else {
        return Ok(());
    };
    let ids: Vec<i64> = {
        let mut s = bd(tx.prepare(
            "SELECT pista_id FROM dj_sesion_pistas WHERE sesion_id = ?1 ORDER BY posicion",
        ))?;
        let v = bd(s.query_map([sesion], |f| f.get(0)))?;
        bd(v.collect::<rusqlite::Result<Vec<i64>>>())?
    };
    bd(tx.execute("UPDATE dj_escritura SET abierta = 1 WHERE id = 1", []))?;
    bd(tx.execute(
        "DELETE FROM playlist_pistas WHERE playlist_id = ?1",
        [playlist],
    ))?;
    let mut vistas = std::collections::HashSet::new();
    for (k, p) in ids.iter().filter(|p| vistas.insert(**p)).enumerate() {
        bd(tx.execute(
            "INSERT INTO playlist_pistas (playlist_id, pista_id, posicion) VALUES (?1, ?2, ?3)",
            params![playlist, p, k as i64],
        ))?;
    }
    bd(tx.execute("UPDATE dj_escritura SET abierta = 0 WHERE id = 1", []))?;
    Ok(())
}

/// Crea (o recupera) la playlist de la actuación de una sesión, con su
/// contenido. Devuelve su id. Una sesión tiene una sola playlist: guardarla
/// otra vez devuelve la misma, al día.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la sesión no existe; [`NsError::NameTaken`] si
/// el nombre lo tiene otra playlist; [`NsError::StorageFailure`].
pub fn playlist_de_sesion(
    db: &BaseDeDatos,
    sesion: i64,
    nombre: &str,
    descripcion: Option<&str>,
) -> NsResult<i64> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let existe: Option<i64> = bd(tx
        .query_row(
            "SELECT id FROM playlists WHERE dj_sesion_id = ?1",
            [sesion],
            |f| f.get(0),
        )
        .optional())?;
    let id = match existe {
        Some(id) => id,
        None => {
            let hay: bool = bd(tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM dj_sesiones WHERE id = ?1)",
                [sesion],
                |f| f.get(0),
            ))?;
            if !hay {
                return Err(NsError::InvalidInput);
            }
            let nombre = nombre.trim();
            if nombre.is_empty() || nombre.chars().count() > 200 {
                return Err(NsError::InvalidInput);
            }
            let ocupado: bool = bd(tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM playlists WHERE nombre = ?1 COLLATE NOCASE)",
                [nombre],
                |f| f.get(0),
            ))?;
            if ocupado {
                return Err(NsError::NameTaken);
            }
            bd(tx.execute(
                "INSERT INTO playlists (nombre, descripcion, tipo, subtipo, origen, dj_sesion_id, id)
                 VALUES (?1, ?2, 'manual', 'dj_privado', 'usuario', ?3, ?4)",
                params![nombre, descripcion, sesion, db::numero_nuevo(&tx, db::Entidad::Playlist)?],
            ))?;
            tx.last_insert_rowid()
        }
    };
    bd(tx.execute(
        "UPDATE dj_sesiones SET playlist_id = ?1,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        params![id, sesion],
    ))?;
    sincronizar_playlist_en(&tx, sesion)?;
    bd(tx.commit())?;
    Ok(id)
}

/// `crear_sesion`: en estado `construyendo`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn crear(
    db: &BaseDeDatos,
    peticion: &str,
    intencion_json: &str,
    objetivo_minutos: u32,
    motor_version: &str,
    semilla: Option<i64>,
) -> NsResult<i64> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "INSERT INTO dj_sesiones (peticion, intencion, objetivo_minutos, estado, motor_version, semilla)
         VALUES (?1, ?2, ?3, 'construyendo', ?4, ?5)",
        params![peticion, intencion_json, objetivo_minutos, motor_version, semilla],
    ))?;
    let id = tx.last_insert_rowid();
    bd(tx.commit())?;
    Ok(id)
}

/// `actualizar_estado_sesion`. `terminar` apunta la hora de fin.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn cambiar_estado(db: &BaseDeDatos, id: i64, estado: &str, terminar: bool) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "UPDATE dj_sesiones SET estado = ?1,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
             terminada_en = CASE WHEN ?3 THEN strftime('%Y-%m-%dT%H:%M:%fZ', 'now') ELSE terminada_en END
         WHERE id = ?2",
        params![estado, id, terminar],
    ))?;
    bd(tx.commit())
}

/// Añade las pistas de un bloque y deja el resumen de la sesión al día, en una
/// sola transacción: una sesión nunca queda con pistas que su resumen no cuenta.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn guardar_bloque(
    db: &BaseDeDatos,
    id: i64,
    bloque: &Bloque,
    resumen: &serde_json::Value,
) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (k, p) in bloque.pistas.iter().enumerate() {
        // `bloque_a_rows`: cada pista guarda la transición que la trae.
        let transicion = k
            .checked_sub(1)
            .and_then(|i| bloque.transiciones.get(i))
            .map(super::transiciones::Transicion::a_json);
        bd(tx.execute(
            "INSERT OR REPLACE INTO dj_sesion_pistas (sesion_id, posicion, pista_id, puntuacion,
                 puntuacion_intencion, puntuacion_transicion, puntuacion_curva, razones, transicion)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                p.posicion as i64,
                p.pista.id,
                p.puntuacion,
                p.puntuacion_intencion,
                transicion
                    .as_ref()
                    .and_then(|t| t["score"].as_f64())
                    .unwrap_or(0.0),
                p.puntuacion_curva,
                serde_json::to_string(&p.razones).unwrap_or_else(|_| "[]".to_owned()),
                transicion.map_or_else(|| "{}".to_owned(), |t| t.to_string()),
            ],
        ))?;
    }
    bd(tx.execute(
        "UPDATE dj_sesiones SET resumen = ?1, actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?2",
        params![resumen.to_string(), id],
    ))?;
    // La sesión creció: su playlist, si la tiene, también.
    sincronizar_playlist_en(&tx, id)?;
    bd(tx.commit())
}

/// `obtener_sesion`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn una(db: &BaseDeDatos, id: i64) -> NsResult<Option<Sesion>> {
    let conn = db.conexion()?;
    bd(conn
        .query_row(
            &format!("SELECT {COLUMNAS} FROM dj_sesiones WHERE id = ?1"),
            [id],
            sesion,
        )
        .optional())
}

/// `sesiones_recientes`: de la más nueva a la más vieja. Cota: `limite`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn recientes(db: &BaseDeDatos, limite: u32) -> NsResult<Vec<Sesion>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(&format!(
        "SELECT {COLUMNAS} FROM dj_sesiones ORDER BY creada_en DESC, id DESC LIMIT ?1"
    )))?;
    let filas = bd(s.query_map([limite], sesion))?;
    bd(filas.collect())
}

/// Una pista planificada, con lo que la vista muestra de ella.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PistaDeSesion {
    pub posicion: u32,
    #[ts(type = "number")]
    pub pista_id: i64,
    pub titulo: String,
    pub artista: String,
    pub duracion_seg: f64,
    pub puntuacion: f64,
    pub puntuacion_transicion: f64,
    pub razones: Vec<String>,
    /// La transición que la trae, con las claves; `{}` en la primera.
    #[ts(type = "Record<string, unknown>")]
    pub transicion: serde_json::Value,
    pub estado: String,
    pub bloqueada: bool,
}

/// `listar_pistas_sesion`, en su orden. Cota: las de una sesión, que el
/// constructor limita a 200 por bloque y a la duración pedida (8 h como mucho).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn pistas(db: &BaseDeDatos, id: i64) -> NsResult<Vec<PistaDeSesion>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT s.posicion, s.pista_id, p.titulo, p.artista_nombre, COALESCE(p.duracion_seg, 0),
                s.puntuacion, s.puntuacion_transicion, s.razones, s.transicion, s.estado, s.bloqueada
         FROM dj_sesion_pistas s JOIN pistas p ON p.id = s.pista_id
         WHERE s.sesion_id = ?1 ORDER BY s.posicion",
    ))?;
    let filas = bd(s.query_map([id], |f| {
        let razones: String = f.get(7)?;
        let transicion: String = f.get(8)?;
        Ok(PistaDeSesion {
            posicion: f.get(0)?,
            pista_id: f.get(1)?,
            titulo: f.get(2)?,
            artista: f.get(3)?,
            duracion_seg: f.get(4)?,
            puntuacion: f.get(5)?,
            puntuacion_transicion: f.get(6)?,
            razones: serde_json::from_str(&razones).unwrap_or_default(),
            transicion: serde_json::from_str(&transicion).unwrap_or_default(),
            estado: f.get(9)?,
            bloqueada: f.get(10)?,
        })
    }))?;
    bd(filas.collect())
}

/// Lo que se hizo con una pista durante la sesión, con los tipos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Reproducida,
    Saltada,
    MeGusta,
    NoMeGusta,
    Comentario,
}

impl Evento {
    const fn tipo(self) -> &'static str {
        match self {
            Self::Reproducida => "reproducida",
            Self::Saltada => "saltada",
            Self::MeGusta => "like",
            Self::NoMeGusta => "dislike",
            Self::Comentario => "feedback",
        }
    }

    /// El estado en que deja la pista en la sesión, si lo cambia.
    const fn estado(self) -> Option<&'static str> {
        match self {
            Self::Reproducida => Some("reproducida"),
            Self::Saltada | Self::NoMeGusta => Some("saltada"),
            Self::MeGusta | Self::Comentario => None,
        }
    }
}

/// `registrar_evento` y, si el evento lo pide, `marcar_pista_estado`, juntos.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn registrar(
    db: &BaseDeDatos,
    sesion: i64,
    posicion: Option<u32>,
    pista: Option<i64>,
    evento: Evento,
    datos: &serde_json::Value,
) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if let (Some(estado), Some(posicion)) = (evento.estado(), posicion) {
        bd(tx.execute(
            "UPDATE dj_sesion_pistas SET estado = ?1 WHERE sesion_id = ?2 AND posicion = ?3",
            params![estado, sesion, posicion],
        ))?;
    }
    bd(tx.execute(
        "INSERT INTO dj_eventos (sesion_id, pista_id, tipo, datos) VALUES (?1, ?2, ?3, ?4)",
        params![sesion, pista, evento.tipo(), datos.to_string()],
    ))?;
    bd(tx.commit())
}

/// `vincular_playlist`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn vincular_playlist(db: &BaseDeDatos, sesion: i64, playlist: i64) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "UPDATE dj_sesiones SET playlist_id = ?1,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        params![playlist, sesion],
    ))?;
    bd(tx.commit())
}

/// Borra una sesión con sus pistas y sus eventos (por la cascada del esquema), y
/// deja de recordarla como la que sonaba.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn borrar(db: &BaseDeDatos, id: i64) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute("DELETE FROM dj_sesiones WHERE id = ?1", [id]))?;
    bd(tx.commit())
}

/// `leer_preferencia`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn preferencia(db: &BaseDeDatos, clave: &str) -> NsResult<Option<serde_json::Value>> {
    let conn = db.conexion()?;
    let valor: Option<String> = bd(conn
        .query_row(
            "SELECT valor FROM dj_preferencias WHERE clave = ?1",
            [clave],
            |f| f.get(0),
        )
        .optional())?;
    Ok(valor.and_then(|v| serde_json::from_str(&v).ok()))
}

/// `guardar_preferencia`.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con una clave vacía; [`NsError::StorageFailure`].
pub fn guardar_preferencia(
    db: &BaseDeDatos,
    clave: &str,
    valor: &serde_json::Value,
) -> NsResult<()> {
    if clave.trim().is_empty() {
        return Err(NsError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "INSERT INTO dj_preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![clave, valor.to_string()],
    ))?;
    bd(tx.commit())
}

/// Dónde iba la sesión que sonaba al cerrar (`dj_en_curso`). La pista se guarda por
/// su posición en la sesión, que no cambia, y no por su índice en el reproductor,
/// que cambia si se salta una pista ilegible; se guarda también su id para no
/// perderse por eso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnCurso {
    pub sesion: i64,
    pub posicion: u32,
    pub segundos: f64,
    pub segundos_global: f64,
    pub volumen: f64,
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn en_curso(db: &BaseDeDatos) -> NsResult<Option<EnCurso>> {
    let conn = db.conexion()?;
    let fila = bd(conn
        .query_row(
            "SELECT sesion_id, indice, posicion_seg, posicion_global_seg, volumen
             FROM dj_en_curso WHERE id = 1",
            [],
            |f| {
                Ok(f.get::<_, Option<i64>>(0)?.map(|sesion| EnCurso {
                    sesion,
                    posicion: f.get::<_, Option<u32>>(1).ok().flatten().unwrap_or(0),
                    segundos: f.get(2).unwrap_or(0.0),
                    segundos_global: f.get(3).unwrap_or(0.0),
                    volumen: f.get(4).unwrap_or(1.0),
                }))
            },
        )
        .optional())?;
    Ok(fila.flatten())
}

/// Guarda o, con `None`, olvida la sesión en curso. El volumen se conserva.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn guardar_en_curso(db: &BaseDeDatos, estado: Option<&EnCurso>) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    match estado {
        Some(e) => bd(tx.execute(
            "UPDATE dj_en_curso SET sesion_id = ?1, indice = ?2, posicion_seg = ?3,
                 posicion_global_seg = ?4, volumen = ?5 WHERE id = 1",
            params![
                e.sesion,
                e.posicion,
                e.segundos.max(0.0),
                e.segundos_global.max(0.0),
                e.volumen.clamp(0.0, 1.0)
            ],
        ))?,
        None => bd(tx.execute(
            "UPDATE dj_en_curso SET sesion_id = NULL, indice = NULL, posicion_seg = 0,
                 posicion_global_seg = 0 WHERE id = 1",
            [],
        ))?,
    };
    bd(tx.commit())
}
