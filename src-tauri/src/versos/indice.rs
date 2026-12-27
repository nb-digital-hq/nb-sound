//! El índice de versos: una base SQLite propia en la caché.
//!
//! `versos` es una tabla FTS5 con una fila por verso; su `rowid` es
//! `pista * PASO + orden`, así que borrar o leer una canción es un rango. Cada
//! fila lleva también el principio del verso siguiente, para encontrar una frase
//! que la letra parte en dos líneas.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use super::modelo::DIMENSION;
use crate::db::transaccion_de_escritura;
use crate::error::{NsError, NsResult};

/// Si cambia lo que se guarda, el índice se tira y se rehace.
const ESQUEMA: i64 = 1;
/// Versos por canción como mucho: el mismo tope que admite una letra.
pub const MAX_VERSOS: usize = 2000;
const PASO: i64 = 10_000;
/// Versos de una estrofa y cuánto avanza la siguiente: se solapan en uno, para
/// que una idea partida entre dos estrofas quede entera en alguna.
pub const ESTROFA: usize = 4;
pub const AVANCE: usize = 3;

const TABLAS: &str = "
    CREATE TABLE canciones (
        pista_id INTEGER PRIMARY KEY,
        -- De qué versión de la canción y de su traducción salió: si no cambia,
        -- no hace falta ni leer la letra.
        sello    TEXT NOT NULL,
        huella   TEXT NOT NULL,
        idioma   TEXT,
        -- Cuántos versos nombran cada tema, en JSON.
        nombra   TEXT NOT NULL,
        -- El modelo con que se calcularon sus vectores; NULL si faltan.
        modelo   TEXT
    ) STRICT;
    CREATE VIRTUAL TABLE versos USING fts5 (
        texto, siguiente, traduccion, inicio_ms UNINDEXED,
        tokenize = 'unicode61 remove_diacritics 2',
        prefix = '2 3'
    );
    CREATE TABLE estrofas (
        pista_id INTEGER NOT NULL,
        orden    INTEGER NOT NULL,
        vector   BLOB    NOT NULL,
        PRIMARY KEY (pista_id, orden)
    ) STRICT, WITHOUT ROWID;
";

