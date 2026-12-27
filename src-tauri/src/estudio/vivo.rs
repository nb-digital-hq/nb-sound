//! La cadena de Studio sobre lo que está sonando.
//!
//! Vive en la pista maestra, antes del limitador del motor. Apagada, no toca
//! ninguna muestra (ADR-003); al encenderla o apagarla, un fundido corto evita el
//! clic. El hilo de audio nunca espera: si los ajustes están ocupados los recoge
//! en el bloque siguiente.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use kira::effect::{Effect, EffectBuilder};
use kira::info::Info;
use kira::Frame;

use super::cadena::{Cadena, Compilada, Procesador};

const FUNDIDO_SEG: f32 = 0.06;
/// Cuánto audio se guarda para los medidores: más de los 400 ms que pide la
/// sonoridad momentánea, hasta a 48 kHz.
pub const VENTANA: usize = 20_480;
/// Lo que tarda en asentarse el volumen igualado.
const IGUALAR_SEG: f32 = 1.5;

/// Lo que la persona tiene puesto, aunque ahora suene otra cosa.
#[derive(Clone, Default)]
struct Propio {
    cadena: Cadena,
    encendido: bool,
    igualar: bool,
}

/// Lo que comparten la aplicación y el hilo de audio.
pub struct Mando {
    /// Lo de la persona, y si ahora manda una cadena prestada.
    propio: Mutex<(Propio, bool)>,
    encendido: AtomicBool,
    /// Si está puesto el ecualizador de diez bandas: los dos a la vez se sumarían.
    sencillo: AtomicBool,
    version: AtomicU64,
    ajustes: Mutex<Compilada>,
    /// Que lo tratado suene igual de fuerte que el original.
    igualar: AtomicBool,
    tasa: AtomicU32,
    /// Si alguien mira los medidores: sin nadie delante no se copia nada.
    mirando: AtomicBool,
    escritura: AtomicU64,
    anillo: Box<[AtomicU32]>,
}

impl Default for Mando {
    fn default() -> Self {
        Self {
            propio: Mutex::default(),
            encendido: AtomicBool::new(false),
            sencillo: AtomicBool::new(false),
            version: AtomicU64::new(0),
            ajustes: Mutex::new(Cadena::default().compilada()),
            igualar: AtomicBool::new(false),
            tasa: AtomicU32::new(44_100),
            mirando: AtomicBool::new(false),
            escritura: AtomicU64::new(0),
            anillo: (0..VENTANA * 4).map(|_| AtomicU32::new(0)).collect(),
        }
    }
}

impl Mando {
    /// Cambia lo de la persona; con una cadena prestada, se oirá al devolverla.
    fn cambiar(&self, que: impl FnOnce(&mut Propio), oir: impl FnOnce(&Self, &Propio)) {
        let mut g = self
            .propio
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        que(&mut g.0);
        if !g.1 {
            oir(self, &g.0);
        }
    }

    fn cargar(&self, cadena: Cadena) {
        *self
            .ajustes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = cadena.compilada();
        self.version.fetch_add(1, Ordering::Release);
    }

    pub fn fijar(&self, cadena: Cadena) {
        self.cambiar(|p| p.cadena = cadena, |s, p| s.cargar(p.cadena.clone()));
    }

    pub fn encender(&self, si: bool) {
        self.cambiar(
            |p| p.encendido = si,
            |s, _| s.encendido.store(si, Ordering::Release),
        );
    }

    /// Si la persona tiene encendida la mejora, aunque ahora suene otra cosa.
    #[must_use]
    pub fn en_uso(&self) -> bool {
        self.propio
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0
            .encendido
    }

    /// Lo dice el reproductor al poner o quitar el ecualizador de diez bandas.
    pub fn con_sencillo(&self, si: bool) {
        self.sencillo.store(si, Ordering::Release);
    }

    #[must_use]
    pub fn hay_sencillo(&self) -> bool {
        self.sencillo.load(Ordering::Acquire)
    }

    pub fn igualar(&self, si: bool) {
        self.cambiar(
            |p| p.igualar = si,
            |s, _| s.igualar.store(si, Ordering::Relaxed),
        );
    }

    /// Pone otra cadena por un rato (la sala de un concierto). Lo de la persona
    /// no se pierde: lo que cambie mientras tanto espera a [`Mando::devolver`].
    pub fn prestar(&self, cadena: Cadena) {
        self.propio
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .1 = true;
        self.cargar(cadena);
        self.igualar.store(false, Ordering::Relaxed);
        self.encendido.store(true, Ordering::Release);
    }

