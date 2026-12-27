//! Decodificación en streaming con Symphonia 0.6 (ADR-003).
//!
//! Entrega frames estéreo en `f32` por bloques, sin cargar la pista entera: una
//! canción de cinco minutos son 106 MB en `f32`, y el prototipo, que la decodificaba
//! de golpe, no habría aguantado una cola. Se pide al decodificador que recorte el
//! retardo y el relleno del codificador (`gapless`), que es lo que hace posible
//! encadenar pistas sin silencio.

use std::fs::File;
use std::path::Path;

use kira::Frame;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Time;

use crate::error::{NsError, NsResult};

/// Los decodificadores de Symphonia más el de Opus, que Symphonia 0.6 no trae.
/// Opus entra en el nivel de reserva: si una versión futura de Symphonia trae
/// el suyo, ese gana sin tocar nada aquí.
pub(crate) fn registro() -> &'static symphonia::core::codecs::registry::CodecRegistry {
    static REGISTRO: std::sync::OnceLock<symphonia::core::codecs::registry::CodecRegistry> =
        std::sync::OnceLock::new();
    REGISTRO.get_or_init(|| {
        let mut r = symphonia::core::codecs::registry::CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut r);
        r.register_audio_decoder_at_tier::<symphonia_opus::OpusDecoder>(
            symphonia::core::common::Tier::Fallback,
        );
        r
    })
}

/// Lo que hay que decodificar antes del punto pedido en Opus (RFC 7845, 4.6).
const CARRERA_OPUS: f64 = 0.08;

/// Un archivo abierto y listo para leer.
pub struct Decodificador {
    lector: Box<dyn FormatReader>,
    decodificador: Box<dyn AudioDecoder>,
    pista_id: u32,
    pub tasa: u32,
    /// Lo decodificado que aún no se ha entregado.
    sobrante: Vec<Frame>,
    entrelazado: Vec<f32>,
    /// Frames que hay que tirar tras una búsqueda para caer en el instante exacto.
    descartar: u64,
    /// Los frames que Opus pone por delante de la canción (`pre-skip`). El
    /// lector los cuenta en su reloj y ni él ni el decodificador los quitan.
    retardo: u64,
    ganancia: f32,
    agotado: bool,
}

fn error_de(error: &Error) -> NsError {
    match error {
        Error::IoError(e) if e.kind() == std::io::ErrorKind::NotFound => NsError::FileNotFound,
        Error::Unsupported(_) => NsError::FormatUnsupported,
        Error::DecodeError(_) => NsError::AudioCorrupted,
        _ => NsError::AudioCorrupted,
    }
}

/// Si una búsqueda falló por pedir un instante después del final del archivo.
fn fuera_del_final(error: &Error) -> bool {
    match error {
        Error::SeekError(symphonia::core::errors::SeekErrorKind::OutOfRange) => true,
        Error::IoError(e) => e.kind() == std::io::ErrorKind::UnexpectedEof,
        _ => false,
    }
}

