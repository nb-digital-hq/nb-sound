//! Un mashup como canción de la biblioteca.
//!
//! **Por qué una pista de verdad.** Un mashup terminado es música del usuario:
//! tiene que poder buscarse, ir a una playlist, marcarse como favorito, sonar en
//! el reproductor y llegar al teléfono. Exportar un WAV e importarlo después
//! perdería la relación con su origen. Aquí se da de alta como una fila más de
//! `pistas`, con su álbum (uno por mashup, con su portada dibujada), el artista
//! virtual [`ARTISTA`] y su letra compuesta; todo lo demás (búsqueda, playlists,
//! historial, sincronización con el móvil) ya funciona con cualquier pista.
//!
//! **Su archivo.** Un FLAC en la carpeta de datos (`mashups/biblioteca`), no en
//! la carpeta de la música: NB Sound no escribe en ella sin una acción
//! explícita. Es una copia sin pérdida del render, la mitad de grande que el WAV.
//!
//! **Idempotente.** Añadir dos veces el mismo mashup devuelve la misma pista. Si
//! el mashup se renombra, la pista y su álbum cambian de nombre con él. Si el
//! mashup se borra, la canción se queda: el usuario decidió guardarla.

use std::path::{Path, PathBuf};

use rusqlite::{params, OptionalExtension};

use crate::audio::decodificador::Decodificador;
use crate::audio::flac::EscritorFlac;
use crate::catalogo::portadas_red::{self, Imagen};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

/// El artista de todos los mashups: una identidad propia de NB Sound.
pub const ARTISTA: &str = "DJ MashUps";
const CLAVE_ARTISTA: &str = "dj mashups";
/// El género con el que se guardan: lo que los distingue en las listas.
pub const GENERO: &str = "Mashup";
/// El proveedor de la letra compuesta.
pub const PROVEEDOR_LETRA: &str = "nb_sound_mashup";

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló el alta de un mashup en la biblioteca");
        NsError::StorageFailure
    })
}

/// La carpeta de los mashups de la biblioteca.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> PathBuf {
    super::servicio::carpeta(rutas).join("biblioteca")
}

/// Si una ruta de pista es la de un mashup de la biblioteca.
#[must_use]
pub fn es_de_mashup(rutas: &Rutas, ruta: &Path) -> bool {
    let c = carpeta(rutas);
    ruta.starts_with(&c)
        || ruta
            .canonicalize()
            .ok()
            .zip(c.canonicalize().ok())
            .is_some_and(|(r, c)| r.starts_with(c))
}

/// Copia el WAV del render a FLAC por bloques, sin cargarlo entero.
fn a_flac(origen: &Path, destino: &Path) -> NsResult<(u64, f64)> {
    let mut d = Decodificador::abrir(origen, 0.0)?;
    let tasa = d.tasa;
    let parcial = destino.with_extension("flac.parcial");
    let mut e = EscritorFlac::crear(&parcial, tasa)?;
    let mut frames = Vec::with_capacity(65_536);
    let mut total = 0usize;
    let r = (|| -> NsResult<u64> {
        loop {
            frames.clear();
            if d.leer(&mut frames, 65_536)? == 0 {
                break;
            }
            total += frames.len();
            let a: Vec<f32> = frames.iter().map(|f| f.left).collect();
            let b: Vec<f32> = frames.iter().map(|f| f.right).collect();
            e.escribir(&a, &b)?;
        }
        e.terminar()
    })();
    match r {
        Ok(bytes) => {
            std::fs::rename(&parcial, destino).map_err(|_| {
                let _ = std::fs::remove_file(&parcial);
                NsError::StorageFailure
            })?;
            Ok((bytes, total as f64 / f64::from(tasa)))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&parcial);
            Err(e)
        }
    }
}

/// Lo que hace falta del mashup para darlo de alta.
struct Datos {
    titulo: String,
    archivo: String,
    semilla: i64,
    plan: Option<super::compositor::Plan>,
    letra: Option<String>,
    pista_id: Option<i64>,
}

