//! Funciones entre NB Sound y las demás apps de la suite (ADR-023).
//!
//! Reglas comunes (las mismas que NB Books y NB SelfCare):
//!
//! - **Todas apagadas de fábrica.** Cada una se enciende en Ajustes → NB Hub y la suite.
//! - **Solo con la otra app instalada.** Si no está, la opción aparece deshabilitada con la
//!   explicación en ES/EN/PT de lo que hace falta; si se desinstala después, deja de
//!   aplicarse sola.
//! - **Cada app es dueña de sus datos.** NB Sound solo escribe en `nb-digital/puentes/nb.sound/`
//!   y solo lee archivos publicados a propósito por la otra app (su carpeta de puentes o su
//!   instantánea del tablero). Nunca se abre la base de otra app. Apagar una función borra lo
//!   que generó (su archivo o sus listas).
//! - **Sin red.** Todo son archivos locales; nada depende de que NB Hub esté abierto.
//!
//! | Función | Vía | Qué debe hacer la otra app |
//! | --- | --- | --- |
//! | `sesiones` | Lee `puentes/nb.selfcare/sesiones-v1.json` y crea una lista viva por sesión | NB SelfCare ya lo publica (esquema 1) |
//! | `escucha` | Publica `puentes/nb.sound/escucha-v1.json` | NB SelfCare: leerlo y marcar su hábito de música o relajación |
//! | `lectura` | Lista viva «NB Books · Lectura»; la orden `alternar` sin nada en la cola la pone | NB Books ya manda `alternar` a su buzón |
//! | `cunas` | El locutor de las emisoras propias lee cuñas con el avance de NB Books y NB SelfCare, desde sus instantáneas del tablero | Nada: ya publican `libro`, `progreso`, `rachaDias` y `habitosHoy` |
//!
//! Detección: NB Hub, por la carpeta del tablero o `nb-digital/hub`; las demás, por su señal de
//! instalación `nb-digital/apps/<app>.json` con el `ejecutable` aún en disco (ADR-017 de NB Capital),
//! su instantánea en el tablero, su carpeta de puentes o su carpeta de datos (`nb-<app>` en
//! `$XDG_DATA_HOME`, `NB <App>` en `%APPDATA%` o en `~/Library/Application Support`).
//! No se busca ningún ejecutable ni se consulta la red.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::idioma::t;
use crate::paths::Rutas;
use crate::playlists::inteligentes::{self, OrdenInteligente, ReglaInteligente};

/// Una app de la suite con la que NB Sound colabora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum AppSuite {
    Hub,
    Books,
    SelfCare,
}

impl AppSuite {
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Hub => "nb.hub",
            Self::Books => "nb.books",
            Self::SelfCare => "nb.selfcare",
        }
    }

    fn carpetas(self) -> (&'static str, &'static str) {
        match self {
            Self::Hub => ("nb-hub", "NB Hub"),
            Self::Books => ("nb-books", "NB Books"),
            Self::SelfCare => ("nb-selfcare", "NB SelfCare"),
        }
    }
}

/// Las funciones entre apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Puente {
    /// Listas de entrenamiento, respiración y pausa a partir de las sesiones de NB SelfCare.
    Sesiones,
    /// Publicar los minutos de música de hoy para un hábito de NB SelfCare.
    Escucha,
    /// Música de lectura para NB Books.
    Lectura,
    /// Cuñas del locutor con el avance de NB Books y NB SelfCare.
    Cunas,
}

/// Todas, en el orden de Ajustes.
pub const PUENTES: [Puente; 4] = [
    Puente::Sesiones,
    Puente::Escucha,
    Puente::Lectura,
    Puente::Cunas,
];

impl Puente {
    /// La clave con la que se guarda.
    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Sesiones => "sesiones",
            Self::Escucha => "escucha",
            Self::Lectura => "lectura",
            Self::Cunas => "cunas",
        }
    }

    /// Las apps de las que depende (basta una).
    #[must_use]
    pub fn apps(self) -> &'static [AppSuite] {
        match self {
            Self::Sesiones | Self::Escucha => &[AppSuite::SelfCare],
            Self::Lectura => &[AppSuite::Books],
            Self::Cunas => &[AppSuite::Books, AppSuite::SelfCare],
        }
    }

    #[must_use]
    pub fn desde_clave(c: &str) -> Option<Self> {
        PUENTES.into_iter().find(|p| p.clave() == c)
    }
}

