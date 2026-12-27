//! Las emisoras propias (ADR-021): qué son, de dónde salen y su identidad.
//!
//! Hay dos clases. Las **automáticas** las agrupa NB Sound con lo que sabe de la
//! biblioteca (género, década, energía, calma, favoritas y redescubrimiento) y
//! se regeneran al pedirlo; conservan su dial y su identidad mientras su clave
//! exista. Las **del usuario** salen de «Convertir en emisora» sobre una
//! playlist o un artista con al menos [`MIN_PISTAS`] canciones: con menos, el
//! reloj repetiría demasiado pronto y dejaría de parecer una radio.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::reloj::{semilla_de, PistaReloj, Reloj};
use crate::db::{transaccion_de_escritura, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Canciones mínimas para que algo sea una emisora.
pub const MIN_PISTAS: usize = 20;
/// Tope de emisoras automáticas: las de perfil más favoritas y redescubrimiento.
/// Una barra con cuarenta emisoras deja de ser una barra.
pub const MAX_AUTOMATICAS: usize = super::perfiles::MAX_PERFILES + 2;
/// Tope de pistas por emisora: el reloj es O(n) por consulta.
pub const MAX_PISTAS: usize = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum OrigenEmisora {
    Playlist,
    Artista,
    Genero,
    Epoca,
    Energia,
    Calma,
    Favoritas,
    Redescubrimiento,
}

impl OrigenEmisora {
    fn clave(self) -> &'static str {
        match self {
            Self::Playlist => "playlist",
            Self::Artista => "artista",
            Self::Genero => "genero",
            Self::Epoca => "epoca",
            Self::Energia => "energia",
            Self::Calma => "calma",
            Self::Favoritas => "favoritas",
            Self::Redescubrimiento => "redescubrimiento",
        }
    }

    fn desde(c: &str) -> Self {
        match c {
            "playlist" => Self::Playlist,
            "artista" => Self::Artista,
            "genero" => Self::Genero,
            "epoca" => Self::Epoca,
            "energia" => Self::Energia,
            "calma" => Self::Calma,
            "favoritas" => Self::Favoritas,
            _ => Self::Redescubrimiento,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Personalidad {
    Cercana,
    Energica,
    Nocturna,
    Elegante,
    Divertida,
}

impl Personalidad {
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Cercana => "cercana",
            Self::Energica => "energica",
            Self::Nocturna => "nocturna",
            Self::Elegante => "elegante",
            Self::Divertida => "divertida",
        }
    }

    #[must_use]
    pub fn desde(c: &str) -> Self {
        match c {
            "energica" => Self::Energica,
            "nocturna" => Self::Nocturna,
            "elegante" => Self::Elegante,
            "divertida" => Self::Divertida,
            _ => Self::Cercana,
        }
    }
}

/// Cuánto habla el locutor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum FrecuenciaLocutor {
    Apagado,
    Poca,
    Normal,
    Mucha,
}

impl FrecuenciaLocutor {
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Apagado => "apagado",
            Self::Poca => "poca",
            Self::Normal => "normal",
            Self::Mucha => "mucha",
        }
    }

    #[must_use]
    pub fn desde(c: &str) -> Self {
        match c {
            "apagado" => Self::Apagado,
            "poca" => Self::Poca,
            "mucha" => Self::Mucha,
            _ => Self::Normal,
        }
    }

    /// Cada cuántas transiciones habla, de media (0: nunca).
    #[must_use]
    pub fn cada(self) -> u32 {
        match self {
            Self::Apagado => 0,
            Self::Poca => 5,
            Self::Normal => 3,
            Self::Mucha => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum ColorAcustico {
    Ninguno,
    Calida,
    Broadcast,
    Vinilo,
}

impl ColorAcustico {
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Ninguno => "ninguno",
            Self::Calida => "calida",
            Self::Broadcast => "broadcast",
            Self::Vinilo => "vinilo",
        }
    }

    #[must_use]
    pub fn desde(c: &str) -> Self {
        match c {
            "calida" => Self::Calida,
            "broadcast" => Self::Broadcast,
            "vinilo" => Self::Vinilo,
            _ => Self::Ninguno,
        }
    }

    #[must_use]
    pub fn efecto(self) -> crate::audio::efectos::Color {
        crate::audio::efectos::Color::desde_clave(self.clave())
    }
}

/// La franja horaria de una emisora con programación por horario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Franja {
    Madrugada,
    Manana,
    Tarde,
    Noche,
}

impl Franja {
    /// La franja de una hora local (0 a 23).
    #[must_use]
    pub fn de_hora(hora: u32) -> Self {
        match hora {
            0..=5 => Self::Madrugada,
            6..=11 => Self::Manana,
            12..=18 => Self::Tarde,
            _ => Self::Noche,
        }
    }

    /// La franja de un instante con el desfase horario del equipo.
    #[must_use]
    pub fn en(ahora_ms: i64, desfase_min: i32) -> Self {
        let local = ahora_ms + i64::from(desfase_min) * 60_000;
        let hora = local.div_euclid(3_600_000).rem_euclid(24);
        Self::de_hora(u32::try_from(hora).unwrap_or(0))
    }

    fn sufijo(self) -> &'static str {
        match self {
            Self::Madrugada => "madrugada",
            Self::Manana => "manana",
            Self::Tarde => "tarde",
            Self::Noche => "noche",
        }
    }

    /// La condición sobre `rasgos` (alias `r`) de las canciones de la franja.
    fn condicion(self) -> &'static str {
        match self {
            Self::Madrugada => "(r.calma >= 0.5 OR r.energia < 0.4)",
            Self::Manana => "(r.valencia >= 0.5 AND r.energia >= 0.4)",
            Self::Tarde => "(r.bailabilidad >= 0.5 OR r.para_fiesta >= 0.5)",
            Self::Noche => "(r.para_la_noche >= 0.5 OR r.melancolia >= 0.5)",
        }
    }
}

