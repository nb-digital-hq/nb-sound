//! Lo que está pedido a la traducción (ADR-020) y a «¿Quién canta?» (ADR-028): una
//! cola por tarea en la misma tabla, que sobrevive al cierre.
//!
//! Lo que se pide para la canción que se mira va antes que los lotes y se hace
//! aunque los lotes estén en pausa. Lo hecho sale de la cola.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Cuántas canciones de la cola enseña su consola.
pub const CABEZA: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tarea {
    Traduccion,
    Voces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    Pendiente,
    EnCurso,
    /// A que Letras tenga la letra.
    Espera,
    Fallida,
}

/// A qué canciones se pide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(
    tag = "tipo",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GrupoPistas {
    Favoritas,
    Biblioteca,
    /// Las que ya tienen el karaoke hecho: su voz sale sin separarlas otra vez.
    ConKaraoke,
    Playlist {
        #[ts(type = "number")]
        id: i64,
    },
    Pista {
        #[ts(type = "number")]
        id: i64,
    },
}

/// Una canción de la cola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EnColaPista {
    #[ts(type = "number")]
    pub pista: i64,
    pub titulo: String,
    pub artista: String,
    pub tiene_portada: bool,
    /// El idioma pedido; vacío en «¿Quién canta?».
    pub destino: String,
}

/// El resumen de una cola para su consola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ResumenCola {
    pub pausada: bool,
    pub pendientes: u32,
    pub fallidas: u32,
    /// Las primeras, la que se hace primero. Cota: [`CABEZA`].
    pub cola: Vec<EnColaPista>,
}

/// Lo que sigue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turno {
    pub pista: i64,
    pub destino: String,
}

impl Tarea {
    fn clave(self) -> &'static str {
        match self {
            Self::Traduccion => "traduccion",
            Self::Voces => "voces",
        }
    }

    fn preferencia(self) -> &'static str {
        match self {
            Self::Traduccion => "traduccion_pausada",
            Self::Voces => "voces_pausada",
        }
    }
}

impl Paso {
    fn clave(self) -> &'static str {
        match self {
            Self::Pendiente => "pendiente",
            Self::EnCurso => "en_curso",
            Self::Espera => "espera",
            Self::Fallida => "fallida",
        }
    }

    fn desde(c: &str) -> Self {
        match c {
            "en_curso" => Self::EnCurso,
            "espera" => Self::Espera,
            "fallida" => Self::Fallida,
            _ => Self::Pendiente,
        }
    }
}

/// En «¿Quién canta?», las que ya tienen karaoke salen en un momento y van delante.
const RAPIDAS: &str = "(c.tarea = 'voces' AND EXISTS (SELECT 1 FROM stems k
                          WHERE k.pista_id = c.pista_id AND k.estado = 'lista')) DESC";

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|_| NsError::StorageFailure)
}

fn escribir(db: &BaseDeDatos, sql: &str, p: impl rusqlite::Params) -> NsResult<u32> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let n = bd(tx.execute(sql, p))?;
    bd(tx.commit())?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Las canciones de un grupo, en el orden en que se harán.
///
/// # Errors
///
/// [`NsError::StorageFailure`]; los de leer la playlist.
pub fn pistas_de(db: &BaseDeDatos, grupo: GrupoPistas) -> NsResult<Vec<i64>> {
    let filtro = match grupo {
        GrupoPistas::Pista { id } => return Ok(vec![id]),
        GrupoPistas::Playlist { id } => return crate::playlists::ids(db, id),
        GrupoPistas::Favoritas => "AND favorita = 1",
        GrupoPistas::Biblioteca => "",
        GrupoPistas::ConKaraoke => {
            "AND EXISTS (SELECT 1 FROM stems k WHERE k.pista_id = pistas.id AND k.estado = 'lista')"
        }
    };
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(&format!(
        "SELECT id FROM pistas WHERE estado = 'biblioteca' {filtro}
          ORDER BY reproducciones DESC, id"
    )))?;
    let filas = bd(s.query_map([], |f| f.get(0)))?;
    bd(filas.collect())
}