impl Decodificador {
    /// Abre un archivo. `ganancia_db` es la normalización de volumen de la pista
    ///, que se aplica aquí, al decodificar, y no en la mezcla.
    ///
    /// # Errors
    ///
    /// - [`NsError::FileNotFound`] si el archivo no existe.
    /// - [`NsError::FormatUnsupported`] si Symphonia no sabe leerlo.
    /// - [`NsError::AudioCorrupted`] si el archivo está dañado.
    pub fn abrir(ruta: &Path, ganancia_db: f32) -> NsResult<Self> {
        let archivo = File::open(ruta).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => NsError::FileNotFound,
            _ => NsError::StorageFailure,
        })?;
        let mss = MediaSourceStream::new(Box::new(archivo), Default::default());
        let mut pista = Hint::new();
        if let Some(ext) = ruta.extension().and_then(|e| e.to_str()) {
            pista.with_extension(ext);
        }
        let lector = symphonia::default::get_probe()
            .probe(
                &pista,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| error_de(&e))?;
        let pista = lector
            .first_track_known_codec(TrackType::Audio)
            .ok_or(NsError::FormatUnsupported)?
            .clone();
        let Some(CodecParameters::Audio(params)) = pista.codec_params.clone() else {
            return Err(NsError::FormatUnsupported);
        };
        let decodificador = registro()
            .make_audio_decoder(&params, &AudioDecoderOptions::default().gapless(true))
            .map_err(|e| error_de(&e))?;
        let retardo = if params.codec == symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS {
            u64::from(pista.delay.unwrap_or(0))
        } else {
            0
        };
        Ok(Self {
            lector,
            decodificador,
            pista_id: pista.id,
            tasa: params.sample_rate.unwrap_or(44_100),
            sobrante: Vec::new(),
            entrelazado: Vec::new(),
            descartar: retardo,
            retardo,
            ganancia: 10f32.powf(ganancia_db / 20.0),
            agotado: false,
        })
    }

    /// Salta al instante pedido con precisión de muestra: se busca el paquete
    /// anterior y se descartan los frames sobrantes (se midió un error de un
    /// frame en MP3 con VBR).
    ///
    /// # Errors
    ///
    /// [`NsError::AudioCorrupted`] si el archivo no admite la búsqueda.
    pub fn buscar(&mut self, segundos: f64) -> NsResult<u64> {
        let destino = segundos.max(0.0) + self.retardo as f64 / f64::from(self.tasa);
        // Opus tarda en asentarse tras un salto: se entra antes y se tira.
        let carrera = if self.retardo > 0 { CARRERA_OPUS } else { 0.0 };
        let desde = (destino - carrera).max(0.0);
        let tiempo = Time::try_from_secs_f64(desde).ok_or(NsError::Internal)?;
        let buscado = match self.lector.seek(
            SeekMode::Accurate,
            SeekTo::Time {
                time: tiempo,
                track_id: Some(self.pista_id),
            },
        ) {
            Ok(b) => b,
            // Pedir el final o más allá (soltar la barra en su extremo) no es un
            // archivo dañado: es el final. Antes se daba la pista por ilegible y la
            // barra se quedaba en "0:00" sin pasar a la siguiente.
            Err(e) if fuera_del_final(&e) => {
                self.sobrante.clear();
                self.agotado = true;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let frame = (segundos.max(0.0) * f64::from(self.tasa)) as u64;
                return Ok(frame);
            }
            Err(e) => return Err(error_de(&e)),
        };
        self.decodificador.reset();
        self.sobrante.clear();
        self.agotado = false;
        let requerido = buscado.required_ts.get().max(0) as u64
            + ((destino - desde) * f64::from(self.tasa)).round() as u64;
        let real = buscado.actual_ts.get().max(0) as u64;
        self.descartar = requerido.saturating_sub(real);
        Ok(requerido.saturating_sub(self.retardo))
    }

    /// Salta a un frame exacto. Pasar por segundos pierde un frame por redondeo
    /// según el valor, así que se busca un frame antes y se descarta lo que sobre.
    ///
    /// # Errors
    ///
    /// Los de [`Decodificador::buscar`].
    pub fn buscar_frame(&mut self, frame: u64) -> NsResult<u64> {
        let antes = frame.saturating_sub(1) as f64 / f64::from(self.tasa);
        let llegado = self.buscar(antes)?;
        if llegado < frame {
            self.descartar += frame - llegado;
        }
        Ok(frame.max(llegado))
    }

    /// Añade a `destino` hasta `n` frames. Devuelve cuántos añadió; 0 es el final.
    ///
    /// # Errors
    ///
    /// [`NsError::AudioCorrupted`] si el archivo deja de poder leerse. Un paquete
    /// dañado suelto se salta, como hacen todos los reproductores.
    pub fn leer(&mut self, destino: &mut Vec<Frame>, n: usize) -> NsResult<usize> {
        let mut escritos = 0;
        while escritos < n {
            if !self.sobrante.is_empty() {
                let tomar = (n - escritos).min(self.sobrante.len());
                destino.extend(self.sobrante.drain(..tomar));
                escritos += tomar;
                continue;
            }
            if self.agotado || !self.decodificar_paquete()? {
                self.agotado = true;
                break;
            }
        }
        Ok(escritos)
    }

    /// Decodifica un paquete en `sobrante`. `false` si no quedan.
    fn decodificar_paquete(&mut self) -> NsResult<bool> {
        loop {
            let paquete = match self.lector.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) | Err(Error::ResetRequired) => return Ok(false),
                Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    return Ok(false);
                }
                Err(e) => return Err(error_de(&e)),
            };
            if paquete.track_id != self.pista_id {
                continue;
            }
            let buffer = match self.decodificador.decode(&paquete) {
                Ok(b) => b,
                Err(Error::DecodeError(_)) => continue,
                Err(e) => return Err(error_de(&e)),
            };
            let canales = buffer.spec().channels().count().max(1);
            self.entrelazado.clear();
            buffer.copy_to_vec_interleaved(&mut self.entrelazado);
            let g = self.ganancia;
            // El decodificador de Opus entrega también el relleno final que el
            // contenedor manda quitar. Si algún día lo quita él, el paquete ya
            // mide lo que dura y aquí no se recorta nada.
            let hay = (self.entrelazado.len() / canales) as u64;
            let (antes, dura, sobra) = (
                paquete.trim_start.get(),
                paquete.dur.get(),
                paquete.trim_end.get(),
            );
            let (saltar, tomar) = if antes + dura + sobra == hay {
                (antes as usize, dura as usize)
            } else {
                (0, hay as usize)
            };
            for frame in self
                .entrelazado
                .chunks_exact(canales)
                .skip(saltar)
                .take(tomar)
            {
                if self.descartar > 0 {
                    self.descartar -= 1;
                    continue;
                }
                let izq = frame[0];
                let der = if canales > 1 { frame[1] } else { frame[0] };
                self.sobrante.push(Frame::new(izq * g, der * g));
            }
            return Ok(true);
        }
    }
}