/// Una emisora tal como la ve la interfaz.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Emisora {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub clave: String,
    pub origen: OrigenEmisora,
    pub tema: String,
    pub dial: f64,
    pub tono: u16,
    pub forma: String,
    pub personalidad: Personalidad,
    pub locutores: u8,
    pub frecuencia_locutor: FrecuenciaLocutor,
    pub hablar_encima: bool,
    pub color_acustico: ColorAcustico,
    pub voces: Vec<String>,
    pub por_horario: bool,
    pub automatica: bool,
    pub pistas: u32,
}

/// Lo que se puede cambiar de una emisora.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AjustesEmisora {
    pub nombre: Option<String>,
    pub personalidad: Personalidad,
    pub locutores: u8,
    pub frecuencia_locutor: FrecuenciaLocutor,
    pub hablar_encima: bool,
    pub color_acustico: ColorAcustico,
    pub voces: Vec<String>,
    pub por_horario: bool,
}

const FORMAS: [&str; 5] = ["circulo", "rombo", "hexagono", "onda", "estrella"];
/// Los canales de la FM en América: de 88,1 a 107,9 MHz en décimas impares,
/// uno cada 200 kHz, para que ninguna emisora caiga «entre» dos.
const CANALES: u64 = 100;
/// La separación entre emisoras, en canales de 200 kHz, de mejor a peor: el
/// tercer adyacente (0,6 MHz) es lo recomendado en una misma ciudad; si no caben,
/// el segundo (0,4 MHz). El primero (0,2 MHz) solo con la banda ya llena (más de
/// 33 emisoras): antes que no poder crear una, que se oigan pegadas.
const SEPARACIONES: [i64; 3] = [3, 2, 1];
/// La frecuencia imagen de los receptores (frecuencia intermedia de 10,7 MHz):
/// dos emisoras separadas 10,6 o 10,8 MHz se mezclan en radios sencillas.
const IMAGEN: [i64; 2] = [53, 54];

fn dial_de(k: u64) -> f64 {
    ((881 + 2 * k) as f64) / 10.0
}

/// El canal de una frecuencia (puede caer fuera de la banda en diales antiguos).
fn canal_de(dial: f64) -> i64 {
    ((dial * 10.0).round() as i64 - 881).div_euclid(2)
}

/// Si una emisora en el canal `k` convive con las de `ocupados` a `separacion`.
fn cabe(k: i64, ocupados: &[i64], separacion: i64, sin_imagen: bool) -> bool {
    ocupados.iter().all(|&o| {
        let d = (k - o).abs();
        d >= separacion && !(sin_imagen && IMAGEN.contains(&d))
    })
}

/// El canal de una emisora nueva: parte de uno que sale de su clave (siempre el
/// mismo) y busca el primero que respete la mejor separación posible.
fn elegir_dial(clave: &str, ocupados: &[f64]) -> Option<f64> {
    let ocupados: Vec<i64> = ocupados.iter().map(|&d| canal_de(d)).collect();
    let inicio = semilla_de(clave) % CANALES;
    for separacion in SEPARACIONES {
        for sin_imagen in [true, false] {
            for paso in 0..CANALES {
                let k = (inicio + paso) % CANALES;
                if cabe(k as i64, &ocupados, separacion, sin_imagen) {
                    return Some(dial_de(k));
                }
            }
        }
    }
    None
}

fn diales(conn: &Connection) -> NsResult<Vec<f64>> {
    let mut st = conn
        .prepare("SELECT dial FROM emisoras")
        .map_err(|_| NsError::StorageFailure)?;
    let v = st
        .query_map([], |f| f.get::<_, f64>(0))
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

fn dial_libre(conn: &Connection, clave: &str) -> NsResult<f64> {
    elegir_dial(clave, &diales(conn)?).ok_or(NsError::InvalidInput)
}

/// Los diales de unas emisoras (id, clave, dial; por orden de creación) con la
/// separación de la FM. Primero se decide quién se queda: la que ya está bien
/// (en orden de creación) conserva su frecuencia. Después se mudan las demás,
/// contando con todas las que se quedan, así que ninguna cae donde ya hay otra.
/// Siempre da lo mismo para lo mismo: aplicarlo dos veces no cambia nada.
fn repartir_diales(emisoras: &[(i64, String, f64)]) -> Vec<(i64, f64)> {
    let mut quedan: Vec<f64> = Vec::new();
    let mut mudan: Vec<&(i64, String, f64)> = Vec::new();
    for e in emisoras {
        let canales: Vec<i64> = quedan.iter().map(|&d| canal_de(d)).collect();
        let k = canal_de(e.2);
        let en_banda = (0..CANALES as i64).contains(&k) && (e.2 * 10.0).round() as i64 % 2 == 1;
        if en_banda && cabe(k, &canales, SEPARACIONES[0], true) {
            quedan.push(e.2);
        } else {
            mudan.push(e);
        }
    }
    let mut cambios = Vec::new();
    for (id, clave, dial) in mudan {
        let nuevo = elegir_dial(clave, &quedan).unwrap_or(*dial);
        quedan.push(nuevo);
        if (nuevo - dial).abs() > 1e-6 {
            cambios.push((*id, nuevo));
        }
    }
    cambios
}

/// Muda las emisoras que se pisan (las creadas antes de que el dial respetara la
/// separación de la FM).
fn separar_diales(db: &BaseDeDatos) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let emisoras: Vec<(i64, String, f64)> = {
        let mut st = conn
            .prepare("SELECT id, clave, dial FROM emisoras ORDER BY id")
            .map_err(|_| NsError::StorageFailure)?;
        let v = st
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))
            .map_err(|_| NsError::StorageFailure)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| NsError::StorageFailure)?;
        v
    };
    let cambios = repartir_diales(&emisoras);
    if cambios.is_empty() {
        return Ok(());
    }
    let tx = transaccion_de_escritura(&mut conn)?;
    // El dial es único: una mudanza no puede pasar, ni por un momento, por el
    // dial de otra que también se muda. Primero van todas a un sitio provisional
    // fuera de la rejilla (87,50x MHz, donde no cae ninguna) y luego a su dial.
    for (i, (id, _)) in cambios.iter().enumerate() {
        tx.execute(
            "UPDATE emisoras SET dial = ?2 WHERE id = ?1",
            params![id, 87.5 + i as f64 * 0.0001],
        )
        .map_err(|_| NsError::StorageFailure)?;
    }
    for (id, dial) in &cambios {
        tx.execute(
            "UPDATE emisoras SET dial = ?2 WHERE id = ?1",
            params![id, dial],
        )
        .map_err(|_| NsError::StorageFailure)?;
    }
    tx.commit().map_err(|_| NsError::StorageFailure)
}

