//! Quién hizo cada canción: quién la canta, quién la toca, quién la escribió y
//! quién la produjo.
//!
//! Salen de las etiquetas del archivo, sin red, y de MusicBrainz con una sola
//! petición por canción identificada. Lo que la persona corrige manda: después,
//! nada automático lo vuelve a tocar.

use std::path::Path;

use lofty::file::TaggedFileExt;
use lofty::prelude::ItemKey;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::musicbrainz::Fuente;
use super::texto::para_comparacion;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Créditos de una canción. Cota.
pub const MAX_CREDITOS: usize = 200;
const MAX_NOMBRE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum PapelCredito {
    /// Quien firma la canción.
    Interprete,
    Voz,
    Coros,
    Instrumento,
    Composicion,
    Letra,
    Produccion,
    Arreglos,
    Grabacion,
    Mezcla,
    Masterizacion,
    Remezcla,
}

use PapelCredito as P;

const PAPELES: [(P, &str); 12] = [
    (P::Interprete, "interprete"),
    (P::Voz, "voz"),
    (P::Coros, "coros"),
    (P::Instrumento, "instrumento"),
    (P::Composicion, "composicion"),
    (P::Letra, "letra"),
    (P::Produccion, "produccion"),
    (P::Arreglos, "arreglos"),
    (P::Grabacion, "grabacion"),
    (P::Mezcla, "mezcla"),
    (P::Masterizacion, "masterizacion"),
    (P::Remezcla, "remezcla"),
];

impl P {
    fn clave(self) -> &'static str {
        PAPELES[self as usize].1
    }

    fn desde_clave(c: &str) -> Option<Self> {
        PAPELES.iter().find(|p| p.1 == c).map(|p| p.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Credito {
    pub papel: PapelCredito,
    pub nombre: String,
    /// El instrumento, tal como lo da la fuente; vacío en lo demás.
    pub detalle: String,
}

/// Los créditos de una canción.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CreditosPista {
    /// Cota: [`MAX_CREDITOS`].
    pub creditos: Vec<Credito>,
    /// Los corrigió la persona.
    pub corregidos: bool,
    /// Ya se buscaron: si no hay, es que no se encontraron.
    pub buscados: bool,
}

/// Un crédito de un álbum y en cuántas de sus canciones está.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CreditoAlbum {
    pub papel: PapelCredito,
    pub nombre: String,
    pub detalle: String,
    pub canciones: u32,
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|_| NsError::StorageFailure)
}

fn anadir(lista: &mut Vec<Credito>, papel: P, nombre: &str, detalle: &str) {
    let nombre: String = nombre.trim().chars().take(MAX_NOMBRE).collect();
    let igual = |c: &Credito| {
        c.papel == papel
            && c.detalle == detalle
            && para_comparacion(&c.nombre) == para_comparacion(&nombre)
    };
    if !nombre.is_empty() && lista.len() < MAX_CREDITOS && !lista.iter().any(igual) {
        lista.push(Credito {
            papel,
            nombre,
            detalle: detalle.to_owned(),
        });
    }
}

/// Lo que dicen las etiquetas del archivo.
#[must_use]
pub fn de_etiquetas(ruta: &Path) -> Vec<Credito> {
    let mut lista = Vec::new();
    let Ok(archivo) = lofty::read_from_path(ruta) else {
        return lista;
    };
    let Some(tag) = archivo.primary_tag().or_else(|| archivo.first_tag()) else {
        return lista;
    };
    for (clave, papel) in [
        (ItemKey::Composer, P::Composicion),
        (ItemKey::Writer, P::Composicion),
        (ItemKey::Lyricist, P::Letra),
        (ItemKey::Producer, P::Produccion),
        (ItemKey::Arranger, P::Arreglos),
        (ItemKey::Engineer, P::Grabacion),
        (ItemKey::MixEngineer, P::Mezcla),
        (ItemKey::Remixer, P::Remezcla),
    ] {
        for texto in tag.get_strings(clave) {
            // Varias personas en una etiqueta van separadas por `;` o por ` / `.
            for nombre in texto.split(';').flat_map(|t| t.split(" / ")) {
                anadir(&mut lista, papel, nombre, "");
            }
        }
    }
    lista
}

fn texto<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn lista_de<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    v.get(k).and_then(Value::as_array).into_iter().flatten()
}

