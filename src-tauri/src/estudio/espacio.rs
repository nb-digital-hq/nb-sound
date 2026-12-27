//! La música alrededor de quien escucha con auriculares.
//!
//! No se usan mediciones de cabezas ajenas: se calcula el modelo de cabeza
//! esférica de Brown y Duda (1998). Un sonido a un lado llega más tarde al otro
//! oído (Woodworth) y con menos agudos, por la sombra de la cabeza; los pliegues
//! de la oreja añaden ecos de microsegundos que distinguen delante de detrás.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::cadena::ModoEspacio;
use super::filtros::Linea;

/// Radio medio de una cabeza, en metros, y velocidad del sonido.
const RADIO: f32 = 0.0875;
const SONIDO: f32 = 343.0;
/// Los altavoces virtuales: el triángulo equilátero de un estudio.
const ALTAVOZ: f32 = PI / 6.0;

/// Un oído escuchando una fuente en un ángulo.
struct Oido {
    linea: Linea,
    x1: f32,
    y1: f32,
    retardo: f32,
    alfa: f32,
    /// Cuánto queda de los agudos por estar detrás.
    detras: f32,
    lp: f32,
}

impl Oido {
    fn nuevo(tasa: f32) -> Self {
        Self {
            linea: Linea::nueva((tasa * 0.002) as usize),
            x1: 0.0,
            y1: 0.0,
            retardo: 0.0,
            alfa: 1.0,
            detras: 0.0,
            lp: 0.0,
        }
    }

    /// Coloca la fuente en `azimut` (0 delante, positivo a la derecha) para el
    /// oído que está en `oido` (±90 grados).
    fn colocar(&mut self, azimut: f32, oido: f32, tasa: f32) {
        let mut inc = (azimut - oido).rem_euclid(TAU);
        if inc > PI {
            inc = TAU - inc;
        }
        let seg = if inc < FRAC_PI_2 {
            RADIO / SONIDO * (1.0 - inc.cos())
        } else {
            RADIO / SONIDO * (1.0 + inc - FRAC_PI_2)
        };
        self.retardo = seg * tasa;
        // De 2 (el oído que da a la fuente) a 0,1 (el de la sombra).
        self.alfa = 1.05 + 0.95 * (inc / 2.618 * PI).min(PI).cos();
        self.detras = (-azimut.cos()).max(0.0) * 0.45;
    }

    #[inline]
    fn muestra(&mut self, x: f32, tasa: f32) -> f32 {
        self.linea.meter(x);
        let x = self.linea.hace_fraccion(self.retardo);
        // La sombra: un polo y un cero, por la transformada bilineal.
        let w = 2.0 * SONIDO / RADIO;
        let k = 2.0 * tasa;
        let (b0, b1) = (w + self.alfa * k, w - self.alfa * k);
        let (a0, a1) = (w + k, w - k);
        let y = (b0 * x + b1 * self.x1 - a1 * self.y1) / a0;
        self.x1 = x;
        self.y1 = y;
        self.lp += (y - self.lp) * 0.35;
        let y = y + (self.lp - y) * self.detras;
        // Dos ecos del pabellón, a 0,1 y 0,25 ms.
        y + 0.18 * self.linea.hace_fraccion(self.retardo + tasa * 0.0001)
            - 0.12 * self.linea.hace_fraccion(self.retardo + tasa * 0.000_25)
    }
}

pub struct Espacio {
    tasa: f32,
    modo: ModoEspacio,
    siguiente: ModoEspacio,
    /// 1 con el modo sonando del todo; baja a 0 para cambiar a otro.
    mezcla: f32,
    /// Cada fuente (izquierda, derecha) en cada oído.
    oidos: [[Oido; 2]; 2],
    cruz: [Linea; 2],
    cruz_lp: [f32; 2],
    paredes: [Linea; 2],
    vuelta: f32,
    n: usize,
}

impl Espacio {
    #[must_use]
    pub fn nuevo(modo: ModoEspacio, tasa: f32) -> Self {
        let mut e = Self {
            tasa,
            modo,
            siguiente: modo,
            mezcla: if modo == ModoEspacio::Apagado {
                0.0
            } else {
                1.0
            },
            oidos: std::array::from_fn(|_| std::array::from_fn(|_| Oido::nuevo(tasa))),
            cruz: std::array::from_fn(|_| Linea::nueva((tasa * 0.001) as usize)),
            cruz_lp: [0.0; 2],
            paredes: std::array::from_fn(|_| Linea::nueva((tasa * 0.05) as usize)),
            vuelta: 0.0,
            n: 0,
        };
        e.colocar();
        e
    }

    pub fn fijar(&mut self, modo: ModoEspacio) {
        self.siguiente = modo;
    }

    fn colocar(&mut self) {
        let centro = if self.modo == ModoEspacio::Giro {
            self.vuelta * TAU
        } else {
            0.0
        };
        // Al girar, los dos canales van juntos y casi en el mismo punto: separados,
        // la voz se partiría en dos.
        let abre = if self.modo == ModoEspacio::Giro {
            0.2
        } else {
            ALTAVOZ
        };
        for (f, lado) in self.oidos.iter_mut().zip([-1.0, 1.0]) {
            for (o, oido) in f.iter_mut().zip([-FRAC_PI_2, FRAC_PI_2]) {
                o.colocar(centro + lado * abre, oido, self.tasa);
            }
        }
    }