fn identidad(clave: &str) -> (u16, &'static str) {
    let h = semilla_de(clave);
    ((h % 360) as u16, FORMAS[((h >> 9) % 5) as usize])
}

fn fila(f: &rusqlite::Row<'_>) -> rusqlite::Result<Emisora> {
    let voces: String = f.get("voces")?;
    let nombre: String = f.get("nombre")?;
    let origen = OrigenEmisora::desde(&f.get::<_, String>("origen")?);
    let clave: String = f.get("clave")?;
    let tema: String = f.get("tema")?;
    // Las automáticas no guardan nombre: se compone en el idioma de ahora.
    let nombre = if nombre.trim().is_empty() {
        nombre_automatico(origen, &clave, &tema)
    } else {
        nombre
    };
    Ok(Emisora {
        id: f.get("id")?,
        nombre,
        clave,
        origen,
        tema,
        dial: f.get("dial")?,
        tono: u16::try_from(f.get::<_, i64>("tono")?).unwrap_or(0),
        forma: f.get("forma")?,
        personalidad: Personalidad::desde(&f.get::<_, String>("personalidad")?),
        locutores: u8::try_from(f.get::<_, i64>("locutores")?).unwrap_or(1),
        frecuencia_locutor: FrecuenciaLocutor::desde(&f.get::<_, String>("frecuencia_locutor")?),
        hablar_encima: f.get::<_, i64>("hablar_encima")? == 1,
        color_acustico: ColorAcustico::desde(&f.get::<_, String>("color_acustico")?),
        voces: serde_json::from_str(&voces).unwrap_or_default(),
        por_horario: f.get::<_, i64>("por_horario")? == 1,
        automatica: f.get::<_, i64>("automatica")? == 1,
        pistas: u32::try_from(f.get::<_, i64>("pistas")?).unwrap_or(0),
    })
}

const SELECT: &str = "SELECT e.*, (SELECT count(*) FROM emisora_pistas ep WHERE ep.emisora_id = e.id) AS pistas FROM emisoras e";

/// La emisora con esta clave, si existe. La clave es la misma en el PC y en el
/// teléfono: es como el teléfono pide al PC que sintonice una.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base no responde.
pub fn por_clave(db: &BaseDeDatos, clave: &str) -> NsResult<Option<Emisora>> {
    let conn = db.conexion()?;
    conn.query_row(&format!("{SELECT} WHERE e.clave = ?1"), [clave], fila)
        .optional()
        .map_err(|_| NsError::StorageFailure)
}

/// Todas, por su lugar en el dial.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn listar(db: &BaseDeDatos) -> NsResult<Vec<Emisora>> {
    let conn = db.conexion()?;
    let mut st = conn
        .prepare(&format!("{SELECT} ORDER BY e.dial"))
        .map_err(|_| NsError::StorageFailure)?;
    let v = st
        .query_map([], fila)
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

/// Como [`listar`], pero si quedan automáticas del reparto antiguo (una por
/// género, década, energía o calma) reagrupa antes: así la biblioteca pasa sola
/// al reparto por perfiles sin que el usuario tenga que pedirlo.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn listar_al_dia(db: &BaseDeDatos) -> NsResult<Vec<Emisora>> {
    let antiguas = listar(db)?.iter().any(|e| {
        e.automatica
            && ["genero:", "epoca:", "energia:", "calma:"]
                .iter()
                .any(|p| e.clave.starts_with(p))
    });
    if antiguas {
        generar_automaticas(db)?;
    }
    separar_diales(db)?;
    listar(db)
}

/// # Errors
///
/// [`NsError::FileNotFound`] si no existe.
pub fn una(db: &BaseDeDatos, id: i64) -> NsResult<Emisora> {
    let conn = db.conexion()?;
    conn.query_row(&format!("{SELECT} WHERE e.id = ?1"), [id], fila)
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .ok_or(NsError::FileNotFound)
}

fn ids(conn: &Connection, sql: &str, p: impl rusqlite::Params) -> NsResult<Vec<i64>> {
    let mut st = conn.prepare(sql).map_err(|_| NsError::StorageFailure)?;
    let v = st
        .query_map(p, |f| f.get::<_, i64>(0))
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

struct Nueva<'a> {
    clave: String,
    origen: OrigenEmisora,
    tema: String,
    nombre: String,
    pistas: &'a [i64],
    automatica: bool,
    /// La configuración de partida; sin ella, la de [`por_defecto`].
    config: Option<super::perfiles::Configuracion>,
}

fn por_defecto(origen: OrigenEmisora, tema: &str) -> (Personalidad, ColorAcustico) {
    match origen {
        OrigenEmisora::Energia => (Personalidad::Energica, ColorAcustico::Broadcast),
        OrigenEmisora::Calma => (Personalidad::Nocturna, ColorAcustico::Calida),
        OrigenEmisora::Epoca => {
            let decada: i32 = tema.parse().unwrap_or(2000);
            if decada < 1980 {
                (Personalidad::Elegante, ColorAcustico::Vinilo)
            } else {
                (Personalidad::Elegante, ColorAcustico::Ninguno)
            }
        }
        OrigenEmisora::Favoritas => (Personalidad::Divertida, ColorAcustico::Ninguno),
        _ => (Personalidad::Cercana, ColorAcustico::Ninguno),
    }
}

