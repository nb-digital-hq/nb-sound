//! El buzón del tablero de NB Hub y Spotlight NB (contrato `integracion-suite.md`).
//!
//! - Publica `nb.sound.json` con el esquema del contrato (`titulo`, `artista`,
//!   `reproduciendo`, `posicionMs`, `duracionMs`, `copia`) y los campos aditivos `mando`
//!   (quién dio la última orden remota, ver [`super::mando`]), `radio` (la emisora que
//!   suena) y `escuchaHoyMin`. Como máximo una vez por segundo, y solo si cambió algo.
//! - Anuncia `alternar`, `siguiente`, `anterior`, `buscar` (`{ms}`) y `abrir`; toma las
//!   órdenes cada 500 ms, las valida y las manda al reproductor.
//! - Responde las consultas de Spotlight con canciones de la biblioteca (`nb-sound://pista/<id>`).
//!
//! En A ciegas no se publica el título: el tablero no puede chivar la respuesta.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use nb_suite::{spotlight, tablero};
use serde_json::{json, Value};

use super::mando::{Gesto, Mando, Origen};
use super::APP;
use crate::db::BaseDeDatos;
use crate::paths::Rutas;
use crate::reproductor::{Buzon, Instantanea, Orden};

/// Las acciones que NB Sound acepta por el buzón.
pub const ACCIONES: [&str; 5] = ["alternar", "siguiente", "anterior", "buscar", "abrir"];

/// Una orden ya validada.
#[derive(Debug)]
pub enum Accion {
    Reproductor(Orden),
    /// Poner la lista de lectura (orden `alternar` de NB Books sin nada en la cola).
    Lectura(i64),
    /// Traer la ventana al frente; con `ruta`, abrir esa vista (`pista/<id>`, `radio`…).
    Abrir(Option<String>),
}

/// Republicación sin cambios (NB Hub descarta instantáneas de más de 15 minutos).
const LATIDO: Duration = Duration::from_secs(300);

/// Prefijo de los enlaces profundos de NB Sound (Spotlight y `abrir`).
pub const ESQUEMA: &str = "nb-sound://";

/// Tope de un salto: 24 horas.
const MAX_MS: u64 = 86_400_000;

/// Valida una orden del buzón. `None` si no es una de las anunciadas o su argumento no vale.
#[must_use]
pub fn validar(o: &tablero::Orden, parado: bool, lectura: Option<i64>) -> Option<Accion> {
    match o.accion.as_str() {
        "alternar" => Some(match lectura {
            Some(id) if parado => Accion::Lectura(id),
            _ => Accion::Reproductor(Orden::PausarReanudar),
        }),
        "siguiente" => Some(Accion::Reproductor(Orden::Siguiente)),
        "anterior" => Some(Accion::Reproductor(Orden::Anterior)),
        "buscar" => {
            let ms = o.argumento.as_ref()?.get("ms")?.as_u64()?;
            #[allow(clippy::cast_precision_loss)]
            (ms <= MAX_MS).then(|| Accion::Reproductor(Orden::Buscar(ms as f64 / 1000.0)))
        }
        "abrir" => {
            let ruta = match o.argumento.as_ref().and_then(|a| a.get("ruta")) {
                None => None,
                Some(r) => {
                    let r = r.as_str()?;
                    // NB Hub manda el enlace de Spotlight tal cual (`nb-sound://pista/12`);
                    // se acepta también la ruta sin esquema.
                    let r = r.strip_prefix(ESQUEMA).unwrap_or(r);
                    let ok = !r.is_empty()
                        && r.len() <= 200
                        && !r.starts_with('/')
                        && r.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'/' || b == b'-');
                    if !ok {
                        return None;
                    }
                    Some(r.to_owned())
                }
            };
            Some(Accion::Abrir(ruta))
        }
        _ => None,
    }
}