/// Estado de una función para Ajustes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoPuente {
    pub puente: Puente,
    /// Apps de las que depende, con su prefijo NB.
    pub apps: Vec<String>,
    /// Alguna de esas apps está instalada.
    pub disponible: bool,
    pub activo: bool,
}

// --- Detección -----------------------------------------------------------------------

fn base_datos() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    base
}

/// Carpeta común de puentes (`nb-digital/puentes`).
#[must_use]
pub fn carpeta_puentes() -> Option<PathBuf> {
    super::carpeta_suite().map(|b| b.join("puentes"))
}

/// ¿Está la app en este equipo?
#[must_use]
pub fn instalada(app: AppSuite) -> bool {
    let tablero = super::carpeta_tablero();
    if app == AppSuite::Hub {
        return tablero.as_deref().is_some_and(Path::is_dir)
            || super::carpeta_suite().is_some_and(|b| b.join("hub").is_dir());
    }
    if super::carpeta_suite().is_some_and(|b| super::presencia::senal_valida(&b, app.id()))
        || tablero
            .as_deref()
            .is_some_and(|d| d.join(format!("{}.json", app.id())).is_file())
        || carpeta_puentes().is_some_and(|p| p.join(app.id()).is_dir())
    {
        return true;
    }
    // Con el directorio de pruebas no se mira la instalación real.
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return false;
    }
    let (unix, otros) = app.carpetas();
    base_datos().is_some_and(|b| {
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            b.join(otros).is_dir()
        } else {
            b.join(unix).is_dir()
        }
    })
}

/// Estado de todas las funciones.
#[must_use]
pub fn estado(rutas: &Rutas) -> Vec<EstadoPuente> {
    let a = super::leer_ajustes(rutas);
    PUENTES
        .into_iter()
        .map(|p| {
            let disponible = p.apps().iter().any(|x| instalada(*x));
            EstadoPuente {
                puente: p,
                apps: p.apps().iter().map(|x| nombre_app(*x).to_owned()).collect(),
                disponible,
                activo: disponible && a.puentes.iter().any(|c| c == p.clave()),
            }
        })
        .collect()
}

fn nombre_app(a: AppSuite) -> &'static str {
    match a {
        AppSuite::Hub => "NB Hub",
        AppSuite::Books => "NB Books",
        AppSuite::SelfCare => "NB SelfCare",
    }
}

/// ¿Está encendida y con la otra app presente?
#[must_use]
pub fn activo(rutas: &Rutas, p: Puente) -> bool {
    super::leer_ajustes(rutas)
        .puentes
        .iter()
        .any(|c| c == p.clave())
        && p.apps().iter().any(|x| instalada(*x))
}

/// Enciende o apaga una función. Apagarla borra lo que generó.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si se enciende sin la otra app instalada.
pub fn fijar(db: &BaseDeDatos, rutas: &Rutas, p: Puente, encender: bool) -> NsResult<()> {
    if encender && !p.apps().iter().any(|x| instalada(*x)) {
        return Err(NsError::ComponentUnavailable);
    }
    let mut a = super::leer_ajustes(rutas);
    a.puentes.retain(|c| c != p.clave());
    if encender {
        a.puentes.push(p.clave().to_owned());
    }
    if !encender {
        limpiar(db, &mut a, p);
    }
    super::guardar_ajustes(rutas, &a)?;
    if encender {
        aplicar(db, rutas)?;
    }
    Ok(())
}

fn limpiar(db: &BaseDeDatos, a: &mut super::AjustesSuite, p: Puente) {
    let prefijo = format!("{}:", p.clave());
    let ids: Vec<i64> = a
        .listas
        .iter()
        .filter(|(k, _)| k.starts_with(&prefijo))
        .map(|(_, v)| *v)
        .collect();
    for id in ids {
        let _ = crate::playlists::borrar(db, id);
    }
    a.listas.retain(|k, _| !k.starts_with(&prefijo));
    if p == Puente::Escucha {
        if let Some(d) = carpeta_puentes() {
            let _ = std::fs::remove_file(d.join(super::APP).join(ESCUCHA));
        }
    }
}