/// Crea o actualiza una emisora por su clave. Conserva su dial, su identidad y
/// lo que el usuario ajustó.
fn guardar(conn: &mut Connection, n: &Nueva<'_>) -> NsResult<i64> {
    let tx = transaccion_de_escritura(conn)?;
    let existente: Option<i64> = tx
        .query_row(
            "SELECT id FROM emisoras WHERE clave = ?1",
            [&n.clave],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    let id = if let Some(id) = existente {
        // Lo que el usuario ajustó se respeta: solo cambia el tema (el nombre
        // compuesto en el idioma de ahora).
        tx.execute(
            "UPDATE emisoras SET tema = ?2 WHERE id = ?1",
            params![id, n.tema],
        )
        .map_err(|_| NsError::StorageFailure)?;
        id
    } else {
        let dial = dial_libre(&tx, &n.clave)?;
        let (tono, forma) = identidad(&n.clave);
        let c = n.config.unwrap_or_else(|| {
            let (personalidad, color) = por_defecto(n.origen, &n.tema);
            super::perfiles::Configuracion {
                personalidad,
                color,
                frecuencia: FrecuenciaLocutor::Normal,
                locutores: 1,
                hablar_encima: true,
                por_horario: false,
            }
        });
        tx.execute(
            "INSERT INTO emisoras (nombre, clave, origen, tema, dial, tono, forma, personalidad,
                 color_acustico, automatica, locutores, frecuencia_locutor, hablar_encima,
                 por_horario)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                n.nombre,
                n.clave,
                n.origen.clave(),
                n.tema,
                dial,
                tono,
                forma,
                c.personalidad.clave(),
                c.color.clave(),
                i64::from(n.automatica),
                c.locutores,
                c.frecuencia.clave(),
                i64::from(c.hablar_encima),
                i64::from(c.por_horario)
            ],
        )
        .map_err(|_| NsError::StorageFailure)?;
        tx.last_insert_rowid()
    };
    tx.execute("DELETE FROM emisora_pistas WHERE emisora_id = ?1", [id])
        .map_err(|_| NsError::StorageFailure)?;
    {
        let mut st = tx
            .prepare("INSERT OR IGNORE INTO emisora_pistas (emisora_id, pista_id) VALUES (?1, ?2)")
            .map_err(|_| NsError::StorageFailure)?;
        for p in n.pistas.iter().take(MAX_PISTAS) {
            st.execute(params![id, p])
                .map_err(|_| NsError::StorageFailure)?;
        }
    }
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    Ok(id)
}

const EN_BIBLIOTECA: &str = "p.estado = 'biblioteca'";

/// Cuántas canciones tiene una playlist o un artista, para habilitar «Convertir
/// en emisora».
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn canciones_de(db: &BaseDeDatos, origen: OrigenEmisora, id: i64) -> NsResult<u32> {
    let conn = db.conexion()?;
    let sql = match origen {
        OrigenEmisora::Playlist => format!(
            "SELECT count(*) FROM playlist_pistas pp JOIN pistas p ON p.id = pp.pista_id
             WHERE pp.playlist_id = ?1 AND {EN_BIBLIOTECA}"
        ),
        OrigenEmisora::Artista => {
            format!("SELECT count(*) FROM pistas p WHERE p.artista_id = ?1 AND {EN_BIBLIOTECA}")
        }
        _ => return Err(NsError::InvalidInput),
    };
    let n: i64 = conn
        .query_row(&sql, [id], |f| f.get(0))
        .map_err(|_| NsError::StorageFailure)?;
    Ok(u32::try_from(n).unwrap_or(0))
}

/// «Convertir en emisora» sobre una playlist o un artista.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con menos de [`MIN_PISTAS`] canciones o un origen que
/// no es de usuario.
pub fn convertir(db: &BaseDeDatos, origen: OrigenEmisora, id: i64) -> NsResult<Emisora> {
    let mut conn = db.conexion()?;
    let (sql_pistas, sql_nombre) = match origen {
        OrigenEmisora::Playlist => (
            format!(
                "SELECT p.id FROM playlist_pistas pp JOIN pistas p ON p.id = pp.pista_id
                 WHERE pp.playlist_id = ?1 AND {EN_BIBLIOTECA}"
            ),
            "SELECT nombre FROM playlists WHERE id = ?1",
        ),
        OrigenEmisora::Artista => (
            format!("SELECT p.id FROM pistas p WHERE p.artista_id = ?1 AND {EN_BIBLIOTECA}"),
            "SELECT nombre FROM artistas WHERE id = ?1",
        ),
        _ => return Err(NsError::InvalidInput),
    };
    let pistas = ids(&conn, &sql_pistas, [id])?;
    if pistas.len() < MIN_PISTAS {
        return Err(NsError::InvalidInput);
    }
    let tema: String = conn
        .query_row(sql_nombre, [id], |f| f.get(0))
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .ok_or(NsError::FileNotFound)?;
    let id_emisora = guardar(
        &mut conn,
        &Nueva {
            clave: format!("{}:{id}", origen.clave()),
            origen,
            tema: tema.clone(),
            nombre: tema,
            pistas: &pistas,
            automatica: false,
            config: None,
        },
    )?;
    drop(conn);
    una(db, id_emisora)
}

