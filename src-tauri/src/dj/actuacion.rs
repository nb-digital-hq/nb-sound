//! La actuación de una sesión del DJ en un solo audio, para el teléfono.
//!
//! **Por qué un render.** NB Sound Mobile reproduce archivos con `just_audio`;
//! no tiene los dos platos, el ecualizador por bandas ni el ejecutor de las
//! mezclas. Reproducir allí la lista de canciones sonaría a otra cosa: canciones
//! enteras sin transiciones. Lo que se envía es la actuación tal como suena en
//! el equipo: el mismo motor fuera de línea (`crate::audio::offline`), las
//! mismas partituras, el mismo ejecutor, con la misma sincronía.
//!
//! **Sin archivos gigantes.** Se renderiza por bloques y se codifica a FLAC
//! según sale ([`EscritorFlac`]): una hora de sesión no pasa por la memoria
//! entera ni por un WAV intermedio. Junto al audio van sus capítulos: dónde
//! empieza a sonar cada canción y dónde pasa a mandar, para que el teléfono
//! salte de una a otra sin romper las mezclas.
//!
//! **Revisiones.** Cada cambio de contenido de la sesión sube su revisión; la
//! actuación guarda la que renderizó. El archivo de una revisión nueva se
//! escribe con otro nombre y la fila cambia en una transacción: quien esté
//! descargando o sonando la anterior sigue con un archivo entero, y el anterior
//! se borra después.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::ejecutor::{Ejecutor, Paso};
use super::interprete::{self, Partitura};
use super::mezcla::{self, Lado};
use super::transiciones::Transicion;
use crate::audio::flac::EscritorFlac;
use crate::audio::offline::{motor, renderizar};
use crate::audio::PistaEnCola;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;
use crate::reproductor::persistencia as rp;

/// Sube cuando cambia el render: las actuaciones de otra versión se rehacen.
pub const VERSION: i64 = 2;
const TASA: u32 = 44_100;
/// Bloques de render: unos 0,1 s.
const BLOQUE: usize = 4096;
/// La misma vuelta a la velocidad nominal que en el equipo (`reproductor::dj`).
const VUELTA_A_TEMPO: f64 = 0.0015;
/// Cada cuánto se anota por dónde va la canción mientras su velocidad no es la nominal, y
/// cuántas anotaciones caben por canción.
const ANOTAR_SEG: f64 = 2.0;
const MAX_ANOTACIONES: usize = 64;

/// Una canción dentro de la actuación, en segundos del audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capitulo {
    pub pista_id: i64,
    pub posicion: u32,
    /// Empieza a oírse.
    pub inicio_seg: f64,
    /// Pasa a ser la que manda (la mitad de la mezcla que la trae).
    pub manda_seg: f64,
    /// Por dónde va la canción (segundo de la canción) en cada segundo del audio, desde que
    /// manda: entre dos anotaciones avanza en línea recta y tras la última, a su velocidad
    /// nominal. Con esto el teléfono sitúa la letra. Cota: [`MAX_ANOTACIONES`].
    #[serde(default)]
    pub mapa: Vec<(f64, f64)>,
}

/// Anota por dónde va una canción de la actuación mientras hace falta.
#[derive(Default)]
struct Anotador {
    mapa: Vec<(f64, f64)>,
    nominal: bool,
}

impl Anotador {
    fn anotar(&mut self, audio: f64, cancion: f64, velocidad: f64) {
        if self.nominal || self.mapa.len() >= MAX_ANOTACIONES {
            return;
        }
        let nominal = (velocidad - 1.0).abs() <= 1e-6;
        let toca = self
            .mapa
            .last()
            .is_none_or(|(a, _)| nominal || audio - a >= ANOTAR_SEG);
        if toca {
            let ms = |x: f64| (x * 1000.0).round() / 1000.0;
            self.mapa.push((ms(audio), ms(cancion)));
            self.nominal = nominal;
        }
    }
}

