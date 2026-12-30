//! Las versiones de una canción: su cola y su sitio en la biblioteca.
//!
//! Un hilo de prioridad baja crea una cada vez. La cola está en la base: si la
//! aplicación se cierra a medias, al volver sigue. Las cuatro pistas salen de la
//! misma caché que usan el karaoke y los mashups, así que una canción se separa
//! una sola vez.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use super::receta::{Estilo, Receta};
use super::render::{self, Stems};
use crate::audio::flac::EscritorFlac;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::karaoke::{self, Estereo, STEMS, TASA};
use crate::mashup::stems::{self, CacheStems};
use crate::paths::Rutas;

/// Versiones que se enseñan de una vez.
pub const MAX_LISTA: usize = 500;
/// Canciones con versiones que se enseñan de una vez.
pub const MAX_CANCIONES: usize = 5000;
/// Canciones de una sola petición.
pub const MAX_LOTE: usize = 500;

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la base de versiones");
        NsError::StorageFailure
    })
}

/// La carpeta del audio de las versiones.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> PathBuf {
    rutas.datos.join("estudio")
}

/// Si una ruta de pista es la de una versión.
#[must_use]
pub fn es_de_version(rutas: &Rutas, ruta: &Path) -> bool {
    ruta.starts_with(carpeta(rutas))
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Version {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub origen_id: Option<i64>,
    #[ts(type = "number | null")]
    pub pista_id: Option<i64>,
    pub nombre: String,
    pub estilo: Option<Estilo>,
    pub receta: Receta,
    /// `pendiente`, `creando`, `lista` o `fallida`.
    pub estado: String,
    pub error: Option<String>,
    /// El título de la canción de la que sale.
    pub titulo: String,
    pub artista: String,
    pub tiene_portada: bool,
}

/// Una canción con versiones, para la rejilla de Estudio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CancionConVersiones {
    /// `None` si la original ya no está en la biblioteca.
    #[ts(type = "number | null")]
    pub origen_id: Option<i64>,
    /// La pista cuya portada se enseña: la original o, sin ella, la versión.
    #[ts(type = "number | null")]
    pub pista_id: Option<i64>,
    pub titulo: String,
    pub artista: String,
    pub tiene_portada: bool,
    pub listas: u32,
    /// En espera o creándose.
    pub pendientes: u32,
    pub fallidas: u32,
}

/// Lo que pasó con un pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Pedido {
    pub nuevas: u32,
    /// Las que ya estaban creadas o en la cola: no se repiten.
    pub repetidas: u32,
}

/// Enseña u oculta todas las versiones fuera de Estudio.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn mostrar(conn: &rusqlite::Connection, si: bool) -> NsResult<()> {
    let (de, a) = if si {
        ("oculta", "biblioteca")
    } else {
        ("biblioteca", "oculta")
    };
    bd(conn.execute(
        "UPDATE pistas SET estado = ?2 WHERE estado = ?1
         AND id IN (SELECT pista_id FROM versiones WHERE pista_id IS NOT NULL)",
        [de, a],
    ))?;
    // En el teléfono también: una tumba las quita y, al mostrarlas, vuelven solas
    // porque su versión de sincronización acaba de subir.
    bd(conn.execute(
        "DELETE FROM tumbas WHERE entidad = 'pista'
         AND entidad_id IN (SELECT pista_id FROM versiones WHERE pista_id IS NOT NULL)",
        [],
    ))?;
    bd(conn.execute(
        "INSERT INTO tumbas (entidad, entidad_id, sync_version)
         SELECT 'pista', id, sync_version FROM pistas WHERE estado = 'oculta' AND sync_version > 0",
        [],
    ))?;
    Ok(())
}

/// La versión que se está creando.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Creando {
    #[ts(type = "number")]
    pub id: i64,
    /// 0 a 1.
    pub avance: f64,
    /// Separando la canción en pistas: la parte larga.
    pub separando: bool,
}

pub enum Aviso {
    Progreso(Creando),
    /// Cambió la lista; con la pista si se añadió una a la biblioteca.
    Cambio(Option<i64>),
}

type Separador = dyn Fn(&Estereo, &mut dyn FnMut(f64) -> bool) -> NsResult<Stems> + Send + Sync;

struct Interior {
    db: BaseDeDatos,
    rutas: Rutas,
    avisar: Box<dyn Fn(Aviso) + Send + Sync>,
    separar: Box<Separador>,
    creando: Mutex<Option<Creando>>,
    cancelar: AtomicBool,
    timbre: Mutex<Sender<()>>,
}

/// El servicio. Clonable.
#[derive(Clone)]
pub struct Versiones(Arc<Interior>);

impl Versiones {
    pub fn arrancar(
        db: BaseDeDatos,
        rutas: Rutas,
        avisar: impl Fn(Aviso) + Send + Sync + 'static,
    ) -> Self {
        let r = rutas.clone();
        Self::con_separador(db, rutas, avisar, move |mezcla, seguir| {
            let modelo = karaoke::modelo_instalado(&r).ok_or(NsError::ComponentUnavailable)?;
            let s = karaoke::separar_archivo_stems_de(
                &modelo,
                &mezcla.0,
                &mezcla.1,
                [true; 4],
                karaoke::hilos_cola(),
                seguir,
            )?;
            enteros(s)
        })
    }

