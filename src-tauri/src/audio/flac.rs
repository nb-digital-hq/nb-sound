//! Un FLAC que se escribe por bloques, sin tener el audio entero en memoria.
//!
//! `flacenc` codifica un flujo completo desde memoria; para una actuación del
//! DJ de una hora (unos 1,3 GB en flotantes) eso no cabe. Aquí se codifica cada
//! marco en cuanto se llena, se escribe al archivo y se olvida; al terminar se
//! reescribe la cabecera con el total de muestras y los tamaños de marco. El
//! resultado es un FLAC estéreo de 16 bits que lee cualquier decodificador
//! (Symphonia, `just_audio`, libFLAC).

use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use flacenc::component::{BitRepr as _, Stream, StreamInfo};
use flacenc::config::Encoder;
use flacenc::error::{Verified, Verify as _};
use flacenc::source::{Fill as _, FrameBuf};

use crate::error::{NsError, NsResult};

const BLOQUE: usize = 4096;

pub struct EscritorFlac {
    archivo: BufWriter<File>,
    config: Verified<Encoder>,
    info: StreamInfo,
    marco: FrameBuf,
    pendiente: Vec<i32>,
    marcos: usize,
    cabecera: usize,
}

fn q(v: f32) -> i32 {
    i32::from((v.clamp(-1.0, 1.0) * 32_767.0).round() as i16)
}

impl EscritorFlac {
    /// Crea el archivo y escribe una cabecera provisional.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si no se puede crear; [`NsError::Internal`]
    /// si el codificador no acepta la tasa.
    pub fn crear(destino: &Path, tasa: u32) -> NsResult<Self> {
        let config = Encoder::default()
            .into_verified()
            .map_err(|_| NsError::Internal)?;
        let info = StreamInfo::new(tasa as usize, 2, 16).map_err(|_| NsError::Internal)?;
        let archivo = File::create(destino).map_err(|_| NsError::StorageFailure)?;
        let mut e = Self {
            archivo: BufWriter::new(archivo),
            config,
            info,
            marco: FrameBuf::with_size(2, BLOQUE).map_err(|_| NsError::Internal)?,
            pendiente: Vec::with_capacity(BLOQUE * 2),
            marcos: 0,
            cabecera: 0,
        };
        let cabecera = e.cabecera()?;
        e.cabecera = cabecera.len();
        e.archivo
            .write_all(&cabecera)
            .map_err(|_| NsError::StorageFailure)?;
        Ok(e)
    }

    fn cabecera(&self) -> NsResult<Vec<u8>> {
        let mut sumidero = flacenc::bitsink::ByteSink::new();
        Stream::with_stream_info(self.info.clone())
            .write(&mut sumidero)
            .map_err(|_| NsError::Internal)?;
        let mut bytes = sumidero.as_slice().to_vec();
        // El mismo arreglo que `stems::escribir_flac`: el mínimo de bloque que
        // apunta `flacenc` es el del último marco, que es más corto, y con
        // mínimo distinto del máximo los lectores toman el flujo por variable.
        if bytes.len() > 12 && &bytes[..4] == b"fLaC" {
            let m = [bytes[10], bytes[11]];
            bytes[8..10].copy_from_slice(&m);
        }
        Ok(bytes)
    }

    fn codificar(&mut self, muestras: &[i32]) -> NsResult<()> {
        let n = muestras.len() / 2;
        if n == 0 {
            return Ok(());
        }
        if n != self.marco.size() {
            self.marco.resize(n);
        }
        self.marco
            .fill_interleaved(muestras)
            .map_err(|_| NsError::Internal)?;
        let marco =
            flacenc::encode_fixed_size_frame(&self.config, &self.marco, self.marcos, &self.info)
                .map_err(|_| NsError::Internal)?;
        self.info.update_frame_info(&marco);
        let mut sumidero = flacenc::bitsink::ByteSink::new();
        marco.write(&mut sumidero).map_err(|_| NsError::Internal)?;
        self.archivo
            .write_all(sumidero.as_slice())
            .map_err(|_| NsError::StorageFailure)?;
        self.marcos += 1;
        Ok(())
    }

    /// Añade audio estéreo planar.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn escribir(&mut self, izq: &[f32], der: &[f32]) -> NsResult<()> {
        for (a, b) in izq.iter().zip(der) {
            self.pendiente.push(q(*a));
            self.pendiente.push(q(*b));
            if self.pendiente.len() == BLOQUE * 2 {
                let bloque = std::mem::take(&mut self.pendiente);
                self.codificar(&bloque)?;
                self.pendiente = bloque;
                self.pendiente.clear();
            }
        }
        Ok(())
    }

    /// Escribe lo que queda y la cabecera definitiva. Devuelve los bytes.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la escritura falla.
    pub fn terminar(mut self) -> NsResult<u64> {
        // El último marco puede ser más corto, pero no de menos de 16 muestras.
        let mut resto = std::mem::take(&mut self.pendiente);
        if !resto.is_empty() {
            while resto.len() < 32 {
                resto.push(0);
            }
            self.codificar(&resto)?;
        }
        let cabecera = self.cabecera()?;
        if cabecera.len() != self.cabecera {
            return Err(NsError::Internal);
        }
        self.archivo
            .seek(SeekFrom::Start(0))
            .and_then(|_| self.archivo.write_all(&cabecera))
            .and_then(|()| self.archivo.flush())
            .map_err(|_| NsError::StorageFailure)?;
        let archivo = self
            .archivo
            .into_inner()
            .map_err(|_| NsError::StorageFailure)?;
        archivo.sync_all().map_err(|_| NsError::StorageFailure)?;
        archivo
            .metadata()
            .map(|m| m.len())
            .map_err(|_| NsError::StorageFailure)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::audio::decodificador::Decodificador;

    #[test]
    fn un_flac_escrito_por_trozos_se_lee_entero_y_exacto() {
        let d = std::env::temp_dir().join(format!("ns-flac-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let ruta = d.join("a.flac");
        let n = 44_100 * 3 + 1234;
        let tono: Vec<f32> = (0..n).map(|i| (i as f32 * 0.03).sin() * 0.5).collect();
        let mut e = EscritorFlac::crear(&ruta, 44_100).unwrap();
        for trozo in tono.chunks(10_000) {
            e.escribir(trozo, trozo).unwrap();
        }
        assert!(e.terminar().unwrap() > 1000);
        let mut dec = Decodificador::abrir(&ruta, 0.0).unwrap();
        let mut frames = Vec::new();
        while dec.leer(&mut frames, 65_536).unwrap() > 0 {}
        // El último marco se rellena hasta 16 muestras como mucho.
        assert!(
            frames.len() >= n && frames.len() < n + 16,
            "{}",
            frames.len()
        );
        let peor = tono
            .iter()
            .zip(&frames)
            .fold(0.0f32, |m, (a, f)| m.max((a - f.left).abs()));
        assert!(peor < 1e-4, "{peor}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