fn datos(db: &BaseDeDatos, id: i64) -> NsResult<Datos> {
    let conn = db.conexion()?;
    type Fila = (
        String,
        Option<String>,
        i64,
        Option<String>,
        Option<String>,
        Option<i64>,
    );
    let fila: Option<Fila> = bd(conn
        .query_row(
            "SELECT titulo, archivo, semilla, plan, letra, pista_id FROM mashups
                 WHERE id = ?1 AND estado = 'lista'",
            [id],
            |f| {
                Ok((
                    f.get(0)?,
                    f.get(1)?,
                    f.get(2)?,
                    f.get(3)?,
                    f.get(4)?,
                    f.get(5)?,
                ))
            },
        )
        .optional())?;
    let (titulo, archivo, semilla, plan, letra, pista_id) = fila.ok_or(NsError::InvalidInput)?;
    Ok(Datos {
        titulo,
        archivo: archivo.ok_or(NsError::InvalidInput)?,
        semilla,
        plan: plan.and_then(|p| serde_json::from_str(&p).ok()),
        letra,
        pista_id,
    })
}

/// La energía por frase del plan: lo que dibuja la portada.
fn energias(plan: Option<&super::compositor::Plan>) -> (Vec<f32>, u32) {
    let Some(p) = plan else {
        return (Vec::new(), 0);
    };
    let mut v: Vec<(u32, f32)> = Vec::new();
    for c in &p.capas {
        let peso = match c.material {
            super::compositor::Material::Bateria => 0.15,
            super::compositor::Material::Voz => 0.25,
            _ => 0.6,
        };
        match v.iter_mut().find(|(d, _)| *d == c.destino) {
            Some((_, e)) => *e += peso,
            None => v.push((c.destino, peso)),
        }
    }
    v.sort_by_key(|(d, _)| *d);
    (
        v.into_iter().map(|(_, e)| e.min(1.0)).collect(),
        p.pistas_reconocibles().len() as u32,
    )
}

