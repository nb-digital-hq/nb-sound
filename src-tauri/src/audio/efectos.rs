//! Dos efectos de la versión 1.1 (ADR-021): la transposición de tono del
//! karaoke y el color acústico de cada emisora.
//!
//! Los dos cumplen la regla del motor (ADR-003): **en reposo son la identidad
//! exacta**. Con 0 semitonos o sin color, `process` no toca ninguna muestra; al
//! activarlos o quitarlos, un fundido corto entre la señal seca y la tratada
//! evita el clic y, al terminar el fundido de salida, se vuelve al camino exacto.

use std::f32::consts::PI;
use std::sync::atomic::{AtomicI32, AtomicU8, Ordering};
use std::sync::Arc;

use kira::effect::{Effect, EffectBuilder};
use kira::info::Info;
use kira::Frame;

/// Duración de los fundidos entre seco y tratado.
const FUNDIDO_SEG: f32 = 0.08;

// --- Tono -----------------------------------------------------------------------

/// Hasta dónde se transpone: más allá la voz deja de sonar a voz.
pub const SEMITONOS_MAX: i32 = 6;

/// El mando del tono, compartido con el motor: semitonos por cien.
#[derive(Default)]
pub struct MandoTono {
    pub centesimas: AtomicI32,
}

impl MandoTono {
    pub fn fijar(&self, semitonos: f32) {
        let s = semitonos.clamp(-(SEMITONOS_MAX as f32), SEMITONOS_MAX as f32);
        self.centesimas
            .store((s * 100.0).round() as i32, Ordering::Relaxed);
    }

    #[must_use]
    pub fn semitonos(&self) -> f32 {
        self.centesimas.load(Ordering::Relaxed) as f32 / 100.0
    }
}

pub struct Tono {
    pub mando: Arc<MandoTono>,
}

impl EffectBuilder for Tono {
    type Handle = ();

    fn build(self) -> (Box<dyn Effect>, ()) {
        (Box::new(EfectoTono::nuevo(self.mando, 44_100)), ())
    }
}

/// Transposición por línea de retardo con dos lecturas a media ventana y
/// ventanas de Hann complementarias: sin latencia de análisis y sin FFT, que en
/// el hilo de audio importa. Se probó un vocoder de fase: suena mejor en
/// instrumentos sostenidos, pero añade 46 ms de latencia y un coste que no cabe
/// junto al karaoke en equipos modestos.
pub struct EfectoTono {
    mando: Arc<MandoTono>,
    tasa: f32,
    linea: Vec<Frame>,
    escritura: usize,
    fase: f32,
    ventana: f32,
    mezcla: f32,
    razon: f32,
}

const LINEA: usize = 1 << 14;

impl EfectoTono {
    #[must_use]
    pub fn nuevo(mando: Arc<MandoTono>, tasa: u32) -> Self {
        let mut e = Self {
            mando,
            tasa: tasa as f32,
            linea: vec![Frame::ZERO; LINEA],
            escritura: 0,
            fase: 0.0,
            ventana: 0.0,
            mezcla: 0.0,
            razon: 1.0,
        };
        e.ajustar_tasa(tasa);
        e
    }

    fn ajustar_tasa(&mut self, tasa: u32) {
        self.tasa = tasa.max(1) as f32;
        self.ventana = (self.tasa * 0.05).min((LINEA / 2) as f32);
    }

    fn leer(&self, retardo: f32) -> Frame {
        let pos = self.escritura as f32 - retardo;
        let pos = pos.rem_euclid(LINEA as f32);
        let i = pos as usize % LINEA;
        let j = (i + 1) % LINEA;
        let t = pos.fract();
        self.linea[i] + (self.linea[j] - self.linea[i]) * t
    }

    /// Procesa un frame. Público para las pruebas sin Kira.
    pub fn frame(&mut self, entrada: Frame) -> Frame {
        self.linea[self.escritura] = entrada;
        self.escritura = (self.escritura + 1) % LINEA;
        // La fase avanza (1 - razón) por muestra: subir el tono acorta el retardo.
        self.fase = (self.fase + (1.0 - self.razon)).rem_euclid(self.ventana);
        let a = self.fase;
        let b = (self.fase + self.ventana * 0.5).rem_euclid(self.ventana);
        let ga = (PI * a / self.ventana).sin().powi(2);
        let gb = 1.0 - ga;
        let tratada = self.leer(a + 1.0) * ga + self.leer(b + 1.0) * gb;
        entrada + (tratada - entrada) * self.mezcla
    }
}

