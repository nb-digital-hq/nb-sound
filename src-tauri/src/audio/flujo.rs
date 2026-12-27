//! Emisoras en vivo por streaming (ADR-021).
//!
//! Una emisora en vivo no es un archivo: no tiene final, no se puede buscar en
//! ella y llega a trompicones por la red. Por eso no pasa por los platos (cuyo
//! alimentador lee del disco y sabe ir y volver) sino por una fuente propia
//! colgada de la pista maestra, con el mismo ecualizador, limitador y volumen.
//!
//! * Un hilo abre la emisora con la puerta de red ([`crate::net::Red::abrir_flujo`]),
//!   separa los metadatos ICY (el título que la emisora dice que suena), decodifica
//!   con Symphonia (MP3, AAC en ADTS, Ogg Vorbis u Opus) y entrega bloques.
//! * La fuente arranca con unos segundos de margen y, si la red se atasca, suena
//!   silencio en lugar de cortar o repetir: una radio que se queda muda un
//!   instante es lo esperable; una que tartamudea, no.
//! * Si la conexión cae, el hilo reconecta solo unas cuantas veces con espera
//!   creciente antes de rendirse.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use kira::info::Info;
use kira::sound::{Sound, SoundData};
use kira::Frame;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::CodecParameters;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;

use crate::error::{NsError, NsResult};
use crate::net::FlujoRed;

/// Margen antes de empezar a sonar y tras un atasco: unos 2 s a 44,1 kHz.
const FRAMES_DE_MARGEN: usize = 88_200;
/// Bloques en tránsito entre el hilo y la fuente (unos 6 s).
const BLOQUES: usize = 64;
const REINTENTOS: u32 = 4;

/// Cómo va la emisora, para la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EstadoFlujo {
    Conectando = 0,
    Sonando = 1,
    Reconectando = 2,
    Caida = 3,
}

impl EstadoFlujo {
    fn desde(v: u8) -> Self {
        match v {
            1 => Self::Sonando,
            2 => Self::Reconectando,
            3 => Self::Caida,
            _ => Self::Conectando,
        }
    }
}

/// Lo que el hilo, la fuente y el resto comparten.
#[derive(Default)]
pub struct CompartidoFlujo {
    pub estado: AtomicU8,
    /// El título ICY, tal como lo manda la emisora. Lo escribe el hilo.
    pub titulo: Mutex<Option<String>>,
    /// Se acabó: el hilo deja de leer y la fuente desaparece.
    pub parar: AtomicBool,
    /// Atenuación del locutor (ducking) en bits de `f32`, lineal. 0 es «sin
    /// tocar» (1,0): así el valor por defecto no cambia ninguna muestra.
    pub atenuacion: AtomicU32,
}

impl CompartidoFlujo {
    #[must_use]
    pub fn estado(&self) -> EstadoFlujo {
        EstadoFlujo::desde(self.estado.load(Ordering::Relaxed))
    }

    #[must_use]
    pub fn titulo(&self) -> Option<String> {
        self.titulo
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Quien abre la emisora: en la aplicación, la puerta de red.
pub type Abridor = Box<dyn Fn() -> NsResult<FlujoRed> + Send>;

struct BloqueVivo {
    tasa: u32,
    frames: Vec<Frame>,
}

/// Separa el audio de los metadatos ICY (`StreamTitle='…';`), que algunas
/// emisoras intercalan cada `metaint` bytes.
pub struct LectorIcy<R> {
    interior: R,
    metaint: Option<usize>,
    hasta_meta: usize,
    compartido: Arc<CompartidoFlujo>,
}

impl<R: Read> LectorIcy<R> {
    pub fn nuevo(interior: R, metaint: Option<usize>, compartido: Arc<CompartidoFlujo>) -> Self {
        Self {
            interior,
            metaint,
            hasta_meta: metaint.unwrap_or(usize::MAX),
            compartido,
        }
    }

    fn leer_meta(&mut self) -> std::io::Result<()> {
        let mut largo = [0u8; 1];
        self.interior.read_exact(&mut largo)?;
        let n = usize::from(largo[0]) * 16;
        if n == 0 {
            return Ok(());
        }
        let mut meta = vec![0u8; n];
        self.interior.read_exact(&mut meta)?;
        if let Some(t) = titulo_icy(&meta) {
            *self
                .compartido
                .titulo
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(t);
        }
        Ok(())
    }
}

impl<R: Read> Read for LectorIcy<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let Some(metaint) = self.metaint else {
            return self.interior.read(buf);
        };
        if self.hasta_meta == 0 {
            self.leer_meta()?;
            self.hasta_meta = metaint;
        }
        let tope = buf.len().min(self.hasta_meta);
        let n = self.interior.read(&mut buf[..tope])?;
        self.hasta_meta -= n;
        Ok(n)
    }
}

