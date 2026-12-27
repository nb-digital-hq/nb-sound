//! El locutor en marcha (ADR-022): mientras suena una emisora propia, prepara
//! las intervenciones de las próximas emisiones y se las da al reproductor con
//! el segundo en que deben entrar.
//!
//! Todo es local: la decisión de hablar es determinista (la misma en el
//! escritorio y en el teléfono), el guion sale de la biblioteca y la voz se
//! sintetiza en el equipo. Los clips se guardan en la caché para no sintetizar
//! dos veces lo mismo.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kira::Frame;
use rusqlite::OptionalExtension;

use super::guiones::{self, Cancion, Contexto, Efemeride, Linea};
use super::voces::{self, Sintetizador, Voz};
use crate::agregados;
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;
use crate::radio::emisoras::{self, Emisora};
use crate::radio::reloj::{mezclar, semilla_de, Emision, Reloj};
use crate::reproductor::{Buzon, ClipLocutor, Orden};

/// Voces cargadas a la vez. Cota: tres, las de una conversación.
const MAX_VOCES_CARGADAS: usize = 3;
/// Clips guardados en la caché. Cota: los más viejos se borran.
const MAX_CLIPS_EN_CACHE: usize = 400;
/// Pausa entre las frases de dos locutores.
const PAUSA_ENTRE_LOCUTORES_SEG: f64 = 0.25;
/// Margen antes de que entre la voz de la canción.
const MARGEN_ANTES_DE_LA_VOZ_SEG: f64 = 0.6;
/// Cuánto se baja la música si el locutor habla sobre una intro instrumental.
const ATENUACION_SOBRE_INTRO_DB: f32 = 11.0;
/// Cuánto más se baja si habla sobre la parte cantada.
const EXTRA_SOBRE_LA_VOZ_DB: f32 = 4.0;
/// La atenuación de los avisos sueltos (dedicatorias, la entrada del DJ, probar
/// una voz): la música sigue debajo, pero la voz manda.
pub const ATENUACION_AVISO_DB: f32 = 16.0;
/// Las voces que el usuario quitó a mano: la descarga automática no las vuelve
/// a traer.
pub const CLAVE_VOCES_QUITADAS: &str = "locutor.voces_quitadas";
/// Cuánto se baja si no cabe en la intro y no se quiere hablar encima.
const ATENUACION_SIN_HABLAR_ENCIMA_DB: f32 = 30.0;
/// Cada cuántas intervenciones va una cuña de la suite.
const CUNA_CADA: u64 = 7;

/// El locutor. Vive en el estado de la aplicación.
#[derive(Clone)]
pub struct Locutor {
    rutas: Rutas,
    db: BaseDeDatos,
    generacion: Arc<AtomicU64>,
    /// Cota: [`MAX_VOCES_CARGADAS`].
    cargadas: Arc<Mutex<VecDeque<Arc<Sintetizador>>>>,
}