// --- Aplicar ---------------------------------------------------------------------------

const ESCUCHA: &str = "escucha-v1.json";
const SESIONES: &str = "sesiones-v1.json";

/// Pone al día todo lo que generan las funciones encendidas. Lo llama el servicio del
/// tablero cada minuto y al encender una función.
///
/// # Errors
///
/// Los de la base.
pub fn aplicar(db: &BaseDeDatos, rutas: &Rutas) -> NsResult<()> {
    let mut a = super::leer_ajustes(rutas);
    let antes = a.clone();
    // Lo que dejó de estar disponible deja de aplicarse (y se limpia).
    for p in PUENTES {
        let encendida = a.puentes.iter().any(|c| c == p.clave());
        if encendida && !p.apps().iter().any(|x| instalada(*x)) {
            limpiar(db, &mut a, p);
        }
    }
    if activo(rutas, Puente::Sesiones) {
        sesiones(db, &mut a)?;
    }
    if activo(rutas, Puente::Lectura) {
        lista(
            db,
            &mut a,
            "lectura:libros",
            &nombre_lectura(),
            &regla_lectura(),
        )?;
    }
    if activo(rutas, Puente::Escucha) {
        if let Some(d) = carpeta_puentes() {
            let v = escucha(db)?;
            super::escribir_atomico(
                &d.join(super::APP).join(ESCUCHA),
                &serde_json::to_vec(&v).map_err(|_| NsError::Internal)?,
            )?;
        }
    }
    if a != antes {
        super::guardar_ajustes(rutas, &a)?;
    }
    Ok(())
}

/// El nombre de la lista de lectura.
#[must_use]
pub fn nombre_lectura() -> String {
    t(
        "NB Books · Lectura",
        "NB Books · Reading",
        "NB Books · Leitura",
    )
    .to_owned()
}

fn base_regla(limite: u32) -> ReglaInteligente {
    ReglaInteligente {
        bpm_min: None,
        bpm_max: None,
        energia_min: None,
        energia_max: None,
        animo: None,
        con_instrumental: None,
        solo_favoritas: false,
        reproducciones_min: None,
        reproducciones_max: None,
        escuchada_en_dias: None,
        sin_escuchar_dias: None,
        anio_min: None,
        anio_max: None,
        genero: None,
        orden: OrdenInteligente::MenosEscuchadas,
        limite,
    }
}

/// Música tranquila y sin estridencias para leer.
#[must_use]
pub fn regla_lectura() -> ReglaInteligente {
    ReglaInteligente {
        energia_max: Some(0.45),
        animo: Some("concentracion".to_owned()),
        ..base_regla(60)
    }
}

/// La regla de una sesión de NB SelfCare: energía según el tipo y tantas canciones como
/// quepan en sus minutos (unos 3,5 por canción).
#[must_use]
pub fn regla_sesion(tipo: &str, minutos: u32) -> ReglaInteligente {
    let limite =
        (minutos.saturating_mul(60).div_ceil(210)).clamp(5, inteligentes::MAX_LIMITE_INTELIGENTE);
    match tipo {
        "entrenamiento" => ReglaInteligente {
            energia_min: Some(0.6),
            bpm_min: Some(110.0),
            orden: OrdenInteligente::EnergiaDesc,
            ..base_regla(limite)
        },
        "respiracion" => ReglaInteligente {
            energia_max: Some(0.35),
            bpm_max: Some(90.0),
            animo: Some("relajada".to_owned()),
            ..base_regla(limite)
        },
        _ => ReglaInteligente {
            energia_min: Some(0.4),
            energia_max: Some(0.75),
            ..base_regla(limite)
        },
    }
}