/// Pide unas canciones, las primeras antes. Lo que ya estaba pedido no se repite;
/// con `antes`, pasa delante de todo y lo fallido se vuelve a intentar.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pedir(
    db: &BaseDeDatos,
    tarea: Tarea,
    pistas: &[i64],
    destino: &str,
    antes: bool,
) -> NsResult<u32> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let prioridad: i64 = if antes {
        bd(tx.query_row(
            "SELECT coalesce(max(prioridad), 0) + 1 FROM cola_de_letra WHERE tarea = ?1",
            [tarea.clave()],
            |f| f.get(0),
        ))?
    } else {
        0
    };
    let mut n = 0;
    {
        let mut s = bd(tx.prepare(
            "INSERT INTO cola_de_letra (tarea, pista_id, destino, prioridad)
             SELECT ?1, id, ?3, ?4 FROM pistas WHERE id = ?2
             ON CONFLICT (tarea, pista_id, destino) DO UPDATE
                SET prioridad = max(cola_de_letra.prioridad, excluded.prioridad),
                    estado = 'pendiente', error = NULL
              WHERE cola_de_letra.estado = 'fallida'
                 OR (excluded.prioridad > 0 AND cola_de_letra.estado = 'pendiente')",
        ))?;
        for p in pistas {
            n += bd(s.execute(params![tarea.clave(), p, destino, prioridad]))?;
        }
    }
    bd(tx.commit())?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// La siguiente. En pausa, solo lo que se pidió para la canción que se mira.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn siguiente(db: &BaseDeDatos, tarea: Tarea) -> NsResult<Option<Turno>> {
    let en_pausa = pausada(db, tarea)?;
    bd(db
        .conexion()?
        .query_row(
            &format!(
                "SELECT c.pista_id, c.destino FROM cola_de_letra c
                  WHERE c.tarea = ?1 AND c.estado = 'pendiente' AND c.prioridad >= ?2
                  ORDER BY c.prioridad DESC, {RAPIDAS}, c.solicitada_en, c.rowid LIMIT 1"
            ),
            params![tarea.clave(), i64::from(en_pausa)],
            |f| {
                Ok(Turno {
                    pista: f.get(0)?,
                    destino: f.get(1)?,
                })
            },
        )
        .optional())
}

/// Cómo va lo pedido de una canción, si está pedida.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn paso(db: &BaseDeDatos, tarea: Tarea, pista: i64, destino: &str) -> NsResult<Option<Paso>> {
    let p: Option<String> = bd(db
        .conexion()?
        .query_row(
            "SELECT estado FROM cola_de_letra
              WHERE tarea = ?1 AND pista_id = ?2 AND destino = ?3",
            params![tarea.clave(), pista, destino],
            |f| f.get(0),
        )
        .optional())?;
    Ok(p.as_deref().map(Paso::desde))
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn marcar(
    db: &BaseDeDatos,
    tarea: Tarea,
    t: &Turno,
    paso: Paso,
    error: Option<&str>,
) -> NsResult<()> {
    escribir(
        db,
        "UPDATE cola_de_letra SET estado = ?4, error = ?5
          WHERE tarea = ?1 AND pista_id = ?2 AND destino = ?3",
        params![tarea.clave(), t.pista, t.destino, paso.clave(), error],
    )
    .map(|_| ())
}

/// Lo que esperaba la letra de una canción ya puede seguir. Dice si había algo.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn letra_lista(db: &BaseDeDatos, pista: i64) -> NsResult<bool> {
    escribir(
        db,
        "UPDATE cola_de_letra SET estado = 'pendiente'
          WHERE pista_id = ?1 AND estado = 'espera'",
        [pista],
    )
    .map(|n| n > 0)
}

/// Quita lo pedido de una canción (en un idioma, o en todos).
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn quitar(db: &BaseDeDatos, tarea: Tarea, pista: i64, destino: Option<&str>) -> NsResult<()> {
    escribir(
        db,
        "DELETE FROM cola_de_letra
          WHERE tarea = ?1 AND pista_id = ?2 AND (?3 IS NULL OR destino = ?3)",
        params![tarea.clave(), pista, destino],
    )
    .map(|_| ())
}

