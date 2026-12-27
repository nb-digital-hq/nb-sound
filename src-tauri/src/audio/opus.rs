//! Escribir Opus en Ogg (RFC 6716 y RFC 7845): el formato con pérdida que
//! exporta Estudio (ADR-025).
//!
//! El códec es libopus, enlazado dentro del programa; el contenedor son estas
//! líneas. Opus trabaja siempre a 48 kHz, así que el audio llega ya a esa tasa.

use std::io::Write;
use std::path::Path;

use opusic_c::{Application, Bitrate, Channels, Encoder, SampleRate};

use crate::error::{NsError, NsResult};

/// La única tasa de música de Opus.
pub const TASA_OPUS: u32 = 48_000;
/// Transparente para música en estéreo en las pruebas de escucha públicas.
const BITS_POR_SEGUNDO: u32 = 192_000;
/// Muestras por canal de cada paquete: 20 ms.
const CUADRO: usize = 960;
/// Paquetes por página: un segundo, lo que recomienda el RFC 7845.
const PAQUETES_POR_PAGINA: usize = 50;
/// El mayor paquete que puede dar el códec, con la holgura que pide libopus.
const MAX_PAQUETE: usize = 4_000;

/// El CRC de Ogg: polinomio 0x04c11db7, sin reflejar y desde cero.
fn crc(datos: &[u8]) -> u32 {
    datos.iter().fold(0u32, |c, b| {
        (0..8).fold(c ^ (u32::from(*b) << 24), |c, _| {
            (c << 1) ^ (if c >> 31 == 1 { 0x04c1_1db7 } else { 0 })
        })
    })
}

/// Reúne paquetes en páginas de un único flujo.
struct Ogg<W: Write> {
    salida: W,
    serie: u32,
    pagina: u32,
    segmentos: Vec<u8>,
    cuerpo: Vec<u8>,
    paquetes: usize,
}

impl<W: Write> Ogg<W> {
    /// Añade un paquete a la página. `false` si no cabe y hay que cerrarla.
    fn cabe(&self, bytes: usize) -> bool {
        self.paquetes < PAQUETES_POR_PAGINA && self.segmentos.len() + bytes / 255 < 255
    }

    fn poner(&mut self, paquete: &[u8]) {
        let enteros = paquete.len() / 255;
        self.segmentos.extend(std::iter::repeat_n(255u8, enteros));
        // El último segmento, aunque sea de cero bytes, cierra el paquete.
        self.segmentos.push((paquete.len() % 255) as u8);
        self.cuerpo.extend_from_slice(paquete);
        self.paquetes += 1;
    }

    /// Cierra la página. `posicion` es la muestra en la que acaba.
    fn cerrar(&mut self, posicion: u64, ultima: bool) -> NsResult<()> {
        let mut p = Vec::with_capacity(27 + self.segmentos.len() + self.cuerpo.len());
        p.extend_from_slice(b"OggS\0");
        p.push(u8::from(self.pagina == 0) * 2 + u8::from(ultima) * 4);
        p.extend_from_slice(&posicion.to_le_bytes());
        p.extend_from_slice(&self.serie.to_le_bytes());
        p.extend_from_slice(&self.pagina.to_le_bytes());
        p.extend_from_slice(&[0; 4]);
        p.push(u8::try_from(self.segmentos.len()).map_err(|_| NsError::Internal)?);
        p.append(&mut self.segmentos);
        p.append(&mut self.cuerpo);
        let c = crc(&p);
        p[22..26].copy_from_slice(&c.to_le_bytes());
        self.salida
            .write_all(&p)
            .map_err(|_| NsError::StorageFailure)?;
        self.pagina += 1;
        self.paquetes = 0;
        Ok(())
    }
}

/// Escribe un archivo `.opus` estéreo a partir de audio a [`TASA_OPUS`].
///
/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede escribir; [`NsError::Internal`]
/// si el códec rechaza el audio.
pub fn escribir(destino: &Path, izq: &[f32], der: &[f32]) -> NsResult<()> {
    let interno = |_| NsError::Internal;
    let mut e =
        Encoder::new(Channels::Stereo, SampleRate::Hz48000, Application::Audio).map_err(interno)?;
    e.set_bitrate(Bitrate::Value(BITS_POR_SEGUNDO))
        .map_err(interno)?;
    e.set_vbr(true).map_err(interno)?;
    e.set_complexity(10).map_err(interno)?;
    // Lo que el códec añade por delante: quien lee lo descarta.
    let previo = e.get_look_ahead().map_err(interno)?;

    let archivo = std::fs::File::create(destino).map_err(|_| NsError::StorageFailure)?;
    let mut ogg = Ogg {
        salida: std::io::BufWriter::new(archivo),
        serie: 0x4e42_534f,
        pagina: 0,
        segmentos: Vec::new(),
        cuerpo: Vec::new(),
        paquetes: 0,
    };
    let mut cabeza = b"OpusHead\x01\x02".to_vec();
    cabeza.extend_from_slice(
        &u16::try_from(previo)
            .map_err(|_| NsError::Internal)?
            .to_le_bytes(),
    );
    cabeza.extend_from_slice(&TASA_OPUS.to_le_bytes());
    // Sin ganancia, y el reparto de canales de siempre.
    cabeza.extend_from_slice(&[0, 0, 0]);
    ogg.poner(&cabeza);
    ogg.cerrar(0, false)?;
    // Las etiquetas de verdad las pone después quien escribe las de cualquier formato.
    let marca = b"NB Sound";
    let mut notas = b"OpusTags".to_vec();
    notas.extend_from_slice(&(marca.len() as u32).to_le_bytes());
    notas.extend_from_slice(marca);
    notas.extend_from_slice(&0u32.to_le_bytes());
    ogg.poner(&notas);
    ogg.cerrar(0, false)?;

    let n = izq.len().min(der.len());
    let final_ = u64::from(previo) + n as u64;
    let cuadros = (final_ as usize).div_ceil(CUADRO).max(1);
    let mut entrada = vec![0f32; CUADRO * 2];
    let mut paquete = vec![0u8; MAX_PAQUETE];
    for k in 0..cuadros {
        for j in 0..CUADRO {
            let i = k * CUADRO + j;
            // Pasado el final, silencio: vacía lo que el códec retiene.
            let (a, b) = if i < n { (izq[i], der[i]) } else { (0.0, 0.0) };
            entrada[j * 2] = a.clamp(-1.0, 1.0);
            entrada[j * 2 + 1] = b.clamp(-1.0, 1.0);
        }
        let largo = e
            .encode_float_to_slice(&entrada, &mut paquete)
            .map_err(interno)?;
        if !ogg.cabe(largo) {
            ogg.cerrar((k * CUADRO) as u64, false)?;
        }
        ogg.poner(&paquete[..largo]);
    }
    // La última posición dice la duración exacta, sin el relleno.
    ogg.cerrar(final_, true)?;
    ogg.salida
        .into_inner()
        .map_err(|_| NsError::StorageFailure)?
        .sync_all()
        .map_err(|_| NsError::StorageFailure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_crc_es_el_de_ogg() {
        // Valor de referencia de CRC-32/MPEG-2 sin inicio: el mismo polinomio.
        assert_eq!(crc(&[]), 0);
        assert_eq!(crc(&[1]), 0x04c1_1db7);
    }
}
