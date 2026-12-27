//! Migraciones de esquema.
//!
//! La base vive en la máquina del usuario: si una migración falla, esa persona
//! pierde su biblioteca. De ahí las reglas, las mismas que NB Books
//! (`src-tauri/src/db/migrations.rs`):
//!
//! 1. **Embebidas en el binario** con `include_str!`.
//! 2. **Transaccionales:** cada una se aplica entera o no se aplica.
//! 3. **Solo hacia adelante.**
//! 4. **Respaldo previo** antes de tocar una base con datos.
//! 5. Una versión antigua que encuentra una base más nueva **se niega a operar**.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::{NsError, NsResult};

#[derive(Clone, Copy)]
struct Migracion {
    version: u32,
    nombre: &'static str,
    sql: &'static str,
}

/// En orden estricto. **Nunca se edita una entrada publicada**: un error en una
/// migración aplicada se corrige con una migración nueva.
const MIGRACIONES: &[Migracion] = &[
    Migracion {
        version: 1,
        nombre: "metadatos de la instalación",
        sql: include_str!("../../migrations/V1__instalacion.sql"),
    },
    Migracion {
        version: 2,
        nombre: "catálogo",
        sql: include_str!("../../migrations/V2__catalogo.sql"),
    },
    Migracion {
        version: 3,
        nombre: "uso",
        sql: include_str!("../../migrations/V3__uso.sql"),
    },
    Migracion {
        version: 4,
        nombre: "análisis resumido",
        sql: include_str!("../../migrations/V4__analisis.sql"),
    },
    Migracion {
        version: 5,
        nombre: "sincronización con el móvil",
        sql: include_str!("../../migrations/V5__sincronizacion.sql"),
    },
    Migracion {
        version: 6,
        nombre: "karaoke y DJ",
        sql: include_str!("../../migrations/V6__karaoke_y_dj.sql"),
    },
    Migracion {
        version: 7,
        nombre: "búsqueda",
        sql: include_str!("../../migrations/V7__busqueda.sql"),
    },
    Migracion {
        version: 8,
        nombre: "sonoridad",
        sql: include_str!("../../migrations/V8__sonoridad.sql"),
    },
    Migracion {
        version: 9,
        nombre: "importacion",
        sql: include_str!("../../migrations/V9__importacion.sql"),
    },
    Migracion {
        version: 10,
        nombre: "forma de onda",
        sql: include_str!("../../migrations/V10__forma_de_onda.sql"),
    },
    Migracion {
        version: 11,
        nombre: "completar en segundo plano",
        sql: include_str!("../../migrations/V11__completar_fondo.sql"),
    },
    Migracion {
        version: 12,
        nombre: "revisión de recursos compartidos",
        sql: include_str!("../../migrations/V12__revision_de_recursos.sql"),
    },
    Migracion {
        version: 13,
        nombre: "mashups",
        sql: include_str!("../../migrations/V13__mashups.sql"),
    },
    Migracion {
        version: 14,
        nombre: "interpretación musical",
        sql: include_str!("../../migrations/V14__interpretacion.sql"),
    },
    Migracion {
        version: 15,
        nombre: "inteligencia lírica",
        sql: include_str!("../../migrations/V15__inteligencia_lirica.sql"),
    },
    Migracion {
        version: 16,
        nombre: "radio",
        sql: include_str!("../../migrations/V16__radio.sql"),
    },
    Migracion {
        version: 17,
        nombre: "traducciones de letras",
        sql: include_str!("../../migrations/V17__traducciones.sql"),
    },
    Migracion {
        version: 18,
        nombre: "estudio",
        sql: include_str!("../../migrations/V18__estudio.sql"),
    },
    Migracion {
        version: 19,
        nombre: "modo músico",
        sql: include_str!("../../migrations/V19__musico.sql"),
    },
    Migracion {
        version: 20,
        nombre: "concierto",
        sql: include_str!("../../migrations/V20__concierto.sql"),
    },
    Migracion {
        version: 21,
        nombre: "versiones_ocultas",
        sql: include_str!("../../migrations/V21__versiones_ocultas.sql"),
    },
    Migracion {
        version: 22,
        nombre: "creditos",
        sql: include_str!("../../migrations/V22__creditos.sql"),
    },
    Migracion {
        version: 23,
        nombre: "concierto_rostros",
        sql: include_str!("../../migrations/V23__concierto_rostros.sql"),
    },
    Migracion {
        version: 24,
        nombre: "traducciones_y_colas",
        sql: include_str!("../../migrations/V24__traducciones_y_colas.sql"),
    },
    Migracion {
        version: 25,
        nombre: "sin_artista",
        sql: include_str!("../../migrations/V25__sin_artista.sql"),
    },
];

