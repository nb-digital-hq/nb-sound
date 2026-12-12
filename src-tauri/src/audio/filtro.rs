//! El filtro del Modo seguro en el motor (ADR-020).
//!
//! Los intervalos que hay que tapar se calculan fuera, antes de que suene la
//! pista (`modo_seguro`), y llegan aquí ya en frames de la pista. En el hilo de
//! audio solo se mira si el frame que sale cae dentro de uno y se aplica una
//! **envolvente de ganancia** con rampas cortas, para que no haya clics: no hay
//! inferencia, ni base, ni red, ni temporizadores, ni memoria nueva. La
//! posición es la de la fuente, frame a frame, así que no hay deriva ni con
//! búsquedas, ni con pausas, ni a velocidad distinta de la nominal.
//!
//! * **Silencio:** la ganancia baja a 0.
//! * **Atenuar:** baja a la ganancia elegida.
//! * **Pitido:** baja a 0 y entra un tono de 1 kHz a -18 dBFS por la misma
//!   rampa: nunca suma más que lo que sonaba ni revela lo tapado.
//!
//! Con el karaoke sonando, el instrumental solo se tapa si el ajuste lo pide
//! (estricto): la separación puede dejar restos de voz.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Los intervalos de una pista, en frames a su tasa: `[inicio, fin)`, ordenados
/// y sin solaparse.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Intervalos {
    pub frames: Vec<(u64, u64)>,
}

impl Intervalos {
    /// Desde milisegundos, a la tasa de la pista.
    #[must_use]
    pub fn desde_ms(ms: &[(u32, u32)], tasa: u32) -> Self {
        let f = |m: u32| u64::from(m) * u64::from(tasa) / 1000;
        let mut frames: Vec<(u64, u64)> = ms
            .iter()
            .filter(|(a, b)| b > a)
            .map(|(a, b)| (f(*a), f(*b)))
            .collect();
        frames.sort_unstable();
        // Unidos si se tocan: la fuente avanza con un solo cursor.
        let mut unidos: Vec<(u64, u64)> = Vec::with_capacity(frames.len());
        for (a, b) in frames {
            match unidos.last_mut() {
                Some(u) if a <= u.1 => u.1 = u.1.max(b),
                _ => unidos.push((a, b)),
            }
        }
        Self { frames: unidos }
    }
}

/// El efecto elegido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Efecto {
    Silencio = 0,
    Atenuar = 1,
    Pitido = 2,
}

/// Lo que el resto del motor cambia sin cerrojos.
#[derive(Debug)]
pub struct Ajustes {
    pub activo: AtomicBool,
    efecto: AtomicU32,
    /// Ganancia lineal al atenuar, en bits de `f32`.
    ganancia: AtomicU32,
    pub sobre_instrumental: AtomicBool,
    /// Si la pista tiene instrumental, sonarlo durante lo tapado en lugar del
    /// efecto.
    pub usar_instrumental: AtomicBool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            activo: AtomicBool::new(false),
            efecto: AtomicU32::new(Efecto::Silencio as u32),
            ganancia: AtomicU32::new(0.1f32.to_bits()),
            sobre_instrumental: AtomicBool::new(false),
            usar_instrumental: AtomicBool::new(false),
        }
    }
}

impl Ajustes {
    pub fn fijar(
        &self,
        activo: bool,
        efecto: Efecto,
        atenuacion_db: f32,
        sobre_instrumental: bool,
        usar_instrumental: bool,
    ) {
        let g = 10f32.powf(atenuacion_db.clamp(-60.0, 0.0) / 20.0);
        self.efecto.store(efecto as u32, Ordering::Relaxed);
        self.ganancia.store(g.to_bits(), Ordering::Relaxed);
        self.sobre_instrumental
            .store(sobre_instrumental, Ordering::Relaxed);
        self.usar_instrumental
            .store(usar_instrumental, Ordering::Relaxed);
        self.activo.store(activo, Ordering::Release);
    }

    fn efecto(&self) -> Efecto {
        match self.efecto.load(Ordering::Relaxed) {
            1 => Efecto::Atenuar,
            2 => Efecto::Pitido,
            _ => Efecto::Silencio,
        }
    }
}

/// Duración de las rampas: más de los 5 ms en que un corte se oye como clic y
/// menos de lo que tarda en oírse el principio de una sílaba (los márgenes de
/// los intervalos ya la cubren).
pub const RAMPA_SEG: f64 = 0.008;
const PITIDO_HZ: f64 = 1000.0;
/// -18 dBFS.
const PITIDO_AMPLITUD: f32 = 0.125;

/// El estado de la envolvente en la fuente.
#[derive(Debug)]
pub struct Envolvente {
    /// Ganancia actual del original (y del instrumental en modo estricto).
    g: f32,
    cursor: usize,
    ultimo: u64,
    fase: f64,
    iniciada: bool,
}