/// Vacía la cola; lo que falló se queda para poder reintentarlo.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn vaciar(db: &BaseDeDatos, tarea: Tarea) -> NsResult<()> {
    escribir(
        db,
        "DELETE FROM cola_de_letra WHERE tarea = ?1 AND estado <> 'fallida'",
        [tarea.clave()],
    )
    .map(|_| ())
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn reintentar(db: &BaseDeDatos, tarea: Tarea) -> NsResult<u32> {
    escribir(
        db,
        "UPDATE cola_de_letra SET estado = 'pendiente', error = NULL
          WHERE tarea = ?1 AND estado = 'fallida'",
        [tarea.clave()],
    )
}

/// Lo que cortó un cierre vuelve a su sitio.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn retomar(db: &BaseDeDatos, tarea: Tarea) -> NsResult<()> {
    escribir(
        db,
        "UPDATE cola_de_letra SET estado = 'pendiente'
          WHERE tarea = ?1 AND estado IN ('en_curso', 'espera')",
        [tarea.clave()],
    )
    .map(|_| ())
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pausada(db: &BaseDeDatos, tarea: Tarea) -> NsResult<bool> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, tarea.preferencia())?
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pausar(db: &BaseDeDatos, tarea: Tarea, si: bool) -> NsResult<()> {
    escribir(
        db,
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![tarea.preferencia(), if si { "true" } else { "false" }],
    )
    .map(|_| ())
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn resumen(db: &BaseDeDatos, tarea: Tarea) -> NsResult<ResumenCola> {
    let en_pausa = pausada(db, tarea)?;
    let conn = db.conexion()?;
    let (pendientes, fallidas) = bd(conn.query_row(
        "SELECT count(*) FILTER (WHERE estado <> 'fallida'),
                count(*) FILTER (WHERE estado = 'fallida')
           FROM cola_de_letra WHERE tarea = ?1",
        [tarea.clave()],
        |f| Ok((f.get(0)?, f.get(1)?)),
    ))?;
    let mut s = bd(conn.prepare(&format!(
        "SELECT c.pista_id, p.titulo, coalesce(p.artista_nombre, ''),
                coalesce(p.portada_id, a.portada_id) IS NOT NULL, c.destino
           FROM cola_de_letra c JOIN pistas p ON p.id = c.pista_id
           LEFT JOIN albumes a ON a.id = p.album_id
          WHERE c.tarea = ?1 AND c.estado <> 'fallida'
          ORDER BY c.estado = 'en_curso' DESC, c.estado = 'espera',
                   c.prioridad DESC, {RAPIDAS}, c.solicitada_en, c.rowid
          LIMIT ?2"
    )))?;
    let cola = bd(s.query_map(params![tarea.clave(), CABEZA], |f| {
        Ok(EnColaPista {
            pista: f.get(0)?,
            titulo: f.get(1)?,
            artista: f.get(2)?,
            tiene_portada: f.get(3)?,
            destino: f.get(4)?,
        })
    }))?;
    Ok(ResumenCola {
        pausada: en_pausa,
        pendientes,
        fallidas,
        cola: bd(cola.collect())?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> BaseDeDatos {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, titulo, ruta, favorita) VALUES
                   (1, 'a', 'a.mp3', 0), (2, 'b', 'b.mp3', 1), (3, 'c', 'c.mp3', 0)",
            )
            .unwrap();
        db
    }

    const T: Tarea = Tarea::Traduccion;

    #[test]
    fn las_que_ya_tienen_karaoke_se_piden_aparte_y_van_delante() {
        let db = base();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO stems (pista_id, estado, instrumental, modelo) VALUES
                   (3, 'lista', 'v3-3.flac', 'm'), (2, 'pendiente', NULL, 'm')",
            )
            .unwrap();
        assert_eq!(pistas_de(&db, GrupoPistas::ConKaraoke), Ok(vec![3]));
        for t in [Tarea::Voces, T] {
            pedir(&db, t, &[1, 2, 3], "", false).unwrap();
        }
        let primera = |t| siguiente(&db, t).unwrap().map(|x| x.pista);
        assert_eq!(primera(Tarea::Voces), Some(3));
        assert_eq!(resumen(&db, Tarea::Voces).unwrap().cola[0].pista, 3);
        assert_eq!(primera(T), Some(1));
        // Pero lo que se está mirando sigue mandando.
        pedir(&db, Tarea::Voces, &[1], "", true).unwrap();
        assert_eq!(primera(Tarea::Voces), Some(1));
    }

    #[test]
    fn lo_que_se_mira_va_primero_y_no_lo_para_la_pausa() {
        let db = base();
        assert_eq!(pedir(&db, T, &[1, 2], "es", false), Ok(2));
        // Otra vez no entra dos veces, y otra tarea no se mezcla.
        assert_eq!(pedir(&db, T, &[1, 2], "es", false), Ok(0));
        assert_eq!(siguiente(&db, Tarea::Voces), Ok(None));
        let turno = |d: &BaseDeDatos| siguiente(d, T).unwrap().map(|t| t.pista);
        assert_eq!(turno(&db), Some(1));
        pedir(&db, T, &[3], "en", true).unwrap();
        assert_eq!(turno(&db), Some(3));
        pedir(&db, T, &[2], "es", true).unwrap();
        assert_eq!(turno(&db), Some(2));
        quitar(&db, T, 2, None).unwrap();
        quitar(&db, T, 3, Some("es")).unwrap();
        assert_eq!(turno(&db), Some(3));
        quitar(&db, T, 3, Some("en")).unwrap();
        pausar(&db, T, true).unwrap();
        assert_eq!(turno(&db), None);
        pedir(&db, T, &[1], "es", true).unwrap();
        assert_eq!(turno(&db), Some(1));
        let r = resumen(&db, T).unwrap();
        assert_eq!((r.pausada, r.pendientes, r.cola.len()), (true, 1, 1));
    }

    #[test]
    fn lo_fallido_se_reintenta_y_lo_cortado_vuelve() {
        let db = base();
        pedir(&db, T, &[1, 2, 3], "es", false).unwrap();
        let t = |pista| Turno {
            pista,
            destino: "es".into(),
        };
        marcar(&db, T, &t(1), Paso::Fallida, Some("X")).unwrap();
        marcar(&db, T, &t(2), Paso::EnCurso, None).unwrap();
        marcar(&db, T, &t(3), Paso::Espera, None).unwrap();
        assert_eq!(paso(&db, T, 1, "es"), Ok(Some(Paso::Fallida)));
        assert_eq!(siguiente(&db, T), Ok(None));
        assert_eq!(letra_lista(&db, 3), Ok(true));
        assert_eq!(letra_lista(&db, 1), Ok(false));
        assert_eq!(siguiente(&db, T), Ok(Some(t(3))));
        retomar(&db, T).unwrap();
        assert_eq!(resumen(&db, T).unwrap().fallidas, 1);
        vaciar(&db, T).unwrap();
        assert_eq!(resumen(&db, T).unwrap().pendientes, 0);
        assert_eq!(reintentar(&db, T), Ok(1));
        assert_eq!(siguiente(&db, T), Ok(Some(t(1))));
    }

    #[test]
    fn los_grupos_son_los_de_la_biblioteca() {
        let db = base();
        assert_eq!(pistas_de(&db, GrupoPistas::Favoritas), Ok(vec![2]));
        assert_eq!(pistas_de(&db, GrupoPistas::Biblioteca).unwrap().len(), 3);
        assert_eq!(pistas_de(&db, GrupoPistas::Pista { id: 9 }), Ok(vec![9]));
        // Una canción que ya no está no entra.
        assert_eq!(pedir(&db, T, &[9], "", true), Ok(0));
    }
}