    /// Vuelve a lo de la persona.
    pub fn devolver(&self) {
        let mut g = self
            .propio
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !std::mem::take(&mut g.1) {
            return;
        }
        self.cargar(g.0.cadena.clone());
        self.igualar.store(g.0.igualar, Ordering::Relaxed);
        self.encendido.store(g.0.encendido, Ordering::Release);
    }

    pub fn mirar(&self, si: bool) {
        self.mirando.store(si, Ordering::Relaxed);
    }

    #[must_use]
    pub fn tasa(&self) -> u32 {
        self.tasa.load(Ordering::Relaxed)
    }

    /// Lo último que sonó por cada canal, de más viejo a más nuevo.
    #[must_use]
    pub fn ventana(&self) -> (Vec<f32>, Vec<f32>) {
        let fin = self.escritura.load(Ordering::Acquire) as usize;
        let n = self.anillo.len() / 2;
        let leer = |canal: usize| {
            (0..VENTANA)
                .map(|i| {
                    let p = (fin + n - VENTANA + i) % n;
                    f32::from_bits(self.anillo[p * 2 + canal].load(Ordering::Relaxed))
                })
                .collect()
        };
        (leer(0), leer(1))
    }
}

/// El mando del motor que suena.
pub fn compartido() -> Arc<Mando> {
    static M: std::sync::OnceLock<Arc<Mando>> = std::sync::OnceLock::new();
    Arc::clone(M.get_or_init(Arc::default))
}

pub struct EnVivo {
    pub mando: Arc<Mando>,
}

impl EffectBuilder for EnVivo {
    type Handle = ();

    fn build(self) -> (Box<dyn Effect>, ()) {
        (Box::new(EfectoEnVivo::nuevo(self.mando, 44_100)), ())
    }
}

struct EfectoEnVivo {
    mando: Arc<Mando>,
    procesador: Procesador,
    tasa: f32,
    version: u64,
    mezcla: f32,
    igual: f32,
    /// La energía reciente de lo que entra y de lo que sale.
    energia: [f32; 2],
}

impl EfectoEnVivo {
    fn nuevo(mando: Arc<Mando>, tasa: u32) -> Self {
        Self {
            procesador: Procesador::nuevo(Cadena::default(), tasa),
            mando,
            tasa: tasa.max(1) as f32,
            version: 0,
            mezcla: 0.0,
            igual: 1.0,
            energia: [0.0; 2],
        }
    }

    fn cambiar_tasa(&mut self, tasa: u32) {
        self.mando.tasa.store(tasa, Ordering::Relaxed);
        self.tasa = tasa.max(1) as f32;
        self.procesador = Procesador::nuevo(Cadena::default(), tasa);
        // Los ajustes se vuelven a leer con la tasa nueva.
        self.version = 0;
    }
}