impl Locutor {
    #[must_use]
    pub fn nuevo(rutas: Rutas, db: BaseDeDatos) -> Self {
        Self {
            rutas,
            db,
            generacion: Arc::new(AtomicU64::new(0)),
            cargadas: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    /// Deja de preparar intervenciones (se cambió de emisora o se salió).
    pub fn parar(&self) {
        self.generacion.fetch_add(1, Ordering::SeqCst);
    }

    /// Las voces instaladas.
    #[must_use]
    pub fn instaladas(&self) -> Vec<Voz> {
        voces::VOCES
            .iter()
            .copied()
            .filter(|v| agregados::instalado(&self.rutas, v.id).is_some())
            .collect()
    }

    /// Las voces que usa una emisora: las suyas si están instaladas; si no, las
    /// instaladas del idioma de la aplicación con la principal delante.
    #[must_use]
    pub fn voces_de(&self, e: &Emisora, idioma: &str) -> Vec<Voz> {
        let mut v = self.voces_de_sin_orden(e, idioma);
        if e.voces.is_empty() {
            if let Some(p) = voz_principal(self, &self.db) {
                if let Some(i) = v.iter().position(|x| *x == p) {
                    v[..=i].rotate_right(1);
                }
            }
        }
        v
    }

    fn voces_de_sin_orden(&self, e: &Emisora, idioma: &str) -> Vec<Voz> {
        let instaladas = self.instaladas();
        let propias: Vec<Voz> = e
            .voces
            .iter()
            .filter_map(|c| instaladas.iter().copied().find(|v| v.id.carpeta() == c))
            .collect();
        if !propias.is_empty() {
            return propias;
        }
        let del_idioma: Vec<Voz> = instaladas
            .iter()
            .copied()
            .filter(|v| v.dialecto.idioma() == idioma)
            .collect();
        if del_idioma.is_empty() {
            instaladas
        } else {
            del_idioma
        }
    }

    fn sintetizador(&self, voz: Voz) -> NsResult<Arc<Sintetizador>> {
        let mut c = self
            .cargadas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(s) = c.iter().find(|s| s.voz == voz) {
            return Ok(Arc::clone(s));
        }
        let s = Arc::new(Sintetizador::cargar(
            voz,
            &agregados::carpeta(&self.rutas, voz.id),
        )?);
        if c.len() >= MAX_VOCES_CARGADAS {
            c.pop_front();
        }
        c.push_back(Arc::clone(&s));
        Ok(s)
    }

    /// Sintetiza un guion entero, con la voz de cada locutor, y lo deja listo
    /// para el motor. Usa la caché.
    ///
    /// # Errors
    ///
    /// [`NsError::AddonRequired`] si no hay voz y [`NsError::Internal`] si la
    /// síntesis falla.
    pub fn sintetizar(
        &self,
        guion: &[Linea],
        voces_: &[Voz],
        ritmo: f32,
    ) -> NsResult<(Arc<[Frame]>, u32)> {
        if voces_.is_empty() {
            return Err(NsError::AddonRequired);
        }
        let mut muestras: Vec<f32> = Vec::new();
        let mut tasa = 0u32;
        for (i, l) in guion.iter().enumerate() {
            let voz = voces_[usize::from(l.locutor) % voces_.len()];
            let (audio, t) = self.frase(voz, &l.texto, ritmo)?;
            if tasa == 0 {
                tasa = t;
            }
            let audio = if t == tasa {
                audio
            } else {
                remuestrear(&audio, t, tasa)
            };
            if i > 0 {
                let pausa = (f64::from(tasa) * PAUSA_ENTRE_LOCUTORES_SEG) as usize;
                muestras.extend(std::iter::repeat_n(0.0, pausa));
            }
            muestras.extend_from_slice(&audio);
        }
        let frames: Arc<[Frame]> = muestras.iter().map(|&m| Frame::from_mono(m)).collect();
        Ok((frames, tasa.max(1)))
    }

    fn frase(&self, voz: Voz, texto: &str, ritmo: f32) -> NsResult<(Vec<f32>, u32)> {
        let carpeta = self.rutas.cache.join("locutor");
        let clave = format!(
            "{:016x}",
            // «v2»: desde que la voz se normaliza por nivel eficaz; los clips
            // de antes sonaban bajos y no se reutilizan.
            semilla_de(&format!("v3|{}|{ritmo:.2}|{texto}", voz.id.carpeta()))
                ^ voz.hablante.map_or(0, |h| h as u64)
        );
        let ruta = carpeta.join(format!("{clave}.pcm"));
        if let Some(c) = leer_clip(&ruta) {
            return Ok(c);
        }
        let s = self.sintetizador(voz)?;
        let audio = s.decir(texto, ritmo)?;
        let _ = std::fs::create_dir_all(&carpeta);
        let _ = guardar_clip(&ruta, &audio, s.tasa);
        podar_cache(&carpeta);
        Ok((audio, s.tasa))
    }

    /// Empieza a preparar las intervenciones de una emisora que suena.
    pub fn seguir(
        &self,
        emisora: Emisora,
        reloj: Reloj,
        idioma: String,
        desfase_min: i32,
        buzon: Buzon,
    ) {
        let generacion = self.generacion.fetch_add(1, Ordering::SeqCst) + 1;
        if emisora.locutores == 0 || emisora.frecuencia_locutor.cada() == 0 {
            return;
        }
        let voces_ = self.voces_de(&emisora, &idioma);
        if voces_.is_empty() {
            return;
        }
        let yo = self.clone();
        let _ = std::thread::Builder::new()
            .name("locutor".into())
            .spawn(move || {
                // Cota: las emisiones ya atendidas de esta escucha; se vacía al
                // pasar de cien.
                let mut hechas: HashSet<i64> = HashSet::new();
                while yo.generacion.load(Ordering::SeqCst) == generacion {
                    let ahora = ahora_ms();
                    for e in reloj.siguientes(ahora, 2) {
                        if yo.generacion.load(Ordering::SeqCst) != generacion {
                            return;
                        }
                        if !hechas.insert(e.inicio_ms) {
                            continue;
                        }
                        if hechas.len() > 100 {
                            hechas.clear();
                            hechas.insert(e.inicio_ms);
                        }
                        let previa = reloj.en(e.inicio_ms - 1).0;
                        match yo.preparar(&emisora, &voces_, &idioma, desfase_min, previa, e) {
                            Ok(Some(clip)) => buzon.enviar(Orden::ClipRadio(clip)),
                            Ok(None) => {}
                            Err(err) => {
                                tracing::warn!(codigo = err.code(), "el locutor no pudo preparar");
                            }
                        }
                    }
                    std::thread::sleep(Duration::from_secs(8));
                }
            });
    }

    /// La intervención de una emisión, si toca hablar en ella.
    ///
    /// # Errors
    ///
    /// Los de la base y la síntesis.
    #[allow(clippy::too_many_arguments)]
    pub fn preparar(
        &self,
        emisora: &Emisora,
        voces_: &[Voz],
        idioma: &str,
        desfase_min: i32,
        anterior: Emision,
        emision: Emision,
    ) -> NsResult<Option<ClipLocutor>> {
        let semilla = semilla_de(&emisora.clave);
        let cada = u64::from(emisora.frecuencia_locutor.cada().max(1));
        let tirada = mezclar(semilla, emision.inicio_ms as u64);
        if !tirada.is_multiple_of(cada) {
            return Ok(None);
        }
        let guion = if (tirada / cada).is_multiple_of(CUNA_CADA) {
            guiones::cuna(idioma, tirada)
        } else {
            let conn = self.db.conexion()?;
            let siguiente = cancion(&conn, emision.pista_id)?;
            let previa = cancion(&conn, anterior.pista_id)?;
            let efemeride = if (tirada >> 8).is_multiple_of(3) {
                efemeride(&conn, emision.pista_id, emision.inicio_ms)?
            } else {
                None
            };
            let local = emision.inicio_ms + i64::from(desfase_min) * 60_000;
            let minutos_dia = local.rem_euclid(86_400_000) / 60_000;
            guiones::transicion(&Contexto {
                idioma: idioma.to_owned(),
                personalidad: emisora.personalidad,
                emisora: emisora.nombre.clone(),
                dial: emisora.dial,
                anterior: previa,
                siguiente,
                hora: Some(((minutos_dia / 60) as u32, (minutos_dia % 60) as u32)),
                locutores: emisora.locutores.min(voces_.len() as u8).max(1),
                semilla: tirada,
                efemeride,
            })
        };
        if guion.is_empty() {
            return Ok(None);
        }
        let ritmo = match emisora.personalidad {
            emisoras::Personalidad::Energica => 0.9,
            emisoras::Personalidad::Nocturna => 1.12,
            _ => 1.0,
        };
        let (frames, tasa) = self.sintetizar(&guion, voces_, ritmo)?;
        let dura = frames.len() as f64 / f64::from(tasa);
        let primera_voz = primera_voz_seg(&self.db, emision.pista_id);
        let (en_seg, atenuacion_db) = colocar(dura, primera_voz, emisora.hablar_encima);
        Ok(Some(ClipLocutor {
            frames,
            tasa,
            inicio_ms: emision.inicio_ms,
            en_seg,
            atenuacion_db,
            subtitulos: guion,
        }))
    }
}

/// Dónde entra el clip y cuánto baja la música: si cabe en la intro, termina
/// justo antes de la voz (como un locutor de verdad); si no, entra al principio
/// y la música se queda debajo.
#[must_use]
pub fn colocar(dura_seg: f64, primera_voz_seg: Option<f64>, hablar_encima: bool) -> (f64, f32) {
    match primera_voz_seg {
        Some(v) if v - MARGEN_ANTES_DE_LA_VOZ_SEG >= dura_seg => (
            (v - MARGEN_ANTES_DE_LA_VOZ_SEG - dura_seg).max(0.0),
            ATENUACION_SOBRE_INTRO_DB,
        ),
        _ if hablar_encima => (0.0, ATENUACION_SOBRE_INTRO_DB + EXTRA_SOBRE_LA_VOZ_DB),
        _ => (0.0, ATENUACION_SIN_HABLAR_ENCIMA_DB),
    }
}

fn cancion(conn: &rusqlite::Connection, pista: i64) -> NsResult<Option<Cancion>> {
    conn.query_row(
        "SELECT titulo, artista_nombre, anio, nullif(album_titulo, '') FROM pistas WHERE id = ?1",
        [pista],
        |f| {
            Ok(Cancion {
                titulo: f.get(0)?,
                artista: f.get(1)?,
                anio: f
                    .get::<_, Option<i64>>(2)?
                    .and_then(|a| u32::try_from(a).ok()),
                album: f.get(3)?,
            })
        },
    )
    .optional()
    .map_err(|_| NsError::StorageFailure)
}

/// Un dato del archivo para la canción, si lo hay.
fn efemeride(
    conn: &rusqlite::Connection,
    pista: i64,
    ahora_ms: i64,
) -> NsResult<Option<Efemeride>> {
    let anio_actual = 1970 + (ahora_ms / 31_556_952_000) as u32;
    let (anio, album): (Option<i64>, String) = conn
        .query_row(
            "SELECT anio, album_titulo FROM pistas WHERE id = ?1",
            [pista],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .unwrap_or((None, String::new()));
    if let Some(a) = anio.and_then(|a| u32::try_from(a).ok()) {
        let anios = anio_actual.saturating_sub(a);
        if anios >= 10 && anios % 5 == 0 && !album.is_empty() {
            return Ok(Some(Efemeride::Aniversario { anios, album }));
        }
    }
    let ultima: Option<String> = conn
        .query_row(
            "SELECT max(reproducida_en) FROM historial WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .map_err(|_| NsError::StorageFailure)?;
    let Some(ultima) = ultima else {
        return Ok(Some(Efemeride::Estreno));
    };
    let dias: Option<f64> = conn
        .query_row(
            "SELECT julianday(?2 / 1000.0, 'unixepoch') - julianday(?1)",
            rusqlite::params![ultima, ahora_ms],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .flatten();
    Ok(dias
        .filter(|d| *d >= 60.0)
        .map(|d| Efemeride::Olvidada { dias: d as u32 }))
}

/// El segundo en que empieza a cantarse, si la letra está preparada.
fn primera_voz_seg(db: &BaseDeDatos, pista: i64) -> Option<f64> {
    let conn = db.conexion().ok()?;
    let letra = crate::inteligencia_lirica::almacen::leer(&conn, pista).ok()??;
    letra
        .lineas
        .iter()
        .find_map(|l| l.inicio_ms)
        .map(|ms| f64::from(ms) / 1000.0)
}

fn ahora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

pub(super) fn remuestrear(x: &[f32], de: u32, a: u32) -> Vec<f32> {
    if x.is_empty() || de == 0 || a == 0 {
        return Vec::new();
    }
    let n = (x.len() as u64 * u64::from(a) / u64::from(de)) as usize;
    let paso = f64::from(de) / f64::from(a);
    (0..n)
        .map(|i| {
            let t = i as f64 * paso;
            let k = t as usize;
            let f = (t - k as f64) as f32;
            let a0 = x[k.min(x.len() - 1)];
            let a1 = x[(k + 1).min(x.len() - 1)];
            a0 + (a1 - a0) * f
        })
        .collect()
}

/// Un clip en caché: la tasa (u32) y las muestras (f32), en little endian.
fn guardar_clip(ruta: &Path, audio: &[f32], tasa: u32) -> std::io::Result<()> {
    let tmp = ruta.with_extension("parcial");
    let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
    f.write_all(&tasa.to_le_bytes())?;
    for m in audio {
        f.write_all(&m.to_le_bytes())?;
    }
    f.flush()?;
    drop(f);
    std::fs::rename(tmp, ruta)
}

fn leer_clip(ruta: &Path) -> Option<(Vec<f32>, u32)> {
    let mut f = std::fs::File::open(ruta).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    if b.len() < 8 || (b.len() - 4) % 4 != 0 {
        return None;
    }
    let tasa = u32::from_le_bytes(b[..4].try_into().ok()?);
    let audio = b[4..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect();
    Some((audio, tasa))
}

fn podar_cache(carpeta: &Path) {
    let Ok(lectura) = std::fs::read_dir(carpeta) else {
        return;
    };
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = lectura
        .filter_map(Result::ok)
        .filter_map(|e| {
            let m = e.metadata().ok()?.modified().ok()?;
            Some((m, e.path()))
        })
        .collect();
    if v.len() <= MAX_CLIPS_EN_CACHE {
        return;
    }
    v.sort();
    let sobran = v.len() - MAX_CLIPS_EN_CACHE;
    for (_, p) in v.into_iter().take(sobran) {
        let _ = std::fs::remove_file(p);
    }
}

/// Preferencia con la carpeta de la voz principal (dedicatorias, avisos).
pub const CLAVE_VOZ_PRINCIPAL: &str = "locutor.voz_principal";

/// La voz principal del locutor: la elegida en Ajustes si está instalada; si
/// no, la primera instalada del idioma de la aplicación, y si no, cualquiera.
#[must_use]
pub fn voz_principal(locutor: &Locutor, db: &BaseDeDatos) -> Option<Voz> {
    let instaladas = locutor.instaladas();
    let elegida = db.conexion().ok().and_then(|conn| {
        crate::preferencias::leer(&conn, CLAVE_VOZ_PRINCIPAL)
            .ok()
            .flatten()
            .and_then(|v| v.as_str().map(str::to_owned))
    });
    if let Some(v) = elegida.and_then(|c| instaladas.iter().copied().find(|v| v.id.carpeta() == c))
    {
        return Some(v);
    }
    let idioma = crate::idioma::actual().codigo();
    instaladas
        .iter()
        .copied()
        .find(|v| v.dialecto.idioma() == idioma)
        .or_else(|| instaladas.first().copied())
}

/// Lee una dedicatoria de la fiesta con la voz principal. Sin voz instalada,
/// no hace nada (la dedicatoria se ve en la página de los invitados igualmente).
pub fn leer_dedicatoria(
    locutor: &Locutor,
    db: &BaseDeDatos,
    buzon: &Buzon,
    d: &crate::fiesta::Dedicatoria,
) {
    let Some(voz) = voz_principal(locutor, db) else {
        return;
    };
    let Ok(conn) = db.conexion() else { return };
    let Ok(Some(c)) = cancion(&conn, d.pista_id) else {
        return;
    };
    drop(conn);
    let guion = guiones::dedicatoria(voz.dialecto.idioma(), &d.de, &d.mensaje, &c);
    match locutor.sintetizar(&guion, &[voz], 1.0) {
        Ok((frames, tasa)) => buzon.enviar(Orden::Hablar(ClipLocutor {
            frames,
            tasa,
            inicio_ms: 0,
            en_seg: 0.0,
            atenuacion_db: ATENUACION_AVISO_DB,
            subtitulos: guion,
        })),
        Err(e) => tracing::warn!(codigo = e.code(), "no se pudo leer la dedicatoria"),
    }
}

/// Las voces que el usuario quitó a mano.
#[must_use]
pub fn voces_quitadas(db: &BaseDeDatos) -> Vec<String> {
    db.conexion()
        .ok()
        .and_then(|c| {
            crate::preferencias::leer(&c, CLAVE_VOCES_QUITADAS)
                .ok()
                .flatten()
        })
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn escribir_preferencia(db: &BaseDeDatos, clave: &str, valor: &serde_json::Value) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        rusqlite::params![clave, valor.to_string()],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// Marca o desmarca una voz como quitada a mano.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn marcar_quitada(db: &BaseDeDatos, carpeta: &str, quitada: bool) -> NsResult<()> {
    let mut v = voces_quitadas(db);
    v.retain(|c| c != carpeta);
    if quitada {
        v.push(carpeta.to_owned());
    }
    escribir_preferencia(db, CLAVE_VOCES_QUITADAS, &serde_json::Value::from(v))
}

/// Elige la voz principal ([`voz_principal`]).
///
/// # Errors
///
/// [`NsError::InvalidInput`] si no es una voz del catálogo.
pub fn fijar_voz_principal(db: &BaseDeDatos, voz: crate::agregados::IdAgregado) -> NsResult<()> {
    let v = voces::voz(voz).ok_or(NsError::InvalidInput)?;
    escribir_preferencia(
        db,
        CLAVE_VOZ_PRINCIPAL,
        &serde_json::Value::from(v.id.carpeta()),
    )
}

/// Las voces del idioma que la descarga automática debe traer: las del idioma
/// de la aplicación sin instalar que el usuario no quitó a mano.
#[must_use]
pub fn voces_por_descargar(rutas: &Rutas, db: &BaseDeDatos, idioma: &str) -> Vec<Voz> {
    let quitadas = voces_quitadas(db);
    voces::de_idioma(idioma)
        .filter(|v| agregados::instalado(rutas, v.id).is_none())
        .filter(|v| !quitadas.iter().any(|q| q == v.id.carpeta()))
        .collect()
}

/// Lo que sabe el locutor de las voces, para la interfaz.
#[must_use]
pub fn catalogo(locutor: &Locutor) -> Vec<voces::VozDisponible> {
    let principal = voz_principal(locutor, &locutor.db).map(|v| v.id);
    voces::VOCES
        .iter()
        .map(|v| voces::VozDisponible {
            id: v.id,
            idioma: v.dialecto.idioma().to_owned(),
            region: voces::region(v.dialecto).to_owned(),
            nombre: v.nombre.to_owned(),
            genero: v.genero,
            instalada: agregados::instalado(&locutor.rutas, v.id).is_some(),
            principal: principal == Some(v.id),
        })
        .collect()
}

/// Las voces por idioma (para elegir una por locutor).
#[must_use]
pub fn por_idioma(locutor: &Locutor) -> HashMap<String, Vec<voces::VozDisponible>> {
    let mut m: HashMap<String, Vec<voces::VozDisponible>> = HashMap::new();
    for v in catalogo(locutor) {
        m.entry(v.idioma.clone()).or_default().push(v);
    }
    m
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_clip_termina_antes_de_que_entre_la_voz() {
        let (en, at) = colocar(5.0, Some(12.0), false);
        assert!((en + 5.0 - (12.0 - MARGEN_ANTES_DE_LA_VOZ_SEG)).abs() < 1e-9);
        assert!((at - ATENUACION_SOBRE_INTRO_DB).abs() < 1e-6);
    }

    #[test]
    fn sin_intro_y_sin_hablar_encima_la_musica_se_queda_debajo() {
        let (en, at) = colocar(5.0, Some(3.0), false);
        assert_eq!(en, 0.0);
        assert!((at - ATENUACION_SIN_HABLAR_ENCIMA_DB).abs() < 1e-6);
        let (_, at) = colocar(5.0, None, true);
        assert!(at < ATENUACION_SIN_HABLAR_ENCIMA_DB);
    }

    #[test]
    fn la_cache_guarda_y_lee_el_mismo_clip() {
        let dir = std::env::temp_dir().join(format!("ns-locutor-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("x.pcm");
        guardar_clip(&ruta, &[0.5, -0.25], 22_050).unwrap();
        assert_eq!(leer_clip(&ruta), Some((vec![0.5, -0.25], 22_050)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn remuestrear_conserva_la_duracion() {
        let x = vec![0.0f32; 22_050];
        assert_eq!(remuestrear(&x, 22_050, 44_100).len(), 44_100);
    }
}