    #[inline]
    pub fn muestra(&mut self, x: [f32; 2], cantidad: f32, vpm: f32) -> [f32; 2] {
        if self.modo != self.siguiente {
            self.mezcla -= 1.0 / (0.03 * self.tasa);
            if self.mezcla <= 0.0 {
                self.mezcla = 0.0;
                self.modo = self.siguiente;
                self.colocar();
            }
        } else if self.modo != ModoEspacio::Apagado && self.mezcla < 1.0 {
            self.mezcla = (self.mezcla + 1.0 / (0.03 * self.tasa)).min(1.0);
        }
        if self.modo == ModoEspacio::Apagado {
            return x;
        }
        let y = match self.modo {
            ModoEspacio::Cruzado => {
                let mut y = [0.0; 2];
                for k in 0..2 {
                    self.cruz[k].meter(x[k]);
                }
                for k in 0..2 {
                    let otro = self.cruz[1 - k].hace_fraccion(self.tasa * 0.000_3);
                    // Al otro oído solo llega con fuerza lo que rodea la cabeza.
                    let a = 1.0 - (-TAU * 750.0 / self.tasa).exp();
                    self.cruz_lp[k] += (otro - self.cruz_lp[k]) * a;
                    y[k] = (x[k] + self.cruz_lp[k] * 0.5) * 0.78;
                }
                y
            }
            _ => {
                if self.modo == ModoEspacio::Giro {
                    self.vuelta = (self.vuelta + vpm / 60.0 / self.tasa).fract();
                    if self.n.is_multiple_of(32) {
                        self.colocar();
                    }
                    self.n = self.n.wrapping_add(1);
                }
                let mut y = [0.0; 2];
                for (f, x) in self.oidos.iter_mut().zip(x) {
                    for (o, y) in f.iter_mut().zip(&mut y) {
                        *y += o.muestra(x, self.tasa);
                    }
                }
                // Las primeras paredes: sin ellas, el sonido se queda dentro de la
                // cabeza por bien colocado que esté.
                for k in 0..2 {
                    self.paredes[k].meter(x[k]);
                }
                for k in 0..2 {
                    let (a, b) = (&self.paredes[k], &self.paredes[1 - k]);
                    let ms = self.tasa * 0.001;
                    y[k] = (y[k]
                        + 0.16 * a.hace((9.1 * ms) as usize)
                        + 0.13 * b.hace((13.7 * ms) as usize)
                        + 0.09 * a.hace((21.3 * ms) as usize)
                        + 0.07 * b.hace((29.9 * ms) as usize))
                        * 0.52;
                }
                y
            }
        };
        let m = self.mezcla * cantidad;
        [x[0] + (y[0] - x[0]) * m, x[1] + (y[1] - x[1]) * m]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f32 = 48_000.0;

    fn energia(azimut: f32, hz: f32) -> [f32; 2] {
        let mut o = [Oido::nuevo(T), Oido::nuevo(T)];
        o[0].colocar(azimut, -FRAC_PI_2, T);
        o[1].colocar(azimut, FRAC_PI_2, T);
        let mut e = [0.0; 2];
        for i in 0..9600 {
            let x = (TAU * hz * i as f32 / T).sin();
            for (o, e) in o.iter_mut().zip(&mut e) {
                *e += o.muestra(x, T).powi(2);
            }
        }
        e
    }

    #[test]
    fn un_sonido_a_la_derecha_llega_antes_y_mas_brillante_a_la_derecha() {
        let mut izq = Oido::nuevo(T);
        let mut der = Oido::nuevo(T);
        izq.colocar(FRAC_PI_2, -FRAC_PI_2, T);
        der.colocar(FRAC_PI_2, FRAC_PI_2, T);
        // Unos 0,65 ms entre oídos, lo que mide una cabeza real.
        let ms = (izq.retardo - der.retardo) / T * 1000.0;
        assert!((0.55..0.75).contains(&ms), "{ms}");
        let agudos = energia(FRAC_PI_2, 8000.0);
        let graves = energia(FRAC_PI_2, 100.0);
        assert!(agudos[1] / agudos[0] > 20.0);
        assert!(graves[1] / graves[0] < 2.0);
    }

    #[test]
    fn de_frente_los_dos_oidos_oyen_lo_mismo() {
        let e = energia(0.0, 3000.0);
        assert!((e[0] / e[1] - 1.0).abs() < 1e-3);
    }

    #[test]
    fn el_giro_pasa_por_los_dos_lados() {
        let mut e = Espacio::nuevo(ModoEspacio::Giro, T);
        let mut lados = [0u32; 2];
        for v in 0..20 {
            let mut s = [0.0f32; 2];
            for i in 0..12_000 {
                let x = (TAU * 2000.0 * i as f32 / T).sin();
                let y = e.muestra([x, x], 1.0, 12.0);
                s[0] += y[0] * y[0];
                s[1] += y[1] * y[1];
            }
            let _ = v;
            lados[usize::from(s[1] > s[0])] += 1;
        }
        assert!(lados[0] >= 8 && lados[1] >= 8, "{lados:?}");
    }

    #[test]
    fn cambiar_de_modo_no_da_un_salto() {
        let mut e = Espacio::nuevo(ModoEspacio::Apagado, T);
        let mut previa = 0.0;
        for i in 0..48_000 {
            match i {
                10_000 => e.fijar(ModoEspacio::Altavoces),
                20_000 => e.fijar(ModoEspacio::Cruzado),
                30_000 => e.fijar(ModoEspacio::Apagado),
                _ => {}
            }
            let x = 0.5 * (TAU * 200.0 * i as f32 / T).sin();
            let y = e.muestra([x, x], 1.0, 6.0)[0];
            assert!((y - previa).abs() < 0.03, "{i}");
            previa = y;
        }
    }
}