/// Lo que hay que multiplicar a cada parte de un frame y el pitido a sumar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ganancias {
    pub original: f32,
    pub instrumental: f32,
    pub pitido: f32,
    /// Cuánto instrumental entra en lugar del original tapado.
    pub sustituto: f32,
}

impl Ganancias {
    pub const NEUTRAS: Self = Self {
        original: 1.0,
        instrumental: 1.0,
        pitido: 0.0,
        sustituto: 0.0,
    };
}

impl Default for Envolvente {
    fn default() -> Self {
        Self {
            g: 1.0,
            cursor: 0,
            ultimo: 0,
            fase: 0.0,
            iniciada: false,
        }
    }
}

impl Envolvente {
    fn dentro(&mut self, iv: &Intervalos, frame: u64) -> bool {
        // Tras una búsqueda hacia atrás o una pista nueva, el cursor se recoloca
        // por búsqueda binaria; si no, avanza.
        if !self.iniciada || frame < self.ultimo {
            self.cursor = iv.frames.partition_point(|(_, b)| *b <= frame);
            self.iniciada = true;
        }
        self.ultimo = frame;
        while self.cursor < iv.frames.len() && iv.frames[self.cursor].1 <= frame {
            self.cursor += 1;
        }
        self.cursor < iv.frames.len() && iv.frames[self.cursor].0 <= frame
    }

    /// Una pista nueva: el cursor vuelve a buscarse.
    pub fn reiniciar(&mut self) {
        self.iniciada = false;
    }

