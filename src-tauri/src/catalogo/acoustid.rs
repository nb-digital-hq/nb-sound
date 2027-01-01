//! La huella acústica y AcoustID.
//!
//! La huella la calcula `fpcalc` 1.6.2, que viaja dentro del instalador
//! (medido: `rusty-chromaprint` no da huellas idénticas). AcoustID devuelve las
//! grabaciones de MusicBrainz que suenan así, con su confianza; las de menos de
//! 0,60 se descartan.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::modelo::{CancionOida, DeAcoustid};
use super::texto::{limpiar_version_titulo, para_comparacion};
use crate::error::{NsError, NsResult};
use crate::net::{Red, Servicio};

const API: &str = "https://api.acoustid.org/v2";

/// `_SCORE_MINIMO`.
pub const CONFIANZA_MINIMA: f64 = 0.60;
/// `ACOUSTID_MAX_RETRIES` y la espera inicial, que se dobla.
const REINTENTOS: u32 = 3;
const ESPERA_INICIAL: Duration = Duration::from_secs(2);

/// La huella de un archivo y la duración que midió `fpcalc`.
#[derive(Debug, Clone, PartialEq)]
pub struct Huella {
    pub huella: String,
    pub duracion_seg: f64,
}

/// Dónde está `fpcalc`: junto al ejecutable, que es donde Tauri deja los binarios
/// de `externalBin`; si no, en el `PATH` (desarrollo).
pub fn ruta_fpcalc() -> PathBuf {
    let nombre = if cfg!(windows) {
        "fpcalc.exe"
    } else {
        "fpcalc"
    };
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join(nombre)))
        .filter(|r| r.is_file())
        .unwrap_or_else(|| PathBuf::from(nombre))
}

#[derive(Deserialize)]
struct SalidaFpcalc {
    duration: f64,
    fingerprint: String,
}

/// # Errors
///
/// - [`NsError::ComponentUnavailable`] si `fpcalc` no se puede lanzar.
/// - [`NsError::AudioCorrupted`] si no saca huella del archivo.
pub fn calcular(fpcalc: &Path, archivo: &Path) -> NsResult<Huella> {
    let mut orden = Command::new(fpcalc);
    orden.arg("-json").arg(archivo);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: sin esto se abre una consola por cada canción.
        orden.creation_flags(0x0800_0000);
    }
    let salida = orden.output().map_err(|_| NsError::ComponentUnavailable)?;
    if !salida.status.success() {
        return Err(NsError::AudioCorrupted);
    }
    let s: SalidaFpcalc =
        serde_json::from_slice(&salida.stdout).map_err(|_| NsError::AudioCorrupted)?;
    if s.fingerprint.is_empty() || !s.duration.is_finite() || s.duration <= 0.0 {
        return Err(NsError::AudioCorrupted);
    }
    Ok(Huella {
        huella: s.fingerprint,
        duracion_seg: s.duration,
    })
}

/// Una grabación candidata, su confianza y cuántas personas la respaldan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coincidencia {
    pub mbid_grabacion: String,
    pub confianza: f64,
    pub fuentes: u32,
    pub titulo: String,
    pub artista: String,
    pub duracion_seg: Option<f64>,
}

#[derive(Deserialize)]
struct Respuesta {
    status: String,
    #[serde(default)]
    results: Vec<Resultado>,
}

#[derive(Deserialize)]
struct Resultado {
    score: f64,
    #[serde(default)]
    recordings: Vec<Grabacion>,
}

#[derive(Deserialize)]
struct Grabacion {
    id: String,
    #[serde(default)]
    sources: u32,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    artists: Vec<Artista>,
}

#[derive(Deserialize)]
struct Artista {
    name: String,
    #[serde(default)]
    joinphrase: Option<String>,
}

fn nombre_de(artistas: &[Artista]) -> String {
    let mut s = String::new();
    for (i, a) in artistas.iter().enumerate() {
        s += &a.name;
        if i + 1 < artistas.len() {
            s += a.joinphrase.as_deref().unwrap_or(", ");
        }
    }
    s
}