/// Crea o pone al día una lista viva generada por un puente.
fn lista(
    db: &BaseDeDatos,
    a: &mut super::AjustesSuite,
    clave: &str,
    nombre: &str,
    regla: &ReglaInteligente,
) -> NsResult<()> {
    let descripcion = t(
        "Generada con la suite NB. Se borra al apagar la función.",
        "Generated with the NB suite. Removed when the feature is turned off.",
        "Gerada com a suíte NB. Some ao desligar a função.",
    );
    if let Some(id) = a.listas.get(clave).copied() {
        match inteligentes::editar_inteligente(db, id, nombre, Some(descripcion), regla) {
            Ok(()) => return Ok(()),
            // La borró la persona: se vuelve a crear.
            Err(NsError::FileNotFound | NsError::PathNotAllowed) => {
                a.listas.remove(clave);
            }
            Err(e) => return Err(e),
        }
    }
    match inteligentes::crear_inteligente(db, nombre, Some(descripcion), regla) {
        Ok(id) => {
            a.listas.insert(clave.to_owned(), id);
            Ok(())
        }
        // Ya existe una lista propia con ese nombre: no se toca.
        Err(NsError::NameTaken) => Ok(()),
        Err(e) => Err(e),
    }
}

/// Una sesión publicada por NB SelfCare.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sesion {
    pub id: String,
    pub tipo: String,
    pub nombre: String,
    pub minutos: u32,
}

/// Lee y valida `sesiones-v1.json` (máximo 64 KiB y 40 sesiones).
#[must_use]
pub fn leer_sesiones(dir: &Path) -> Vec<Sesion> {
    let ruta = dir.join(AppSuite::SelfCare.id()).join(SESIONES);
    let Ok(m) = std::fs::metadata(&ruta) else {
        return Vec::new();
    };
    if m.len() > 64 * 1024 {
        return Vec::new();
    }
    let Some(v) = std::fs::read(&ruta)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
    else {
        return Vec::new();
    };
    v.get("sesiones")
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter_map(|s| serde_json::from_value::<Sesion>(s.clone()).ok())
                .filter(|s| {
                    let n = s.nombre.trim().chars().count();
                    (1..=80).contains(&n)
                        && !s.nombre.chars().any(char::is_control)
                        && (1..=64).contains(&s.id.len())
                        && (1..=600).contains(&s.minutos)
                        && matches!(s.tipo.as_str(), "entrenamiento" | "respiracion" | "pausa")
                })
                .take(40)
                .collect()
        })
        .unwrap_or_default()
}

fn sesiones(db: &BaseDeDatos, a: &mut super::AjustesSuite) -> NsResult<()> {
    let Some(dir) = carpeta_puentes() else {
        return Ok(());
    };
    let lista_s = leer_sesiones(&dir);
    let claves: Vec<String> = lista_s
        .iter()
        .map(|s| format!("sesiones:{}", s.id))
        .collect();
    // Las sesiones que ya no publica NB SelfCare se van con su lista.
    let sobran: Vec<(String, i64)> = a
        .listas
        .iter()
        .filter(|(k, _)| k.starts_with("sesiones:") && !claves.contains(k))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    for (k, id) in sobran {
        let _ = crate::playlists::borrar(db, id);
        a.listas.remove(&k);
    }
    for (s, clave) in lista_s.iter().zip(claves) {
        let nombre = format!("NB SelfCare · {}", s.nombre.trim());
        lista(db, a, &clave, &nombre, &regla_sesion(&s.tipo, s.minutos))?;
    }
    Ok(())
}

/// Lo que se publica para NB SelfCare: minutos de música de hoy y días seguidos con música.
///
/// # Errors
///
/// Los de la base.
pub fn escucha(db: &BaseDeDatos) -> NsResult<Value> {
    let conn = db.conexion()?;
    let segundos: f64 = conn
        .query_row(
            "SELECT coalesce(sum(escuchado_seg), 0) FROM historial
             WHERE date(reproducida_en, 'localtime') = date('now', 'localtime')",
            [],
            |f| f.get(0),
        )
        .map_err(|_| NsError::StorageFailure)?;
    let mut st = conn
        .prepare(
            "SELECT DISTINCT date(reproducida_en, 'localtime') AS d FROM historial
             WHERE reproducida_en >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-400 days')
             ORDER BY d DESC",
        )
        .map_err(|_| NsError::StorageFailure)?;
    let dias: Vec<String> = st
        .query_map([], |f| f.get(0))
        .map_err(|_| NsError::StorageFailure)?
        .flatten()
        .collect();
    let hoy: String = conn
        .query_row("SELECT date('now', 'localtime')", [], |f| f.get(0))
        .map_err(|_| NsError::StorageFailure)?;
    let racha = racha(&hoy, &dias);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let minutos = (segundos.max(0.0) / 60.0).floor() as u64;
    Ok(json!({
        "esquema": 1,
        "propietario": super::APP,
        "minutosHoy": minutos,
        "rachaDias": racha,
        "actualizado": super::ahora(),
    }))
}