impl Effect for EfectoTono {
    fn init(&mut self, sample_rate: u32, _internal_buffer_size: usize) {
        self.ajustar_tasa(sample_rate);
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.ajustar_tasa(sample_rate);
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        let semitonos = self.mando.semitonos();
        let objetivo = if semitonos == 0.0 { 0.0 } else { 1.0 };
        if objetivo == 0.0 && self.mezcla == 0.0 {
            // En reposo: la identidad exacta. La línea se sigue llenando para que
            // encender el efecto no empiece con silencio.
            for f in input.iter() {
                self.linea[self.escritura] = *f;
                self.escritura = (self.escritura + 1) % LINEA;
            }
            return;
        }
        if semitonos != 0.0 {
            self.razon = 2f32.powf(semitonos / 12.0);
        }
        let paso = 1.0 / (FUNDIDO_SEG * self.tasa);
        for f in input.iter_mut() {
            self.mezcla = if objetivo > self.mezcla {
                (self.mezcla + paso).min(1.0)
            } else {
                (self.mezcla - paso).max(0.0)
            };
            *f = self.frame(*f);
        }
    }
}

// --- Color acústico ---------------------------------------------------------------

/// El color de una emisora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Color {
    #[default]
    Ninguno = 0,
    /// Graves un poco arriba y agudos suaves.
    Calida = 1,
    /// Compresión de emisora comercial y presencia.
    Broadcast = 2,
    /// Banda estrecha y una saturación muy leve.
    Vinilo = 3,
}

impl Color {
    #[must_use]
    pub fn desde(v: u8) -> Self {
        match v {
            1 => Self::Calida,
            2 => Self::Broadcast,
            3 => Self::Vinilo,
            _ => Self::Ninguno,
        }
    }

    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Ninguno => "ninguno",
            Self::Calida => "calida",
            Self::Broadcast => "broadcast",
            Self::Vinilo => "vinilo",
        }
    }

    #[must_use]
    pub fn desde_clave(c: &str) -> Self {
        match c {
            "calida" => Self::Calida,
            "broadcast" => Self::Broadcast,
            "vinilo" => Self::Vinilo,
            _ => Self::Ninguno,
        }
    }
}

#[derive(Default)]
pub struct MandoColor {
    pub color: AtomicU8,
}

impl MandoColor {
    pub fn fijar(&self, c: Color) {
        self.color.store(c as u8, Ordering::Relaxed);
    }
}

/// Un biquad de la receta de RBJ, en forma directa transpuesta II.
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: [f32; 2],
    z2: [f32; 2],
}

enum Forma {
    EstanteGraves,
    EstanteAgudos,
    Campana,
    PasaAltos,
    PasaBajos,
}

impl Biquad {
    fn nuevo(forma: &Forma, tasa: f32, hz: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * (hz / tasa).min(0.49);
        let (s, c) = w.sin_cos();
        let alfa = s / (2.0 * q);
        let (b0, b1, b2, a0, a1, a2) = match forma {
            Forma::EstanteGraves => {
                let r = 2.0 * a.sqrt() * alfa;
                (
                    a * ((a + 1.0) - (a - 1.0) * c + r),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                    a * ((a + 1.0) - (a - 1.0) * c - r),
                    (a + 1.0) + (a - 1.0) * c + r,
                    -2.0 * ((a - 1.0) + (a + 1.0) * c),
                    (a + 1.0) + (a - 1.0) * c - r,
                )
            }
            Forma::EstanteAgudos => {
                let r = 2.0 * a.sqrt() * alfa;
                (
                    a * ((a + 1.0) + (a - 1.0) * c + r),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                    a * ((a + 1.0) + (a - 1.0) * c - r),
                    (a + 1.0) - (a - 1.0) * c + r,
                    2.0 * ((a - 1.0) - (a + 1.0) * c),
                    (a + 1.0) - (a - 1.0) * c - r,
                )
            }
            Forma::Campana => (
                1.0 + alfa * a,
                -2.0 * c,
                1.0 - alfa * a,
                1.0 + alfa / a,
                -2.0 * c,
                1.0 - alfa / a,
            ),
            Forma::PasaAltos => (
                (1.0 + c) / 2.0,
                -(1.0 + c),
                (1.0 + c) / 2.0,
                1.0 + alfa,
                -2.0 * c,
                1.0 - alfa,
            ),
            Forma::PasaBajos => (
                (1.0 - c) / 2.0,
                1.0 - c,
                (1.0 - c) / 2.0,
                1.0 + alfa,
                -2.0 * c,
                1.0 - alfa,
            ),
        };
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            ..Self::default()
        }
    }

    fn canal(&mut self, x: f32, k: usize) -> f32 {
        let y = self.b0 * x + self.z1[k];
        self.z1[k] = self.b1 * x - self.a1 * y + self.z2[k];
        self.z2[k] = self.b2 * x - self.a2 * y;
        y
    }

    fn frame(&mut self, f: Frame) -> Frame {
        Frame::new(self.canal(f.left, 0), self.canal(f.right, 1))
    }
}