/// Las grabaciones de una respuesta, sin repetir y por encima del umbral. De cada
/// huella, primero la que más personas respaldan: solo se consultan las primeras.
///
/// # Errors
///
/// [`NsError::NetworkFailure`] si la respuesta no es la esperada o trae un error.
pub fn interpretar(cuerpo: &[u8]) -> NsResult<Vec<Coincidencia>> {
    let r: Respuesta = serde_json::from_slice(cuerpo).map_err(|_| NsError::NetworkFailure)?;
    if r.status != "ok" {
        return Err(NsError::NetworkFailure);
    }
    let mut salida: Vec<Coincidencia> = Vec::new();
    for res in r.results.iter().filter(|r| r.score >= CONFIANZA_MINIMA) {
        let mut grabaciones: Vec<&Grabacion> = res.recordings.iter().collect();
        grabaciones.sort_by_key(|g| std::cmp::Reverse(g.sources));
        for g in grabaciones {
            if !g.id.is_empty() && !salida.iter().any(|c| c.mbid_grabacion == g.id) {
                salida.push(Coincidencia {
                    mbid_grabacion: g.id.clone(),
                    confianza: res.score,
                    fuentes: g.sources,
                    titulo: g.title.clone().unwrap_or_default(),
                    artista: nombre_de(&g.artists),
                    duracion_seg: g.duration,
                });
            }
        }
    }
    Ok(salida)
}

/// Por debajo, el parecido no basta para decir qué canción es sin otro dato.
const CONFIANZA_SIN_DATOS: f64 = 0.90;
/// Cuánto puede variar la duración entre ediciones de la misma grabación.
const MARGEN_DURACION: f64 = 7.0;

/// La canción que suena, si la huella lo deja claro: la que dura lo mismo y tiene al
/// menos el doble de respaldo que cualquier otra. Con la misma huella hay envíos mal
/// puestos, y por eso cuentan las personas y no el orden.
fn cancion_oida(c: &[Coincidencia], duracion_seg: f64) -> Option<CancionOida> {
    let mut canciones: Vec<(String, String, u32, &Coincidencia)> = Vec::new();
    for x in c.iter().filter(|x| {
        x.confianza >= CONFIANZA_SIN_DATOS
            && x.duracion_seg
                .is_none_or(|d| (d - duracion_seg).abs() <= MARGEN_DURACION)
    }) {
        let titulo = para_comparacion(&limpiar_version_titulo(&x.titulo));
        let artista = para_comparacion(&x.artista);
        if titulo.is_empty() || artista.is_empty() {
            continue;
        }
        match canciones
            .iter_mut()
            .find(|y| y.0 == titulo && y.1 == artista)
        {
            Some(y) => y.2 += x.fuentes,
            None => canciones.push((titulo, artista, x.fuentes, x)),
        }
    }
    canciones.sort_by_key(|y| std::cmp::Reverse(y.2));
    let (_, _, fuentes, mejor) = canciones.first()?;
    if canciones.get(1).is_some_and(|otra| *fuentes < otra.2 * 2) {
        return None;
    }
    Some(CancionOida {
        titulo: mejor.titulo.clone(),
        artista: mejor.artista.clone(),
        segura: *fuentes >= 2,
    })
}

/// Lo que se saca de las grabaciones de una huella.
pub fn reunir(c: &[Coincidencia], duracion_seg: f64) -> DeAcoustid {
    DeAcoustid {
        grabaciones: c.iter().map(|x| x.mbid_grabacion.clone()).collect(),
        confianzas: c.iter().map(|x| x.confianza).collect(),
        cancion: cancion_oida(c, duracion_seg),
    }
}

/// La clave de NB Sound en AcoustID. Es pública: identifica al programa, no a la
/// persona, y viaja en el binario.
pub const CLAVE_APLICACION: &str = "ImIhIcwBY2";

/// Códigos de error de AcoustID que no se arreglan repitiendo.
const ERROR_CLAVE_APLICACION: u32 = 4;
const ERROR_CLAVE_PERSONA: u32 = 6;
const ERROR_DEMASIADAS: u32 = 14;
const ERROR_FALTA_CLAVE: u32 = 21;