    /// Las ganancias del frame `frame` de la pista. `hay_instrumental` dice si el
    /// bloque trae instrumental, para sonarlo en lugar del efecto si se pide.
    pub fn muestra(
        &mut self,
        ajustes: &Ajustes,
        iv: Option<&Intervalos>,
        frame: u64,
        tasa: f64,
        hay_instrumental: bool,
    ) -> Ganancias {
        let activo = ajustes.activo.load(Ordering::Relaxed);
        let tapar = activo && iv.is_some_and(|iv| self.dentro(iv, frame));
        let sustituir = hay_instrumental && ajustes.usar_instrumental.load(Ordering::Relaxed);
        let efecto = ajustes.efecto();
        let objetivo = if !tapar {
            1.0
        } else if sustituir {
            0.0
        } else if efecto == Efecto::Atenuar {
            f32::from_bits(ajustes.ganancia.load(Ordering::Relaxed))
        } else {
            0.0
        };
        let paso = (1.0 / (RAMPA_SEG * tasa).max(1.0)) as f32;
        if self.g < objetivo {
            self.g = (self.g + paso).min(objetivo);
        } else if self.g > objetivo {
            self.g = (self.g - paso).max(objetivo);
        }
        if self.g >= 1.0 {
            return Ganancias::NEUTRAS;
        }
        let pitido = if efecto == Efecto::Pitido && !sustituir {
            self.fase = (self.fase + PITIDO_HZ / tasa).fract();
            (std::f64::consts::TAU * self.fase).sin() as f32 * PITIDO_AMPLITUD * (1.0 - self.g)
        } else {
            0.0
        };
        Ganancias {
            original: self.g,
            instrumental: if ajustes.sobre_instrumental.load(Ordering::Relaxed) {
                self.g
            } else {
                1.0
            },
            pitido,
            sustituto: if sustituir { 1.0 - self.g } else { 0.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASA: f64 = 44_100.0;

    fn ajustes(efecto: Efecto) -> Ajustes {
        let a = Ajustes::default();
        a.fijar(true, efecto, -20.0, false, false);
        a
    }

    fn iv() -> Intervalos {
        Intervalos::desde_ms(&[(1000, 1500)], TASA as u32)
    }

    fn recorrer(
        e: &mut Envolvente,
        a: &Ajustes,
        iv: &Intervalos,
        desde: u64,
        hasta: u64,
    ) -> Vec<Ganancias> {
        (desde..hasta)
            .map(|f| e.muestra(a, Some(iv), f, TASA, false))
            .collect()
    }

    #[test]
    fn el_silencio_tapa_exactamente_el_intervalo_con_rampas_sin_saltos() {
        let a = ajustes(Efecto::Silencio);
        let iv = iv();
        let mut e = Envolvente::default();
        let g = recorrer(&mut e, &a, &iv, 0, 88_200);
        let original: Vec<f32> = g.iter().map(|g| g.original).collect();
        assert!(
            original[..44_100].iter().all(|g| *g == 1.0),
            "antes: intacto"
        );
        let rampa = (RAMPA_SEG * TASA) as usize + 1;
        assert!(
            original[44_100 + rampa..66_150].iter().all(|g| *g == 0.0),
            "dentro: silencio"
        );
        assert!(
            original[66_150 + rampa..].iter().all(|g| *g == 1.0),
            "después: el volumen vuelve"
        );
        // Sin clics: ningún salto entre frames mayor que un paso de rampa.
        let paso = 1.0 / (RAMPA_SEG * TASA) as f32 + 1e-6;
        assert!(original.windows(2).all(|w| (w[0] - w[1]).abs() <= paso));
    }

    #[test]
    fn atenuar_baja_a_la_ganancia_elegida() {
        let a = ajustes(Efecto::Atenuar);
        let mut e = Envolvente::default();
        let g = recorrer(&mut e, &a, &iv(), 44_100, 60_000);
        assert!((g.last().unwrap().original - 0.1).abs() < 1e-6, "-20 dB");
    }

    #[test]
    fn el_pitido_no_satura_y_solo_suena_dentro() {
        let a = ajustes(Efecto::Pitido);
        let mut e = Envolvente::default();
        let g = recorrer(&mut e, &a, &iv(), 0, 88_200);
        assert!(g[..44_100].iter().all(|g| g.pitido == 0.0));
        assert!(g.iter().all(|g| g.pitido.abs() <= PITIDO_AMPLITUD + 1e-6));
        assert!(g[50_000..60_000].iter().any(|g| g.pitido.abs() > 0.1));
        // Lo que suena es original·g + pitido: nunca más de lo que había.
        assert!(g.iter().all(|g| g.original + g.pitido.abs() <= 1.0 + 1e-6));
    }

    #[test]
    fn una_busqueda_dentro_del_intervalo_lo_tapa_al_instante_y_hacia_atras_tambien() {
        let a = ajustes(Efecto::Silencio);
        let iv = iv();
        let mut e = Envolvente::default();
        recorrer(&mut e, &a, &iv, 80_000, 80_100);
        let g = recorrer(&mut e, &a, &iv, 50_000, 50_000 + 1_000);
        assert_eq!(
            g.last().unwrap().original,
            0.0,
            "buscar hacia atrás dentro tapa"
        );
        let g = recorrer(&mut e, &a, &iv, 20_000, 21_000);
        assert_eq!(g.last().unwrap().original, 1.0);
    }

    #[test]
    fn desactivado_o_sin_intervalos_no_cambia_nada() {
        let a = Ajustes::default();
        let mut e = Envolvente::default();
        assert!(recorrer(&mut e, &a, &iv(), 0, 88_200)
            .iter()
            .all(|g| *g == Ganancias::NEUTRAS));
        let a = ajustes(Efecto::Silencio);
        let mut e = Envolvente::default();
        assert!((0..1000).all(|f| e.muestra(&a, None, f, TASA, false) == Ganancias::NEUTRAS));
    }

    #[test]
    fn el_instrumental_solo_se_tapa_en_modo_estricto() {
        let a = ajustes(Efecto::Silencio);
        let mut e = Envolvente::default();
        let g = recorrer(&mut e, &a, &iv(), 50_000, 51_000);
        assert_eq!(g.last().unwrap().instrumental, 1.0);
        a.fijar(true, Efecto::Silencio, -20.0, true, false);
        let g = recorrer(&mut e, &a, &iv(), 51_000, 52_000);
        assert_eq!(g.last().unwrap().instrumental, 0.0);
    }

    #[test]
    fn con_instrumental_preparado_suena_el_instrumental_en_lugar_del_efecto() {
        let a = ajustes(Efecto::Pitido);
        a.fijar(true, Efecto::Pitido, -20.0, false, true);
        let iv = iv();
        let mut e = Envolvente::default();
        let g: Vec<Ganancias> = (44_100..60_000)
            .map(|f| e.muestra(&a, Some(&iv), f, TASA, true))
            .collect();
        let fin = g.last().unwrap();
        assert_eq!((fin.original, fin.sustituto, fin.pitido), (0.0, 1.0, 0.0));
        // Sin instrumental en la pista, el efecto básico.
        let mut e = Envolvente::default();
        let g: Vec<Ganancias> = (44_100..60_000)
            .map(|f| e.muestra(&a, Some(&iv), f, TASA, false))
            .collect();
        assert_eq!(g.last().unwrap().sustituto, 0.0);
        assert!(g.iter().any(|g| g.pitido != 0.0));
    }

    #[test]
    fn los_intervalos_se_ordenan_y_se_unen() {
        let iv = Intervalos::desde_ms(
            &[(2000, 2500), (1000, 1200), (1100, 1300), (3000, 2900)],
            1000,
        );
        assert_eq!(iv.frames, vec![(1000, 1300), (2000, 2500)]);
    }
}