/// Lo que queda de una actuación renderizada.
#[derive(Debug, Clone, PartialEq)]
pub struct Actuacion {
    pub archivo: String,
    pub sha256: String,
    pub bytes: u64,
    pub duracion_seg: f64,
    pub capitulos: Vec<Capitulo>,
}

/// La carpeta de las actuaciones: en datos, junto a lo que el usuario guardó.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> PathBuf {
    rutas.datos.join("actuaciones")
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló el render de una actuación");
        NsError::StorageFailure
    })
}

struct Pista {
    posicion: u32,
    pista_id: i64,
    duracion: f64,
    bpm: Option<f64>,
    ruta: PathBuf,
    ganancia_db: f32,
    transicion: Transicion,
    interpretacion: Option<Partitura>,
}

fn cargar(db: &BaseDeDatos, sesion: i64) -> NsResult<Vec<Pista>> {
    let conn = db.conexion()?;
    let musica = rp::carpeta_musica(&conn)?;
    let filas: Vec<(u32, i64, f64, Option<f64>, String, String)> = {
        let mut q = bd(conn.prepare(
            "SELECT s.posicion, s.pista_id, COALESCE(p.duracion_seg, 0), r.bpm, s.transicion,
                    s.interpretacion
             FROM dj_sesion_pistas s JOIN pistas p ON p.id = s.pista_id
             LEFT JOIN rasgos r ON r.pista_id = s.pista_id
             WHERE s.sesion_id = ?1 ORDER BY s.posicion",
        ))?;
        let v = bd(q.query_map([sesion], |f| {
            Ok((
                f.get(0)?,
                f.get(1)?,
                f.get(2)?,
                f.get(3)?,
                f.get(4)?,
                f.get(5)?,
            ))
        }))?;
        bd(v.collect::<rusqlite::Result<Vec<_>>>())?
    };
    let mut v = Vec::with_capacity(filas.len());
    for (posicion, pista_id, duracion, bpm, t, i) in filas {
        // La normalización del reproductor y sin instrumental: la actuación es
        // la del perfil de equipo más prudente, que no depende del karaoke.
        let Some(r) = rp::resolver(&conn, pista_id, musica.as_deref(), Path::new(""), true)? else {
            continue;
        };
        if !r.ruta.is_file() {
            continue;
        }
        v.push(Pista {
            posicion,
            pista_id,
            duracion,
            bpm,
            ruta: r.ruta,
            ganancia_db: r.ganancia_db,
            transicion: Transicion::desde_json(&serde_json::from_str(&t).unwrap_or_default()),
            interpretacion: serde_json::from_str::<Partitura>(&i)
                .ok()
                .filter(|p| p.version == interprete::VERSION),
        });
    }
    Ok(v)
}

/// El plan de la mezcla hacia `b`: el de su partitura o la reserva.
fn plan(a: &Pista, b: &Pista) -> mezcla::Plan {
    let perfil = super::equipo::Perfil::Bajo;
    b.interpretacion
        .as_ref()
        .map(|p| p.plan_para(mezcla::tecnicas(perfil), false))
        .filter(|p| p.salida_a_seg + p.solapamiento_seg <= a.duracion + 0.5)
        .unwrap_or_else(|| {
            mezcla::preparar(
                &b.transicion,
                perfil,
                "groove",
                Lado {
                    duracion_seg: a.duracion,
                    bpm: a.bpm,
                },
                Lado {
                    duracion_seg: b.duracion,
                    bpm: b.bpm,
                },
                false,
            )
        })
}