fn fallo(error: rusqlite::Error) -> NsError {
    tracing::warn!(error = %error, "falló el índice de versos");
    NsError::StorageFailure
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verso {
    pub texto: String,
    pub inicio_ms: Option<u32>,
    pub traduccion: Option<String>,
}

/// Un verso encontrado, con las marcas de lo que coincide.
#[derive(Debug, Clone, PartialEq)]
pub struct Hallado {
    pub pista: i64,
    pub orden: usize,
    pub inicio_ms: Option<u32>,
    /// El verso en trozos: (texto, si coincide).
    pub trozos: Vec<(String, bool)>,
    /// La traducción, si es lo que coincide.
    pub traduccion: Option<Vec<(String, bool)>>,
}

/// De qué canción y verso es cada vector, y todos los vectores seguidos.
pub type Vectores = (Vec<(i64, u32)>, Vec<i8>);

#[derive(Clone)]
pub struct Indice {
    conn: Arc<Mutex<Connection>>,
}

const ABRE: char = '\u{2}';
const CIERRA: char = '\u{3}';

fn trozos(marcado: &str) -> Vec<(String, bool)> {
    let mut v: Vec<(String, bool)> = Vec::new();
    let mut dentro = false;
    let mut actual = String::new();
    for c in marcado.chars() {
        if c == ABRE || c == CIERRA {
            if !actual.is_empty() {
                v.push((std::mem::take(&mut actual), dentro));
            }
            dentro = c == ABRE;
        } else {
            actual.push(c);
        }
    }
    if !actual.is_empty() {
        v.push((actual, dentro));
    }
    v
}

/// La huella de una letra: si no cambia, no hay nada que rehacer.
#[must_use]
pub fn huella(versos: &[Verso]) -> String {
    use std::fmt::Write as _;
    let mut h = Sha256::new();
    for v in versos {
        h.update(v.texto.as_bytes());
        h.update([0]);
        h.update(v.inicio_ms.unwrap_or(u32::MAX).to_le_bytes());
        h.update(v.traduccion.as_deref().unwrap_or("").as_bytes());
        h.update([0]);
    }
    h.finalize()[..12].iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Una estrofa de tarareos o de una palabra repetida ("oh, oh", "tiki tiki") no
/// dice nada, y su vector se parece un poco a cualquier petición.
fn dice_algo(texto: &str) -> bool {
    let mut distintas = std::collections::HashSet::new();
    let mut ideogramas = 0;
    for p in texto.split(|c: char| !c.is_alphanumeric()) {
        // El chino y el japonés no separan palabras.
        ideogramas += p.chars().filter(|c| *c >= '\u{3040}').count();
        if !p.is_empty() {
            distintas.insert(p.to_lowercase());
        }
    }
    distintas.len() >= 5 || ideogramas >= 8
}

/// Las estrofas de una letra que dicen algo: (primer verso, texto). Las
/// repetidas (el estribillo) entran una vez.
#[must_use]
pub fn estrofas(versos: &[Verso]) -> Vec<(usize, String)> {
    let mut vistas = std::collections::HashSet::new();
    let mut salida = Vec::new();
    let mut i = 0;
    while i < versos.len() {
        let fin = versos.len().min(i + ESTROFA);
        let texto = versos[i..fin]
            .iter()
            .map(|v| v.texto.as_str())
            .collect::<Vec<_>>()
            .join(". ");
        if dice_algo(&texto) && vistas.insert(texto.to_lowercase()) {
            salida.push((i, texto));
        }
        if fin == versos.len() {
            break;
        }
        i += AVANCE;
    }
    salida
}

/// Un vector de norma uno en un byte por dimensión.
#[must_use]
pub fn comprimir(v: &[f32]) -> Vec<u8> {
    v.iter()
        .map(|x| (x * UNIDAD).round().clamp(-127.0, 127.0) as i8 as u8)
        .collect()
}

/// Las componentes de un vector de 384 y norma uno rara vez pasan de 0,25: se
/// amplían para aprovechar el byte entero.
const ESCALA: f32 = 4.0;
/// Lo que vale en el byte una componente de 1.
pub const UNIDAD: f32 = 127.0 * ESCALA;

/// El coseno aproximado de una consulta con un vector comprimido.
#[must_use]
pub fn parecido(consulta: &[f32], comprimido: &[i8]) -> f32 {
    let suma: f32 = consulta
        .iter()
        .zip(comprimido)
        .map(|(a, b)| a * f32::from(*b))
        .sum();
    suma / UNIDAD
}

impl Indice {
    #[must_use]
    pub fn ruta(cache: &Path) -> PathBuf {
        cache.join("versos.sqlite")
    }

    /// Abre el índice, o lo crea de nuevo si falta, es de otro esquema o está
    /// dañado: todo lo que contiene se puede rehacer.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si no se puede crear.
    pub fn abrir(cache: &Path) -> NsResult<Self> {
        std::fs::create_dir_all(cache).map_err(|_| NsError::StorageFailure)?;
        let ruta = Self::ruta(cache);
        if let Ok(conn) = Self::conectar(&ruta) {
            return Ok(Self::de(conn));
        }
        for sufijo in ["", "-wal", "-shm"] {
            let mut r = ruta.clone().into_os_string();
            r.push(sufijo);
            let _ = std::fs::remove_file(PathBuf::from(r));
        }
        Self::conectar(&ruta).map(Self::de)
    }

    fn de(conn: Connection) -> Self {
        Self {
            conn: Arc::new(Mutex::new(conn)),
        }
    }

    fn conectar(ruta: &Path) -> NsResult<Connection> {
        let mut conn = Connection::open(ruta).map_err(fallo)?;
        conn.busy_timeout(crate::db::BUSY_TIMEOUT).map_err(fallo)?;
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .map_err(fallo)?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(fallo)?;
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |f| f.get(0))
            .map_err(fallo)?;
        if version == 0 {
            let tx = transaccion_de_escritura(&mut conn)?;
            tx.execute_batch(TABLAS).map_err(fallo)?;
            tx.pragma_update(None, "user_version", ESQUEMA)
                .map_err(fallo)?;
            tx.commit().map_err(fallo)?;
        } else if version != ESQUEMA {
            return Err(NsError::SchemaMismatch);
        }
        Ok(conn)
    }

    fn con(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// El sello y la huella de cada canción del índice.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn sellos(&self) -> NsResult<std::collections::HashMap<i64, (String, String)>> {
        let conn = self.con();
        let mut s = conn
            .prepare("SELECT pista_id, sello, huella FROM canciones")
            .map_err(fallo)?;
        let r = s
            .query_map([], |f| Ok((f.get(0)?, (f.get(1)?, f.get(2)?))))
            .map_err(fallo)?
            .collect::<rusqlite::Result<_>>()
            .map_err(fallo)?;
        Ok(r)
    }

    /// La letra es la misma aunque la canción cambiara: solo se anota el sello.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn resellar(&self, pista: i64, sello: &str) -> NsResult<()> {
        let mut conn = self.con();
        let tx = transaccion_de_escritura(&mut conn)?;
        tx.execute(
            "UPDATE canciones SET sello = ?2 WHERE pista_id = ?1",
            params![pista, sello],
        )
        .map_err(fallo)?;
        tx.commit().map_err(fallo)
    }

    /// Guarda la letra de una canción en lugar de la que hubiera. Sus vectores
    /// quedan pendientes.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn poner(
        &self,
        pista: i64,
        sello: &str,
        idioma: Option<&str>,
        versos: &[Verso],
    ) -> NsResult<()> {
        let nombra =
            serde_json::to_string(&super::temas::nombra(versos)).map_err(|_| NsError::Internal)?;
        let mut conn = self.con();
        let tx = transaccion_de_escritura(&mut conn)?;
        Self::borrar(&tx, pista)?;
        tx.execute(
            "INSERT INTO canciones (pista_id, sello, huella, idioma, nombra)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![pista, sello, huella(versos), idioma, nombra],
        )
        .map_err(fallo)?;
        {
            let mut s = tx
                .prepare_cached(
                    "INSERT INTO versos (rowid, texto, siguiente, traduccion, inicio_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                )
                .map_err(fallo)?;
            for (i, v) in versos.iter().take(MAX_VERSOS).enumerate() {
                let siguiente: String = versos.get(i + 1).map_or_else(String::new, |s| {
                    s.texto
                        .split_whitespace()
                        .take(6)
                        .collect::<Vec<_>>()
                        .join(" ")
                });
                s.execute(params![
                    pista * PASO + i as i64,
                    v.texto,
                    siguiente,
                    v.traduccion,
                    v.inicio_ms
                ])
                .map_err(fallo)?;
            }
        }
        tx.commit().map_err(fallo)
    }

    fn borrar(conn: &Connection, pista: i64) -> NsResult<()> {
        conn.execute(
            "DELETE FROM versos WHERE rowid BETWEEN ?1 AND ?2",
            [pista * PASO, pista * PASO + PASO - 1],
        )
        .map_err(fallo)?;
        conn.execute("DELETE FROM estrofas WHERE pista_id = ?1", [pista])
            .map_err(fallo)?;
        conn.execute("DELETE FROM canciones WHERE pista_id = ?1", [pista])
            .map_err(fallo)?;
        Ok(())
    }

    /// Quita una canción del índice.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn quitar(&self, pista: i64) -> NsResult<()> {
        let mut conn = self.con();
        let tx = transaccion_de_escritura(&mut conn)?;
        Self::borrar(&tx, pista)?;
        tx.commit().map_err(fallo)
    }

    /// Los versos de una canción, en orden.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn versos(&self, pista: i64) -> NsResult<Vec<Verso>> {
        let conn = self.con();
        let mut s = conn
            .prepare_cached(
                "SELECT texto, inicio_ms, traduccion FROM versos
                 WHERE rowid BETWEEN ?1 AND ?2 ORDER BY rowid",
            )
            .map_err(fallo)?;
        let r = s
            .query_map([pista * PASO, pista * PASO + PASO - 1], |f| {
                Ok(Verso {
                    texto: f.get(0)?,
                    inicio_ms: f.get(1)?,
                    traduccion: f.get(2)?,
                })
            })
            .map_err(fallo)?
            .collect::<rusqlite::Result<_>>()
            .map_err(fallo)?;
        Ok(r)
    }

    /// Las canciones cuyos vectores faltan o son de otro modelo.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn sin_vectores(&self, modelo: &str) -> NsResult<Vec<i64>> {
        let conn = self.con();
        let mut s = conn
            .prepare("SELECT pista_id FROM canciones WHERE modelo IS NOT ?1")
            .map_err(fallo)?;
        let r = s
            .query_map([modelo], |f| f.get(0))
            .map_err(fallo)?
            .collect::<rusqlite::Result<_>>()
            .map_err(fallo)?;
        Ok(r)
    }

    /// (canciones con letra, canciones con vectores de `modelo`).
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn cuenta(&self, modelo: &str) -> NsResult<(u32, u32)> {
        self.con()
            .query_row(
                "SELECT count(*), coalesce(sum(modelo IS ?1), 0) FROM canciones",
                [modelo],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .map_err(fallo)
    }

    /// Guarda los vectores de una canción, si su letra sigue siendo la misma.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn poner_vectores(
        &self,
        pista: i64,
        huella: &str,
        modelo: &str,
        vectores: &[(usize, Vec<f32>)],
    ) -> NsResult<()> {
        let mut conn = self.con();
        let tx = transaccion_de_escritura(&mut conn)?;
        let vigente = tx
            .execute(
                "UPDATE canciones SET modelo = ?3 WHERE pista_id = ?1 AND huella = ?2",
                params![pista, huella, modelo],
            )
            .map_err(fallo)?;
        if vigente == 1 {
            tx.execute("DELETE FROM estrofas WHERE pista_id = ?1", [pista])
                .map_err(fallo)?;
            for (orden, v) in vectores {
                tx.execute(
                    "INSERT INTO estrofas (pista_id, orden, vector) VALUES (?1, ?2, ?3)",
                    params![pista, *orden as i64, comprimir(v)],
                )
                .map_err(fallo)?;
            }
        }
        tx.commit().map_err(fallo)
    }

    /// Todas las estrofas con vector de `modelo`: (canción, primer verso) y sus
    /// vectores seguidos, listos para recorrerlos.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn vectores(&self, modelo: &str) -> NsResult<Vectores> {
        let conn = self.con();
        let mut s = conn
            .prepare(
                "SELECT e.pista_id, e.orden, e.vector FROM estrofas e
                 JOIN canciones c ON c.pista_id = e.pista_id AND c.modelo = ?1
                 ORDER BY e.pista_id, e.orden",
            )
            .map_err(fallo)?;
        let mut filas = s.query([modelo]).map_err(fallo)?;
        let (mut quien, mut datos) = (Vec::new(), Vec::new());
        while let Some(f) = filas.next().map_err(fallo)? {
            let b = f
                .get_ref(2)
                .map_err(fallo)?
                .as_blob()
                .map_err(|_| NsError::StorageFailure)?;
            if b.len() != DIMENSION {
                continue;
            }
            quien.push((f.get(0).map_err(fallo)?, f.get(1).map_err(fallo)?));
            datos.extend(b.iter().map(|x| *x as i8));
        }
        Ok((quien, datos))
    }

    /// Cuántos versos de cada canción nombran cada tema.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn nombran(&self) -> NsResult<std::collections::HashMap<i64, [u8; 14]>> {
        let conn = self.con();
        let mut s = conn
            .prepare("SELECT pista_id, nombra FROM canciones")
            .map_err(fallo)?;
        let r = s
            .query_map([], |f| Ok((f.get(0)?, f.get::<_, String>(1)?)))
            .map_err(fallo)?
            .filter_map(Result::ok)
            .filter_map(|(p, j)| Some((p, serde_json::from_str(&j).ok()?)))
            .collect();
        Ok(r)
    }

    /// El idioma de cada canción que lo tiene.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn idiomas(&self) -> NsResult<std::collections::HashMap<i64, String>> {
        let conn = self.con();
        let mut s = conn
            .prepare("SELECT pista_id, idioma FROM canciones WHERE idioma IS NOT NULL")
            .map_err(fallo)?;
        let r = s
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?)))
            .map_err(fallo)?
            .collect::<rusqlite::Result<_>>()
            .map_err(fallo)?;
        Ok(r)
    }

    /// Los versos que contienen lo escrito, los mejores primero: antes la frase
    /// seguida que las palabras sueltas.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn buscar(&self, texto: &str, limite: u32) -> NsResult<Vec<Hallado>> {
        let Some(sueltas) = crate::db::busqueda::consulta(texto) else {
            return Ok(Vec::new());
        };
        let palabras: Vec<&str> = texto
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .take(12)
            .collect();
        let frase = format!("\"{}\"", palabras.join(" "));
        let conn = self.con();
        let mut salida: Vec<Hallado> = Vec::new();
        let mut vistos = std::collections::HashSet::new();
        for consulta in [
            // Con la palabra entera, «el mar» va antes que «el mariachi»; después,
            // con la última a medio escribir.
            format!("texto : {frase}"),
            format!("texto : {frase}*"),
            format!("texto : ({sueltas})"),
            format!("{{texto siguiente}} : ({sueltas})"),
            format!("traduccion : ({sueltas})"),
        ] {
            let mut s = conn
                .prepare_cached(
                    "SELECT rowid, inicio_ms, highlight(versos, 0, char(2), char(3)),
                            highlight(versos, 2, char(2), char(3))
                     FROM versos WHERE versos MATCH ?1 ORDER BY rank LIMIT ?2",
                )
                .map_err(fallo)?;
            let mut filas = s.query(params![consulta, limite]).map_err(fallo)?;
            while let Some(f) = filas.next().map_err(fallo)? {
                let id: i64 = f.get(0).map_err(fallo)?;
                if !vistos.insert(id) {
                    continue;
                }
                let texto: String = f.get(2).map_err(fallo)?;
                let marcada: Option<String> = f
                    .get::<_, Option<String>>(3)
                    .map_err(fallo)?
                    .filter(|m| m.contains(ABRE));
                // Si todo lo que coincide está en el verso siguiente, el hallazgo
                // es ese otro, que ya sale por su cuenta.
                if marcada.is_none() && !texto.contains(ABRE) {
                    continue;
                }
                salida.push(Hallado {
                    pista: id / PASO,
                    orden: usize::try_from(id % PASO).unwrap_or(0),
                    inicio_ms: f.get(1).map_err(fallo)?,
                    trozos: trozos(&texto),
                    traduccion: marcada.map(|m| trozos(&m)),
                });
            }
            if salida.len() >= limite as usize {
                break;
            }
        }
        salida.truncate(limite as usize);
        Ok(salida)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letra(l: &[&str]) -> Vec<Verso> {
        l.iter()
            .enumerate()
            .map(|(i, t)| Verso {
                texto: (*t).to_owned(),
                inicio_ms: Some(i as u32 * 1000),
                traduccion: None,
            })
            .collect()
    }

    fn con_letras() -> (tempfile_propio::Carpeta, Indice) {
        let dir = tempfile_propio::Carpeta::nueva();
        let i = Indice::abrir(&dir.0).unwrap();
        let a = letra(&[
            "Camino solo por la playa",
            "y el mar me nombra",
            "Adiós, mi amor",
        ]);
        i.poner(1, "1", Some("es"), &a).unwrap();
        let b = letra(&["El amor es mi enemigo", "Nunca digas adiós"]);
        i.poner(2, "1", Some("es"), &b).unwrap();
        (dir, i)
    }

    /// Una carpeta temporal que se borra sola.
    mod tempfile_propio {
        pub struct Carpeta(pub std::path::PathBuf);
        impl Carpeta {
            pub fn nueva() -> Self {
                static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let d = std::env::temp_dir().join(format!("ns-versos-{}-{n}", std::process::id()));
                std::fs::create_dir_all(&d).unwrap();
                Self(d)
            }
        }
        impl Drop for Carpeta {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn la_frase_seguida_va_antes_que_las_palabras_sueltas() {
        let (_d, i) = con_letras();
        let r = i.buscar("mi amor", 10).unwrap();
        assert_eq!((r[0].pista, r[0].orden), (1, 2));
        assert_eq!(r[1].pista, 2);
    }

    #[test]
    fn la_palabra_entera_va_antes_que_la_que_solo_empieza_igual() {
        let (_d, i) = con_letras();
        let c = letra(&["El mariachi", "El mariachi, el mariachi"]);
        i.poner(3, "1", Some("es"), &c).unwrap();
        let r = i.buscar("el mar", 10).unwrap();
        assert_eq!((r[0].pista, r[0].orden), (1, 1));
        assert_eq!(r[1].pista, 3);
    }

    #[test]
    fn se_encuentra_sin_tildes_y_se_marca_lo_que_coincide() {
        let (_d, i) = con_letras();
        let r = i.buscar("adios", 10).unwrap();
        assert_eq!(r.len(), 2);
        assert!(r[0].trozos.iter().any(|(t, m)| *m && t == "Adiós"));
    }

    #[test]
    fn una_frase_partida_en_dos_versos_se_encuentra() {
        let (_d, i) = con_letras();
        let r = i.buscar("por la playa y el mar", 10).unwrap();
        assert_eq!((r[0].pista, r[0].orden), (1, 0));
    }

    #[test]
    fn la_sintaxis_del_motor_no_rompe_la_busqueda() {
        let (_d, i) = con_letras();
        for q in ["\"", "NEAR(", "a* OR -", "()", "texto:", "^"] {
            assert!(i.buscar(q, 5).is_ok(), "{q}");
        }
    }

    #[test]
    fn cambiar_una_letra_sustituye_la_anterior_y_deja_sus_vectores_pendientes() {
        let (_d, i) = con_letras();
        let h = i.sellos().unwrap()[&1].1.clone();
        i.poner_vectores(1, &h, "m", &[(0, vec![0.05; DIMENSION])])
            .unwrap();
        assert_eq!(i.cuenta("m").unwrap(), (2, 1));
        assert_eq!(i.vectores("m").unwrap().0, [(1, 0)]);
        let n = letra(&["Otra letra"]);
        i.poner(1, "2", None, &n).unwrap();
        assert!(i.buscar("playa", 5).unwrap().is_empty());
        assert_eq!(i.cuenta("m").unwrap(), (2, 0));
        // Los vectores de la letra vieja llegan tarde: no se guardan.
        i.poner_vectores(1, &h, "m", &[(0, vec![0.05; DIMENSION])])
            .unwrap();
        assert_eq!(i.cuenta("m").unwrap(), (2, 0));
        i.quitar(1).unwrap();
        assert_eq!(i.sellos().unwrap().len(), 1);
    }

    #[test]
    fn un_indice_danado_se_rehace() {
        let d = tempfile_propio::Carpeta::nueva();
        std::fs::write(Indice::ruta(&d.0), b"esto no es una base").unwrap();
        assert!(Indice::abrir(&d.0).unwrap().sellos().unwrap().is_empty());
    }

    #[test]
    fn las_estrofas_se_solapan_y_no_se_repiten() {
        let v = letra(&["a b", "c d", "e f", "g h", "i j", "k l", "m n", "o p"]);
        let e = estrofas(&v);
        assert_eq!(e[0], (0, "a b. c d. e f. g h".to_owned()));
        assert_eq!(e[1].0, 3);
        assert_eq!(
            estrofas(&letra(&["uno dos tres cuatro cinco"; 40])).len(),
            1
        );
        assert!(estrofas(&[]).is_empty());
    }

    #[test]
    fn un_tarareo_no_cuenta_como_estrofa() {
        assert!(estrofas(&letra(&["oh, oh, oh", "tiki tiki", "oh", "tiki"])).is_empty());
    }

    #[test]
    fn comprimir_un_vector_conserva_su_parecido() {
        let mut a: Vec<f32> = (0..DIMENSION)
            .map(|i| ((i * 37 % 101) as f32) - 50.0)
            .collect();
        let mut b: Vec<f32> = (0..DIMENSION)
            .map(|i| ((i * 53 % 97) as f32) - 40.0)
            .collect();
        super::super::modelo::normalizar(&mut a);
        super::super::modelo::normalizar(&mut b);
        let c: Vec<i8> = comprimir(&b).into_iter().map(|x| x as i8).collect();
        let exacto = super::super::modelo::producto(&a, &b);
        assert!((parecido(&a, &c) - exacto).abs() < 0.01);
    }
}
