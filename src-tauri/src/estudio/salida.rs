//! Por dónde suena: el altavoz o los auriculares que el sistema tiene puestos.
//!
//! En Linux lo dice el servidor de sonido (PipeWire o PulseAudio) por su socket
//! local, con el protocolo nativo, y avisa cuando cambia: entre cambios el hilo
//! duerme. cpal ahí solo ve «default». En los demás sistemas lo dice cpal cuando
//! se le pregunta. Nada de esto sale del equipo ni necesita la red.

use serde::Serialize;
use ts_rs::TS;

/// Una salida de sonido. La clave la reconoce la próxima vez; el nombre lo pone el
/// sistema, en su idioma.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct Salida {
    pub clave: String,
    pub nombre: String,
}

/// Salidas que se enseñan como mucho.
pub const MAX_SALIDAS: usize = 50;

/// Lo más largo que se guarda de una clave o de un nombre.
pub const MAX_TEXTO: usize = 200;

pub(super) fn recortar(s: &str) -> String {
    s.chars().take(MAX_TEXTO).collect()
}

#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn actual() -> Option<Salida> {
    use kira::backend::cpal::cpal::traits::{DeviceTrait, HostTrait};
    let d = kira::backend::cpal::cpal::default_host().default_output_device()?;
    let nombre = recortar(d.description().ok()?.name());
    (!nombre.is_empty()).then(|| Salida {
        clave: nombre.clone(),
        nombre,
    })
}

/// Las salidas que el equipo tiene ahora, suenen o no. Cota: [`MAX_SALIDAS`]. Sin
/// servidor de sonido, ninguna.
#[must_use]
pub fn todas() -> Vec<Salida> {
    #[cfg(target_os = "linux")]
    let mut v = super::salida_linux::todas().unwrap_or_default();
    #[cfg(not(target_os = "linux"))]
    let mut v: Vec<Salida> = {
        use kira::backend::cpal::cpal::traits::{DeviceTrait, HostTrait};
        kira::backend::cpal::cpal::default_host()
            .output_devices()
            .into_iter()
            .flatten()
            .filter_map(|d| {
                let nombre = recortar(d.description().ok()?.name());
                (!nombre.is_empty()).then(|| Salida {
                    clave: nombre.clone(),
                    nombre,
                })
            })
            .collect()
    };
    v.truncate(MAX_SALIDAS);
    v
}

/// Llama con la salida puesta, y otra vez cada que cambie, hasta que el aviso
/// devuelve `false`. Si el servidor de sonido se reinicia, vuelve a buscarlo.
#[cfg(target_os = "linux")]
pub fn vigilar(mut aviso: impl FnMut(Salida) -> bool + Send + 'static) {
    let hilo = std::thread::Builder::new().name("ns-salida".into());
    let r = hilo.spawn(move || {
        let mut espera = 2;
        loop {
            let mut ultima = None;
            let seguir = super::salida_linux::escuchar(&mut |s| {
                espera = 2;
                if ultima.as_ref() == Some(&s) {
                    return true;
                }
                ultima = Some(s.clone());
                aviso(s)
            });
            if seguir.is_ok() {
                return;
            }
            // Sin servidor de sonido, cada vez se pregunta menos.
            std::thread::sleep(std::time::Duration::from_secs(espera));
            espera = (espera * 2).min(300);
        }
    });
    if let Err(error) = r {
        tracing::warn!(error = %error, "no se vigila la salida de sonido");
    }
}