/// Añade el mashup `id` a la biblioteca y devuelve su pista. Si ya estaba,
/// devuelve la misma.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si el mashup no está listo; los de la copia del
/// audio y de la base.
pub fn anadir(db: &BaseDeDatos, rutas: &Rutas, id: i64) -> NsResult<i64> {
    let d = datos(db, id)?;
    if let Some(p) = d.pista_id {
        let existe: bool = bd(db.conexion()?.query_row(
            "SELECT EXISTS (SELECT 1 FROM pistas WHERE id = ?1)",
            [p],
            |f| f.get(0),
        ))?;
        if existe {
            return Ok(p);
        }
    }
    let origen = super::servicio::carpeta(rutas).join(&d.archivo);
    let dir = carpeta(rutas);
    std::fs::create_dir_all(&dir).map_err(|_| NsError::StorageFailure)?;
    let destino = dir.join(format!("{id}.flac"));
    let (bytes, duracion) = a_flac(&origen, &destino)?;
    // La huella que el teléfono comprueba (`x-nb-sound-hash`), no el SHA-256 entero.
    let sha = crate::catalogo::duplicados::huella_de_archivo(&destino)?;
    let (e, canciones) = energias(d.plan.as_ref());
    let portada = super::portada::generar(d.semilla, &e, canciones)?;
    let portada_id = portadas_red::guardar(
        db,
        rutas,
        &Imagen {
            bytes: portada,
            ancho: super::portada::LADO,
            alto: super::portada::LADO,
            mime: "image/jpeg",
            origen: "nb_sound",
        },
    )?;
    let r = (|| -> NsResult<i64> {
        let mut conn = db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        bd(tx.execute(
            "INSERT INTO artistas (nombre, clave, id) VALUES (?1, ?2, ?3) ON CONFLICT (clave) DO NOTHING",
            params![ARTISTA, CLAVE_ARTISTA, db::numero_nuevo(&tx, db::Entidad::Artista)?],
        ))?;
        let artista: i64 = bd(tx.query_row(
            "SELECT id FROM artistas WHERE clave = ?1",
            [CLAVE_ARTISTA],
            |f| f.get(0),
        ))?;
        // Un álbum por mashup: su portada es la suya y renombrar uno no
        // renombra otro.
        let clave_album = format!("mashup-{id}");
        bd(tx.execute(
            "INSERT INTO albumes (artista_id, titulo, clave, tipo, anio, portada_id, id)
             VALUES (?1, ?2, ?3, 'Single', CAST(strftime('%Y', 'now') AS INTEGER), ?4, ?5)
             ON CONFLICT (artista_id, clave) DO UPDATE SET titulo = excluded.titulo,
                 portada_id = excluded.portada_id",
            params![
                artista,
                d.titulo,
                clave_album,
                portada_id,
                db::numero_nuevo(&tx, db::Entidad::Album)?
            ],
        ))?;
        let album: i64 = bd(tx.query_row(
            "SELECT id FROM albumes WHERE artista_id = ?1 AND clave = ?2",
            params![artista, clave_album],
            |f| f.get(0),
        ))?;
        let ruta = destino.to_string_lossy().into_owned();
        bd(tx.execute(
            "INSERT INTO pistas (album_id, artista_id, titulo, artista_nombre, album_titulo, numero,
                 duracion_seg, anio, genero, ruta, tamano, sha256, portada_id, verificada, id)
             VALUES (?1, ?2, ?3, ?4, ?3, 1, ?5, CAST(strftime('%Y', 'now') AS INTEGER), ?6, ?7, ?8,
                 ?9, ?10, 1, ?11)
             ON CONFLICT (ruta) DO UPDATE SET titulo = excluded.titulo, duracion_seg = excluded.duracion_seg,
                 tamano = excluded.tamano, sha256 = excluded.sha256, portada_id = excluded.portada_id",
            params![
                album,
                artista,
                d.titulo,
                ARTISTA,
                duracion,
                GENERO,
                ruta,
                bytes as i64,
                sha,
                portada_id,
                db::numero_nuevo(&tx, db::Entidad::Pista)?
            ],
        ))?;
        let pista: i64 = bd(
            tx.query_row("SELECT id FROM pistas WHERE ruta = ?1", [&ruta], |f| {
                f.get(0)
            }),
        )?;
        if let Some(l) = d.letra.as_deref().filter(|l| !l.trim().is_empty()) {
            bd(tx.execute(
                "INSERT INTO letras (pista_id, sincronizadas, proveedor) VALUES (?1, ?2, ?3)
                 ON CONFLICT (pista_id) DO UPDATE SET sincronizadas = excluded.sincronizadas,
                     proveedor = excluded.proveedor, obtenidas_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
                params![pista, l, PROVEEDOR_LETRA],
            ))?;
        }
        bd(tx.execute(
            "UPDATE mashups SET pista_id = ?2 WHERE id = ?1",
            params![id, pista],
        ))?;
        bd(tx.commit())?;
        Ok(pista)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&destino);
    }
    let pista = r?;
    tracing::info!(mashup = id, pista, "mashup añadido a la biblioteca");
    Ok(pista)
}

/// Lleva un título nuevo del mashup a su pista y a su álbum, dentro de la
/// transacción de quien renombra.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub(crate) fn renombrar_en(tx: &rusqlite::Transaction<'_>, id: i64, titulo: &str) -> NsResult<()> {
    let pista: Option<i64> = bd(tx
        .query_row("SELECT pista_id FROM mashups WHERE id = ?1", [id], |f| {
            f.get(0)
        })
        .optional())?
    .flatten();
    let Some(pista) = pista else {
        return Ok(());
    };
    bd(tx.execute(
        "UPDATE pistas SET titulo = ?2, album_titulo = ?2,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
        params![pista, titulo],
    ))?;
    bd(tx.execute(
        "UPDATE albumes SET titulo = ?2 WHERE id = (SELECT album_id FROM pistas WHERE id = ?1)",
        params![pista, titulo],
    ))?;
    Ok(())
}