/// Una emisora con unas canciones ya elegidas (un tema de las letras). La misma
/// `clave` actualiza la que hubiera. Viaja al teléfono como «género» con su
/// nombre, igual que las de perfil.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con menos de [`MIN_PISTAS`] canciones;
/// [`NsError::StorageFailure`] si falla la base.
pub fn con_canciones(
    db: &BaseDeDatos,
    clave: String,
    nombre: &str,
    pistas: &[i64],
) -> NsResult<Emisora> {
    if pistas.len() < MIN_PISTAS {
        return Err(NsError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let id = guardar(
        &mut conn,
        &Nueva {
            clave,
            origen: OrigenEmisora::Genero,
            tema: nombre.to_owned(),
            nombre: nombre.to_owned(),
            pistas,
            automatica: false,
            config: None,
        },
    )?;
    drop(conn);
    una(db, id)
}

/// Agrupa la biblioteca en emisoras automáticas. Las que ya no reúnen
/// [`MIN_PISTAS`] canciones desaparecen; las demás conservan su dial.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn generar_automaticas(db: &BaseDeDatos) -> NsResult<Vec<Emisora>> {
    let mut conn = db.conexion()?;
    /// Clave, origen, tema, canciones y configuración de partida.
    type Grupo = (
        String,
        OrigenEmisora,
        String,
        Vec<i64>,
        Option<super::perfiles::Configuracion>,
    );
    let mut grupos: Vec<Grupo> = Vec::new();

    // Las emisoras de perfil: la biblioteca repartida por estilo, idioma,
    // época y ánimo (`perfiles.rs`). Viajan al teléfono como «género» con su
    // nombre ya compuesto en `tema`, que es lo que el teléfono enseña.
    let repartidas = super::perfiles::repartir(&pistas_para_repartir(&conn)?);
    let idioma = crate::idioma::actual();
    let nombres = super::perfiles::nombres(&repartidas, idioma);
    for (g, nombre) in repartidas.into_iter().zip(nombres) {
        let config = g.perfil.configuracion(g.pistas.len());
        grupos.push((
            g.perfil.clave(),
            OrigenEmisora::Genero,
            nombre,
            g.pistas,
            Some(config),
        ));
    }

    let favoritas = ids(
        &conn,
        &format!("SELECT p.id FROM pistas p WHERE {EN_BIBLIOTECA} AND p.favorita = 1"),
        [],
    )?;
    grupos.push((
        "favoritas".into(),
        OrigenEmisora::Favoritas,
        String::new(),
        favoritas,
        None,
    ));
    let olvidadas = ids(&conn, &sql_redescubrimiento(400), [])?;
    grupos.push((
        "redescubrimiento".into(),
        OrigenEmisora::Redescubrimiento,
        String::new(),
        olvidadas,
        None,
    ));

    grupos.retain(|g| g.3.len() >= MIN_PISTAS);
    grupos.truncate(MAX_AUTOMATICAS);
    let vigentes: Vec<String> = grupos.iter().map(|g| g.0.clone()).collect();
    for (clave, origen, tema, pistas, config) in &grupos {
        guardar(
            &mut conn,
            &Nueva {
                clave: clave.clone(),
                origen: *origen,
                tema: tema.clone(),
                nombre: String::new(),
                pistas,
                automatica: true,
                config: *config,
            },
        )?;
    }
    // Las automáticas que ya no salen, fuera.
    {
        let tx = transaccion_de_escritura(&mut conn)?;
        let todas = ids(&tx, "SELECT id FROM emisoras WHERE automatica = 1", [])?;
        for id in todas {
            let clave: String = tx
                .query_row("SELECT clave FROM emisoras WHERE id = ?1", [id], |f| {
                    f.get(0)
                })
                .map_err(|_| NsError::StorageFailure)?;
            if !vigentes.contains(&clave) {
                tx.execute("DELETE FROM emisoras WHERE id = ?1", [id])
                    .map_err(|_| NsError::StorageFailure)?;
            }
        }
        tx.commit().map_err(|_| NsError::StorageFailure)?;
    }
    drop(conn);
    listar(db)
}

/// Lo que el reparto sabe de cada canción de la biblioteca: el estilo (de la
/// etiqueta del archivo o, si no la hay, del análisis profundo), el idioma de su
/// letra, la época y el ánimo.
fn pistas_para_repartir(conn: &Connection) -> NsResult<Vec<super::perfiles::Pista>> {
    use super::perfiles::{animos, completar_por_artista, Familia, Lengua, Medidas, Pista};
    let mut st = conn
        .prepare(&format!(
            "SELECT p.id, p.artista_id, p.anio, p.genero, ap.etiquetas,
                    r.energia, r.valencia, r.calma, r.melancolia,
                    substr(coalesce(l.planas, l.sincronizadas), 1, 4000)
             FROM pistas p
             LEFT JOIN rasgos r ON r.pista_id = p.id
             LEFT JOIN analisis_profundo ap ON ap.pista_id = p.id
             LEFT JOIN letras l ON l.pista_id = p.id
             WHERE {EN_BIBLIOTECA} ORDER BY p.id"
        ))
        .map_err(|_| NsError::StorageFailure)?;
    type Fila = (Pista, Option<Medidas>);
    let filas: Vec<Fila> = st
        .query_map([], |f| {
            let genero: Option<String> = f.get(3)?;
            let etiquetas: Option<String> = f.get(4)?;
            let familia = genero.as_deref().and_then(Familia::de_texto).or_else(|| {
                let v: Vec<(String, f64)> = etiquetas
                    .as_deref()
                    .and_then(|e| serde_json::from_str(e).ok())
                    .unwrap_or_default();
                let nombres: Vec<String> = v.into_iter().map(|e| e.0).collect();
                Familia::de_etiquetas(&nombres)
            });
            let medidas = match (
                f.get::<_, Option<f64>>(5)?,
                f.get::<_, Option<f64>>(6)?,
                f.get::<_, Option<f64>>(7)?,
                f.get::<_, Option<f64>>(8)?,
            ) {
                (Some(energia), Some(valencia), Some(calma), Some(melancolia)) => Some(Medidas {
                    energia,
                    valencia,
                    calma,
                    melancolia,
                }),
                _ => None,
            };
            let letra: Option<String> = f.get(9)?;
            Ok((
                Pista {
                    id: f.get(0)?,
                    artista: f.get(1)?,
                    anio: f.get(2)?,
                    familia,
                    lengua: letra.as_deref().and_then(Lengua::de_letra),
                    animo: None,
                },
                medidas,
            ))
        })
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    let medidas: Vec<Option<Medidas>> = filas.iter().map(|f| f.1).collect();
    let mut pistas: Vec<Pista> = filas
        .into_iter()
        .zip(animos(&medidas))
        .map(|((mut p, _), a)| {
            p.animo = a;
            p
        })
        .collect();
    completar_por_artista(&mut pistas);
    Ok(pistas)
}

/// El nombre de una emisora automática en el idioma de la interfaz. Las de
/// perfil se componen de su clave, así que siguen al idioma sin reagrupar.
#[must_use]
pub fn nombre_automatico(origen: OrigenEmisora, clave: &str, tema: &str) -> String {
    use crate::idioma::t;
    if let Some(p) = super::perfiles::Perfil::de_clave(clave) {
        return p.nombre(crate::idioma::actual());
    }
    match origen {
        OrigenEmisora::Favoritas => t("Tus favoritas", "Your favorites", "Suas favoritas").into(),
        OrigenEmisora::Redescubrimiento => {
            t("Redescubrimiento", "Rediscovery", "Redescoberta").into()
        }
        OrigenEmisora::Energia => t("Energía", "Energy", "Energia").into(),
        OrigenEmisora::Calma => t("Calma", "Chill", "Calma").into(),
        OrigenEmisora::Epoca => match crate::idioma::actual() {
            crate::idioma::Idioma::En => format!("{tema}s"),
            crate::idioma::Idioma::Pt => format!("Anos {tema}"),
            crate::idioma::Idioma::Es => format!("Años {tema}"),
        },
        _ => tema.to_owned(),
    }
}

/// Las canciones olvidadas: gustaron (o se pusieron) y hace mucho que no suenan,
/// o nunca sonaron desde que se importaron hace tiempo.
fn sql_redescubrimiento(limite: u32) -> String {
    format!(
        "SELECT p.id FROM pistas p WHERE {EN_BIBLIOTECA}
           AND p.creada_en < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-60 days')
           AND (p.ultima_reproduccion IS NULL
                OR p.ultima_reproduccion < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-120 days'))
         ORDER BY p.favorita DESC, p.reproducciones DESC, p.id
         LIMIT {limite}"
    )
}

/// Cambia lo ajustable.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si los valores no valen.
pub fn ajustar(db: &BaseDeDatos, id: i64, a: &AjustesEmisora) -> NsResult<Emisora> {
    if a.locutores > 3 || a.voces.len() > 3 || a.voces.iter().any(|v| v.len() > 64) {
        return Err(NsError::InvalidInput);
    }
    let nombre = a
        .nombre
        .as_deref()
        .map(|n| n.trim().chars().take(60).collect::<String>());
    let mut conn = db.conexion()?;
    let tx = transaccion_de_escritura(&mut conn)?;
    let n = tx
        .execute(
            "UPDATE emisoras SET nombre = coalesce(?2, nombre), personalidad = ?3, locutores = ?4,
                 frecuencia_locutor = ?5, hablar_encima = ?6, color_acustico = ?7, voces = ?8,
                 por_horario = ?9
             WHERE id = ?1",
            params![
                id,
                nombre,
                a.personalidad.clave(),
                a.locutores,
                a.frecuencia_locutor.clave(),
                i64::from(a.hablar_encima),
                a.color_acustico.clave(),
                serde_json::to_string(&a.voces).map_err(|_| NsError::Internal)?,
                i64::from(a.por_horario)
            ],
        )
        .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    drop(conn);
    if n == 0 {
        return Err(NsError::FileNotFound);
    }
    una(db, id)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn borrar(db: &BaseDeDatos, id: i64) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM emisoras WHERE id = ?1", [id])
        .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// El reloj de una emisora en un instante: con programación por horario, solo
/// con las canciones de esa franja (si son bastantes).
///
/// # Errors
///
/// [`NsError::FileNotFound`] si la emisora no existe o se quedó sin canciones.
pub fn reloj(db: &BaseDeDatos, id: i64, ahora_ms: i64, desfase_min: i32) -> NsResult<Reloj> {
    let e = una(db, id)?;
    let conn = db.conexion()?;
    let base = "SELECT p.id, coalesce(p.duracion_seg, 0) FROM emisora_pistas ep
                JOIN pistas p ON p.id = ep.pista_id
                LEFT JOIN rasgos r ON r.pista_id = p.id
                WHERE ep.emisora_id = ?1 AND p.estado = 'biblioteca'";
    let leer = |sql: &str| -> NsResult<Vec<PistaReloj>> {
        let mut st = conn.prepare(sql).map_err(|_| NsError::StorageFailure)?;
        let v = st
            .query_map([id], |f| {
                let seg: f64 = f.get(1)?;
                Ok(PistaReloj {
                    id: f.get(0)?,
                    duracion_ms: (seg.max(0.0) * 1000.0) as u64,
                })
            })
            .map_err(|_| NsError::StorageFailure)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| NsError::StorageFailure)?;
        Ok(v)
    };
    let mut semilla = semilla_de(&e.clave);
    let mut pistas = Vec::new();
    if e.por_horario {
        let franja = Franja::en(ahora_ms, desfase_min);
        let de_franja = leer(&format!("{base} AND {}", franja.condicion()))?;
        if de_franja.len() >= MIN_PISTAS {
            semilla = semilla_de(&format!("{}#{}", e.clave, franja.sufijo()));
            pistas = de_franja;
        }
    }
    if pistas.is_empty() {
        pistas = leer(base)?;
    }
    Reloj::nuevo(semilla, pistas).ok_or(NsError::FileNotFound)
}

/// Las franjas en el orden del día.
pub const FRANJAS: [Franja; 4] = [
    Franja::Madrugada,
    Franja::Manana,
    Franja::Tarde,
    Franja::Noche,
];

/// Lo que necesita NB Sound Mobile para sonar igual que el PC (ADR-021, ADR-023): las
/// emisoras con sus pistas y, para las programadas por horario, el repertorio y la
/// semilla de cada franja. Las de energía, calma y redescubrimiento dependen del análisis
/// del PC, por eso viaja la lista ya resuelta y no la regla.
///
/// Formato (`formato: 1`): ver `docs/architecture/mobile-radio.md`.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn para_movil(db: &BaseDeDatos) -> NsResult<serde_json::Value> {
    use serde_json::json;
    let emisoras = listar(db)?;
    let conn = db.conexion()?;
    let base = "SELECT p.id, coalesce(p.duracion_seg, 0) FROM emisora_pistas ep
                JOIN pistas p ON p.id = ep.pista_id
                LEFT JOIN rasgos r ON r.pista_id = p.id
                WHERE ep.emisora_id = ?1 AND p.estado = 'biblioteca'";
    let leer = |id: i64, sql: &str| -> NsResult<Vec<serde_json::Value>> {
        let mut st = conn.prepare(sql).map_err(|_| NsError::StorageFailure)?;
        let mut v: Vec<(i64, u64)> = st
            .query_map([id], |f| {
                let seg: f64 = f.get(1)?;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let ms = (seg.max(0.0) * 1000.0) as u64;
                Ok((f.get::<_, i64>(0)?, ms))
            })
            .map_err(|_| NsError::StorageFailure)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| NsError::StorageFailure)?;
        v.sort_unstable();
        v.dedup_by_key(|p| p.0);
        Ok(v.into_iter().map(|(id, ms)| json!([id, ms])).collect())
    };
    let mut lista = Vec::with_capacity(emisoras.len());
    for e in emisoras {
        let pistas = leer(e.id, base)?;
        if pistas.is_empty() {
            continue;
        }
        let mut franjas = serde_json::Map::new();
        if e.por_horario {
            for f in FRANJAS {
                let de_franja = leer(e.id, &format!("{base} AND {}", f.condicion()))?;
                if de_franja.len() >= MIN_PISTAS {
                    franjas.insert(
                        f.sufijo().to_owned(),
                        json!({
                            "semilla": format!("{}#{}", e.clave, f.sufijo()),
                            "pistas": de_franja,
                        }),
                    );
                }
            }
        }
        lista.push(json!({
            "id": e.id,
            "clave": e.clave,
            "nombre": e.nombre,
            "origen": e.origen,
            // Las de perfil viajan como «género»: el teléfono enseña el tema, así
            // que va su nombre ya compuesto en el idioma de ahora.
            "tema": if e.clave.starts_with("perfil:") { e.nombre.clone() } else { e.tema },
            "dial": e.dial,
            "color_acustico": e.color_acustico.clave(),
            "por_horario": e.por_horario,
            "automatica": e.automatica,
            "semilla": e.clave,
            "pistas": pistas,
            "franjas": franjas,
        }));
    }
    Ok(json!({
        "formato": 1,
        "epoca_ms": super::reloj::EPOCA_MS,
        "duracion_minima_ms": 1000,
        "emisoras": lista,
    }))
}