/// En qué segundo de su archivo va la canción `posicion` de la sesión cuando
/// lleva `en_cancion_seg` oyéndose en la actuación: entró en la mezcla por su
/// punto de entrada, no por el principio. Así el PC retoma por donde iba la
/// actuación del teléfono. Si la sesión no se puede leer, cuenta desde el
/// principio de la canción.
#[must_use]
pub fn segundo_en_pista(db: &BaseDeDatos, sesion: i64, posicion: u32, en_cancion_seg: f64) -> f64 {
    let en_cancion = en_cancion_seg.max(0.0);
    let pistas = cargar(db, sesion).unwrap_or_default();
    let Some(k) = pistas.iter().position(|p| p.posicion == posicion) else {
        return en_cancion;
    };
    let entrada = match k.checked_sub(1) {
        Some(a) => plan(&pistas[a], &pistas[k]).entrada_b_seg,
        None => 0.0,
    };
    (entrada + en_cancion).min((pistas[k].duracion - 1.0).max(0.0))
}

/// Renderiza la sesión en `destino` (FLAC) y devuelve sus capítulos y su
/// duración. `cancelar` lo para entre bloques.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la sesión no tiene pistas que se puedan
/// abrir; [`NsError::Cancelled`]; los de la escritura.
pub fn renderizar_en(
    db: &BaseDeDatos,
    sesion: i64,
    destino: &Path,
    cancelar: &AtomicBool,
) -> NsResult<(f64, Vec<Capitulo>)> {
    let pistas = cargar(db, sesion)?;
    if pistas.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let mut m = motor(TASA);
    let mut flac = EscritorFlac::crear(destino, TASA)?;
    let mut escritos = 0usize;
    let mut capitulos = Vec::with_capacity(pistas.len());
    // Un bloque de audio al FLAC; fuera de una mezcla, la velocidad vuelve a la
    // nominal al mismo ritmo que en el equipo.
    let volcar = |m: &mut crate::audio::Motor<crate::audio::offline::Offline>,
                  flac: &mut EscritorFlac,
                  escritos: &mut usize,
                  mezclando: bool|
     -> NsResult<()> {
        if cancelar.load(Ordering::Relaxed) {
            return Err(NsError::Cancelled);
        }
        if !mezclando {
            let v = m.factor_velocidad();
            if (v - 1.0).abs() > 1e-6 {
                let paso = VUELTA_A_TEMPO * BLOQUE as f64 / f64::from(TASA);
                m.velocidad(if v > 1.0 {
                    (v - paso).max(1.0)
                } else {
                    (v + paso).min(1.0)
                });
            }
        }
        let x = renderizar(m, BLOQUE);
        let (a, b): (Vec<f32>, Vec<f32>) =
            x.as_chunks::<2>().0.iter().map(|f| (f[0], f[1])).unzip();
        flac.escribir(&a, &b)?;
        *escritos += a.len();
        Ok(())
    };
    let seg = |n: usize| n as f64 / f64::from(TASA);
    let mut ficha = 1u64;
    let pista = |p: &Pista, ficha: u64| PistaEnCola {
        ficha,
        ruta: p.ruta.clone(),
        instrumental: None,
        ganancia_db: p.ganancia_db,
        filtro: None,
    };
    m.reproducir(pista(&pistas[0], ficha), 0.0);
    // Hasta que la primera suena de verdad: antes, la posición es la de nada.
    let mut espera = 0;
    while m.posicion().ficha != ficha {
        volcar(&mut m, &mut flac, &mut escritos, false)?;
        espera += 1;
        if espera > 400 {
            return Err(NsError::FileNotFound);
        }
    }
    capitulos.push(Capitulo {
        pista_id: pistas[0].pista_id,
        posicion: pistas[0].posicion,
        inicio_seg: 0.0,
        manda_seg: 0.0,
        mapa: Vec::new(),
    });
    let mut anotador = Anotador::default();
    anotador.anotar(seg(escritos), m.posicion().segundos, m.factor_velocidad());
    for k in 0..pistas.len() {
        let a = &pistas[k];
        let Some(b) = pistas.get(k + 1) else {
            // La última suena hasta el final: hasta que su posición deja de
            // avanzar o llega a su duración.
            let mut quieta = 0;
            let mut antes = -1.0;
            while quieta < 20 {
                volcar(&mut m, &mut flac, &mut escritos, false)?;
                let p = m.posicion();
                if p.ficha == ficha {
                    anotador.anotar(seg(escritos), p.segundos, m.factor_velocidad());
                }
                if p.ficha != ficha || p.segundos >= a.duracion - 0.02 {
                    break;
                }
                quieta = if (p.segundos - antes).abs() < 1e-9 {
                    quieta + 1
                } else {
                    0
                };
                antes = p.segundos;
            }
            capitulos[k].mapa = std::mem::take(&mut anotador).mapa;
            break;
        };
        let pl = plan(a, b);
        // Hasta el punto de salida de la que suena.
        while m.posicion().segundos < pl.salida_a_seg && m.posicion().ficha == ficha {
            volcar(&mut m, &mut flac, &mut escritos, false)?;
            let p = m.posicion();
            if p.ficha == ficha {
                anotador.anotar(seg(escritos), p.segundos, m.factor_velocidad());
            }
        }
        capitulos[k].mapa = std::mem::take(&mut anotador).mapa;
        ficha += 1;
        let inicio = seg(escritos);
        let mut e = Ejecutor::armar(&mut m, pl, pista(b, ficha), Instant::now());
        let mut manda = None;
        let mut vueltas = 0usize;
        loop {
            let paso = e.tic(&mut m, Instant::now());
            match paso {
                Paso::Terminada => break,
                Paso::Mezclando(p) if p >= 0.5 && manda.is_none() => manda = Some(seg(escritos)),
                _ => {}
            }
            volcar(&mut m, &mut flac, &mut escritos, true)?;
            let (entra, segundos) = m.posicion_entrante();
            if manda.is_some() && entra == ficha {
                // Aún en la mezcla: su velocidad puede cambiar, así que no se da por nominal.
                anotador.anotar(seg(escritos), segundos, f64::NAN);
            }
            vueltas += 1;
            // Un plan absurdo no puede dejar el render girando.
            if vueltas > 200_000 {
                return Err(NsError::Internal);
            }
        }
        capitulos.push(Capitulo {
            pista_id: b.pista_id,
            posicion: b.posicion,
            inicio_seg: inicio,
            manda_seg: manda.unwrap_or_else(|| seg(escritos)),
            mapa: Vec::new(),
        });
    }
    let duracion = seg(escritos);
    flac.terminar()?;
    Ok((duracion, capitulos))
}