/// El título de un bloque ICY, limpio de comillas y de caracteres de control.
#[must_use]
pub fn titulo_icy(meta: &[u8]) -> Option<String> {
    let texto = String::from_utf8_lossy(meta);
    let inicio = texto.find("StreamTitle='")? + "StreamTitle='".len();
    let resto = &texto[inicio..];
    let fin = resto
        .find("';")
        .unwrap_or_else(|| resto.trim_end_matches('\0').len());
    let titulo: String = resto[..fin]
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect();
    let titulo = titulo.trim().to_owned();
    (!titulo.is_empty()).then_some(titulo)
}

/// El lector de red como fuente de Symphonia: sin búsqueda ni longitud.
struct FuenteRed<R>(R);

impl<R: Read> Read for FuenteRed<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl<R: Read> std::io::Seek for FuenteRed<R> {
    fn seek(&mut self, _: std::io::SeekFrom) -> std::io::Result<u64> {
        Err(std::io::Error::other(
            "una emisora en vivo no se puede recorrer",
        ))
    }
}

impl<R: Read + Send + Sync> MediaSource for FuenteRed<R> {
    fn is_seekable(&self) -> bool {
        false
    }

    fn byte_len(&self) -> Option<u64> {
        None
    }
}

fn pista_de(tipo: Option<&str>) -> Hint {
    let mut h = Hint::new();
    match tipo.map(str::to_ascii_lowercase).as_deref() {
        Some(t) if t.contains("mpeg") || t.contains("mp3") => {
            h.with_extension("mp3");
        }
        Some(t) if t.contains("aac") => {
            h.with_extension("aac");
        }
        Some(t) if t.contains("ogg") || t.contains("opus") => {
            h.with_extension("ogg");
        }
        _ => {}
    }
    h
}

/// Decodifica una conexión hasta que se corta o se pide parar. Devuelve si sonó
/// algo (para reiniciar la cuenta de reintentos).
fn decodificar(
    flujo: FlujoRed,
    compartido: &Arc<CompartidoFlujo>,
    salida: &SyncSender<BloqueVivo>,
) -> NsResult<bool> {
    let hint = pista_de(flujo.tipo.as_deref());
    let lector = LectorIcy::nuevo(flujo.lector, flujo.icy_metaint, Arc::clone(compartido));
    let mss = MediaSourceStream::new(
        Box::new(FuenteRed(lector)),
        MediaSourceStreamOptions::default(),
    );
    let mut formato = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|_| NsError::FormatUnsupported)?;
    let pista = formato
        .first_track_known_codec(TrackType::Audio)
        .ok_or(NsError::FormatUnsupported)?
        .clone();
    let Some(CodecParameters::Audio(params)) = pista.codec_params.clone() else {
        return Err(NsError::FormatUnsupported);
    };
    let mut decodificador = super::decodificador::registro()
        .make_audio_decoder(&params, &AudioDecoderOptions::default())
        .map_err(|_| NsError::FormatUnsupported)?;
    let mut entrelazado: Vec<f32> = Vec::new();
    let mut sono = false;
    loop {
        if compartido.parar.load(Ordering::Relaxed) {
            return Ok(sono);
        }
        let paquete = match formato.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => return Ok(sono),
            Err(_) => return Ok(sono),
        };
        if paquete.track_id != pista.id {
            continue;
        }
        let Ok(audio) = decodificador.decode(&paquete) else {
            // Un paquete dañado en la red no tira la emisora.
            continue;
        };
        let canales = audio.spec().channels().count().max(1);
        let tasa = audio.spec().rate();
        entrelazado.clear();
        audio.copy_to_vec_interleaved(&mut entrelazado);
        let frames: Vec<Frame> = entrelazado
            .chunks_exact(canales)
            .map(|c| {
                if canales == 1 {
                    Frame::from_mono(c[0])
                } else {
                    Frame::new(c[0], c[1])
                }
            })
            .collect();
        if frames.is_empty() {
            continue;
        }
        sono = true;
        if salida.send(BloqueVivo { tasa, frames }).is_err() {
            return Ok(sono);
        }
    }
}

