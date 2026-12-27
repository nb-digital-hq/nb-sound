//! Las emisoras en vivo (ADR-021): el directorio abierto de Radio Browser y las
//! favoritas del usuario.
//!
//! La radio AM y FM llega por internet, nunca por una antena: el directorio no
//! dice en qué banda emite cada una, así que se deduce del nombre y de las
//! etiquetas («Radio Uno 94.5 FM», «La Voz 1010 AM»). Lo que no se deja deducir
//! es «solo en línea».
//!
//! Nada sale sin consentimiento: buscar necesita el servicio `RadioBrowser`, y
//! escuchar, `RadioEnVivo`, que además solo admite el servidor de la emisora
//! que el usuario eligió. No se avisa al directorio de qué se escucha (su
//! contador de clics es opcional y aquí no se usa).

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{transaccion_de_escritura, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::net::{Red, Servicio};

const DIRECTORIO: &str = "https://all.api.radio-browser.info/json";
/// Tope de resultados: una página de la vista.
pub const MAX_RESULTADOS: u32 = 60;
pub const MAX_FAVORITAS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Banda {
    Am,
    Fm,
    Web,
}

impl Banda {
    fn clave(self) -> &'static str {
        match self {
            Self::Am => "am",
            Self::Fm => "fm",
            Self::Web => "web",
        }
    }

    fn desde(c: &str) -> Self {
        match c {
            "am" => Self::Am,
            "fm" => Self::Fm,
            _ => Self::Web,
        }
    }
}

/// Una emisora en vivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EmisoraVivo {
    pub uuid: String,
    pub nombre: String,
    pub url: String,
    pub pais: String,
    pub idioma: String,
    pub etiquetas: String,
    pub codec: String,
    pub bitrate: u32,
    pub banda: Banda,
    /// MHz en FM, kHz en AM.
    pub frecuencia: Option<f64>,
    pub favorita: bool,
}

/// Lo que se busca.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BusquedaVivo {
    pub texto: Option<String>,
    /// Código ISO 3166-1 de dos letras.
    pub pais: Option<String>,
    pub etiqueta: Option<String>,
    pub banda: Option<Banda>,
}

/// La banda y la frecuencia de una emisora por su nombre y etiquetas.
#[must_use]
pub fn banda_de(nombre: &str, etiquetas: &str) -> (Banda, Option<f64>) {
    let crudo: Vec<char> = format!("{nombre} {etiquetas}")
        .to_lowercase()
        .chars()
        .collect();
    // La coma decimal («101,3») no separa: se pasa a punto antes de partir.
    let texto: String = crudo
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let entre_cifras = i > 0
                && crudo[i - 1].is_ascii_digit()
                && crudo.get(i + 1).is_some_and(char::is_ascii_digit);
            if c == ',' && entre_cifras {
                '.'
            } else {
                c
            }
        })
        .collect();
    let palabras: Vec<&str> = texto
        .split(|c: char| {
            c.is_whitespace() || c == ',' || c == '-' || c == '|' || c == '(' || c == ')'
        })
        .filter(|p| !p.is_empty())
        .collect();
    for (i, p) in palabras.iter().enumerate() {
        // «94.5fm» pegado o «94.5 fm» separado.
        let (num, banda) = if let Some(n) = p.strip_suffix("fm").filter(|n| !n.is_empty()) {
            (Some(n), Some(Banda::Fm))
        } else if let Some(n) = p.strip_suffix("am").filter(|n| !n.is_empty()) {
            (Some(n), Some(Banda::Am))
        } else if *p == "fm" || *p == "am" {
            let b = if *p == "fm" { Banda::Fm } else { Banda::Am };
            (i.checked_sub(1).map(|j| palabras[j]), Some(b))
        } else {
            (None, None)
        };
        let Some(banda) = banda else { continue };
        let f = num.and_then(|n| n.replace(',', ".").parse::<f64>().ok());
        match (banda, f) {
            (Banda::Fm, Some(f)) if (87.5..=108.0).contains(&f) => return (Banda::Fm, Some(f)),
            (Banda::Am, Some(f)) if (530.0..=1710.0).contains(&f) => return (Banda::Am, Some(f)),
            (b, _) if *p == "fm" || *p == "am" => return (b, None),
            _ => {}
        }
    }
    (Banda::Web, None)
}

#[derive(Deserialize)]
struct Crudo {
    stationuuid: String,
    name: String,
    #[serde(default)]
    url_resolved: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    countrycode: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    tags: String,
    #[serde(default)]
    codec: String,
    #[serde(default)]
    bitrate: u32,
    #[serde(default)]
    lastcheckok: u8,
}