/// La revisión de la sesión y la de su actuación, si la tiene.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pendiente(db: &BaseDeDatos, sesion: i64) -> NsResult<bool> {
    let conn = db.conexion()?;
    type Fila = (i64, Option<i64>, Option<String>, Option<i64>);
    let fila: Option<Fila> = bd(conn
        .query_row(
            "SELECT s.revision, a.revision, a.estado, a.version FROM dj_sesiones s
             LEFT JOIN dj_actuaciones a ON a.sesion_id = s.id WHERE s.id = ?1",
            [sesion],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .optional())?;
    Ok(fila.is_some_and(|(r, ar, estado, v)| {
        ar != Some(r) || estado.as_deref() != Some("lista") || v != Some(VERSION)
    }))
}

/// Renderiza la actuación de una sesión con playlist si su revisión cambió, la
/// publica y borra la anterior. `None` si ya estaba al día.
///
/// # Errors
///
/// Los del render y de la base.
pub fn actualizar(
    db: &BaseDeDatos,
    rutas: &Rutas,
    sesion: i64,
    cancelar: &AtomicBool,
) -> NsResult<Option<Actuacion>> {
    if !pendiente(db, sesion)? {
        return Ok(None);
    }
    let revision: i64 = bd(db.conexion()?.query_row(
        "SELECT revision FROM dj_sesiones WHERE id = ?1",
        [sesion],
        |f| f.get(0),
    ))?;
    let dir = carpeta(rutas);
    std::fs::create_dir_all(&dir).map_err(|_| NsError::StorageFailure)?;
    let nombre = format!("{sesion}-{revision}.flac");
    let destino = dir.join(&nombre);
    let parcial = dir.join(format!("{nombre}.parcial"));
    {
        let mut conn = db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        bd(tx.execute(
            "INSERT INTO dj_actuaciones (sesion_id, revision, estado) VALUES (?1, ?2, 'renderizando')
             ON CONFLICT (sesion_id) DO UPDATE SET estado = CASE WHEN estado = 'lista'
                 THEN 'lista' ELSE 'renderizando' END",
            params![sesion, revision],
        ))?;
        bd(tx.commit())?;
    }
    let r = renderizar_en(db, sesion, &parcial, cancelar);
    let (duracion, capitulos) = match r {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_file(&parcial);
            if e != NsError::Cancelled {
                let mut conn = db.conexion()?;
                let tx = db::transaccion_de_escritura(&mut conn)?;
                bd(tx.execute(
                    "UPDATE dj_actuaciones SET estado = CASE WHEN archivo IS NULL THEN 'fallida' ELSE 'lista' END
                     WHERE sesion_id = ?1",
                    [sesion],
                ))?;
                bd(tx.commit())?;
            }
            return Err(e);
        }
    };
    std::fs::rename(&parcial, &destino).map_err(|_| {
        let _ = std::fs::remove_file(&parcial);
        NsError::StorageFailure
    })?;
    // La huella con la que el teléfono comprueba la descarga (`x-nb-sound-hash`).
    let sha = crate::catalogo::duplicados::huella_de_archivo(&destino)?;
    let bytes = std::fs::metadata(&destino).map(|m| m.len()).unwrap_or(0);
    let anterior: Option<String> = {
        let mut conn = db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        let anterior: Option<String> = bd(tx
            .query_row(
                "SELECT archivo FROM dj_actuaciones WHERE sesion_id = ?1",
                [sesion],
                |f| f.get(0),
            )
            .optional())?
        .flatten();
        bd(tx.execute(
            "UPDATE dj_actuaciones SET revision = ?2, estado = 'lista', archivo = ?3, sha256 = ?4,
                 bytes = ?5, duracion_seg = ?6, capitulos = ?7, version = ?8,
                 actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE sesion_id = ?1",
            params![
                sesion,
                revision,
                nombre,
                sha,
                bytes as i64,
                duracion,
                serde_json::to_string(&capitulos).map_err(|_| NsError::Internal)?,
                VERSION
            ],
        ))?;
        bd(tx.commit())?;
        anterior
    };
    // El archivo anterior, ya fuera de la base: quien lo tenga abierto sigue
    // leyendo un archivo entero (en Windows el borrado puede fallar mientras lo
    // esté; se recoge en la limpieza del arranque).
    if let Some(a) = anterior.filter(|a| *a != nombre) {
        let _ = std::fs::remove_file(dir.join(a));
    }
    tracing::info!(sesion, revision, "actuación del DJ renderizada");
    Ok(Some(Actuacion {
        archivo: nombre,
        sha256: sha,
        bytes,
        duracion_seg: duracion,
        capitulos,
    }))
}