/// Como mucho tres peticiones por segundo por persona.
const ENTRE_PETICIONES: Duration = Duration::from_millis(340);
static ULTIMA: Mutex<Option<Instant>> = Mutex::new(None);

/// AcoustID rechazó la conexión guardada en esta sesión: hay que volver a conectar.
static RECHAZADA: AtomicBool = AtomicBool::new(false);

#[must_use]
pub fn rechazada() -> bool {
    RECHAZADA.load(Ordering::Relaxed)
}

/// La conexión guardada cambió: lo que se supiera de la anterior ya no vale.
pub fn olvidar_rechazo() {
    RECHAZADA.store(false, Ordering::Relaxed);
}

fn esperar_turno() {
    let mut u = ULTIMA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(falta) = u.and_then(|t| ENTRE_PETICIONES.checked_sub(t.elapsed())) {
        std::thread::sleep(falta);
    }
    *u = Some(Instant::now());
}

#[derive(Deserialize)]
struct RespuestaDeError {
    error: DetalleDeError,
}

#[derive(Deserialize)]
struct DetalleDeError {
    code: u32,
}

fn codigo_de_error(cuerpo: &[u8]) -> Option<u32> {
    serde_json::from_slice::<RespuestaDeError>(cuerpo)
        .ok()
        .map(|r| r.error.code)
}

/// Qué hacer con una respuesta que no es 2xx.
#[derive(Debug, PartialEq, Eq)]
enum Fallo {
    Conexion,
    Pasajero,
    Definitivo,
}

fn clasificar(estado: u16, cuerpo: &[u8]) -> Fallo {
    match codigo_de_error(cuerpo) {
        Some(ERROR_CLAVE_PERSONA | ERROR_FALTA_CLAVE) => Fallo::Conexion,
        Some(ERROR_DEMASIADAS) => Fallo::Pasajero,
        Some(ERROR_CLAVE_APLICACION) => Fallo::Definitivo,
        _ if estado == 429 || estado >= 500 => Fallo::Pasajero,
        _ => Fallo::Definitivo,
    }
}

/// Pregunta a AcoustID por una huella, con la clave de NB Sound y la de la persona.
/// Solo repite lo que puede cambiar: la red y los topes de ritmo.
///
/// # Errors
///
/// Los de [`Red::obtener_con_estado`] y [`interpretar`]; [`NsError::ConsentRequired`]
/// si AcoustID ya no acepta la conexión de la persona.
pub fn consultar(red: &Red, clave: &str, h: &Huella) -> NsResult<Vec<Coincidencia>> {
    let url = format!(
        "{API}/lookup?format=json&meta=recordings+sources&duration={}&fingerprint={}",
        h.duracion_seg as u64, h.huella
    );
    let cabeceras = [
        ("Acoustid-App-Key", CLAVE_APLICACION),
        ("Acoustid-User-Key", clave),
    ];
    let mut espera = ESPERA_INICIAL;
    let mut intento = 0;
    loop {
        red.autorizar(Servicio::AcoustId, &url)?;
        esperar_turno();
        match red.obtener_con_estado(Servicio::AcoustId, &url, &cabeceras) {
            Ok((200..=299, cuerpo)) => {
                olvidar_rechazo();
                return interpretar(&cuerpo);
            }
            Ok((estado, cuerpo)) => match clasificar(estado, &cuerpo) {
                Fallo::Conexion => {
                    RECHAZADA.store(true, Ordering::Relaxed);
                    tracing::warn!("AcoustID no acepta la conexión guardada");
                    return Err(NsError::ConsentRequired);
                }
                Fallo::Definitivo => {
                    tracing::warn!(estado, "AcoustID rechazó la consulta");
                    return Err(NsError::NetworkFailure);
                }
                Fallo::Pasajero => {}
            },
            Err(NsError::NetworkFailure) => {}
            Err(e) => return Err(e),
        }
        if intento == REINTENTOS {
            return Err(NsError::NetworkFailure);
        }
        std::thread::sleep(espera);
        espera *= 2;
        intento += 1;
    }
}