    fn con_separador(
        db: BaseDeDatos,
        rutas: Rutas,
        avisar: impl Fn(Aviso) + Send + Sync + 'static,
        separar: impl Fn(&Estereo, &mut dyn FnMut(f64) -> bool) -> NsResult<Stems>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let s = Self(Arc::new(Interior {
            db,
            rutas,
            avisar: Box::new(avisar),
            separar: Box::new(separar),
            creando: Mutex::new(None),
            cancelar: AtomicBool::new(false),
            timbre: Mutex::new(tx),
        }));
        let hilo = Arc::downgrade(&s.0);
        let r = std::thread::Builder::new()
            .name("estudio".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                // Lo que un cierre dejó a medias vuelve a la cola.
                if let Some(i) = hilo.upgrade() {
                    let _ = i.ejecutar(
                        "UPDATE versiones SET estado = 'pendiente' WHERE estado = 'creando'",
                    );
                }
                loop {
                    let Some(i) = hilo.upgrade() else { return };
                    let hubo = i.una().unwrap_or(false);
                    drop(i);
                    if !hubo
                        && rx.recv_timeout(Duration::from_secs(60))
                            == Err(mpsc::RecvTimeoutError::Disconnected)
                    {
                        return;
                    }
                }
            });
        if r.is_err() {
            tracing::error!("no se pudo arrancar el hilo de versiones");
        }
        s
    }

    fn despertar(&self) {
        let _ = self
            .0
            .timbre
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(());
    }

    /// La canción de la que sale una pista: ella misma si no es una versión, y
    /// `None` si lo es y su original ya no está.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn original(&self, pista: i64) -> NsResult<Option<i64>> {
        bd(origen_de(&*self.0.db.conexion()?, pista))
    }

    /// Pone en la cola una versión de cada canción. La que ya está creada o en la
    /// cola no se repite; la que falló se vuelve a intentar.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] sin canciones, con demasiadas o sin nombre;
    /// [`NsError::ComponentUnavailable`] si hay que separar pistas y falta el
    /// agregado; [`NsError::StorageFailure`].
    pub fn pedir(
        &self,
        pistas: &[i64],
        nombre: &str,
        estilo: Option<Estilo>,
        receta: Option<Receta>,
    ) -> NsResult<Pedido> {
        let nombre = nombre.trim();
        if pistas.is_empty()
            || pistas.len() > MAX_LOTE
            || nombre.is_empty()
            || nombre.chars().count() > 80
            || (estilo.is_none() && receta.is_none())
        {
            return Err(NsError::InvalidInput);
        }
        let receta = receta.map(Receta::saneada);
        let prueba = receta
            .clone()
            .or_else(|| estilo.map(|e| Receta::de(e, None)))
            .ok_or(NsError::InvalidInput)?;
        if prueba.necesita_pistas() && karaoke::modelo_instalado(&self.0.rutas).is_none() {
            return Err(NsError::ComponentUnavailable);
        }
        let mut conn = self.0.db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        let mut y = Pedido {
            nuevas: 0,
            repetidas: 0,
        };
        for p in pistas {
            // De una versión no se saca otra: cada vuelta estropea más el sonido.
            // Un estilo sale de la original; una receta está hecha para su audio.
            let original = match bd(origen_de(&tx, *p))? {
                Some(o) if o == *p || receta.is_none() => o,
                _ => continue,
            };
            let p = &original;
            let bpm: Option<Option<f64>> = bd(tx
                .query_row(
                    "SELECT r.bpm FROM pistas p LEFT JOIN rasgos r ON r.pista_id = p.id WHERE p.id = ?1",
                    [p],
                    |f| f.get(0),
                )
                .optional())?;
            let Some(bpm) = bpm else { continue };
            let r = match (&receta, estilo) {
                (Some(r), _) => r.clone(),
                (None, Some(e)) => Receta::de(e, bpm),
                (None, None) => return Err(NsError::InvalidInput),
            };
            let (estilo, receta) = (estilo.and_then(a_texto), json(&r)?);
            // Un estilo de fábrica es el mismo aunque el pulso medido haya cambiado.
            let ya: Option<(i64, bool)> = bd(tx
                .query_row(
                    "SELECT id, estado = 'fallida' FROM versiones WHERE origen_id = ?1
                     AND CASE WHEN ?2 IS NULL THEN estilo IS NULL AND receta = ?3
                              ELSE estilo = ?2 END
                     ORDER BY estado = 'fallida' LIMIT 1",
                    params![p, estilo, receta],
                    |f| Ok((f.get(0)?, f.get(1)?)),
                )
                .optional())?;
            match ya {
                Some((_, false)) => {
                    y.repetidas += 1;
                    continue;
                }
                Some((id, true)) => bd(tx.execute(
                    "UPDATE versiones SET estado = 'pendiente', error = NULL, receta = ?2 WHERE id = ?1",
                    params![id, receta],
                ))?,
                None => bd(tx.execute(
                    "INSERT INTO versiones (origen_id, nombre, estilo, receta) VALUES (?1, ?2, ?3, ?4)",
                    params![p, nombre, estilo, receta],
                ))?,
            };
            y.nuevas += 1;
        }
        bd(tx.commit())?;
        if y.nuevas == 0 && y.repetidas > 0 {
            return Ok(y);
        }
        if y.nuevas == 0 {
            return Err(NsError::FileNotFound);
        }
        self.despertar();
        (self.0.avisar)(Aviso::Cambio(None));
        Ok(y)
    }

    /// Las canciones que tienen versiones, de la más reciente a la más antigua.
    /// Cota: [`MAX_CANCIONES`].
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn canciones(&self) -> NsResult<Vec<CancionConVersiones>> {
        let conn = self.0.db.conexion()?;
        let mut s = bd(conn.prepare(
            "SELECT v.origen_id, coalesce(v.origen_id, max(v.pista_id)),
                    coalesce(o.titulo, p.titulo, v.nombre),
                    coalesce(o.artista_nombre, p.artista_nombre, ''),
                    coalesce(o.portada_id, a.portada_id, p.portada_id) IS NOT NULL,
                    sum(v.estado = 'lista'), sum(v.estado IN ('pendiente', 'creando')),
                    sum(v.estado = 'fallida')
             FROM versiones v
             LEFT JOIN pistas o ON o.id = v.origen_id
             LEFT JOIN albumes a ON a.id = o.album_id
             LEFT JOIN pistas p ON p.id = v.pista_id
             -- Sin la original, cada versión va por su cuenta.
             GROUP BY coalesce(v.origen_id, -v.id)
             ORDER BY max(v.id) DESC LIMIT ?1",
        ))?;
        let filas = bd(s.query_map([MAX_CANCIONES as i64], |f| {
            Ok(CancionConVersiones {
                origen_id: f.get(0)?,
                pista_id: f.get(1)?,
                titulo: f.get(2)?,
                artista: f.get(3)?,
                tiene_portada: f.get(4)?,
                listas: f.get(5)?,
                pendientes: f.get(6)?,
                fallidas: f.get(7)?,
            })
        }))?;
        bd(filas.collect())
    }

    #[must_use]
    pub fn creando(&self) -> Option<Creando> {
        self.0
            .creando
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Las versiones, de la más nueva a la más antigua; con `origen`, solo las de
    /// esa canción. Cota: [`MAX_LISTA`].
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn listar(&self, origen: Option<i64>) -> NsResult<Vec<Version>> {
        let conn = self.0.db.conexion()?;
        let mut s = bd(conn.prepare(
            "SELECT v.id, v.origen_id, v.pista_id, v.nombre, v.estilo, v.receta, v.estado, v.error,
                    coalesce(o.titulo, p.titulo, v.nombre), coalesce(o.artista_nombre, p.artista_nombre, ''),
                    CASE WHEN v.pista_id IS NULL THEN coalesce(o.portada_id, a.portada_id)
                         ELSE p.portada_id END IS NOT NULL
             FROM versiones v
             LEFT JOIN pistas o ON o.id = v.origen_id
             LEFT JOIN albumes a ON a.id = o.album_id
             LEFT JOIN pistas p ON p.id = v.pista_id
             WHERE ?1 IS NULL OR v.origen_id = ?1
             ORDER BY v.id DESC LIMIT ?2",
        ))?;
        let filas = bd(s.query_map(params![origen, MAX_LISTA as i64], |f| {
            let estilo: Option<String> = f.get(4)?;
            let receta: String = f.get(5)?;
            Ok(Version {
                id: f.get(0)?,
                origen_id: f.get(1)?,
                pista_id: f.get(2)?,
                nombre: f.get(3)?,
                estilo: estilo.and_then(|e| serde_json::from_value(e.into()).ok()),
                receta: serde_json::from_str(&receta).unwrap_or_default(),
                estado: f.get(6)?,
                error: f.get(7)?,
                titulo: f.get(8)?,
                artista: f.get(9)?,
                tiene_portada: f.get(10)?,
            })
        }))?;
        bd(filas.collect())
    }

    /// Quita una versión que todavía no está lista; si se está creando, la para.
    /// Las listas se borran como cualquier canción de la biblioteca.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn quitar(&self, id: i64) -> NsResult<()> {
        self.0.db.conexion().and_then(|c| {
            bd(c.execute(
                "DELETE FROM versiones WHERE id = ?1 AND estado <> 'lista'",
                [id],
            ))
        })?;
        if self.creando().is_some_and(|c| c.id == id) {
            self.0.cancelar.store(true, Ordering::Release);
        }
        (self.0.avisar)(Aviso::Cambio(None));
        Ok(())
    }

    /// Vuelve a intentar una versión que falló.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn reintentar(&self, id: i64) -> NsResult<()> {
        self.0.db.conexion().and_then(|c| {
            bd(c.execute(
                "UPDATE versiones SET estado = 'pendiente', error = NULL
                 WHERE id = ?1 AND estado = 'fallida'",
                [id],
            ))
        })?;
        self.despertar();
        (self.0.avisar)(Aviso::Cambio(None));
        Ok(())
    }

    /// Título, artista y año de una canción, para las etiquetas.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`] si ya no está.
    pub fn datos_de(&self, pista: i64) -> NsResult<(String, String, Option<i64>)> {
        let o = self.0.origen(pista)?;
        Ok((o.titulo, o.artista, o.anio))
    }

    /// Una canción entera, sin separar.
    ///
    /// # Errors
    ///
    /// Los de la lectura.
    pub fn mezcla_de(&self, pista: i64) -> NsResult<Estereo> {
        karaoke::cargar(&self.0.origen(pista)?.ruta)
    }

    /// Las cuatro pistas de una canción, separándola si hace falta. El editor las
    /// usa para dibujar y escuchar.
    ///
    /// # Errors
    ///
    /// Los de la lectura y la separación; [`NsError::Cancelled`].
    pub fn pistas_de(
        &self,
        pista: i64,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<(Estereo, Stems)> {
        let o = self.0.origen(pista)?;
        let mezcla = karaoke::cargar(&o.ruta)?;
        let s = self.0.stems(pista, &o, &mezcla, seguir)?;
        Ok((mezcla, s))
    }

    /// Las cuatro pistas solo si la canción ya está separada.
    #[must_use]
    pub fn pistas_guardadas(&self, pista: i64, mezcla: &Estereo) -> Option<Stems> {
        let o = self.0.origen(pista).ok()?;
        let sha = o.huella().ok()?;
        let cache = self.0.cache().ok()?;
        let _p = stems::proteger(&sha);
        leer_stems(&cache, &sha, mezcla)
    }

    /// El SHA-256 del archivo de una canción.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`]; los de la lectura.
    pub fn huella_de(&self, pista: i64) -> NsResult<String> {
        self.0.origen(pista)?.huella()
    }
}