/// Pone en marcha el hilo de una emisora y devuelve la fuente para Kira.
///
/// # Errors
///
/// [`NsError::Internal`] si no se puede crear el hilo.
pub fn sintonizar(abridor: Abridor) -> NsResult<(DatosFlujo, Arc<CompartidoFlujo>)> {
    let compartido = Arc::new(CompartidoFlujo::default());
    let (tx, rx) = mpsc::sync_channel(BLOQUES);
    let hilo = Arc::clone(&compartido);
    std::thread::Builder::new()
        .name("radio-en-vivo".into())
        .spawn(move || {
            let mut fallos = 0u32;
            while !hilo.parar.load(Ordering::Relaxed) {
                let resultado = abridor().and_then(|f| {
                    hilo.estado
                        .store(EstadoFlujo::Sonando as u8, Ordering::Relaxed);
                    decodificar(f, &hilo, &tx)
                });
                if hilo.parar.load(Ordering::Relaxed) {
                    break;
                }
                match resultado {
                    Ok(true) => fallos = 0,
                    Ok(false) | Err(_) => fallos += 1,
                }
                if fallos >= REINTENTOS {
                    hilo.estado
                        .store(EstadoFlujo::Caida as u8, Ordering::Relaxed);
                    tracing::info!("la emisora en vivo dejó de responder");
                    break;
                }
                hilo.estado
                    .store(EstadoFlujo::Reconectando as u8, Ordering::Relaxed);
                std::thread::sleep(Duration::from_secs(u64::from(1 + fallos * 2)));
            }
        })
        .map_err(|_| NsError::Internal)?;
    Ok((
        DatosFlujo {
            bloques: rx,
            compartido: Arc::clone(&compartido),
        },
        compartido,
    ))
}

pub struct DatosFlujo {
    bloques: Receiver<BloqueVivo>,
    compartido: Arc<CompartidoFlujo>,
}

impl SoundData for DatosFlujo {
    type Error = ();
    type Handle = ();

    fn into_sound(self) -> Result<(Box<dyn Sound>, ()), ()> {
        Ok((
            Box::new(FuenteViva {
                bloques: self.bloques,
                compartido: self.compartido,
                cola: std::collections::VecDeque::with_capacity(FRAMES_DE_MARGEN * 2),
                tasa: 44_100,
                fraccion: 0.0,
                previo: Frame::ZERO,
                llenando: true,
                ganancia: 1.0,
            }),
            (),
        ))
    }
}

struct FuenteViva {
    bloques: Receiver<BloqueVivo>,
    compartido: Arc<CompartidoFlujo>,
    /// Lo recibido y aún no sonado. Se reserva de una vez al construir; en el
    /// hilo de audio solo crece si una emisora manda ráfagas mayores que el margen.
    cola: std::collections::VecDeque<Frame>,
    tasa: u32,
    fraccion: f64,
    previo: Frame,
    /// Esperando a tener margen (al empezar o tras un atasco).
    llenando: bool,
    ganancia: f32,
}

impl FuenteViva {
    fn recibir(&mut self) {
        while self.cola.len() < FRAMES_DE_MARGEN * 3 {
            match self.bloques.try_recv() {
                Ok(b) => {
                    self.tasa = b.tasa.max(1);
                    self.cola.extend(b.frames);
                }
                Err(_) => break,
            }
        }
    }
}