pub struct Coloracion {
    pub mando: Arc<MandoColor>,
}

impl EffectBuilder for Coloracion {
    type Handle = ();

    fn build(self) -> (Box<dyn Effect>, ()) {
        (Box::new(EfectoColor::nuevo(self.mando, 44_100)), ())
    }
}

pub struct EfectoColor {
    mando: Arc<MandoColor>,
    tasa: f32,
    activo: Color,
    filtros: Vec<Biquad>,
    envolvente: f32,
    mezcla: f32,
}

impl EfectoColor {
    #[must_use]
    pub fn nuevo(mando: Arc<MandoColor>, tasa: u32) -> Self {
        Self {
            mando,
            tasa: tasa.max(1) as f32,
            activo: Color::Ninguno,
            filtros: Vec::new(),
            envolvente: 0.0,
            mezcla: 0.0,
        }
    }

    fn preparar(&mut self, color: Color) {
        let t = self.tasa;
        self.filtros = match color {
            Color::Ninguno => Vec::new(),
            Color::Calida => vec![
                Biquad::nuevo(&Forma::EstanteGraves, t, 180.0, 2.5, 0.7),
                Biquad::nuevo(&Forma::EstanteAgudos, t, 7_000.0, -2.0, 0.7),
            ],
            Color::Broadcast => vec![
                Biquad::nuevo(&Forma::EstanteGraves, t, 100.0, 1.5, 0.7),
                Biquad::nuevo(&Forma::Campana, t, 3_000.0, 1.5, 0.9),
            ],
            Color::Vinilo => vec![
                Biquad::nuevo(&Forma::PasaAltos, t, 35.0, 0.0, 0.707),
                Biquad::nuevo(&Forma::PasaBajos, t, 11_000.0, 0.0, 0.707),
                Biquad::nuevo(&Forma::EstanteGraves, t, 250.0, 1.0, 0.7),
            ],
        };
        self.activo = color;
    }

    /// Procesa un frame con el color activo.
    pub fn frame(&mut self, entrada: Frame) -> Frame {
        let mut f = entrada;
        for b in &mut self.filtros {
            f = b.frame(f);
        }
        match self.activo {
            Color::Broadcast => {
                // Compresor de 3:1 por encima de −20 dBFS con ganancia de
                // compensación: el «empuje» de una emisora comercial.
                let nivel = f.left.abs().max(f.right.abs());
                let coef = if nivel > self.envolvente {
                    1.0 - (-1.0 / (0.010 * self.tasa)).exp()
                } else {
                    1.0 - (-1.0 / (0.150 * self.tasa)).exp()
                };
                self.envolvente += (nivel - self.envolvente) * coef;
                let db = 20.0 * self.envolvente.max(1e-6).log10();
                let exceso = (db + 20.0).max(0.0);
                let reduccion = exceso - exceso / 3.0;
                f * 10f32.powf((4.0 - reduccion) / 20.0)
            }
            Color::Vinilo => {
                let s = |x: f32| (x * 1.2).tanh() / 1.2f32.tanh();
                Frame::new(s(f.left), s(f.right))
            }
            _ => f,
        }
    }
}