fn de_relacion(r: &Value, lista: &mut Vec<Credito>) {
    let nombre = r
        .get("artist")
        .map(|a| texto(a, "name"))
        .unwrap_or_default();
    let atributos: Vec<&str> = lista_de(r, "attributes")
        .filter_map(Value::as_str)
        .collect();
    let papel = match texto(r, "type") {
        "vocal" => {
            let de_fondo = |a: &&str| a.contains("background") || a.contains("choir");
            if atributos.iter().any(de_fondo) {
                P::Coros
            } else {
                P::Voz
            }
        }
        "instrument" => {
            let no = ["additional", "guest", "solo", "minor"];
            let mut alguno = false;
            for a in atributos.iter().filter(|a| !no.contains(a)) {
                anadir(lista, P::Instrumento, nombre, a);
                alguno = true;
            }
            if !alguno {
                anadir(lista, P::Instrumento, nombre, "");
            }
            return;
        }
        "programming" => return anadir(lista, P::Instrumento, nombre, "programming"),
        "performing orchestra" => return anadir(lista, P::Instrumento, nombre, "orchestra"),
        "composer" | "writer" => P::Composicion,
        "lyricist" | "librettist" => P::Letra,
        "producer" => P::Produccion,
        "arranger" | "instrument arranger" | "vocal arranger" | "orchestrator" => P::Arreglos,
        "engineer" | "recording" | "audio" | "sound" => P::Grabacion,
        "mix" => P::Mezcla,
        "mastering" => P::Masterizacion,
        "remixer" => P::Remezcla,
        _ => return,
    };
    anadir(lista, papel, nombre, "");
}

/// Los créditos de una grabación de MusicBrainz con sus relaciones.
#[must_use]
pub fn de_grabacion(g: &Value) -> Vec<Credito> {
    let mut lista = Vec::new();
    for a in lista_de(g, "artist-credit") {
        if let Some(artista) = a.get("artist") {
            anadir(&mut lista, P::Interprete, texto(artista, "name"), "");
        }
    }
    for r in lista_de(g, "relations") {
        match r.get("work") {
            Some(obra) => lista_de(obra, "relations").for_each(|r| de_relacion(r, &mut lista)),
            None => de_relacion(r, &mut lista),
        }
    }
    lista.sort_by_key(|c| c.papel);
    lista
}

/// Lo que se añade a lo que ya había, sin repetir.
fn juntar(mut primero: Vec<Credito>, segundo: &[Credito]) -> Vec<Credito> {
    for c in segundo {
        anadir(&mut primero, c.papel, &c.nombre, &c.detalle);
    }
    primero.sort_by_key(|c| c.papel);
    primero
}

/// Los créditos guardados de una canción.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn leer(db: &BaseDeDatos, pista: i64) -> NsResult<CreditosPista> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare_cached(
        "SELECT papel, nombre, detalle FROM creditos WHERE pista_id = ?1 ORDER BY orden LIMIT ?2",
    ))?;
    let filas = bd(s.query_map(params![pista, MAX_CREDITOS as i64], |f| {
        Ok((f.get::<_, String>(0)?, f.get(1)?, f.get(2)?))
    }))?;
    let mut creditos = Vec::new();
    for f in filas {
        let (papel, nombre, detalle) = bd(f)?;
        if let Some(papel) = P::desde_clave(&papel) {
            creditos.push(Credito {
                papel,
                nombre,
                detalle,
            });
        }
    }
    let corregida: Option<bool> = bd(conn
        .query_row(
            "SELECT corregida FROM creditos_busqueda WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional())?;
    Ok(CreditosPista {
        creditos,
        corregidos: corregida == Some(true),
        buscados: corregida.is_some(),
    })
}

/// Los de un álbum: cada persona una vez, primero quien está en más canciones.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn de_album(db: &BaseDeDatos, album: i64) -> NsResult<Vec<CreditoAlbum>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT c.papel, c.nombre, c.detalle, count(*) AS n
           FROM creditos c JOIN pistas p ON p.id = c.pista_id
          WHERE p.album_id = ?1 AND p.estado = 'biblioteca'
          GROUP BY c.papel, c.nombre, c.detalle
          ORDER BY n DESC, min(c.orden), c.nombre LIMIT ?2",
    ))?;
    let filas = bd(s.query_map(params![album, 5 * MAX_CREDITOS as i64], |f| {
        Ok((
            f.get::<_, String>(0)?,
            f.get(1)?,
            f.get(2)?,
            f.get::<_, u32>(3)?,
        ))
    }))?;
    let mut lista = Vec::new();
    for f in filas {
        let (papel, nombre, detalle, canciones) = bd(f)?;
        if let Some(papel) = P::desde_clave(&papel) {
            lista.push(CreditoAlbum {
                papel,
                nombre,
                detalle,
                canciones,
            });
        }
    }
    lista.sort_by_key(|c| c.papel);
    Ok(lista)
}