fn limpiar(s: &str, tope: usize) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .take(tope)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Interpreta la respuesta del directorio. Descarta lo que no se puede escuchar.
///
/// # Errors
///
/// [`NsError::NetworkFailure`] si no es la respuesta esperada.
pub fn interpretar(json: &[u8]) -> NsResult<Vec<EmisoraVivo>> {
    let crudas: Vec<Crudo> = serde_json::from_slice(json).map_err(|_| NsError::NetworkFailure)?;
    Ok(crudas
        .into_iter()
        .filter(|c| c.lastcheckok == 1)
        .filter_map(|c| {
            let url = if c.url_resolved.is_empty() {
                c.url
            } else {
                c.url_resolved
            };
            let url = limpiar(&url, 500);
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return None;
            }
            // Las listas (.m3u, .pls) no son audio: el directorio ya resuelve la
            // mayoría; las que no, se dejan fuera.
            let minus = url.to_lowercase();
            if minus.ends_with(".m3u") || minus.ends_with(".pls") || minus.ends_with(".m3u8") {
                return None;
            }
            let nombre = limpiar(&c.name, 120);
            if nombre.is_empty() || c.stationuuid.len() > 64 {
                return None;
            }
            let etiquetas = limpiar(&c.tags, 200);
            let (banda, frecuencia) = banda_de(&nombre, &etiquetas);
            Some(EmisoraVivo {
                uuid: c.stationuuid,
                nombre,
                url,
                pais: limpiar(&c.countrycode, 2).to_uppercase(),
                idioma: limpiar(&c.language, 60),
                etiquetas,
                codec: limpiar(&c.codec, 16),
                bitrate: c.bitrate.min(10_000),
                banda,
                frecuencia,
                favorita: false,
            })
        })
        .collect())
}

fn codificar(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// La URL de una búsqueda en el directorio.
#[must_use]
pub fn url_busqueda(b: &BusquedaVivo) -> String {
    let mut url = format!(
        "{DIRECTORIO}/stations/search?hidebroken=true&order=clickcount&reverse=true&limit={MAX_RESULTADOS}"
    );
    if let Some(t) = b.texto.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let t: String = t.chars().take(80).collect();
        url.push_str("&name=");
        url.push_str(&codificar(&t));
    }
    if let Some(p) = b
        .pais
        .as_deref()
        .filter(|p| p.len() == 2 && p.bytes().all(|c| c.is_ascii_alphabetic()))
    {
        url.push_str("&countrycode=");
        url.push_str(&p.to_uppercase());
    }
    if let Some(e) = b
        .etiqueta
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        let e: String = e.chars().take(40).collect();
        url.push_str("&tag=");
        url.push_str(&codificar(&e));
    }
    url
}

/// Busca en el directorio.
///
/// # Errors
///
/// Los de la puerta de red.
pub fn buscar(red: &Red, db: &BaseDeDatos, b: &BusquedaVivo) -> NsResult<Vec<EmisoraVivo>> {
    let cuerpo = red.obtener(Servicio::RadioBrowser, &url_busqueda(b), &[])?;
    let mut v = interpretar(&cuerpo)?;
    if let Some(banda) = b.banda {
        v.retain(|e| e.banda == banda);
    }
    let favoritas: Vec<String> = favoritas(db)?.into_iter().map(|f| f.uuid).collect();
    for e in &mut v {
        e.favorita = favoritas.contains(&e.uuid);
    }
    Ok(v)
}

/// Las favoritas guardadas.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn favoritas(db: &BaseDeDatos) -> NsResult<Vec<EmisoraVivo>> {
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(
            "SELECT uuid, nombre, url, pais, idioma, etiquetas, codec, bitrate, banda, frecuencia
             FROM radio_vivo_favoritas ORDER BY nombre COLLATE NOCASE LIMIT ?1",
        )
        .map_err(|_| NsError::StorageFailure)?;
    let v = st
        .query_map([MAX_FAVORITAS as i64], |f| {
            Ok(EmisoraVivo {
                uuid: f.get(0)?,
                nombre: f.get(1)?,
                url: f.get(2)?,
                pais: f.get(3)?,
                idioma: f.get(4)?,
                etiquetas: f.get(5)?,
                codec: f.get(6)?,
                bitrate: u32::try_from(f.get::<_, i64>(7)?).unwrap_or(0),
                banda: Banda::desde(&f.get::<_, String>(8)?),
                frecuencia: f.get(9)?,
                favorita: true,
            })
        })
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