/// Días seguidos con música hasta hoy (o hasta ayer, si hoy aún no sonó nada).
#[must_use]
pub fn racha(hoy: &str, dias_desc: &[String]) -> u32 {
    let Some(mut esperado) = fecha(hoy) else {
        return 0;
    };
    let mut n = 0;
    let mut primero = true;
    for d in dias_desc {
        let Some(f) = fecha(d) else { continue };
        if f == esperado {
            n += 1;
            esperado -= 1;
        } else if primero && f == esperado - 1 {
            n += 1;
            esperado -= 2;
        } else {
            break;
        }
        primero = false;
    }
    n
}

/// Días civiles desde 1970 de una fecha `AAAA-MM-DD`.
fn fecha(s: &str) -> Option<i64> {
    let mut p = s.split('-');
    let y: i64 = p.next()?.parse().ok()?;
    let m: i64 = p.next()?.parse().ok()?;
    let d: i64 = p.next()?.parse().ok()?;
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// La lista de lectura, si la función está encendida y la lista existe.
#[must_use]
pub fn lista_lectura(rutas: &Rutas) -> Option<i64> {
    activo(rutas, Puente::Lectura)
        .then(|| {
            super::leer_ajustes(rutas)
                .listas
                .get("lectura:libros")
                .copied()
        })
        .flatten()
}

// --- Cuñas -------------------------------------------------------------------------------

/// Una cuña con el avance de NB Books o NB SelfCare, leída de sus instantáneas del tablero.
/// `None` si la función está apagada o no hay nada que contar.
#[must_use]
pub fn cuna(rutas: &Rutas, idioma: &str, semilla: u64) -> Option<String> {
    if !activo(rutas, Puente::Cunas) {
        return None;
    }
    let dir = super::carpeta_tablero()?;
    let todas = nb_suite::tablero::leer_todas(&dir);
    let mut frases = Vec::new();
    for i in &todas {
        if let Some(f) = frase(&i.app, &i.datos, idioma) {
            frases.push(f);
        }
    }
    if frases.is_empty() {
        return None;
    }
    let n = usize::try_from(semilla % frases.len() as u64).unwrap_or(0);
    Some(frases.swap_remove(n))
}

fn limpio(s: &str, max: usize) -> Option<String> {
    let t: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned();
    (!t.is_empty()).then_some(t)
}

/// La frase de una instantánea (solo NB Books y NB SelfCare; nunca cifras de dinero).
#[must_use]
pub fn frase(app: &str, datos: &Value, idioma: &str) -> Option<String> {
    let es = |a: &str, b: &str, c: &str| -> String {
        match idioma {
            "en" => b.to_owned(),
            "pt" => c.to_owned(),
            _ => a.to_owned(),
        }
    };
    match app {
        "nb.books" => {
            let libro = limpio(datos.get("libro")?.as_str()?, 80)?;
            let progreso = datos.get("progreso")?.as_f64()?;
            if !(0.0..=1.0).contains(&progreso) {
                return None;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let p = (progreso * 100.0).round() as u32;
            Some(
                es(
                    "En NB Books vas por el {p} % de «{l}». Buen momento para leer un rato.",
                    "In NB Books you are {p}% through “{l}”. A good moment to read for a while.",
                    "No NB Books você está em {p}% de «{l}». Bom momento para ler um pouco.",
                )
                .replace("{p}", &p.to_string())
                .replace("{l}", &libro),
            )
        }
        "nb.selfcare" => {
            let h = datos.get("habitosHoy")?;
            let hechos = h.get("hechos")?.as_u64()?;
            let total = h.get("total")?.as_u64()?;
            if total == 0 || hechos > total || total > 100 {
                return None;
            }
            let base = if hechos == total {
                es(
                    "NB SelfCare: hoy ya cumpliste tus {t} hábitos. ¡Esta canción va por ti!",
                    "NB SelfCare: you already did all {t} habits today. This song is for you!",
                    "NB SelfCare: hoje você já cumpriu seus {t} hábitos. Esta música é para você!",
                )
            } else {
                es(
                    "NB SelfCare: llevas {h} de {t} hábitos hoy. Vamos a por el siguiente.",
                    "NB SelfCare: {h} of {t} habits done today. On to the next one.",
                    "NB SelfCare: você já fez {h} de {t} hábitos hoje. Vamos ao próximo.",
                )
            };
            Some(
                base.replace("{h}", &hechos.to_string())
                    .replace("{t}", &total.to_string()),
            )
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_sesiones_se_validan_y_cada_tipo_tiene_su_regla() {
        let dir = std::env::temp_dir().join(format!("ns-puentes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("nb.selfcare")).unwrap();
        std::fs::write(
            dir.join("nb.selfcare").join(SESIONES),
            serde_json::to_vec(&json!({
                "sesiones": [
                    {"id": "rutina-1", "tipo": "entrenamiento", "nombre": "Piernas", "minutos": 45, "energia": "alta"},
                    {"id": "respiracion", "tipo": "respiracion", "nombre": "Respiración guiada", "minutos": 5, "energia": "baja"},
                    {"id": "x", "tipo": "clinico", "nombre": "No", "minutos": 5},
                    {"id": "y", "tipo": "pausa", "nombre": "", "minutos": 2}
                ],
                "ayunoEnCurso": false
            }))
            .unwrap(),
        )
        .unwrap();
        let s = leer_sesiones(&dir);
        assert_eq!(s.len(), 2);
        let r = regla_sesion(&s[0].tipo, s[0].minutos);
        assert_eq!(r.limite, 13);
        assert_eq!(r.orden, OrdenInteligente::EnergiaDesc);
        assert!(inteligentes::normalizar_regla(&r).is_ok());
        let r = regla_sesion(&s[1].tipo, s[1].minutos);
        assert_eq!(r.limite, 5);
        assert_eq!(r.animo.as_deref(), Some("relajada"));
        assert!(inteligentes::normalizar_regla(&r).is_ok());
        assert!(inteligentes::normalizar_regla(&regla_lectura()).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_racha_cuenta_dias_seguidos_aunque_hoy_aun_no_suene() {
        let d = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            racha(
                "2026-12-21",
                &d(&["2026-12-21", "2026-12-20", "2026-12-19", "2026-12-17"])
            ),
            3
        );
        assert_eq!(racha("2026-12-21", &d(&["2026-12-20", "2026-12-19"])), 2);
        assert_eq!(racha("2026-03-01", &d(&["2026-02-28"])), 1);
        assert_eq!(racha("2026-12-21", &d(&["2026-12-18"])), 0);
        assert_eq!(racha("2026-12-21", &[]), 0);
    }

    #[test]
    fn las_cunas_cuentan_el_avance_sin_datos_raros() {
        let f = frase(
            "nb.books",
            &json!({"libro": "Rayuela", "progreso": 0.4}),
            "es",
        )
        .unwrap();
        assert!(f.contains("40 %") && f.contains("Rayuela") && f.starts_with("En NB Books"));
        let f = frase(
            "nb.selfcare",
            &json!({"habitosHoy": {"hechos": 2, "total": 5}}),
            "pt",
        )
        .unwrap();
        assert!(f.contains("2 de 5"));
        assert!(frase(
            "nb.selfcare",
            &json!({"habitosHoy": {"hechos": 6, "total": 5}}),
            "es"
        )
        .is_none());
        assert!(frase("nb.capital", &json!({"saldoTotal": 1}), "es").is_none());
        assert!(frase("nb.books", &json!({"libro": " ", "progreso": 0.4}), "es").is_none());
    }
}