/// Quiénes cantan, por orden: las voces si constan, y si no, quienes la firman.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn cantantes(db: &BaseDeDatos, pista: i64) -> NsResult<Vec<String>> {
    let c = leer(db, pista)?.creditos;
    let de = |p: P| -> Vec<String> {
        c.iter()
            .filter(|c| c.papel == p)
            .map(|c| c.nombre.clone())
            .collect()
    };
    let (firman, voces) = (de(P::Interprete), de(P::Voz));
    // Las voces solo mandan si no se dejan fuera a nadie que firme: en un dúo a
    // veces MusicBrainz solo apunta la de una de las dos personas.
    Ok(if voces.len() > firman.len() {
        voces
    } else {
        firman
    })
}

fn escribir(db: &BaseDeDatos, pista: i64, lista: &[Credito], origen: &str) -> NsResult<()> {
    let corregida = origen == "usuario";
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let ya: bool = bd(tx
        .query_row(
            "SELECT corregida FROM creditos_busqueda WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional())?
    .unwrap_or(false);
    if ya && !corregida {
        return Ok(());
    }
    bd(tx.execute("DELETE FROM creditos WHERE pista_id = ?1", [pista]))?;
    for (i, c) in lista.iter().enumerate() {
        bd(tx.execute(
            "INSERT OR IGNORE INTO creditos (pista_id, orden, papel, nombre, detalle, origen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                pista,
                i as i64,
                c.papel.clave(),
                c.nombre,
                c.detalle,
                origen
            ],
        ))?;
    }
    // Las etiquetas no cuentan como búsqueda: falta preguntar.
    if origen != "etiqueta" {
        bd(tx.execute(
            "INSERT INTO creditos_busqueda (pista_id, corregida) VALUES (?1, ?2)
             ON CONFLICT (pista_id) DO UPDATE SET corregida = excluded.corregida,
                intentada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![pista, corregida],
        ))?;
    }
    bd(tx.commit())
}

/// Lo que se sabe sin red, al importar.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn guardar_etiquetas(db: &BaseDeDatos, pista: i64, ruta: &Path) -> NsResult<()> {
    let lista = de_etiquetas(ruta);
    if lista.is_empty() || leer(db, pista)?.buscados {
        return Ok(());
    }
    escribir(db, pista, &lista, "etiqueta")
}

/// Lo que corrige la persona.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con demasiados o sin nombre; [`NsError::StorageFailure`].
pub fn corregir(db: &BaseDeDatos, pista: i64, lista: &[Credito]) -> NsResult<()> {
    let mal = |c: &Credito| c.nombre.trim().is_empty() || c.nombre.chars().count() > MAX_NOMBRE;
    if lista.len() > MAX_CREDITOS || lista.iter().any(mal) {
        return Err(NsError::InvalidInput);
    }
    escribir(db, pista, &juntar(Vec::new(), lista), "usuario")
}

/// Pregunta a MusicBrainz por los créditos de una canción identificada. Devuelve si
/// encontró algo. Un fallo de la red no cuenta como intento.
///
/// # Errors
///
/// Los de la red; [`NsError::StorageFailure`].
pub fn buscar(db: &BaseDeDatos, fuente: &dyn Fuente, pista: i64) -> NsResult<bool> {
    let mbid: Option<String> = bd(db.conexion()?.query_row(
        "SELECT mbid_grabacion FROM pistas WHERE id = ?1",
        [pista],
        |f| f.get(0),
    ))?;
    let valido =
        |m: &String| m.len() == 36 && m.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    let g = match mbid.filter(valido) {
        Some(m) => fuente.pedir(&format!(
            "recording/{m}?fmt=json&inc=artist-credits+artist-rels+work-rels+work-level-rels"
        ))?,
        None => None,
    };
    let nuevos = g.as_ref().map(de_grabacion).unwrap_or_default();
    let todos = juntar(nuevos.clone(), &leer(db, pista)?.creditos);
    escribir(db, pista, &todos, "musicbrainz")?;
    Ok(!nuevos.is_empty())
}