/// Título y artista de una pista.
fn pista(db: &BaseDeDatos, id: i64) -> Option<(String, String)> {
    db.conexion()
        .ok()?
        .query_row(
            "SELECT titulo, artista_nombre FROM pistas WHERE id = ?1",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .ok()
}

/// Los `datos` del contrato a partir de la instantánea del reproductor.
#[must_use]
pub fn datos(
    db: &BaseDeDatos,
    i: Option<&Instantanea>,
    copia: Option<Value>,
    mando: Option<&str>,
    escucha_min: Option<u64>,
) -> Value {
    let mut d = serde_json::Map::new();
    if let Some(i) = i {
        if !i.ciego {
            if let Some((t, a)) = i.pista_id.and_then(|id| pista(db, id)) {
                d.insert("titulo".into(), json!(t));
                d.insert("artista".into(), json!(a));
            }
        }
        d.insert("reproduciendo".into(), json!(i.estado == "reproduciendo"));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        {
            d.insert(
                "posicionMs".into(),
                json!((i.posicion_seg.max(0.0) * 1000.0) as u64),
            );
            d.insert(
                "duracionMs".into(),
                json!((i.duracion_seg.max(0.0) * 1000.0) as u64),
            );
        }
        if let Some(r) = &i.radio {
            d.insert(
                "radio".into(),
                json!({ "emisoraId": r.emisora_id, "vivo": r.titulo_vivo.is_some() || r.vivo.is_some() }),
            );
        }
    } else {
        d.insert("reproduciendo".into(), json!(false));
    }
    if let Some(c) = copia {
        d.insert("copia".into(), c);
    }
    if let Some(m) = mando {
        d.insert("mando".into(), json!(m));
    }
    if let Some(m) = escucha_min {
        d.insert("escuchaHoyMin".into(), json!(m));
    }
    Value::Object(d)
}

/// `copia` del contrato: la última y la frecuencia.
fn copia(db: &BaseDeDatos, rutas: &Rutas) -> Option<Value> {
    let e = crate::copia_seguridad::estado(db, rutas).ok()?;
    let frecuencia = match e.cada_dias {
        0 => "nunca",
        1 => "diaria",
        30 => "mensual",
        _ => "semanal",
    };
    let ultima: Option<i64> = e.ultima.as_deref().and_then(|u| {
        db.conexion()
            .ok()?
            .query_row("SELECT CAST(strftime('%s', ?1) AS INTEGER)", [u], |f| {
                f.get(0)
            })
            .ok()
    });
    Some(json!({ "ultima": ultima, "frecuencia": frecuencia }))
}

/// Corta un texto a `max` bytes sin partir un carácter (límites de Spotlight).
fn recortar(t: &str, max: usize) -> String {
    let mut fin = t.len().min(max);
    while !t.is_char_boundary(fin) {
        fin -= 1;
    }
    t[..fin].to_owned()
}

/// Resultados de Spotlight: canciones de la biblioteca.
#[must_use]
pub fn buscar(db: &BaseDeDatos, c: &spotlight::Consulta) -> Vec<spotlight::Resultado> {
    let Ok(conn) = db.conexion() else {
        return Vec::new();
    };
    let ids = crate::db::busqueda::buscar(&conn, &c.texto, u32::from(c.limite)).unwrap_or_default();
    let n = ids.len().max(1);
    ids.into_iter()
        .enumerate()
        .filter_map(|(k, id)| {
            let (titulo, artista): (String, String) = conn
                .query_row(
                    "SELECT titulo, artista_nombre FROM pistas WHERE id = ?1",
                    [id],
                    |f| Ok((f.get(0)?, f.get(1)?)),
                )
                .ok()?;
            #[allow(clippy::cast_precision_loss)]
            let puntuacion = 1.0 - (k as f32 / n as f32) * 0.5;
            Some(spotlight::Resultado {
                app: APP.to_owned(),
                tipo: "pista".to_owned(),
                titulo: recortar(&titulo, 300),
                detalle: recortar(&artista, 600),
                accion: format!("{ESQUEMA}pista/{id}"),
                puntuacion,
            })
        })
        .filter(spotlight::valido)
        .collect()
}

/// El servicio del tablero: un hilo que publica, toma órdenes y responde consultas.
#[derive(Clone)]
pub struct Tablero {
    ultima: Arc<Mutex<Option<Instantanea>>>,
    pub mando: Arc<Mando>,
}

impl Default for Tablero {
    fn default() -> Self {
        Self {
            ultima: Arc::new(Mutex::new(None)),
            mando: Arc::new(Mando::default()),
        }
    }
}

impl Tablero {
    /// La llama el oyente del reproductor en cada cambio.
    pub fn actualizar(&self, i: &Instantanea) {
        *self.ultima.lock().unwrap_or_else(PoisonError::into_inner) = Some(i.clone());
    }

    fn instantanea(&self) -> Option<Instantanea> {
        self.ultima
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Arranca el hilo. `abrir` trae la ventana (y abre una ruta interna si llega).
    pub fn arrancar(
        &self,
        db: BaseDeDatos,
        rutas: Rutas,
        buzon: Buzon,
        abrir: impl Fn(Option<String>) + Send + 'static,
    ) {
        let Some(dir) = super::carpeta_tablero() else {
            return;
        };
        let yo = self.clone();
        let _ = std::thread::Builder::new()
            .name("suite-tablero".into())
            .spawn(move || yo.bucle(&dir, &db, &rutas, &buzon, &abrir));
    }

    fn bucle(
        &self,
        dir: &Path,
        db: &BaseDeDatos,
        rutas: &Rutas,
        buzon: &Buzon,
        abrir: &dyn Fn(Option<String>),
    ) {
        let mut publicado: Option<Value> = None;
        let mut ultima_publicacion = Instant::now() - Duration::from_secs(60);
        let mut ultimo_puente = Instant::now() - Duration::from_secs(120);
        let mut revision = 0_u64;
        let mut copia_cache = (Instant::now() - Duration::from_secs(600), None);
        let mut escucha_cache: (Instant, Option<u64>) =
            (Instant::now() - Duration::from_secs(600), None);
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let ahora = Instant::now();
            let i = self.instantanea();
            // Órdenes.
            if let Some(o) = tablero::tomar_orden(dir, APP) {
                let parado = i
                    .as_ref()
                    .is_none_or(|i| i.estado != "reproduciendo" && i.cola.is_empty());
                match validar(&o, parado, super::puentes::lista_lectura(rutas)) {
                    Some(Accion::Reproductor(orden)) => {
                        if self.mando.admitir(Origen::Hub, Gesto::de(&orden), ahora) {
                            buzon.enviar(orden);
                        }
                    }
                    Some(Accion::Lectura(id)) => {
                        if let Ok(ids) = crate::playlists::ids(db, id) {
                            if !ids.is_empty() {
                                buzon.enviar(Orden::ReproducirPistas { ids, desde: 0 });
                            }
                        }
                    }
                    Some(Accion::Abrir(ruta)) => abrir(ruta),
                    None => tracing::warn!("orden del tablero rechazada"),
                }
            }
            // Spotlight.
            if let Some(c) = spotlight::tomar_consulta(dir, APP) {
                let r = buscar(db, &c);
                let _ = spotlight::responder(dir, APP, &r);
            }
            // Funciones entre apps, cada minuto.
            if ahora.duration_since(ultimo_puente) >= Duration::from_secs(60) {
                ultimo_puente = ahora;
                if let Err(e) = super::puentes::aplicar(db, rutas) {
                    tracing::warn!(
                        codigo = e.code(),
                        "no se pudieron aplicar las funciones entre apps"
                    );
                }
            }
            // Publicación: como mucho una por segundo y solo si cambió algo.
            if ahora.duration_since(ultima_publicacion) < Duration::from_secs(1) {
                continue;
            }
            if ahora.duration_since(copia_cache.0) >= Duration::from_secs(300) {
                copia_cache = (ahora, copia(db, rutas));
            }
            if ahora.duration_since(escucha_cache.0) >= Duration::from_secs(60) {
                let m = super::puentes::escucha(db)
                    .ok()
                    .and_then(|v| v.get("minutosHoy").and_then(Value::as_u64));
                escucha_cache = (ahora, m);
            }
            let d = datos(
                db,
                i.as_ref(),
                copia_cache.1.clone(),
                self.mando.quien(ahora),
                escucha_cache.1,
            );
            // Sin cambios, se republica cada 5 minutos: NB Hub solo manda `media_control` al
            // buzón si la instantánea tiene menos de 15 minutos.
            if publicado.as_ref() == Some(&d) && ahora.duration_since(ultima_publicacion) < LATIDO {
                continue;
            }
            revision += 1;
            let inst = tablero::Instantanea {
                app: APP.to_owned(),
                revision,
                actualizado: super::ahora(),
                datos: d.clone(),
                acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
            };
            if tablero::publicar(dir, &inst).is_ok() {
                publicado = Some(d);
                ultima_publicacion = ahora;
            }
        }
    }
}

/// Dónde publica NB Sound (para Ajustes y las pruebas).
#[must_use]
pub fn archivo() -> Option<PathBuf> {
    super::carpeta_tablero().map(|d| d.join(format!("{APP}.json")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orden(accion: &str, argumento: Option<Value>) -> tablero::Orden {
        tablero::Orden {
            id: "o1".into(),
            accion: accion.into(),
            argumento,
            creada: 1,
        }
    }

    fn v(accion: &str, argumento: Option<Value>, parado: bool, lectura: Option<i64>) -> String {
        format!("{:?}", validar(&orden(accion, argumento), parado, lectura))
    }

    #[test]
    fn solo_se_aceptan_las_acciones_anunciadas_con_argumentos_validos() {
        assert_eq!(
            v("alternar", None, false, None),
            "Some(Reproductor(PausarReanudar))"
        );
        assert_eq!(v("alternar", None, true, Some(7)), "Some(Lectura(7))");
        assert_eq!(
            v("alternar", None, true, None),
            "Some(Reproductor(PausarReanudar))"
        );
        assert_eq!(
            v("buscar", Some(json!({"ms": 61_500})), false, None),
            "Some(Reproductor(Buscar(61.5)))"
        );
        assert_eq!(v("buscar", Some(json!({"ms": -1})), false, None), "None");
        assert_eq!(v("buscar", None, false, None), "None");
        assert_eq!(
            v("abrir", Some(json!({"ruta": "pista/12"})), false, None),
            "Some(Abrir(Some(\"pista/12\")))"
        );
        assert_eq!(
            v(
                "abrir",
                Some(json!({"ruta": "nb-sound://pista/12"})),
                false,
                None
            ),
            "Some(Abrir(Some(\"pista/12\")))"
        );
        assert_eq!(
            v(
                "abrir",
                Some(json!({"ruta": "nb-books://libro/3"})),
                false,
                None
            ),
            "None"
        );
        assert_eq!(
            v("abrir", Some(json!({"ruta": "nb-sound://"})), false, None),
            "None"
        );
        assert_eq!(v("abrir", None, false, None), "Some(Abrir(None))");
        assert_eq!(
            spotlight::prefijo_accion(APP).as_deref(),
            Some(ESQUEMA),
            "Spotlight y abrir usan el esquema oficial de NB Sound"
        );
        assert_eq!(
            v("abrir", Some(json!({"ruta": "../x"})), false, None),
            "None"
        );
        assert_eq!(v("borrar", None, false, None), "None");
        assert_eq!(recortar("ñandú", 3), "ña");
        assert_eq!(recortar(&"á".repeat(400), 300).len(), 300);
    }

    #[test]
    fn el_tablero_publica_el_esquema_y_hub_puede_ordenar() {
        let dir = std::env::temp_dir().join(format!("ns-tablero-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let d = datos(
            &db,
            None,
            Some(json!({"ultima": 1, "frecuencia": "semanal"})),
            Some("nb-hub"),
            Some(12),
        );
        assert_eq!(d["reproduciendo"], json!(false));
        assert_eq!(d["copia"]["frecuencia"], json!("semanal"));
        assert_eq!(d["mando"], json!("nb-hub"));
        let t = dir.join("tablero");
        tablero::publicar(
            &t,
            &tablero::Instantanea {
                app: APP.into(),
                revision: 1,
                actualizado: 1,
                datos: d,
                acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
            },
        )
        .unwrap();
        tablero::ordenar(&t, APP, &orden("siguiente", None)).unwrap();
        let o = tablero::tomar_orden(&t, APP).unwrap();
        assert!(matches!(
            validar(&o, false, None),
            Some(Accion::Reproductor(Orden::Siguiente))
        ));
        // Una acción no anunciada no llega a escribirse.
        assert!(tablero::ordenar(&t, APP, &orden("borrar", None)).is_err());
        // Spotlight: una biblioteca vacía responde sin resultados.
        assert!(buscar(&db, &spotlight::Consulta::nueva("lluvia", 5).unwrap()).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