impl Effect for EfectoEnVivo {
    fn init(&mut self, sample_rate: u32, _internal_buffer_size: usize) {
        self.cambiar_tasa(sample_rate);
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.cambiar_tasa(sample_rate);
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        let objetivo = if self.mando.encendido.load(Ordering::Acquire) {
            1.0
        } else {
            0.0
        };
        if objetivo > 0.0 || self.mezcla > 0.0 {
            let v = self.mando.version.load(Ordering::Acquire);
            if v != self.version {
                if let Ok(a) = self.mando.ajustes.try_lock() {
                    self.procesador.fijar(*a);
                    self.version = v;
                }
            }
            let igualar = self.mando.igualar.load(Ordering::Relaxed);
            let lento = 1.0 / (IGUALAR_SEG * self.tasa);
            let paso = 1.0 / (FUNDIDO_SEG * self.tasa);
            for f in input.iter_mut() {
                self.mezcla = if objetivo > self.mezcla {
                    (self.mezcla + paso).min(1.0)
                } else {
                    (self.mezcla - paso).max(0.0)
                };
                let y = self.procesador.muestra([f.left, f.right]);
                let nuevas = [
                    f.left * f.left + f.right * f.right,
                    y[0] * y[0] + y[1] * y[1],
                ];
                for (e, n) in self.energia.iter_mut().zip(nuevas) {
                    *e += (n - *e) * lento;
                }
                let objetivo = if igualar && self.energia[1] > 1e-7 {
                    (self.energia[0] / self.energia[1]).sqrt().clamp(0.1, 4.0)
                } else {
                    1.0
                };
                self.igual += (objetivo - self.igual) * paso * 0.2;
                f.left += (y[0] * self.igual - f.left) * self.mezcla;
                f.right += (y[1] * self.igual - f.right) * self.mezcla;
            }
        }
        if self.mando.mirando.load(Ordering::Relaxed) {
            let n = self.mando.anillo.len() / 2;
            let mut p = self.mando.escritura.load(Ordering::Relaxed) as usize;
            for f in input.iter() {
                self.mando.anillo[p * 2].store(f.left.to_bits(), Ordering::Relaxed);
                self.mando.anillo[p * 2 + 1].store(f.right.to_bits(), Ordering::Relaxed);
                p = (p + 1) % n;
            }
            self.mando.escritura.store(p as u64, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::offline;
    use crate::audio::pruebas::{ruido, wav};
    use crate::audio::PistaEnCola;

    fn sonar(preparar: impl Fn(&Mando), frames: usize) -> (Vec<f32>, Arc<Mando>) {
        let dir = std::env::temp_dir().join(format!("nb-estudio-{}", rand_nombre()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("a.wav");
        wav(&ruta, 44_100, frames, ruido(7));
        let mut m = offline::motor(44_100);
        let mando = m.estudio();
        preparar(&mando);
        m.reproducir(
            PistaEnCola {
                ficha: 1,
                ruta,
                instrumental: None,
                ganancia_db: 0.0,
                filtro: None,
            },
            0.0,
        );
        let y = offline::renderizar(&mut m, frames);
        let _ = std::fs::remove_dir_all(&dir);
        // El motor puede arrancar con un bloque de silencio de más o de menos.
        let inicio = y.iter().position(|v| *v != 0.0).unwrap_or(0) / 2 * 2;
        (y[inicio..].to_vec(), mando)
    }

    fn rand_nombre() -> u64 {
        static N: AtomicU64 = AtomicU64::new(0);
        u64::from(std::process::id()) * 1000 + N.fetch_add(1, Ordering::Relaxed)
    }

    #[test]
    fn la_cadena_prestada_no_pisa_la_de_la_persona() {
        let m = Mando::default();
        let suya = Cadena {
            graves: 0.5,
            ..Cadena::default()
        };
        m.fijar(suya.clone());
        m.prestar(Cadena {
            ambiente: 0.4,
            ..Cadena::default()
        });
        assert!(m.encendido.load(Ordering::Acquire));
        let v = m.version.load(Ordering::Acquire);
        // Lo que cambie una regla mientras tanto espera.
        m.fijar(suya);
        m.encender(false);
        assert_eq!(m.version.load(Ordering::Acquire), v);
        assert!(m.encendido.load(Ordering::Acquire));
        m.devolver();
        assert!(!m.encendido.load(Ordering::Acquire));
        assert_eq!(m.version.load(Ordering::Acquire), v + 1);
        m.devolver();
        assert_eq!(m.version.load(Ordering::Acquire), v + 1, "una sola vez");
    }

    #[test]
    fn apagado_suena_igual_que_sin_estudio_aunque_tenga_ajustes() {
        let (a, _) = sonar(|_| {}, 30_000);
        let (b, _) = sonar(
            |m| {
                m.fijar(Cadena {
                    graves: 1.0,
                    entrada_db: 12.0,
                    ..Cadena::default()
                });
            },
            30_000,
        );
        assert!(a.iter().any(|v| v.abs() > 0.01));
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    }

    #[test]
    fn encendido_aplica_los_ajustes_y_los_medidores_ven_la_salida() {
        let nivel = |y: &[f32]| (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
        let (a, _) = sonar(|_| {}, 60_000);
        let (b, m) = sonar(
            |m| {
                m.mirar(true);
                m.encender(true);
                m.fijar(Cadena {
                    salida_db: -12.0,
                    ..Cadena::default()
                });
            },
            60_000,
        );
        let db = 20.0 * (nivel(&b[40_000..100_000]) / nivel(&a[40_000..100_000])).log10();
        assert!((db + 12.0).abs() < 0.3, "{db}");
        assert!(m.ventana().0.iter().any(|v| *v != 0.0));
    }

    #[test]
    fn al_igualar_suena_tan_fuerte_como_el_original() {
        let nivel = |y: &[f32]| (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
        let (a, _) = sonar(|_| {}, 300_000);
        let (b, _) = sonar(
            |m| {
                m.encender(true);
                m.igualar(true);
                m.fijar(Cadena {
                    salida_db: -9.0,
                    ..Cadena::default()
                });
            },
            300_000,
        );
        let db = 20.0 * (nivel(&b[400_000..560_000]) / nivel(&a[400_000..560_000])).log10();
        assert!(db.abs() < 0.5, "{db}");
    }
}