/// El mashup de una pista de la biblioteca, si lo es.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn de_pista(db: &BaseDeDatos, pista: i64) -> NsResult<Option<i64>> {
    bd(db
        .conexion()?
        .query_row("SELECT id FROM mashups WHERE pista_id = ?1", [pista], |f| {
            f.get(0)
        })
        .optional())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mashup::compositor::pruebas::biblioteca;
    use crate::mashup::compositor::{componer, Estilo, Peticion};
    use crate::mashup::persistencia::{self, crear, renombrar, terminar, PeticionMashup};
    use crate::mashup::render::Metricas;

    #[test]
    fn un_mashup_listo_entra_una_vez_en_la_biblioteca_con_su_artista_su_portada_y_su_letra() {
        let dir = std::env::temp_dir().join(format!("ns-mashup-bib-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let carpeta_m = super::super::servicio::carpeta(&rutas);
        std::fs::create_dir_all(&carpeta_m).unwrap();
        let tono: Vec<f32> = (0..44_100).map(|i| (i as f32 * 0.05).sin() * 0.3).collect();
        crate::karaoke::escribir_wav(&carpeta_m.join("1.wav"), &tono, &tono).unwrap();
        let f = biblioteca(6, true);
        let plan = componer(
            &f,
            &Peticion {
                duracion_seg: 120,
                canciones: 4,
                estilo: Estilo::Equilibrado,
                semilla: 1,
            },
        )
        .unwrap();
        let p = PeticionMashup {
            duracion_seg: 120,
            canciones: 4,
            estilo: Estilo::Equilibrado,
            semilla: Some(1),
            pistas: vec![],
            playlist_id: None,
        };
        let id = crear(&db, "Viaje de House", &p, 1, 3).unwrap();
        assert_eq!(id, 1);
        let met = Metricas {
            duracion_seg: 1.0,
            lufs: -14.0,
            pico_dbfs: -1.0,
            recortes: 0,
            salto_max: 0.0,
            silencio_max_seg: 0.0,
            capas: 1,
            segundos_render: 1.0,
            acumulador_max_seg: 1.0,
            pico_verdadero_dbtp: -1.0,
        };
        terminar(&db, id, &plan, "1.wav", 10, &met, &[]).unwrap();
        persistencia::guardar_letra(
            &db,
            id,
            Some("[00:01.00]hola\n[00:02.00]\n"),
            &serde_json::json!([]),
        )
        .unwrap();
        // Sin haber terminado no se puede.
        let pendiente = crear(&db, "Otro", &p, 2, 3).unwrap();
        assert_eq!(anadir(&db, &rutas, pendiente), Err(NsError::InvalidInput));

        let pista = anadir(&db, &rutas, id).unwrap();
        assert_eq!(anadir(&db, &rutas, id).unwrap(), pista);
        let conn = db.conexion().unwrap();
        let (titulo, artista, genero, portada, ruta): (
            String,
            String,
            String,
            Option<i64>,
            String,
        ) = conn
            .query_row(
                "SELECT titulo, artista_nombre, genero, portada_id, ruta FROM pistas WHERE id = ?1",
                [pista],
                |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?)),
            )
            .unwrap();
        assert_eq!(
            (titulo.as_str(), artista.as_str(), genero.as_str()),
            ("Viaje de House", ARTISTA, GENERO)
        );
        assert!(portada.is_some());
        assert!(Path::new(&ruta).is_file() && ruta.ends_with(".flac"));
        let n: i64 = conn
            .query_row("SELECT count(*) FROM pistas", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 1);
        let letra: String = conn
            .query_row(
                "SELECT sincronizadas FROM letras WHERE pista_id = ?1",
                [pista],
                |f| f.get(0),
            )
            .unwrap();
        assert!(letra.contains("hola"));
        drop(conn);
        assert_eq!(de_pista(&db, pista).unwrap(), Some(id));
        // Renombrar el mashup renombra la canción y su álbum.
        renombrar(&db, id, "Mi mezcla").unwrap();
        let (t, a): (String, String) = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT p.titulo, a.titulo FROM pistas p JOIN albumes a ON a.id = p.album_id WHERE p.id = ?1",
                [pista],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!((t.as_str(), a.as_str()), ("Mi mezcla", "Mi mezcla"));
        assert!(es_de_mashup(&rutas, Path::new(&ruta)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