/// Para las pruebas que simulan una base antigua a partir de una actual: lo
/// que V14 añade, quitado, para que V14 se pueda volver a aplicar. Empieza
/// por lo de V16 y V15 (sus tablas, que se llevan sus disparadores): una base
/// anterior a V14 tampoco lo tiene.
#[cfg(test)]
pub(crate) const DESHACER_V14: &str = "
    DROP TABLE IF EXISTS cola_de_letra;
    DROP TABLE IF EXISTS traducciones;
    DROP TABLE IF EXISTS concierto_rostros;
    DROP TABLE IF EXISTS quien_canta;
    DROP TABLE IF EXISTS creditos_busqueda;
    DROP TABLE IF EXISTS creditos;
    DROP TABLE IF EXISTS estudio_salidas;
    DROP TABLE IF EXISTS concierto_bandas;
    DROP TABLE IF EXISTS musico_cola;
    DROP TABLE IF EXISTS musico_correcciones;
    DROP TABLE IF EXISTS estudio_reglas;
    DROP TABLE IF EXISTS estudio_guardados;
    DROP TABLE IF EXISTS versiones;
    DROP TABLE IF EXISTS letras_traducciones;
    DROP TABLE IF EXISTS radio_vivo_guardadas;
    DROP TABLE IF EXISTS radio_vivo_favoritas;
    DROP TABLE IF EXISTS emisora_pistas;
    DROP TABLE IF EXISTS emisoras;
    DROP TABLE IF EXISTS letras_tiempos;
    DROP TABLE IF EXISTS letras_preparacion;
    DROP TRIGGER IF EXISTS letras_sync_al_insertar;
    DROP TRIGGER IF EXISTS letras_sync_al_cambiar;
    DROP TRIGGER IF EXISTS dj_actuaciones_sync;
    DROP TRIGGER IF EXISTS dj_actuaciones_sync_alta;
    DROP TRIGGER IF EXISTS dj_sesion_pista_perdida;
    DROP TRIGGER IF EXISTS playlist_dj_sin_altas;
    DROP TRIGGER IF EXISTS playlist_dj_sin_bajas;
    DROP TRIGGER IF EXISTS playlist_dj_sin_orden;
    DROP TABLE IF EXISTS dj_actuaciones;
    DROP TABLE IF EXISTS dj_replanificar;
    DROP TABLE IF EXISTS dj_escritura;
    DROP INDEX IF EXISTS playlists_por_sesion_dj;
    ALTER TABLE playlists DROP COLUMN dj_sesion_id;
    ALTER TABLE dj_sesion_pistas DROP COLUMN interpretacion;
    ALTER TABLE dj_sesiones DROP COLUMN titulo;
    ALTER TABLE dj_sesiones DROP COLUMN titulo_propio;
    ALTER TABLE dj_sesiones DROP COLUMN descripcion;
    ALTER TABLE dj_sesiones DROP COLUMN revision;
    ALTER TABLE rasgos DROP COLUMN tempo_version;
    ALTER TABLE rasgos DROP COLUMN tempo_confianza;
    ALTER TABLE rasgos DROP COLUMN tempo_alternativo;
    ALTER TABLE rasgos DROP COLUMN tempo_ambiguo;