/// Lo que el manifiesto móvil lleva de la radio: la ruta de las emisoras, una
/// versión que cambia con cualquier cambio en ellas (o en sus canciones) y, por
/// emisora, si va por horario.
///
/// # Errors
///
/// Los de [`para_movil`].
pub fn resumen_movil(db: &BaseDeDatos) -> NsResult<serde_json::Value> {
    use serde_json::json;
    let completo = para_movil(db)?;
    let texto = completo.to_string();
    let version = format!("{:016x}", semilla_de(&texto));
    let emisoras: Vec<serde_json::Value> = completo["emisoras"]
        .as_array()
        .map(|v| {
            v.iter()
                .map(|e| {
                    json!({
                        "id": e["id"],
                        "clave": e["clave"],
                        "nombre": e["nombre"],
                        "por_horario": e["por_horario"],
                        "automatica": e["automatica"],
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({
        "stations_url": "/api/v1/radio/stations",
        "version": version,
        "emisoras": emisoras,
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_franja_sale_de_la_hora_local() {
        let medianoche_utc = super::super::reloj::EPOCA_MS;
        assert_eq!(Franja::en(medianoche_utc, 0), Franja::Madrugada);
        // Medianoche UTC son las 19:00 en UTC−5.
        assert_eq!(Franja::en(medianoche_utc, -300), Franja::Noche);
        assert_eq!(
            Franja::en(medianoche_utc + 8 * 3_600_000, 0),
            Franja::Manana
        );
        assert_eq!(
            Franja::en(medianoche_utc + 14 * 3_600_000, 0),
            Franja::Tarde
        );
    }

    /// El contrato `mobile-radio.md`: con lo que manda `/api/v1/radio/stations`, el
    /// teléfono rehace el mismo reloj que el escritorio y suena lo mismo a la vez.
    #[test]
    fn el_telefono_rehace_el_mismo_reloj_que_el_escritorio() {
        let db = BaseDeDatos::en_memoria().unwrap();
        {
            let conn = db.conexion().unwrap();
            conn.execute(
                "INSERT INTO artistas (id, nombre, clave) VALUES (1, 'a', 'a')",
                [],
            )
            .unwrap();
            for k in 1..=(MIN_PISTAS as i64 + 5) {
                conn.execute(
                    "INSERT INTO pistas (id, titulo, ruta, duracion_seg, artista_id)
                     VALUES (?1, 't', ?2, ?3, 1)",
                    rusqlite::params![k, format!("/m/{k}.flac"), 120.0 + k as f64 * 7.3],
                )
                .unwrap();
            }
        }
        let e = convertir(&db, OrigenEmisora::Artista, 1).unwrap();
        let v = para_movil(&db).unwrap();
        // El manifiesto lleva el resumen: la ruta, una versión y `por_horario`.
        let r = resumen_movil(&db).unwrap();
        assert_eq!(r["stations_url"], "/api/v1/radio/stations");
        assert_eq!(r["version"].as_str().map(str::len), Some(16));
        assert!(r["emisoras"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == e.id && x["por_horario"].is_boolean()));
        assert_eq!(v["formato"], 1);
        assert_eq!(v["epoca_ms"], super::super::reloj::EPOCA_MS);
        let m = v["emisoras"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == e.id)
            .expect("la emisora viaja");
        let pistas: Vec<PistaReloj> = m["pistas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| PistaReloj {
                id: p[0].as_i64().unwrap(),
                duracion_ms: p[1].as_u64().unwrap(),
            })
            .collect();
        assert_eq!(pistas.len(), MIN_PISTAS + 5);
        let movil =
            Reloj::nuevo(semilla_de(m["semilla"].as_str().unwrap()), pistas).expect("reloj");
        let hora = super::super::reloj::EPOCA_MS + 400 * 86_400_000;
        for k in 0..50i64 {
            let t = hora + k * 97_000;
            let pc = reloj(&db, e.id, t, 0).unwrap();
            assert_eq!(movil.en(t), pc.en(t), "en {t}");
        }
    }

    /// Con una copia de una biblioteca real en `NS_RADIO_DB` (una copia: se
    /// abre y migra), reparte y enseña las emisoras que saldrían.
    #[test]
    fn el_reparto_de_una_biblioteca_real() {
        let Some(ruta) = std::env::var_os("NS_RADIO_DB") else {
            return;
        };
        let db = BaseDeDatos::abrir(std::path::Path::new(&ruta)).unwrap();
        let pistas = pistas_para_repartir(&db.conexion().unwrap()).unwrap();
        let grupos = super::super::perfiles::repartir(&pistas);
        let nombres = super::super::perfiles::nombres(&grupos, crate::idioma::Idioma::Es);
        for (g, n) in grupos.iter().zip(&nombres) {
            eprintln!("{:>5}  {n}", g.pistas.len());
        }
        assert!(grupos.len() >= 8, "{}", grupos.len());
    }

    #[test]
    fn el_dial_cae_en_canales_de_fm_de_america() {
        assert!((dial_de(0) - 88.1).abs() < 1e-9);
        assert!((dial_de(CANALES - 1) - 107.9).abs() < 1e-9);
        assert_eq!(canal_de(98.5), 52);
        assert_eq!(canal_de(dial_de(52)), 52);
    }

    fn canal_entre(a: f64, b: f64) -> i64 {
        (canal_de(a) - canal_de(b)).abs()
    }

    #[test]
    fn las_emisoras_nuevas_quedan_a_0_6_mhz_y_sin_frecuencia_imagen() {
        let mut puestas: Vec<f64> = Vec::new();
        for i in 0..24 {
            let d = elegir_dial(&format!("perfil:{i}"), &puestas).unwrap();
            assert_eq!((d * 10.0).round() as i64 % 2, 1, "décima impar: {d}");
            for &o in &puestas {
                let c = canal_entre(d, o);
                assert!(c >= 3, "{d} y {o} a menos de 0,6 MHz");
                assert!(!IMAGEN.contains(&c), "{d} y {o} en frecuencia imagen");
            }
            puestas.push(d);
        }
    }

    #[test]
    fn sin_sitio_a_0_6_se_separan_a_0_4_y_nunca_comparten_canal() {
        // Cada emisora tapa como mucho tres canales a 0,4 MHz: caben 33 seguro.
        let mut puestas: Vec<f64> = Vec::new();
        for i in 0..33 {
            let d = elegir_dial(&format!("k{i}"), &puestas).unwrap();
            assert!(puestas.iter().all(|&o| canal_entre(d, o) >= 2), "{d}");
            puestas.push(d);
        }
        for i in 33..100 {
            let d = elegir_dial(&format!("k{i}"), &puestas).unwrap();
            assert!(puestas.iter().all(|&o| canal_entre(d, o) >= 1), "{d}");
            puestas.push(d);
        }
    }

    /// Un dial de 2025 con emisoras pegadas, fuera de banda y en décimas pares:
    /// al listar se mudan sin chocar con el índice único del dial, y la segunda
    /// vez no cambia nada.
    #[test]
    fn listar_separa_un_dial_antiguo_sin_chocar_y_una_sola_vez() {
        let antiguos = [
            107.5, 99.7, 90.5, 96.5, 89.1, 92.1, 98.7, 100.3, 97.1, 88.9, 104.9, 87.9, 92.3, 105.3,
            105.1, 95.7, 93.7, 105.5, 96.1, 103.9, 93.1, 88.1, 94.3,
        ];
        let db = BaseDeDatos::en_memoria().unwrap();
        {
            let conn = db.conexion().unwrap();
            for (i, d) in antiguos.iter().enumerate() {
                conn.execute(
                    "INSERT INTO emisoras (nombre, clave, origen, tema, dial, tono, forma)
                     VALUES ('', ?1, 'genero', 't', ?2, 0, 'circulo')",
                    params![format!("perfil:{i}"), d],
                )
                .unwrap();
            }
        }
        separar_diales(&db).unwrap();
        let despues: Vec<f64> = diales(&db.conexion().unwrap()).unwrap();
        assert_eq!(despues.len(), antiguos.len());
        for (i, a) in despues.iter().enumerate() {
            assert_eq!((a * 10.0).round() as i64 % 2, 1, "décima impar: {a}");
            for b in &despues[i + 1..] {
                assert!(canal_entre(*a, *b) >= 2, "{a} y {b} pegadas");
            }
        }
        let antes = diales(&db.conexion().unwrap()).unwrap();
        separar_diales(&db).unwrap();
        assert_eq!(
            diales(&db.conexion().unwrap()).unwrap(),
            antes,
            "la segunda vez nada"
        );
    }

    #[test]
    fn las_emisoras_que_se_pisaban_se_mudan_una_vez_y_las_demas_se_quedan() {
        let antes = vec![
            (1, "a".to_owned(), 98.5),
            (2, "b".to_owned(), 98.7),
            (3, "c".to_owned(), 87.9),
            (4, "d".to_owned(), 103.1),
        ];
        let cambios = repartir_diales(&antes);
        let ids: Vec<i64> = cambios.iter().map(|c| c.0).collect();
        assert_eq!(
            ids,
            vec![2, 3],
            "solo la pegada y la que estaba fuera de banda"
        );
        let despues: Vec<(i64, String, f64)> = antes
            .iter()
            .map(|(id, c, d)| {
                let n = cambios.iter().find(|x| x.0 == *id).map_or(*d, |x| x.1);
                (*id, c.clone(), n)
            })
            .collect();
        assert!(
            repartir_diales(&despues).is_empty(),
            "aplicarlo otra vez no cambia nada"
        );
        for (i, a) in despues.iter().enumerate() {
            for b in &despues[i + 1..] {
                assert!(canal_entre(a.2, b.2) >= 3, "{} y {}", a.2, b.2);
            }
        }
    }

    #[test]
    fn la_identidad_es_estable_por_clave() {
        assert_eq!(identidad("genero:salsa"), identidad("genero:salsa"));
        assert!(FORMAS.contains(&identidad("epoca:1990").1));
    }

    #[test]
    fn las_claves_van_y_vuelven() {
        for o in [
            OrigenEmisora::Playlist,
            OrigenEmisora::Artista,
            OrigenEmisora::Genero,
            OrigenEmisora::Epoca,
            OrigenEmisora::Energia,
            OrigenEmisora::Calma,
            OrigenEmisora::Favoritas,
            OrigenEmisora::Redescubrimiento,
        ] {
            assert_eq!(OrigenEmisora::desde(o.clave()), o);
        }
        for f in [
            FrecuenciaLocutor::Apagado,
            FrecuenciaLocutor::Poca,
            FrecuenciaLocutor::Normal,
            FrecuenciaLocutor::Mucha,
        ] {
            assert_eq!(FrecuenciaLocutor::desde(f.clave()), f);
        }
    }
}