impl Sound for FuenteViva {
    fn process(&mut self, out: &mut [Frame], dt: f64, _info: &Info) {
        self.recibir();
        if self.llenando {
            if self.cola.len() >= FRAMES_DE_MARGEN {
                self.llenando = false;
            } else {
                out.fill(Frame::ZERO);
                return;
            }
        }
        let objetivo = match f32::from_bits(self.compartido.atenuacion.load(Ordering::Relaxed)) {
            0.0 => 1.0,
            a => a.clamp(0.0, 1.0),
        };
        let razon = f64::from(self.tasa) * dt;
        for frame in out.iter_mut() {
            // Rampa corta hacia la atenuación pedida: sin clic.
            self.ganancia += (objetivo - self.ganancia) * 0.0005;
            while self.fraccion >= 1.0 {
                match self.cola.pop_front() {
                    Some(f) => self.previo = f,
                    None => {
                        self.llenando = true;
                        break;
                    }
                }
                self.fraccion -= 1.0;
            }
            if self.llenando {
                *frame = Frame::ZERO;
                continue;
            }
            let siguiente = self.cola.front().copied().unwrap_or(self.previo);
            let t = self.fraccion as f32;
            *frame = (self.previo + (siguiente - self.previo) * t) * self.ganancia;
            self.fraccion += razon;
        }
    }

    fn finished(&self) -> bool {
        self.compartido.parar.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_titulo_icy_se_extrae_limpio() {
        let meta = b"StreamTitle='Artista - Cancion';StreamUrl='';\0\0\0";
        assert_eq!(titulo_icy(meta).as_deref(), Some("Artista - Cancion"));
        assert_eq!(titulo_icy(b"StreamTitle='';\0"), None);
        assert_eq!(titulo_icy(b"nada"), None);
    }

    #[test]
    fn el_lector_icy_quita_los_metadatos_del_audio() {
        let mut datos = Vec::new();
        datos.extend_from_slice(&[1u8; 8]);
        let meta = b"StreamTitle='Hola';";
        let bloques = meta.len().div_ceil(16);
        datos.push(u8::try_from(bloques).unwrap());
        let mut relleno = meta.to_vec();
        relleno.resize(bloques * 16, 0);
        datos.extend_from_slice(&relleno);
        datos.extend_from_slice(&[2u8; 8]);
        datos.push(0);
        datos.extend_from_slice(&[3u8; 4]);
        let compartido = Arc::new(CompartidoFlujo::default());
        let mut l = LectorIcy::nuevo(&datos[..], Some(8), Arc::clone(&compartido));
        let mut audio = Vec::new();
        l.read_to_end(&mut audio).unwrap();
        assert_eq!(audio, [[1u8; 8].as_slice(), &[2u8; 8], &[3u8; 4]].concat());
        assert_eq!(compartido.titulo().as_deref(), Some("Hola"));
    }

    /// Un WAV de un segundo escrito a mano: ningún audio entra en el repositorio.
    fn wav_de_un_segundo() -> Vec<u8> {
        let tasa = 22_050u32;
        let muestras: Vec<i16> = (0..tasa)
            .map(|i| ((i as f32 * 0.05).sin() * 8000.0) as i16)
            .collect();
        let datos = u32::try_from(muestras.len() * 2).unwrap();
        let mut v = Vec::new();
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + datos).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&tasa.to_le_bytes());
        v.extend_from_slice(&(tasa * 2).to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&datos.to_le_bytes());
        for m in muestras {
            v.extend_from_slice(&m.to_le_bytes());
        }
        v
    }

    #[test]
    fn un_flujo_sin_busqueda_se_decodifica_por_bloques() {
        let compartido = Arc::new(CompartidoFlujo::default());
        let (tx, rx) = mpsc::sync_channel(4096);
        let flujo = FlujoRed {
            lector: Box::new(std::io::Cursor::new(wav_de_un_segundo())),
            icy_metaint: None,
            tipo: None,
        };
        assert!(decodificar(flujo, &compartido, &tx).unwrap());
        drop(tx);
        let total: usize = rx.iter().map(|b| b.frames.len()).sum();
        assert_eq!(total, 22_050);
    }
}