";

/// Versión de esquema aplicada (`PRAGMA user_version`).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede leer.
pub fn version_actual(conn: &Connection) -> NsResult<u32> {
    conn.query_row("PRAGMA user_version", [], |f| f.get::<_, i64>(0))
        .map(|v| v.max(0) as u32)
        .map_err(|_| NsError::StorageFailure)
}

/// La versión de esquema que deja esta compilación: la de su última migración.
#[must_use]
pub fn version_esperada() -> u32 {
    MIGRACIONES.last().map_or(0, |m| m.version)
}

/// Aplica las migraciones pendientes. `ruta` es la del archivo, para el
/// respaldo; `None` en las bases en memoria de las pruebas.
///
/// # Errors
///
/// - [`NsError::SchemaMismatch`] si la base es más nueva que esta versión, o si
///   una migración dejó referencias rotas.
/// - [`NsError::StorageFailure`] si una migración falla; se revierte y el
///   respaldo queda en disco.
pub fn aplicar_pendientes(conn: &mut Connection, ruta: Option<&Path>) -> NsResult<u32> {
    aplicar(conn, ruta, MIGRACIONES)
}

/// El motor, con la lista como parámetro para poder probar con listas sintéticas
/// las propiedades que importan (reversión, salto de versiones, respaldo).
fn aplicar(conn: &mut Connection, ruta: Option<&Path>, migraciones: &[Migracion]) -> NsResult<u32> {
    let actual = version_actual(conn)?;
    let objetivo = migraciones.last().map_or(0, |m| m.version);

    if actual > objetivo {
        tracing::error!(
            esquema_actual = actual,
            esquema_soportado = objetivo,
            "la base de datos es más nueva que esta versión de la aplicación"
        );
        return Err(NsError::SchemaMismatch);
    }
    if actual == objetivo {
        return Ok(actual);
    }
    if actual > 0 {
        if let Some(ruta) = ruta {
            respaldar(conn, ruta, actual)?;
        }
    }

    // Las claves foráneas se apagan alrededor de las migraciones y no dentro:
    // reconstruir una tabla con ellas encendidas dispara los `ON DELETE CASCADE`
    // de quien la referencia y borra hijos en silencio (lo midió NB Books). El
    // `PRAGMA` no hace nada dentro de una transacción, por eso va aquí, y la
    // comprobación de después convierte cualquier daño en un error ruidoso.
    conn.pragma_update(None, "foreign_keys", "OFF")
        .map_err(|_| NsError::StorageFailure)?;
    let resultado = aplicar_en_orden(conn, migraciones, actual);
    let reencendido = conn
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|_| NsError::StorageFailure);
    resultado?;
    reencendido?;
    comprobar_referencias(conn)?;

    tracing::info!(esquema = objetivo, "esquema actualizado");
    Ok(objetivo)
}

fn aplicar_en_orden(conn: &mut Connection, migraciones: &[Migracion], actual: u32) -> NsResult<()> {
    for m in migraciones.iter().filter(|m| m.version > actual) {
        tracing::info!(
            version = m.version,
            nombre = m.nombre,
            "aplicando migración"
        );
        let tx = super::transaccion_de_escritura(conn)?;
        tx.execute_batch(m.sql).map_err(|error| {
            tracing::error!(version = m.version, error = %error, "la migración falló; se revierte");
            NsError::StorageFailure
        })?;
        // `user_version` no admite parámetros ligados.
        tx.pragma_update(None, "user_version", m.version)
            .map_err(|_| NsError::StorageFailure)?;
        tx.commit().map_err(|_| NsError::StorageFailure)?;
    }
    Ok(())
}