fn origen_de(conn: &Connection, pista: i64) -> rusqlite::Result<Option<i64>> {
    let de: Option<Option<i64>> = conn
        .query_row(
            "SELECT origen_id FROM versiones WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional()?;
    Ok(de.unwrap_or(Some(pista)))
}

/// Las cuatro pistas de la caché, si están enteras y son de esta mezcla.
fn leer_stems(cache: &CacheStems, sha: &str, mezcla: &Estereo) -> Option<Stems> {
    if !cache.completa(sha) {
        return None;
    }
    let v = STEMS.map(|s| {
        cache
            .ruta(sha, s)
            .and_then(|r| crate::mashup::servicio::leer_todo(&r).ok())
            .filter(|v| v.0.len() == mezcla.0.len())
    });
    enteros(v).ok()
}

fn a_texto(e: Estilo) -> Option<String> {
    serde_json::to_value(e)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
}

fn json(r: &Receta) -> NsResult<String> {
    serde_json::to_string(r).map_err(|_| NsError::Internal)
}

fn enteros(s: [Option<Estereo>; 4]) -> NsResult<Stems> {
    let [a, b, c, d] = s;
    match (a, b, c, d) {
        (Some(a), Some(b), Some(c), Some(d)) => Ok([a, b, c, d]),
        _ => Err(NsError::Internal),
    }
}

/// Lo que hace falta de la canción original.
struct Origen {
    ruta: PathBuf,
    sha: Option<String>,
    titulo: String,
    artista: String,
    artista_id: Option<i64>,
    anio: Option<i64>,
    genero: Option<String>,
    portada_id: Option<i64>,
}

impl Origen {
    fn huella(&self) -> NsResult<String> {
        match self.sha.as_deref().filter(|s| s.len() == 64) {
            Some(s) => Ok(s.to_owned()),
            None => crate::mashup::servicio::sha_de(&self.ruta),
        }
    }
}

impl Interior {
    fn cache(&self) -> NsResult<CacheStems> {
        CacheStems::compartida(crate::mashup::servicio::carpeta_stems(&self.rutas))
    }

    fn ejecutar(&self, sql: &str) -> NsResult<()> {
        let conn = self.db.conexion()?;
        bd(conn.execute(sql, []).map(|_| ()))
    }

    fn origen(&self, pista: i64) -> NsResult<Origen> {
        let conn = self.db.conexion()?;
        let musica = crate::reproductor::persistencia::carpeta_musica(&conn)?;
        let (ruta, mut o) = bd(conn
            .query_row(
                // Sin portada propia, la de su álbum: la misma que se ve en la biblioteca.
                "SELECT p.ruta, p.sha256, p.titulo, p.artista_nombre, p.artista_id, p.anio,
                        p.genero, coalesce(p.portada_id, a.portada_id)
                 FROM pistas p LEFT JOIN albumes a ON a.id = p.album_id WHERE p.id = ?1",
                [pista],
                |f| {
                    Ok((
                        f.get::<_, String>(0)?,
                        Origen {
                            ruta: PathBuf::new(),
                            sha: f.get(1)?,
                            titulo: f.get(2)?,
                            artista: f.get(3)?,
                            artista_id: f.get(4)?,
                            anio: f.get(5)?,
                            genero: f.get(6)?,
                            portada_id: f.get(7)?,
                        },
                    ))
                },
            )
            .optional())?
        .ok_or(NsError::FileNotFound)?;
        let r = PathBuf::from(ruta);
        o.ruta = match musica {
            Some(m) if r.is_relative() => m.join(r),
            _ => r,
        };
        if !o.ruta.is_file() {
            return Err(NsError::FileNotFound);
        }
        Ok(o)
    }

    /// Las cuatro pistas, de la caché o separando la canción.
    fn stems(
        &self,
        pista: i64,
        o: &Origen,
        mezcla: &Estereo,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<Stems> {
        let sha = o.huella()?;
        let cache = self.cache()?;
        let _p = stems::proteger(&sha);
        let leer = || leer_stems(&cache, &sha, mezcla);
        if let Some(s) = leer() {
            return Ok(s);
        }
        let turno = karaoke::turno();
        // Mientras se esperaba el turno, el karaoke pudo separar esta misma.
        if let Some(s) = leer() {
            return Ok(s);
        }
        let s = (self.separar)(mezcla, seguir)?;
        let guardables = s.map(Some);
        if cache.guardar(&sha, &guardables).is_err() {
            tracing::warn!("no se pudieron guardar las pistas de una canción");
        }
        cache.podar(&std::collections::HashSet::new());
        let s = enteros(guardables)?;
        // La cola del karaoke esperaba esta canción: se completa sin volver a pasar
        // el modelo.
        let voz = &s[karaoke::Stem::Voz.indice()];
        if let Err(e) = karaoke::completar_desde_stems(
            &self.db,
            &self.rutas,
            (pista, Some(&sha)),
            (&mezcla.0, &mezcla.1),
            (&voz.0, &voz.1),
            Some(&turno),
        ) {
            tracing::warn!(codigo = e.code(), "no se pudo completar el karaoke");
        }
        Ok(s)
    }

    /// Crea la siguiente de la cola. `false` si no había ninguna.
    fn una(&self) -> NsResult<bool> {
        let siguiente: Option<(i64, Option<i64>, String, String)> = {
            let conn = self.db.conexion()?;
            bd(conn
                .query_row(
                    "UPDATE versiones SET estado = 'creando' WHERE id =
                         (SELECT id FROM versiones WHERE estado = 'pendiente' ORDER BY id LIMIT 1)
                     RETURNING id, origen_id, nombre, receta",
                    [],
                    |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
                )
                .optional())?
        };
        let Some((id, origen, nombre, receta)) = siguiente else {
            return Ok(false);
        };
        self.cancelar.store(false, Ordering::Release);
        self.avanza(id, 0.0, false);
        let r = origen.ok_or(NsError::FileNotFound).and_then(|o| {
            let receta: Receta =
                serde_json::from_str(&receta).map_err(|_| NsError::InvalidInput)?;
            self.crear(id, o, &nombre, &receta.saneada())
        });
        *self.creando.lock().unwrap_or_else(PoisonError::into_inner) = None;
        match r {
            Ok(pista) => (self.avisar)(Aviso::Cambio(Some(pista))),
            Err(e) => {
                if !matches!(e, NsError::Cancelled) {
                    tracing::warn!(
                        version = id,
                        error = e.code(),
                        "no se pudo crear una versión"
                    );
                }
                let conn = self.db.conexion()?;
                // Una cancelada ya no tiene fila; si la tiene, es que se cerró.
                bd(conn.execute(
                    "UPDATE versiones SET estado = 'fallida', error = ?2 WHERE id = ?1",
                    params![id, e.code()],
                ))?;
                (self.avisar)(Aviso::Cambio(None));
            }
        }
        Ok(true)
    }

    fn avanza(&self, id: i64, avance: f64, separando: bool) {
        let c = Creando {
            id,
            avance,
            separando,
        };
        let mut g = self.creando.lock().unwrap_or_else(PoisonError::into_inner);
        let nuevo = g.as_ref().is_none_or(|v| {
            v.id != id || v.separando != separando || (avance - v.avance).abs() >= 0.01
        });
        if nuevo {
            *g = Some(c.clone());
            drop(g);
            (self.avisar)(Aviso::Progreso(c));
        }
    }

    fn crear(&self, id: i64, origen: i64, nombre: &str, receta: &Receta) -> NsResult<i64> {
        let o = self.origen(origen)?;
        let sigue = || !self.cancelar.load(Ordering::Acquire);
        let mezcla = karaoke::cargar(&o.ruta)?;
        let parte = if receta.necesita_pistas() { 0.75 } else { 0.0 };
        let pistas = if receta.necesita_pistas() {
            Some(self.stems(origen, &o, &mezcla, &mut |p| {
                self.avanza(id, p * parte, true);
                sigue()
            })?)
        } else {
            None
        };
        let y = render::crear(&mezcla, pistas.as_ref(), receta, &mut |p| {
            self.avanza(id, parte + (1.0 - parte) * 0.95 * p, false);
            sigue()
        })?;
        drop((mezcla, pistas));

        let dir = carpeta(&self.rutas);
        std::fs::create_dir_all(&dir).map_err(|_| NsError::StorageFailure)?;
        let destino = dir.join(format!("{id}.flac"));
        let parcial = dir.join(format!("{id}.parcial"));
        let r = (|| {
            let mut e = EscritorFlac::crear(&parcial, TASA)?;
            for (a, b) in y.0.chunks(65_536).zip(y.1.chunks(65_536)) {
                if !sigue() {
                    return Err(NsError::Cancelled);
                }
                e.escribir(a, b)?;
            }
            let bytes = e.terminar()?;
            std::fs::rename(&parcial, &destino).map_err(|_| NsError::StorageFailure)?;
            self.alta(id, origen, nombre, receta, &o, &destino, bytes, y.0.len())
        })();
        if r.is_err() {
            let _ = std::fs::remove_file(&parcial);
            let _ = std::fs::remove_file(&destino);
        }
        r
    }

    /// La pista de la versión, con su portada, su letra y su traducción.
    #[allow(clippy::too_many_arguments)]
    fn alta(
        &self,
        id: i64,
        origen: i64,
        nombre: &str,
        receta: &Receta,
        o: &Origen,
        destino: &Path,
        bytes: u64,
        muestras: usize,
    ) -> NsResult<i64> {
        let sha = crate::catalogo::duplicados::huella_de_archivo(destino)?;
        let titulo = format!("{} ({nombre})", o.titulo);
        let mut conn = self.db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        bd(tx.execute(
            "INSERT INTO albumes (artista_id, titulo, clave, tipo, anio, portada_id, id)
             VALUES (?1, ?2, ?3, 'Single', ?4, ?5, ?6)
             ON CONFLICT (artista_id, clave) DO UPDATE SET titulo = excluded.titulo",
            params![
                o.artista_id,
                titulo,
                format!("version-{id}"),
                o.anio,
                o.portada_id,
                db::numero_nuevo(&tx, db::Entidad::Album)?
            ],
        ))?;
        let album: i64 = bd(tx.query_row(
            "SELECT id FROM albumes WHERE artista_id IS ?1 AND clave = ?2",
            params![o.artista_id, format!("version-{id}")],
            |f| f.get(0),
        ))?;
        let visible = crate::preferencias::mostrar_versiones(&tx)?;
        let pista: i64 = bd(tx.query_row(
            "INSERT INTO pistas (album_id, artista_id, titulo, artista_nombre, album_titulo, numero,
                 duracion_seg, anio, genero, ruta, tamano, sha256, portada_id, verificada, estado, id)
             VALUES (?1, ?2, ?3, ?4, ?3, 1, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1, ?12, ?13) RETURNING id",
            params![
                album,
                o.artista_id,
                titulo,
                o.artista,
                muestras as f64 / f64::from(TASA),
                o.anio,
                o.genero,
                destino.to_string_lossy(),
                bytes as i64,
                sha,
                o.portada_id,
                if visible { "biblioteca" } else { "oculta" },
                db::numero_nuevo(&tx, db::Entidad::Pista)?
            ],
            |f| f.get(0),
        ))?;
        let letra: Option<[Option<String>; 4]> = bd(tx
            .query_row(
                "SELECT planas, sincronizadas, proveedor, idioma FROM letras WHERE pista_id = ?1",
                [origen],
                |f| Ok([f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?]),
            )
            .optional())?;
        if let Some([planas, sinc, proveedor, idioma]) = letra {
            let sinc = sinc
                .map(|s| receta.letra(&s))
                .filter(|s| !s.trim().is_empty());
            // Con cortes, la letra entera ya no es la de la versión.
            let planas = planas.filter(|_| receta.tramos.is_empty());
            if sinc.is_some() || planas.as_ref().is_some_and(|p| !p.trim().is_empty()) {
                bd(tx.execute(
                    "INSERT INTO letras (pista_id, planas, sincronizadas, proveedor, idioma)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![pista, planas, sinc, proveedor, idioma],
                ))?;
            }
        }
        let n = bd(tx.execute(
            "UPDATE versiones SET estado = 'lista', pista_id = ?2, error = NULL WHERE id = ?1",
            params![id, pista],
        ))?;
        // Se quitó mientras se guardaba: nada de lo anterior queda.
        if n == 0 {
            return Err(NsError::Cancelled);
        }
        bd(tx.commit())?;
        Ok(pista)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    struct Caso {
        dir: PathBuf,
        rutas: Rutas,
        db: BaseDeDatos,
        v: Versiones,
    }

    impl Drop for Caso {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn caso(nombre: &str) -> Caso {
        let dir =
            std::env::temp_dir().join(format!("ns-versiones-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let ruta = dir.join("a.wav");
        let x: Vec<f32> = (0..TASA as usize * 4)
            .map(|i| 0.3 * (std::f32::consts::TAU * 440.0 * i as f32 / TASA as f32).sin())
            .collect();
        karaoke::escribir_wav(&ruta, &x, &x).unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO artistas (id, nombre, clave) VALUES (1, 'Artista', 'artista');
                 INSERT INTO portadas (id, sha256, ruta, ancho, alto, bytes, mime, origen)
                 VALUES (7, '{}', 'a.jpg', 1, 1, 1, 'image/jpeg', 'archivo');
                 INSERT INTO albumes (id, artista_id, titulo, clave, tipo, portada_id)
                 VALUES (1, 1, 'Disco', 'disco', 'Album', 7);
                 INSERT INTO pistas (id, album_id, titulo, artista_nombre, artista_id, album_titulo, ruta, duracion_seg)
                 VALUES (1, 1, 'Canción', 'Artista', 1, 'Disco', '{}', 4.0);
                 INSERT INTO letras (pista_id, sincronizadas) VALUES (1, '[00:02.00]hola' || char(10));",
                "a".repeat(64),
                ruta.to_string_lossy()
            ))
            .unwrap();
        let v = Versiones::con_separador(
            db.clone(),
            rutas.clone(),
            |_| {},
            |m, _| {
                let nada = (vec![0.0; m.0.len()], vec![0.0; m.0.len()]);
                Ok([nada.clone(), nada.clone(), nada, m.clone()])
            },
        );
        Caso { dir, rutas, db, v }
    }

    /// Separar para otra cosa deja hecho el karaoke que esperaba, también si su cola
    /// ya la había elegido; y no pide uno que nadie pidió.
    #[test]
    fn separar_una_cancion_completa_su_karaoke() {
        let c = caso("karaoke");
        let estado = || -> Option<String> {
            c.db.conexion()
                .unwrap()
                .query_row("SELECT estado FROM stems WHERE pista_id = 1", [], |f| {
                    f.get(0)
                })
                .optional()
                .unwrap()
        };
        let separar = || {
            let cache = crate::mashup::servicio::carpeta_stems(&c.rutas);
            let _ = std::fs::remove_dir_all(cache);
            c.v.pistas_de(1, &mut |_| true).unwrap();
        };
        separar();
        assert_eq!(estado(), None);
        for antes in ["pendiente", "separando"] {
            c.db.conexion()
                .unwrap()
                .execute(
                    "INSERT OR REPLACE INTO stems (pista_id, estado) VALUES (1, ?1)",
                    [antes],
                )
                .unwrap();
            separar();
            assert_eq!(estado().as_deref(), Some("lista"), "{antes}");
            assert!(c.rutas.stems().join("v3-1.flac").is_file());
        }
    }

    fn esperar(c: &Caso) -> Version {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(60) {
            let v = c.v.listar(None).unwrap().remove(0);
            if v.estado == "lista" || v.estado == "fallida" {
                return v;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("no terminó");
    }

    #[test]
    fn una_version_llega_a_la_biblioteca_con_su_letra_y_su_vinculo() {
        let c = caso("alta");
        c.v.pedir(&[1], "Slowed", Some(Estilo::Slowed), None)
            .unwrap();
        let v = esperar(&c);
        assert_eq!(v.estado, "lista", "{:?}", v.error);
        assert_eq!((v.origen_id, v.titulo.as_str()), (Some(1), "Canción"));
        let conn = c.db.conexion().unwrap();
        let (titulo, dur, ruta, letra): (String, f64, String, String) = conn
            .query_row(
                "SELECT p.titulo, p.duracion_seg, p.ruta, l.sincronizadas FROM pistas p
                 JOIN letras l ON l.pista_id = p.id WHERE p.id = ?1",
                [v.pista_id],
                |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
            )
            .unwrap();
        assert_eq!(titulo, "Canción (Slowed)");
        // 4 s al 84 %, más la cola de la sala.
        assert!((dur - (4.0 / 0.84 + 5.0)).abs() < 0.05, "{dur}");
        assert_eq!(letra, "[00:02.38]hola\n");
        assert!(es_de_version(&c.rutas, Path::new(&ruta)));
        assert!(Path::new(&ruta).is_file());
        let portada: Option<i64> = conn
            .query_row(
                "SELECT portada_id FROM pistas WHERE id = ?1",
                [v.pista_id],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(portada, Some(7), "hereda la portada del álbum");
        assert!(v.tiene_portada);
        // El original sigue igual.
        assert!((karaoke::cargar(&c.dir.join("a.wav")).unwrap().0.len()) == TASA as usize * 4);
    }

    #[test]
    fn borrar_la_version_de_la_biblioteca_la_borra_del_estudio_y_borrar_el_original_no() {
        let c = caso("borrar");
        c.v.pedir(&[1], "8D", Some(Estilo::OchoD), None).unwrap();
        let v = esperar(&c);
        let conn = c.db.conexion().unwrap();
        conn.execute("DELETE FROM pistas WHERE id = 1", []).unwrap();
        assert_eq!(c.v.listar(None).unwrap()[0].origen_id, None);
        conn.execute("DELETE FROM pistas WHERE id = ?1", [v.pista_id])
            .unwrap();
        assert!(c.v.listar(None).unwrap().is_empty());
    }

    #[test]
    fn la_misma_version_no_se_crea_dos_veces() {
        let c = caso("repetida");
        let pedir = |e| c.v.pedir(&[1], "x", Some(e), None).unwrap();
        assert_eq!(pedir(Estilo::Slowed).nuevas, 1);
        assert_eq!(pedir(Estilo::Slowed).repetidas, 1, "en la cola");
        esperar(&c);
        let otra = pedir(Estilo::Slowed);
        assert_eq!((otra.nuevas, otra.repetidas), (0, 1), "ya creada");
        assert_eq!(pedir(Estilo::Nightcore).nuevas, 1);
        esperar(&c);
        let mia = || {
            c.v.pedir(&[1], "mía", None, Some(Receta::default()))
                .unwrap()
        };
        assert_eq!((mia().nuevas, mia().nuevas), (1, 0));
        esperar(&c);
        let canciones = c.v.canciones().unwrap();
        assert_eq!(canciones.len(), 1);
        assert_eq!((canciones[0].origen_id, canciones[0].listas), (Some(1), 3));
        assert_eq!(canciones[0].titulo, "Canción");
    }

    #[test]
    fn de_una_version_no_se_saca_otra() {
        let c = caso("de-version");
        c.v.pedir(&[1], "x", Some(Estilo::Slowed), None).unwrap();
        esperar(&c);
        let hecha = c.v.listar(None).unwrap()[0].pista_id.unwrap();
        assert_eq!(c.v.original(hecha).unwrap(), Some(1));
        assert_eq!(c.v.original(1).unwrap(), Some(1));
        // Otro estilo sale de la original; una receta sobre la versión, de ninguna.
        assert_eq!(
            c.v.pedir(&[hecha], "x", Some(Estilo::Nightcore), None)
                .unwrap()
                .nuevas,
            1
        );
        assert_eq!(
            c.v.pedir(&[hecha], "mía", None, Some(Receta::default())),
            Err(NsError::FileNotFound)
        );
        esperar(&c);
        assert!(c
            .v
            .listar(None)
            .unwrap()
            .iter()
            .all(|v| v.origen_id == Some(1)));
    }

    #[test]
    fn ocultas_solo_se_ven_en_estudio_y_vuelven_al_mostrarlas() {
        let c = caso("ocultas");
        let visibles = || -> i64 {
            c.db.conexion()
                .unwrap()
                .query_row(
                    "SELECT count(*) FROM pistas WHERE estado = 'biblioteca'",
                    [],
                    |f| f.get(0),
                )
                .unwrap()
        };
        let fijar = |si: bool| {
            crate::preferencias::guardar(
                &c.db,
                crate::preferencias::CLAVE_VERSIONES,
                &serde_json::json!(si),
            )
            .unwrap();
        };
        c.v.pedir(&[1], "8D", Some(Estilo::OchoD), None).unwrap();
        esperar(&c);
        assert_eq!(visibles(), 2);
        let en_el_telefono = || {
            let conn = c.db.conexion().unwrap();
            let m =
                crate::movil::manifiesto::construir(&conn, 0, None, None, String::new()).unwrap();
            (m.pistas.len(), m.tombstones.len())
        };
        assert_eq!(en_el_telefono(), (2, 0));
        fijar(false);
        assert_eq!(visibles(), 1);
        assert_eq!(en_el_telefono(), (1, 1));
        // Las que se crean después también nacen ocultas.
        c.v.pedir(&[1], "Lo-fi", Some(Estilo::Lofi), None).unwrap();
        esperar(&c);
        assert_eq!(visibles(), 1);
        assert_eq!(c.v.listar(Some(1)).unwrap().len(), 2);
        assert_eq!(
            crate::catalogo::borrado::duplicados(&c.db).unwrap().total,
            0
        );
        fijar(true);
        assert_eq!(visibles(), 3);
        assert_eq!(en_el_telefono(), (3, 0));
    }

    #[test]
    fn sin_el_archivo_la_version_falla_y_se_puede_reintentar() {
        let c = caso("falla");
        let audio = c.dir.join("a.wav");
        let aparte = c.dir.join("b.wav");
        std::fs::rename(&audio, &aparte).unwrap();
        c.v.pedir(&[1], "Vinilo", Some(Estilo::Vinilo), None)
            .unwrap();
        let v = esperar(&c);
        assert_eq!(v.estado, "fallida");
        assert_eq!(v.error.as_deref(), Some(NsError::FileNotFound.code()));
        std::fs::rename(&aparte, &audio).unwrap();
        c.v.reintentar(v.id).unwrap();
        assert_eq!(esperar(&c).estado, "lista");
    }

    #[test]
    fn las_pistas_se_separan_una_sola_vez() {
        let c = caso("pistas");
        let (_, a) = c.v.pistas_de(1, &mut |_| true).unwrap();
        let cache =
            CacheStems::compartida(crate::mashup::servicio::carpeta_stems(&c.rutas)).unwrap();
        let sha = crate::mashup::servicio::sha_de(&c.dir.join("a.wav")).unwrap();
        assert!(cache.completa(&sha));
        let (_, b) =
            c.v.pistas_de(1, &mut |_| panic!("no se separa otra vez"))
                .unwrap();
        assert!((a[3].0[1000] - b[3].0[1000]).abs() < 1e-3);
    }

    #[test]
    fn una_peticion_sin_canciones_o_sin_nombre_se_rechaza() {
        let c = caso("entrada");
        for (p, n) in [(&[][..], "x"), (&[1][..], "  ")] {
            assert!(matches!(
                c.v.pedir(p, n, Some(Estilo::Lofi), None),
                Err(NsError::InvalidInput)
            ));
        }
        assert!(matches!(
            c.v.pedir(&[1], "x", Some(Estilo::Acapella), None),
            Err(NsError::ComponentUnavailable)
        ));
    }
}