/// Una conexión por aprobar: la persona abre `url` y comprueba el código. La clave no
/// sale de aquí hasta que AcoustID la da por buena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enlace {
    pub clave: String,
    pub codigo: String,
    pub url: String,
}

#[derive(Deserialize)]
struct RespuestaDeEnlace {
    user: PersonaNueva,
}

#[derive(Deserialize)]
struct PersonaNueva {
    apikey: String,
    link: DatosDeEnlace,
}

#[derive(Deserialize)]
struct DatosDeEnlace {
    code: String,
    url: String,
}

fn interpretar_enlace(cuerpo: &[u8]) -> NsResult<Enlace> {
    let r: RespuestaDeEnlace =
        serde_json::from_slice(cuerpo).map_err(|_| NsError::NetworkFailure)?;
    // Se abre en el navegador: solo vale una página de AcoustID.
    if r.user.apikey.is_empty() || !r.user.link.url.starts_with("https://acoustid.org/") {
        return Err(NsError::NetworkFailure);
    }
    Ok(Enlace {
        clave: r.user.apikey,
        codigo: r.user.link.code,
        url: r.user.link.url,
    })
}

/// Pide una conexión nueva. El nombre del equipo no se manda: la persona ve «NB Sound».
///
/// # Errors
///
/// Los de [`Red::obtener_con_estado`], y [`NsError::NetworkFailure`] si AcoustID no la da.
pub fn pedir_enlace(red: &Red) -> NsResult<Enlace> {
    let (estado, cuerpo) = red.obtener_con_estado(
        Servicio::AcoustId,
        &format!("{API}/user/request_link?format=json&device=NB%20Sound"),
        &[("Acoustid-App-Key", CLAVE_APLICACION)],
    )?;
    if !(200..300).contains(&estado) {
        tracing::warn!(estado, "AcoustID no dio una conexión");
        return Err(NsError::NetworkFailure);
    }
    interpretar_enlace(&cuerpo)
}

/// En qué va una conexión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum EstadoEnlace {
    Pendiente,
    Aprobado,
    Rechazado,
    Caducado,
}

#[derive(Deserialize)]
struct RespuestaDeEstado {
    key: EstadoDeClave,
}

#[derive(Deserialize)]
struct EstadoDeClave {
    state: String,
}

fn interpretar_estado(cuerpo: &[u8]) -> NsResult<EstadoEnlace> {
    let r: RespuestaDeEstado =
        serde_json::from_slice(cuerpo).map_err(|_| NsError::NetworkFailure)?;
    match r.key.state.as_str() {
        "pending" => Ok(EstadoEnlace::Pendiente),
        "approved" => Ok(EstadoEnlace::Aprobado),
        "declined" | "revoked" => Ok(EstadoEnlace::Rechazado),
        "expired" | "unknown" => Ok(EstadoEnlace::Caducado),
        _ => Err(NsError::NetworkFailure),
    }
}