impl Effect for EfectoColor {
    fn init(&mut self, sample_rate: u32, _internal_buffer_size: usize) {
        self.tasa = sample_rate.max(1) as f32;
        let c = self.activo;
        self.preparar(c);
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.init(sample_rate, 0);
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        let pedido = Color::desde(self.mando.color.load(Ordering::Relaxed));
        if pedido == Color::Ninguno && self.mezcla == 0.0 {
            if self.activo != Color::Ninguno {
                self.preparar(Color::Ninguno);
            }
            return;
        }
        // Cambiar de un color a otro pasa por seco: primero se apaga el actual.
        let objetivo = if pedido == self.activo { 1.0 } else { 0.0 };
        if self.mezcla == 0.0 && pedido != self.activo {
            self.preparar(pedido);
        }
        let paso = 1.0 / (FUNDIDO_SEG * self.tasa);
        for f in input.iter_mut() {
            self.mezcla = if objetivo > self.mezcla {
                (self.mezcla + paso).min(1.0)
            } else {
                (self.mezcla - paso).max(0.0)
            };
            let tratada = self.frame(*f);
            *f = *f + (tratada - *f) * self.mezcla;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn seno(hz: f32, tasa: f32, n: usize) -> Vec<Frame> {
        (0..n)
            .map(|i| Frame::from_mono((2.0 * PI * hz * i as f32 / tasa).sin() * 0.5))
            .collect()
    }

    /// Frecuencia dominante por cruces por cero.
    fn frecuencia(x: &[Frame], tasa: f32) -> f32 {
        let cruces = x
            .windows(2)
            .filter(|w| w[0].left <= 0.0 && w[1].left > 0.0)
            .count();
        cruces as f32 * tasa / x.len() as f32
    }

    fn info_falsa() -> Info<'static> {
        kira::info::MockInfoBuilder::new().build()
    }

    #[test]
    fn el_tono_a_cero_es_la_identidad_exacta() {
        let mando = Arc::new(MandoTono::default());
        let mut e = EfectoTono::nuevo(Arc::clone(&mando), 44_100);
        let original = seno(440.0, 44_100.0, 4096);
        let mut x = original.clone();
        e.process(&mut x, 1.0 / 44_100.0, &info_falsa());
        for (a, b) in x.iter().zip(&original) {
            assert_eq!(a.left.to_bits(), b.left.to_bits());
        }
    }

    #[test]
    fn subir_un_tono_sube_la_frecuencia_en_la_razon_pedida() {
        let mando = Arc::new(MandoTono::default());
        mando.fijar(2.0);
        let mut e = EfectoTono::nuevo(Arc::clone(&mando), 44_100);
        let mut x = seno(440.0, 44_100.0, 44_100);
        e.process(&mut x, 1.0 / 44_100.0, &info_falsa());
        let f = frecuencia(&x[22_050..], 44_100.0);
        let esperada = 440.0 * 2f32.powf(2.0 / 12.0);
        assert!((f - esperada).abs() < 15.0, "{f} frente a {esperada}");
    }

    #[test]
    fn sin_color_es_la_identidad_exacta_y_con_color_cambia() {
        let mando = Arc::new(MandoColor::default());
        let mut e = EfectoColor::nuevo(Arc::clone(&mando), 44_100);
        let original = seno(100.0, 44_100.0, 8192);
        let mut x = original.clone();
        e.process(&mut x, 1.0 / 44_100.0, &info_falsa());
        assert!(x
            .iter()
            .zip(&original)
            .all(|(a, b)| a.left.to_bits() == b.left.to_bits()));
        mando.fijar(Color::Calida);
        let mut y = original.clone();
        e.process(&mut y, 1.0 / 44_100.0, &info_falsa());
        e.process(&mut y, 1.0 / 44_100.0, &info_falsa());
        let energia = |v: &[Frame]| v.iter().map(|f| f.left * f.left).sum::<f32>();
        assert!(energia(&y[4096..]) > energia(&original[4096..]));
    }

    #[test]
    fn las_claves_de_color_van_y_vuelven() {
        for c in [
            Color::Ninguno,
            Color::Calida,
            Color::Broadcast,
            Color::Vinilo,
        ] {
            assert_eq!(Color::desde_clave(c.clave()), c);
            assert_eq!(Color::desde(c as u8), c);
        }
    }
}