/// Las sesiones con playlist cuya actuación no está al día.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn pendientes(db: &BaseDeDatos) -> NsResult<Vec<i64>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT s.id FROM dj_sesiones s JOIN playlists p ON p.dj_sesion_id = s.id
         LEFT JOIN dj_actuaciones a ON a.sesion_id = s.id
         WHERE a.sesion_id IS NULL OR a.revision <> s.revision OR a.estado <> 'lista' OR a.version <> ?1
         ORDER BY s.id",
    ))?;
    let v = bd(s.query_map([VERSION], |f| f.get(0)))?;
    bd(v.collect())
}

/// Borra de la carpeta lo que ninguna actuación nombra: renders a medias y
/// archivos de revisiones viejas que no se pudieron borrar.
pub fn limpiar(db: &BaseDeDatos, rutas: &Rutas) {
    let Ok(conn) = db.conexion() else { return };
    let Ok(mut s) = conn.prepare("SELECT archivo FROM dj_actuaciones WHERE archivo IS NOT NULL")
    else {
        return;
    };
    let Ok(conocidos) = s
        .query_map([], |f| f.get::<_, String>(0))
        .and_then(Iterator::collect::<rusqlite::Result<std::collections::HashSet<String>>>)
    else {
        return;
    };
    if let Ok(rd) = std::fs::read_dir(carpeta(rutas)) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if !conocidos.contains(&n) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// Sesión, revisión, archivo, huella, bytes, duración y capítulos.
pub type DePlaylist = (i64, i64, String, String, u64, f64, Vec<Capitulo>);

/// El archivo y lo que el teléfono necesita de la actuación de una playlist.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn de_playlist(db: &BaseDeDatos, playlist: i64) -> NsResult<Option<DePlaylist>> {
    let conn = db.conexion()?;
    let fila: Option<(i64, i64, String, String, i64, f64, String)> = bd(conn
        .query_row(
            "SELECT a.sesion_id, a.revision, a.archivo, a.sha256, a.bytes, a.duracion_seg, a.capitulos
             FROM playlists p JOIN dj_actuaciones a ON a.sesion_id = p.dj_sesion_id
             WHERE p.id = ?1 AND a.estado = 'lista'",
            [playlist],
            |f| {
                Ok((
                    f.get(0)?,
                    f.get(1)?,
                    f.get(2)?,
                    f.get(3)?,
                    f.get(4)?,
                    f.get(5)?,
                    f.get(6)?,
                ))
            },
        )
        .optional())?;
    Ok(fila.map(|(s, r, a, h, b, d, c)| {
        (
            s,
            r,
            a,
            h,
            u64::try_from(b).unwrap_or(0),
            d,
            serde_json::from_str(&c).unwrap_or_default(),
        )
    }))
}