/// # Errors
///
/// [`NsError::InvalidInput`] si la emisora no tiene una URL válida.
pub fn guardar_favorita(db: &BaseDeDatos, e: &EmisoraVivo) -> NsResult<()> {
    if !(e.url.starts_with("http://") || e.url.starts_with("https://"))
        || e.uuid.is_empty()
        || e.uuid.len() > 64
        || e.nombre.trim().is_empty()
    {
        return Err(NsError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO radio_vivo_favoritas
            (uuid, nombre, url, pais, idioma, etiquetas, codec, bitrate, banda, frecuencia)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT (uuid) DO UPDATE SET nombre = excluded.nombre, url = excluded.url",
        params![
            e.uuid,
            limpiar(&e.nombre, 120),
            limpiar(&e.url, 500),
            limpiar(&e.pais, 2),
            limpiar(&e.idioma, 60),
            limpiar(&e.etiquetas, 200),
            limpiar(&e.codec, 16),
            e.bitrate,
            e.banda.clave(),
            e.frecuencia
        ],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn quitar_favorita(db: &BaseDeDatos, uuid: &str) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM radio_vivo_favoritas WHERE uuid = ?1", [uuid])
        .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// Una favorita por su id.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn favorita(db: &BaseDeDatos, uuid: &str) -> NsResult<Option<EmisoraVivo>> {
    Ok(favoritas(db)?.into_iter().find(|f| f.uuid == uuid))
}

/// Guarda el título que dio una emisora en vivo («¿Qué acaba de sonar?»).
///
/// # Errors
///
/// [`NsError::InvalidInput`] si el título está vacío.
pub fn guardar_titulo(db: &BaseDeDatos, titulo: &str, emisora: &str) -> NsResult<()> {
    let titulo = limpiar(titulo, 200);
    if titulo.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = transaccion_de_escritura(&mut conn)?;
    let ya: Option<i64> = tx
        .query_row(
            "SELECT id FROM radio_vivo_guardadas WHERE titulo = ?1",
            [&titulo],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    if ya.is_none() {
        tx.execute(
            "INSERT INTO radio_vivo_guardadas (titulo, emisora) VALUES (?1, ?2)",
            params![titulo, limpiar(emisora, 120)],
        )
        .map_err(|_| NsError::StorageFailure)?;
    }
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// Un título guardado desde una emisora en vivo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TituloGuardado {
    #[ts(type = "number")]
    pub id: i64,
    pub titulo: String,
    pub emisora: String,
    pub guardada_en: String,
}

/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn titulos_guardados(db: &BaseDeDatos) -> NsResult<Vec<TituloGuardado>> {
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(
            "SELECT id, titulo, emisora, guardada_en FROM radio_vivo_guardadas
             ORDER BY guardada_en DESC LIMIT 200",
        )
        .map_err(|_| NsError::StorageFailure)?;
    let v = st
        .query_map([], |f| {
            Ok(TituloGuardado {
                id: f.get(0)?,
                titulo: f.get(1)?,
                emisora: f.get(2)?,
                guardada_en: f.get(3)?,
            })
        })
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_banda_se_deduce_del_nombre() {
        assert_eq!(banda_de("Radio Uno 94.5 FM", ""), (Banda::Fm, Some(94.5)));
        assert_eq!(banda_de("La Voz 1010 AM", ""), (Banda::Am, Some(1010.0)));
        assert_eq!(banda_de("Tropical 101,3fm", ""), (Banda::Fm, Some(101.3)));
        assert_eq!(banda_de("Clásica", "fm,classical"), (Banda::Fm, None));
        assert_eq!(banda_de("Lofi Beats", "lofi,chill"), (Banda::Web, None));
        // Un número fuera de banda no es una frecuencia.
        assert_eq!(banda_de("Hits 2000 FM", "").0, Banda::Fm);
        assert_eq!(banda_de("Hits 2000 FM", "").1, None);
    }

    #[test]
    fn la_respuesta_del_directorio_se_filtra_y_limpia() {
        let json = br#"[
          {"stationuuid":"a","name":"Uno 94.5 FM","url_resolved":"https://s.example/uno","countrycode":"co","language":"spanish","tags":"pop","codec":"MP3","bitrate":128,"lastcheckok":1},
          {"stationuuid":"b","name":"Rota","url_resolved":"https://s.example/rota","lastcheckok":0},
          {"stationuuid":"c","name":"Lista","url_resolved":"https://s.example/l.m3u","lastcheckok":1},
          {"stationuuid":"d","name":"Ftp","url_resolved":"ftp://s.example/x","lastcheckok":1}
        ]"#;
        let v = interpretar(json).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].pais, "CO");
        assert_eq!(v[0].banda, Banda::Fm);
        assert_eq!(v[0].frecuencia, Some(94.5));
    }

    #[test]
    fn la_busqueda_codifica_lo_que_escribe_el_usuario() {
        let u = url_busqueda(&BusquedaVivo {
            texto: Some("salsa & son".into()),
            pais: Some("co".into()),
            etiqueta: Some("tropical".into()),
            banda: None,
        });
        assert!(u.starts_with("https://all.api.radio-browser.info/json/stations/search?"));
        assert!(u.contains("&name=salsa%20%26%20son"));
        assert!(u.contains("&countrycode=CO"));
        assert!(u.contains("&tag=tropical"));
        let mal = url_busqueda(&BusquedaVivo {
            pais: Some("../x".into()),
            ..Default::default()
        });
        assert!(!mal.contains("countrycode"));
    }
}
