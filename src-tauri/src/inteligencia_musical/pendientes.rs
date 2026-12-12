//! La estructura de la biblioteca, en segundo plano.
//!
//! El DJ Privado la necesita para entrar y salir por frases y sincronizar, y
//! los mashups para componer; las dos la leen de la misma tabla
//! (`estructura_pistas`), por hash y versión. Aquí se calcula para lo que la
//! va a necesitar antes: primero las pistas de las sesiones del DJ más
//! recientes, después el resto de la biblioteca, de una en una, con una pausa
//! entre pistas y en el hilo de prioridad baja de las mediciones. Una pista que
//! no se puede leer se salta en esta pasada.

use std::path::PathBuf;
use std::time::Duration;

use rusqlite::params;

use super::estructura::{self, VERSION};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::reproductor::persistencia;

/// Cuántas pistas por pasada: el resto, en la siguiente vuelta del hilo.
const POR_PASADA: i64 = 24;

fn pendientes(db: &BaseDeDatos) -> NsResult<Vec<(i64, PathBuf, Option<String>)>> {
    let conn = db.conexion()?;
    let musica = persistencia::carpeta_musica(&conn)?;
    let mut s = conn
        .prepare(
            "SELECT p.id, p.ruta, p.sha256 FROM pistas p
             LEFT JOIN estructura_pistas e ON e.pista_id = p.id AND e.version = ?1
                  AND (p.sha256 IS NULL OR e.sha256 = p.sha256)
             LEFT JOIN (SELECT sp.pista_id, max(s.creada_en) AS reciente
                        FROM dj_sesion_pistas sp JOIN dj_sesiones s ON s.id = sp.sesion_id
                        GROUP BY sp.pista_id) d ON d.pista_id = p.id
             WHERE p.estado = 'biblioteca' AND e.pista_id IS NULL
             ORDER BY d.reciente IS NULL, d.reciente DESC, p.id DESC LIMIT ?2",
        )
        .map_err(|_| NsError::StorageFailure)?;
    let filas = s
        .query_map(params![VERSION, POR_PASADA], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(|_| NsError::StorageFailure)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(filas
        .into_iter()
        .map(|(id, r, sha)| {
            let r = PathBuf::from(r);
            let r = match &musica {
                Some(m) if r.is_relative() => m.join(r),
                _ => r,
            };
            (id, r, sha)
        })
        .collect())
}

/// Analiza una pasada de pendientes. Devuelve cuántas guardó.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn analizar(db: &BaseDeDatos, pausa: Duration) -> NsResult<usize> {
    let mut hechas = 0;
    for (id, ruta, sha) in pendientes(db)? {
        let sha = match sha.filter(|s| s.len() == 64) {
            Some(s) => s,
            None => match crate::mashup::servicio::sha_de(&ruta) {
                Ok(s) => s,
                Err(_) => continue,
            },
        };
        match estructura::analizar(&ruta) {
            Ok(e) => {
                crate::mashup::persistencia::guardar_estructura(db, id, &sha, &e)?;
                hechas += 1;
            }
            // Ilegible o silencio: se salta; el archivo puede volver.
            Err(_) => continue,
        }
        std::thread::sleep(pausa);
    }
    Ok(hechas)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::inteligencia_musical::estructura::pruebas::sintetica;

    #[test]
    fn primero_las_pistas_del_dj_y_una_sola_vez() {
        let d = std::env::temp_dir().join(format!("ns-pendientes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let db = BaseDeDatos::en_memoria().unwrap();
        let conn = db.conexion().unwrap();
        for id in 1..=3i64 {
            let y = sintetica(120.0, &[(8, &[261.6, 329.6, 392.0], 1.0)], 0.0);
            let r = d.join(format!("{id}.wav"));
            let _ = crate::audio::pruebas::wav(&r, 22_050, y.len(), |i, _| y[i]);
            conn.execute(
                "INSERT INTO pistas (id, titulo, ruta) VALUES (?1, 't', ?2)",
                params![id, r.to_string_lossy()],
            )
            .unwrap();
        }
        conn.execute_batch(
            "INSERT INTO dj_sesiones (id, peticion, motor_version) VALUES (1, 'x', 'v');
             INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (1, 0, 1);",
        )
        .unwrap();
        drop(conn);
        let orden: Vec<i64> = pendientes(&db).unwrap().into_iter().map(|p| p.0).collect();
        assert_eq!(orden, vec![1, 3, 2]);
        assert_eq!(analizar(&db, Duration::ZERO).unwrap(), 3);
        assert_eq!(analizar(&db, Duration::ZERO).unwrap(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }
}