#[cfg(test)]
mod pruebas_opus {
    //! Opus en Ogg, escrito a mano en la prueba: no entra ningún archivo de
    //! audio en el repositorio y no hace falta ningún codificador.

    use super::Decodificador;

    fn crc_ogg(datos: &[u8]) -> u32 {
        let mut crc = 0u32;
        for &b in datos {
            crc ^= u32::from(b) << 24;
            for _ in 0..8 {
                crc = if crc & 0x8000_0000 != 0 {
                    (crc << 1) ^ 0x04c1_1db7
                } else {
                    crc << 1
                };
            }
        }
        crc
    }

    fn pagina(tipo: u8, granulo: u64, secuencia: u32, paquetes: &[Vec<u8>]) -> Vec<u8> {
        let mut lacing = Vec::new();
        let mut cuerpo = Vec::new();
        for p in paquetes {
            let mut n = p.len();
            while n >= 255 {
                lacing.push(255);
                n -= 255;
            }
            lacing.push(n as u8);
            cuerpo.extend_from_slice(p);
        }
        let mut v = b"OggS".to_vec();
        v.push(0);
        v.push(tipo);
        v.extend_from_slice(&granulo.to_le_bytes());
        v.extend_from_slice(&0x4e53_u32.to_le_bytes());
        v.extend_from_slice(&secuencia.to_le_bytes());
        v.extend_from_slice(&[0; 4]);
        v.push(lacing.len() as u8);
        v.extend_from_slice(&lacing);
        v.extend_from_slice(&cuerpo);
        let crc = crc_ogg(&v);
        v[22..26].copy_from_slice(&crc.to_le_bytes());
        v
    }

    /// Un segundo de Opus estéreo a 48 kHz: 50 paquetes CELT de 20 ms sin
    /// contenido (el decodificador los rellena con silencio).
    fn opus_de_un_segundo() -> Vec<u8> {
        const PRESKIP: u16 = 312;
        let mut cabeza = b"OpusHead".to_vec();
        cabeza.push(1);
        cabeza.push(2);
        cabeza.extend_from_slice(&PRESKIP.to_le_bytes());
        cabeza.extend_from_slice(&48_000u32.to_le_bytes());
        cabeza.extend_from_slice(&0i16.to_le_bytes());
        cabeza.push(0);
        let mut etiquetas = b"OpusTags".to_vec();
        etiquetas.extend_from_slice(&2u32.to_le_bytes());
        etiquetas.extend_from_slice(b"ns");
        etiquetas.extend_from_slice(&0u32.to_le_bytes());
        // TOC: configuración 31 (CELT, banda completa, 20 ms), estéreo, un marco.
        let paquetes: Vec<Vec<u8>> = (0..50).map(|_| vec![0xFC]).collect();
        let mut v = pagina(0x02, 0, 0, &[cabeza]);
        v.extend(pagina(0, 0, 1, &[etiquetas]));
        v.extend(pagina(0x04, 50 * 960 + u64::from(PRESKIP), 2, &paquetes));
        v
    }

    #[test]
    fn un_archivo_opus_se_abre_y_se_decodifica_entero_a_48_khz() {
        let dir = std::env::temp_dir().join(format!("ns-opus-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("prueba.opus");
        std::fs::write(&ruta, opus_de_un_segundo()).unwrap();
        let mut d = Decodificador::abrir(&ruta, 0.0).expect("Opus se abre");
        assert_eq!(d.tasa, 48_000);
        let mut frames = Vec::new();
        while d.leer(&mut frames, 65_536).unwrap() > 0 {}
        // Un segundo menos el pre-skip, con la tolerancia de un marco.
        let n = frames.len();
        assert!((47_000..=48_000).contains(&n), "{n} frames");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