/// # Errors
///
/// Los de [`Red::obtener_con_estado`], y [`NsError::NetworkFailure`] si no se entiende.
pub fn estado_de_enlace(red: &Red, clave: &str) -> NsResult<EstadoEnlace> {
    let (estado, cuerpo) = red.obtener_con_estado(
        Servicio::AcoustId,
        &format!("{API}/user/link_status?format=json"),
        &[
            ("Acoustid-App-Key", CLAVE_APLICACION),
            ("Acoustid-User-Key", clave),
        ],
    )?;
    if !(200..300).contains(&estado) {
        return Err(NsError::NetworkFailure);
    }
    interpretar_estado(&cuerpo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_quedan_las_grabaciones_seguras_sin_repetir() {
        let cuerpo = br#"{"status": "ok", "results": [
            {"id": "a", "score": 0.97, "recordings": [{"id": "r1"}, {"id": "r2"}]},
            {"id": "b", "score": 0.81, "recordings": [{"id": "r2"}, {"id": "r3"}]},
            {"id": "c", "score": 0.40, "recordings": [{"id": "r4"}]},
            {"id": "d", "score": 0.90}
        ]}"#;
        let c = interpretar(cuerpo).unwrap();
        assert_eq!(
            c.iter()
                .map(|x| (x.mbid_grabacion.as_str(), x.confianza))
                .collect::<Vec<_>>(),
            [("r1", 0.97), ("r2", 0.97), ("r3", 0.81)]
        );
    }

    fn oida(titulo: &str, artista: &str, fuentes: u32, duracion: f64) -> Coincidencia {
        Coincidencia {
            mbid_grabacion: format!("{titulo}-{fuentes}"),
            confianza: 0.99,
            fuentes,
            titulo: titulo.into(),
            artista: artista.into(),
            duracion_seg: Some(duracion),
        }
    }

    #[test]
    fn primero_la_grabacion_que_mas_personas_respaldan() {
        let cuerpo = br#"{"status": "ok", "results": [{"id": "a", "score": 1.0, "recordings": [
            {"id": "r1", "sources": 1, "title": "Otra", "artists": [{"name": "X"}]},
            {"id": "r2", "sources": 12, "title": "Dos voces", "duration": 136.0, "artists":
                [{"name": "Ana", "joinphrase": " & "}, {"name": "Luis"}]}
        ]}]}"#;
        let c = interpretar(cuerpo).unwrap();
        assert_eq!(c[0].mbid_grabacion, "r2");
        assert_eq!(
            (
                c[0].titulo.as_str(),
                c[0].artista.as_str(),
                c[0].duracion_seg
            ),
            ("Dos voces", "Ana & Luis", Some(136.0))
        );
    }

    #[test]
    fn la_cancion_se_dice_solo_si_esta_clara() {
        let quien = |c: &[Coincidencia], d: f64| {
            cancion_oida(c, d).map(|x| (x.titulo, x.artista, x.segura))
        };
        // Dos ediciones de la misma suman, y un envío suelto mal puesto no cuenta.
        let c = [
            oida("Cipher", "Kevin", 1, 231.2),
            oida("Cipher", "Kevin", 8, 231.0),
            oida("Broma", "Otro", 4, 231.0),
        ];
        assert_eq!(
            quien(&c, 231.0).unwrap(),
            ("Cipher".into(), "Kevin".into(), true)
        );
        let dudosa = [oida("Una", "A", 4, 200.0), oida("Otra", "B", 3, 200.0)];
        assert_eq!(
            quien(&dudosa, 200.0),
            None,
            "dos canciones con parecido respaldo"
        );
        assert_eq!(quien(&dudosa[..1], 260.0), None, "otra duración");
        assert!(!quien(&[oida("Una", "A", 1, 200.0)], 200.0).unwrap().2);
        let mut lejana = oida("Una", "A", 9, 200.0);
        lejana.confianza = 0.80;
        assert_eq!(
            quien(&[lejana], 200.0),
            None,
            "se parece, pero no lo bastante"
        );
    }

    #[test]
    fn una_respuesta_de_error_no_se_toma_por_vacia() {
        let cuerpo = br#"{"status": "error", "error": {"code": 4, "message": "invalid API key"}}"#;
        assert_eq!(interpretar(cuerpo), Err(NsError::NetworkFailure));
        assert_eq!(
            interpretar(br#"{"status": "ok", "results": []}"#),
            Ok(vec![])
        );
    }

    #[test]
    fn la_clave_de_la_aplicacion_esta_puesta() {
        assert!(
            CLAVE_APLICACION.len() >= 8 && CLAVE_APLICACION.is_ascii(),
            "sin la clave de NB Sound, AcoustID rechaza todas las consultas"
        );
    }

    #[test]
    fn solo_se_repite_lo_que_puede_cambiar() {
        let error = |codigo: u32| {
            format!(r#"{{"status": "error", "error": {{"code": {codigo}, "message": "x"}}}}"#)
                .into_bytes()
        };
        assert_eq!(clasificar(400, &error(6)), Fallo::Conexion);
        assert_eq!(clasificar(400, &error(21)), Fallo::Conexion);
        assert_eq!(clasificar(400, &error(4)), Fallo::Definitivo);
        assert_eq!(clasificar(429, &error(14)), Fallo::Pasajero);
        assert_eq!(clasificar(503, b"<html>"), Fallo::Pasajero);
        assert_eq!(clasificar(404, b""), Fallo::Definitivo);
    }

    #[test]
    fn una_conexion_trae_su_codigo_y_solo_abre_acoustid() {
        let con = |url: &str| {
            format!(
                r#"{{"status": "ok", "user": {{"apikey": "UzBdV3X80J", "link": {{
                    "code": "WT14-9E3S", "url": "{url}", "expires": "2026-12-01T12:15:00+00:00"}}}}}}"#
            )
        };
        assert_eq!(
            interpretar_enlace(con("https://acoustid.org/link?code=WT14-9E3S").as_bytes()),
            Ok(Enlace {
                clave: "UzBdV3X80J".into(),
                codigo: "WT14-9E3S".into(),
                url: "https://acoustid.org/link?code=WT14-9E3S".into(),
            })
        );
        for url in [
            "http://acoustid.org/link",
            "https://acoustid.org.ejemplo.com/",
            "file:///x",
        ] {
            assert_eq!(
                interpretar_enlace(con(url).as_bytes()),
                Err(NsError::NetworkFailure)
            );
        }
    }

    #[test]
    fn cada_estado_de_la_conexion_se_entiende() {
        let de = |s: &str| {
            interpretar_estado(
                format!(r#"{{"status": "ok", "key": {{"state": "{s}"}}}}"#).as_bytes(),
            )
        };
        assert_eq!(de("pending"), Ok(EstadoEnlace::Pendiente));
        assert_eq!(de("approved"), Ok(EstadoEnlace::Aprobado));
        assert_eq!(de("declined"), Ok(EstadoEnlace::Rechazado));
        assert_eq!(de("revoked"), Ok(EstadoEnlace::Rechazado));
        assert_eq!(de("expired"), Ok(EstadoEnlace::Caducado));
        assert_eq!(de("unknown"), Ok(EstadoEnlace::Caducado));
        assert_eq!(de("otra"), Err(NsError::NetworkFailure));
    }

    #[test]
    fn sin_consentimiento_no_sale_ni_reintenta() {
        let red = Red::new(crate::net::PoliticaDeRed::default());
        let h = Huella {
            huella: "AQAA".into(),
            duracion_seg: 200.0,
        };
        let antes = std::time::Instant::now();
        assert_eq!(consultar(&red, "k", &h), Err(NsError::NetworkDisabled));
        assert!(antes.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn sin_fpcalc_el_componente_no_esta() {
        let r = calcular(Path::new("/no/existe/fpcalc"), Path::new("x.mp3"));
        assert_eq!(r, Err(NsError::ComponentUnavailable));
    }

    /// Con el `fpcalc` que descarga `fetch-binarios` (se salta si no está).
    #[test]
    fn fpcalc_saca_la_huella_de_un_archivo() {
        let triple = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            "x86_64-unknown-linux-gnu"
        } else {
            return;
        };
        let fpcalc =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("binarios/fpcalc-{triple}"));
        if !fpcalc.is_file() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("ns-fpcalc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("tono.wav");
        let _ = crate::audio::pruebas::wav(&ruta, 44_100, 44_100 * 12, |i, _| {
            let t = i as f32 / 44_100.0;
            ((2.0 * std::f32::consts::PI * 440.0 * t).sin()
                + (2.0 * std::f32::consts::PI * 660.0 * t * (1.0 + t / 10.0)).sin())
                * 0.2
        });
        let h = calcular(&fpcalc, &ruta).unwrap();
        assert!((h.duracion_seg - 12.0).abs() < 0.1, "{}", h.duracion_seg);
        assert!(
            h.huella.starts_with("AQ"),
            "huella comprimida de Chromaprint"
        );
        assert_eq!(
            calcular(&fpcalc, &ruta).unwrap(),
            h,
            "la misma huella cada vez"
        );
        std::fs::write(dir.join("roto.mp3"), b"nada").unwrap();
        assert_eq!(
            calcular(&fpcalc, &dir.join("roto.mp3")),
            Err(NsError::AudioCorrupted)
        );
    }
}