/// Las canciones identificadas cuyos créditos no se han buscado, o que no dieron
/// nada hace más de un mes. Primero lo que más se escucha.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pendientes(db: &BaseDeDatos, limite: i64) -> NsResult<Vec<i64>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT p.id FROM pistas p LEFT JOIN creditos_busqueda b ON b.pista_id = p.id
          WHERE p.estado = 'biblioteca' AND p.mbid_grabacion IS NOT NULL
            AND (b.pista_id IS NULL
                 OR (b.corregida = 0
                     AND b.intentada_en < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-30 days')
                     AND NOT EXISTS (SELECT 1 FROM creditos c WHERE c.pista_id = p.id)))
          ORDER BY p.reproducciones DESC, p.id LIMIT ?1",
    ))?;
    let filas = bd(s.query_map([limite], |f| f.get(0)))?;
    bd(filas.collect())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    struct Fija(Option<Value>);
    impl Fuente for Fija {
        fn pedir(&self, ruta: &str) -> NsResult<Option<Value>> {
            assert!(ruta.starts_with("recording/") && ruta.contains("work-level-rels"));
            Ok(self.0.clone())
        }
    }

    fn base() -> BaseDeDatos {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO artistas (id, nombre, clave) VALUES (1, 'a', 'a');
                 INSERT INTO albumes (id, artista_id, titulo, clave) VALUES (1, 1, 'x', 'x');
                 INSERT INTO pistas (id, album_id, titulo, ruta, mbid_grabacion) VALUES
                    (1, 1, 'uno', '1.mp3', '00000000-0000-0000-0000-000000000001'),
                    (2, 1, 'dos', '2.mp3', '00000000-0000-0000-0000-000000000002'),
                    (3, 1, 'tres', '3.mp3', NULL);",
            )
            .unwrap();
        db
    }

    fn grabacion() -> Value {
        let de = |tipo: &str, nombre: &str, atributos: &[&str]| json!({"type": tipo, "attributes": atributos, "artist": {"name": nombre}});
        json!({
            "artist-credit": [{"artist": {"name": "Ana"}}, {"artist": {"name": "Beto"}}],
            "relations": [
                de("mix", "Eva", &[]),
                de("vocal", "Ana", &["lead vocals"]),
                de("vocal", "Coral", &["background vocals"]),
                de("instrument", "Dani", &["guitar", "bass"]),
                de("phonographic copyright", "Sello", &[]),
                {"type": "performance", "work": {"relations": [
                    de("writer", "Ana", &[]), de("lyricist", "Beto", &[]), {"type": "based on"},
                ]}},
            ],
        })
    }

    #[test]
    fn una_grabacion_da_a_cada_quien_su_papel() {
        let c = de_grabacion(&grabacion());
        let hay = |p: P, n: &str, d: &str| {
            c.iter()
                .any(|c| c.papel == p && c.nombre == n && c.detalle == d)
        };
        assert!(hay(P::Interprete, "Beto", "") && hay(P::Voz, "Ana", ""));
        assert!(hay(P::Coros, "Coral", "") && hay(P::Mezcla, "Eva", ""));
        assert!(hay(P::Instrumento, "Dani", "guitar") && hay(P::Instrumento, "Dani", "bass"));
        assert!(hay(P::Composicion, "Ana", "") && hay(P::Letra, "Beto", ""));
        assert_eq!(c.len(), 9);
    }

    #[test]
    fn se_buscan_una_vez_y_lo_corregido_no_se_toca() {
        let db = base();
        assert_eq!(pendientes(&db, 10).unwrap(), [1, 2]);
        assert!(buscar(&db, &Fija(Some(grabacion())), 1).unwrap());
        assert!(!buscar(&db, &Fija(None), 2).unwrap());
        assert!(pendientes(&db, 10).unwrap().is_empty());
        assert_eq!(cantantes(&db, 1).unwrap(), ["Ana", "Beto"]);
        let mio = Credito {
            papel: P::Voz,
            nombre: "Carla".into(),
            detalle: String::new(),
        };
        corregir(&db, 1, std::slice::from_ref(&mio)).unwrap();
        buscar(&db, &Fija(Some(grabacion())), 1).unwrap();
        let c = leer(&db, 1).unwrap();
        assert_eq!((c.creditos, c.corregidos), (vec![mio.clone()], true));
        assert_eq!(cantantes(&db, 1).unwrap(), ["Carla"]);
        let vacio = Credito {
            nombre: "  ".into(),
            ..mio
        };
        assert_eq!(corregir(&db, 1, &[vacio]), Err(NsError::InvalidInput));
        let a = de_album(&db, 1).unwrap();
        assert_eq!((a.len(), a[0].canciones), (1, 1));
    }
}
