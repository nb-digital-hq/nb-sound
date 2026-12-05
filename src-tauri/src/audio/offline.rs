//! El motor sin tarjeta de sonido: una salida de Kira que renderiza fuera de
//! línea y entrega lo que produce.
//!
//! Lo usan las pruebas del motor, que lo comprueban muestra a muestra, y el
//! render de las actuaciones del DJ para el teléfono (`dj::actuacion`): el
//! mismo motor, los mismos platos, el mismo ejecutor y las mismas curvas que
//! suenan en el equipo, más rápido que el tiempo real.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kira::backend::{Backend, Renderer};
use kira::AudioManagerSettings;

use super::Motor;

pub(crate) struct Offline {
    pub(crate) renderer: Option<Renderer>,
    pub(crate) bloque: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct Tasa(pub u32);

impl Default for Tasa {
    fn default() -> Self {
        Self(44_100)
    }
}

impl Backend for Offline {
    type Settings = Tasa;
    type Error = ();

    fn setup(tasa: Tasa, internal_buffer_size: usize) -> Result<(Self, u32), ()> {
        Ok((
            Self {
                renderer: None,
                bloque: internal_buffer_size,
            },
            tasa.0,
        ))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), ()> {
        self.renderer = Some(renderer);
        Ok(())
    }
}

/// Un motor fuera de línea a `tasa`.
///
/// # Panics
///
/// Si Kira no puede crear el gestor, que fuera de línea no abre ningún
/// dispositivo y no falla.
pub(crate) fn motor(tasa: u32) -> Motor<Offline> {
    Motor::con(AudioManagerSettings {
        backend_settings: Tasa(tasa),
        ..Default::default()
    })
    .expect("motor")
}

/// Renderiza al menos `frames` frames, esperando antes de cada bloque a que el
/// alimentador tenga datos: en la máquina real la cola va siempre por delante,
/// y aquí el renderizado es más rápido que el tiempo real.
pub(crate) fn renderizar(m: &mut Motor<Offline>, frames: usize) -> Vec<f32> {
    let mut salida = Vec::with_capacity(frames * 2 + 512);
    while salida.len() / 2 < frames {
        let limite = Instant::now() + Duration::from_secs(2);
        // Los dos platos: en una mezcla suenan a la vez.
        let pendiente = |c: &super::fuente::Compartido| {
            let vigente = c.generacion.load(Ordering::Acquire);
            (c.en_cola.load(Ordering::Acquire) == 0
                || c.entregada.load(Ordering::Acquire) != vigente)
                && !c.terminado.load(Ordering::Acquire)
        };
        while m.compartidos().into_iter().any(pendiente) && Instant::now() < limite {
            std::thread::sleep(Duration::from_millis(1));
        }
        let backend = m.backend();
        let n = backend.bloque;
        let renderer = backend.renderer.as_mut().expect("arrancado");
        renderer.on_start_processing();
        let mut buffer = vec![0.0f32; n * 2];
        renderer.process(&mut buffer, 2);
        salida.extend_from_slice(&buffer);
    }
    salida
}