fn comprobar_referencias(conn: &Connection) -> NsResult<()> {
    let violaciones: i64 = conn
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |f| {
            f.get(0)
        })
        .map_err(|_| NsError::StorageFailure)?;
    if violaciones > 0 {
        tracing::error!(violaciones, "una migración dejó referencias rotas");
        return Err(NsError::SchemaMismatch);
    }
    Ok(())
}

/// Copia de seguridad antes de migrar, con `VACUUM INTO`: ve la base entera,
/// incluido lo que aún está en el `-wal` (una copia del archivo no lo vería, que
/// es el error que NB Books encontró en la suya). Se escribe aparte y se renombra
/// al terminar, así que un respaldo a medias nunca sustituye a uno entero.
fn respaldar(conn: &Connection, ruta: &Path, desde: u32) -> NsResult<()> {
    let mut destino = ruta.as_os_str().to_owned();
    destino.push(format!(".v{desde}.respaldo"));
    let destino = PathBuf::from(destino);
    let mut parcial = destino.as_os_str().to_owned();
    parcial.push(".parcial");
    let parcial = PathBuf::from(parcial);
    let _ = std::fs::remove_file(&parcial);

    conn.execute("VACUUM INTO ?1", [parcial.to_string_lossy()])
        .map_err(|error| {
            let _ = std::fs::remove_file(&parcial);
            tracing::error!(error = %error, "no se pudo crear el respaldo previo a la migración");
            NsError::StorageFailure
        })?;
    std::fs::rename(&parcial, &destino).map_err(|error| {
        let _ = std::fs::remove_file(&parcial);
        tracing::error!(error = %error, "no se pudo dejar en su sitio el respaldo");
        NsError::StorageFailure
    })?;
    tracing::info!(
        desde_version = desde,
        respaldo = %crate::telemetry::redact_path(&destino),
        "respaldo previo a la migración creado"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNA: &[Migracion] = &[Migracion {
        version: 1,
        nombre: "una",
        sql: "CREATE TABLE a (x INTEGER) STRICT;",
    }];
    const DOS: &[Migracion] = &[
        Migracion {
            version: 1,
            nombre: "una",
            sql: "CREATE TABLE a (x INTEGER) STRICT;",
        },
        Migracion {
            version: 2,
            nombre: "dos",
            sql: "ALTER TABLE a ADD COLUMN y TEXT;",
        },
    ];
    const ROTA: &[Migracion] = &[
        Migracion {
            version: 1,
            nombre: "una",
            sql: "CREATE TABLE a (x INTEGER) STRICT;",
        },
        Migracion {
            version: 2,
            nombre: "rota",
            sql: "INSERT INTO a VALUES (1); ESTO NO ES SQL;",
        },
    ];

    fn temporal(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ns-mig-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("carpeta");
        dir
    }

    #[test]
    fn las_migraciones_reales_se_aplican_y_son_idempotentes() {
        let mut conn = Connection::open_in_memory().unwrap();
        let v = aplicar_pendientes(&mut conn, None).unwrap();
        assert_eq!(v, MIGRACIONES.last().unwrap().version);
        assert_eq!(aplicar_pendientes(&mut conn, None).unwrap(), v);
    }

    #[test]
    fn una_migracion_que_falla_no_deja_nada_a_medias() {
        let mut conn = Connection::open_in_memory().unwrap();
        aplicar(&mut conn, None, UNA).unwrap();
        assert!(aplicar(&mut conn, None, ROTA).is_err());
        assert_eq!(version_actual(&conn).unwrap(), 1);
        let filas: i64 = conn
            .query_row("SELECT count(*) FROM a", [], |f| f.get(0))
            .unwrap();
        assert_eq!(filas, 0, "el INSERT de la migración rota se revirtió");
    }

    #[test]
    fn una_base_mas_nueva_se_rechaza() {
        let mut conn = Connection::open_in_memory().unwrap();
        aplicar(&mut conn, None, DOS).unwrap();
        assert_eq!(aplicar(&mut conn, None, UNA), Err(NsError::SchemaMismatch));
    }

    #[test]
    fn migrar_una_base_con_datos_deja_un_respaldo_legible() {
        let dir = temporal("respaldo");
        let ruta = dir.join("base.sqlite");
        let mut conn = Connection::open(&ruta).unwrap();
        aplicar(&mut conn, Some(&ruta), UNA).unwrap();
        conn.execute("INSERT INTO a VALUES (42)", []).unwrap();
        aplicar(&mut conn, Some(&ruta), DOS).unwrap();
        let respaldo = Connection::open(dir.join("base.sqlite.v1.respaldo")).unwrap();
        let x: i64 = respaldo
            .query_row("SELECT x FROM a", [], |f| f.get(0))
            .unwrap();
        assert_eq!(x, 42);
        assert!(!dir.join("base.sqlite.v1.respaldo.parcial").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_referencia_rota_tras_migrar_es_un_error() {
        let mut conn = Connection::open_in_memory().unwrap();
        const HUERFANA: &[Migracion] = &[Migracion {
            version: 1,
            nombre: "huérfana",
            sql: "CREATE TABLE p (id INTEGER PRIMARY KEY) STRICT;
                  CREATE TABLE h (p INTEGER REFERENCES p(id)) STRICT;
                  INSERT INTO h VALUES (7);",
        }];
        assert_eq!(
            aplicar(&mut conn, None, HUERFANA),
            Err(NsError::SchemaMismatch)
        );
    }

    #[test]
    fn v13_conserva_las_sesiones_del_dj_y_su_historial() {
        // Una base en V12 con una sesión del DJ y sus pistas: tras V13 (mashups)
        // todo sigue igual y se puede añadir un mashup al lado.
        let mut conn = Connection::open_in_memory().unwrap();
        let hasta_12: Vec<Migracion> = MIGRACIONES
            .iter()
            .filter(|m| m.version <= 12)
            .cloned()
            .collect();
        aplicar(&mut conn, None, &hasta_12).unwrap();
        conn.execute_batch(
            "INSERT INTO pistas (id, titulo, artista_nombre, ruta) VALUES (1, 't', 'a', 'r');
             INSERT INTO dj_sesiones (id, peticion, motor_version, estado) VALUES (5, 'algo tranquilo', 'v', 'terminada');
             INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (5, 0, 1);",
        )
        .unwrap();
        assert_eq!(
            aplicar_pendientes(&mut conn, None).unwrap(),
            version_esperada()
        );
        let (p, n): (String, i64) = conn
            .query_row(
                "SELECT s.peticion, (SELECT count(*) FROM dj_sesion_pistas WHERE sesion_id = s.id)
                 FROM dj_sesiones s WHERE id = 5",
                [],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!((p.as_str(), n), ("algo tranquilo", 1));
        conn.execute(
            "INSERT INTO mashups (titulo, peticion, semilla, version) VALUES ('m', '{}', 1, 1)",
            [],
        )
        .unwrap();
        // Una lista sin archivo es imposible.
        assert!(conn
            .execute("UPDATE mashups SET estado = 'lista' WHERE titulo = 'm'", [])
            .is_err());
    }

    fn hasta(version: u32) -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        let lista: Vec<Migracion> = MIGRACIONES
            .iter()
            .filter(|m| m.version <= version)
            .copied()
            .collect();
        aplicar(&mut conn, None, &lista).unwrap();
        conn
    }

    #[test]
    fn v14_conserva_los_mashups_y_las_sesiones_y_reanuda_lo_cortado() {
        let mut conn = hasta(13);
        conn.execute_batch(
            "INSERT INTO pistas (id, titulo, artista_nombre, ruta) VALUES (1, 't', 'a', 'r');
             INSERT INTO mashups (id, titulo, peticion, semilla, version, estado, plan, archivo, duracion_seg)
                 VALUES (3, 'Mashup 1', '{}', 9, 3, 'lista', '{}', '3.wav', 60.5);
             INSERT INTO mashups (id, titulo, peticion, semilla, version, estado)
                 VALUES (4, 'Mashup 2', '{}', 10, 3, 'fallida');
             INSERT INTO mashup_pistas (mashup_id, orden, pista_id, titulo, artista)
                 VALUES (3, 0, 1, 't', 'a');
             INSERT INTO dj_sesiones (id, peticion, motor_version, estado) VALUES (5, 'algo', 'v', 'lista');
             INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (5, 0, 1);",
        )
        .unwrap();
        aplicar_pendientes(&mut conn, None).unwrap();
        let (titulo, estado, fraccion, semilla): (String, String, f64, i64) = conn
            .query_row(
                "SELECT titulo, estado, fraccion, semilla FROM mashups WHERE id = 3",
                [],
                |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
            )
            .unwrap();
        assert_eq!(
            (titulo.as_str(), estado.as_str(), fraccion, semilla),
            ("Mashup 1", "lista", 1.0, 9)
        );
        let hijos: i64 = conn
            .query_row(
                "SELECT count(*) FROM mashup_pistas WHERE mashup_id = 3",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(hijos, 1);
        // El estado nuevo existe y el viejo sigue valiendo.
        conn.execute(
            "UPDATE mashups SET estado = 'interrumpida' WHERE id = 4",
            [],
        )
        .unwrap();
        let revision: i64 = conn
            .query_row("SELECT revision FROM dj_sesiones WHERE id = 5", [], |f| {
                f.get(0)
            })
            .unwrap();
        assert_eq!(revision, 1);
    }

    #[test]
    fn v14_protege_las_playlists_del_dj_sin_romper_las_cascadas() {
        let conn = hasta(14);
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO pistas (id, titulo, artista_nombre, ruta) VALUES
                 (1, 'a', 'x', 'a'), (2, 'b', 'x', 'b'), (3, 'c', 'x', 'c');
             INSERT INTO dj_sesiones (id, peticion, motor_version, estado) VALUES (5, 'algo', 'v', 'lista');
             INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (5, 0, 1), (5, 1, 2);
             INSERT INTO playlists (id, nombre, dj_sesion_id) VALUES (7, 'Sesión', 5);
             UPDATE dj_escritura SET abierta = 1;
             INSERT INTO playlist_pistas (playlist_id, pista_id, posicion) VALUES (7, 1, 0), (7, 2, 1);
             UPDATE dj_escritura SET abierta = 0;",
        )
        .unwrap();
        let rechazo = |sql: &str| {
            let e = conn.execute(sql, []).unwrap_err().to_string();
            assert!(e.contains("playlist_dj_protegida"), "{sql}: {e}");
        };
        rechazo("INSERT INTO playlist_pistas (playlist_id, pista_id, posicion) VALUES (7, 3, 2)");
        rechazo("DELETE FROM playlist_pistas WHERE playlist_id = 7 AND pista_id = 1");
        rechazo("UPDATE playlist_pistas SET posicion = 5 WHERE playlist_id = 7 AND pista_id = 1");
        // Borrar la pista de la biblioteca sí se puede: la cascada la saca de la
        // playlist y la sesión la apunta para replanificar.
        conn.execute("DELETE FROM pistas WHERE id = 2", []).unwrap();
        let en_playlist: i64 = conn
            .query_row(
                "SELECT count(*) FROM playlist_pistas WHERE playlist_id = 7",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(en_playlist, 1);
        let apuntada: (i64, i64) = conn
            .query_row(
                "SELECT posicion, pista_id FROM dj_replanificar WHERE sesion_id = 5",
                [],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!(apuntada, (1, 2));
        // Y borrar la playlist entera también.
        conn.execute("DELETE FROM playlists WHERE id = 7", [])
            .unwrap();
    }
}