/// El hilo que mantiene al día las actuaciones de las playlists del DJ: en
/// prioridad baja, una a la vez, cuando algo cambia o cada pocos minutos.
#[derive(Clone)]
pub struct Servicio {
    aviso: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
}

impl Servicio {
    /// Arranca el hilo. Antes repara las sesiones con huecos apuntados que
    /// quedaron de la última vez y limpia los restos.
    #[must_use]
    pub fn arrancar(db: BaseDeDatos, rutas: Rutas) -> Self {
        let aviso = std::sync::Arc::new((std::sync::Mutex::new(true), std::sync::Condvar::new()));
        let a = std::sync::Arc::clone(&aviso);
        let lanzado = std::thread::Builder::new()
            .name("dj-actuaciones".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                if let Err(e) = super::replanificacion::atender(&db) {
                    tracing::warn!(
                        codigo = e.code(),
                        "no se pudieron reparar las sesiones del DJ"
                    );
                }
                limpiar(&db, &rutas);
                let no = AtomicBool::new(false);
                loop {
                    {
                        let (m, c) = &*a;
                        let g = m.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        let (mut g, _) = c
                            .wait_timeout_while(g, std::time::Duration::from_secs(300), |d| !*d)
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        *g = false;
                    }
                    let Ok(sesiones) = pendientes(&db) else {
                        continue;
                    };
                    for s in sesiones {
                        match actualizar(&db, &rutas, s, &no) {
                            Ok(_) | Err(NsError::InvalidInput) => {}
                            Err(e) => tracing::warn!(
                                codigo = e.code(),
                                "no se pudo renderizar una actuación"
                            ),
                        }
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar el render de actuaciones");
        }
        Self { aviso }
    }

    /// Hay algo que renderizar: que el hilo mire ya.
    pub fn despertar(&self) {
        let (m, c) = &*self.aviso;
        *m.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = true;
        c.notify_one();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::audio::decodificador::Decodificador;
    use crate::audio::pruebas::wav;

    #[test]
    fn una_sesion_se_renderiza_entera_con_sus_mezclas_y_capitulos_y_se_rehace_al_cambiar() {
        let dir = std::env::temp_dir().join(format!("ns-actuacion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let musica = dir.join("musica");
        std::fs::create_dir_all(&musica).unwrap();
        let conn = db.conexion().unwrap();
        for (k, f) in [220.0f32, 330.0, 440.0].iter().enumerate() {
            let r = musica.join(format!("{k}.wav"));
            let f = *f;
            let _ = wav(&r, 44_100, 44_100 * 70, move |i, _| {
                (std::f32::consts::TAU * f * i as f32 / 44_100.0).sin() * 0.2
            });
            conn.execute(
                "INSERT INTO pistas (id, titulo, ruta, duracion_seg) VALUES (?1, ?2, ?3, 70)",
                params![k as i64 + 1, format!("t{k}"), r.to_string_lossy()],
            )
            .unwrap();
        }
        conn.execute_batch(
            "INSERT INTO dj_sesiones (id, peticion, motor_version, estado) VALUES (1, 'x', 'v', 'lista');
             INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (1, 0, 1), (1, 1, 2), (1, 2, 3);
             INSERT INTO playlists (id, nombre, dj_sesion_id) VALUES (9, 'Sesión', 1);",
        )
        .unwrap();
        drop(conn);
        let no = AtomicBool::new(false);
        assert_eq!(pendientes(&db).unwrap(), vec![1]);
        let a = actualizar(&db, &rutas, 1, &no).unwrap().unwrap();
        // Tres canciones de 70 s con dos mezclas: menos que la suma, más que dos.
        assert!(
            a.duracion_seg > 140.0 && a.duracion_seg < 210.0,
            "{} {:?}",
            a.duracion_seg,
            a.capitulos
        );
        assert_eq!(a.capitulos.len(), 3);
        assert!(a
            .capitulos
            .windows(2)
            .all(|w| w[0].manda_seg < w[1].manda_seg));
        // Cada canción sabe por dónde va: empieza a anotarse cuando manda y, sin cambios de
        // velocidad, avanza un segundo por segundo.
        for (k, c) in a.capitulos.iter().enumerate() {
            let (audio, cancion) = *c.mapa.first().unwrap();
            assert!((audio - c.manda_seg).abs() < 1.0, "{k} {c:?}");
            assert!((0.0..70.0).contains(&cancion), "{k} {c:?}");
            assert!(c.mapa.len() <= MAX_ANOTACIONES);
            assert!(c
                .mapa
                .windows(2)
                .all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1));
            let (fin_audio, fin_cancion) = *c.mapa.last().unwrap();
            let ritmo = (fin_cancion - cancion) / (fin_audio - audio).max(1e-9);
            assert!(c.mapa.len() == 1 || (ritmo - 1.0).abs() < 0.15, "{k} {c:?}");
        }
        let ruta = carpeta(&rutas).join(&a.archivo);
        let mut d = Decodificador::abrir(&ruta, 0.0).unwrap();
        let mut frames = Vec::new();
        while d.leer(&mut frames, 65_536).unwrap() > 0 {}
        assert!((frames.len() as f64 / 44_100.0 - a.duracion_seg).abs() < 0.1);
        assert!(pendientes(&db).unwrap().is_empty());
        assert_eq!(actualizar(&db, &rutas, 1, &no).unwrap(), None);
        // Cambia la sesión: otra revisión, otro archivo, y el anterior se va.
        db.conexion()
            .unwrap()
            .execute(
                "UPDATE dj_sesiones SET revision = revision + 1 WHERE id = 1",
                [],
            )
            .unwrap();
        let b = actualizar(&db, &rutas, 1, &no).unwrap().unwrap();
        assert_ne!(a.archivo, b.archivo);
        assert!(!ruta.exists());
        let m = de_playlist(&db, 9).unwrap().unwrap();
        assert_eq!(m.2, b.archivo);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
