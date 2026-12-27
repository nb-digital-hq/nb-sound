//! Las salas: una red de ocho retardos que se realimentan (Jot, 1991).
//!
//! Cada sala son números, no una grabación: su tamaño, cuánto dura la cola y
//! cuántos agudos se comen las paredes. Así no hay respuestas al impulso de
//! terceros, y la sala cuesta lo mismo dure la cola lo que dure.

use super::cadena::TipoSala;
use super::filtros::Linea;

const LINEAS: usize = 8;
/// Retardos sin divisores comunes a tamaño 1, en milisegundos.
const RETARDOS_MS: [f32; LINEAS] = [29.7, 34.1, 37.9, 41.3, 45.7, 50.3, 56.9, 61.1];
const DIFUSORES_MS: [f32; 4] = [4.77, 3.59, 12.73, 9.31];

struct Medidas {
    tamano: f32,
    /// Segundos en caer 60 dB.
    cola: f32,
    /// Frecuencia desde la que las paredes absorben.
    agudos_hz: f32,
    previo_ms: f32,
    nivel: f32,
}

fn medidas(s: TipoSala) -> Medidas {
    let (tamano, cola, agudos_hz, previo_ms, nivel) = match s {
        TipoSala::Intima => (0.45, 0.5, 5500.0, 4.0, 0.8),
        TipoSala::Estudio => (0.6, 0.35, 9000.0, 8.0, 0.75),
        TipoSala::Club => (0.85, 1.1, 5000.0, 14.0, 0.75),
        TipoSala::Teatro => (1.2, 2.0, 6500.0, 24.0, 0.7),
        TipoSala::Catedral => (1.9, 5.0, 4200.0, 38.0, 0.6),
        TipoSala::Estadio => (2.4, 3.2, 3200.0, 75.0, 0.7),
    };
    Medidas {
        tamano,
        cola,
        agudos_hz,
        previo_ms,
        nivel,
    }
}

const TAMANO_MAX: f32 = 2.4;

pub struct Sala {
    tasa: f32,
    tipo: TipoSala,
    siguiente: TipoSala,
    mezcla: f32,
    previo: [Linea; 2],
    previo_n: usize,
    difusores: [Linea; 4],
    lineas: [Linea; LINEAS],
    largos: [usize; LINEAS],
    ganancias: [f32; LINEAS],
    lp: [f32; LINEAS],
    hp: [f32; 2],
    amortigua: f32,
    nivel: f32,
}

impl Sala {
    #[must_use]
    pub fn nueva(tipo: TipoSala, tasa: f32) -> Self {
        let n = |ms: f32| (ms * 0.001 * tasa) as usize;
        let mut s = Self {
            tasa,
            tipo,
            siguiente: tipo,
            mezcla: 1.0,
            previo: std::array::from_fn(|_| Linea::nueva(n(80.0))),
            previo_n: 0,
            difusores: std::array::from_fn(|i| Linea::nueva(n(DIFUSORES_MS[i]))),
            lineas: std::array::from_fn(|i| Linea::nueva(n(RETARDOS_MS[i] * TAMANO_MAX))),
            largos: [1; LINEAS],
            ganancias: [0.0; LINEAS],
            lp: [0.0; LINEAS],
            hp: [0.0; 2],
            amortigua: 1.0,
            nivel: 1.0,
        };
        s.construir();
        s
    }

    pub fn fijar(&mut self, tipo: TipoSala) {
        self.siguiente = tipo;
    }

    fn construir(&mut self) {
        let m = medidas(self.tipo);
        self.previo_n = (m.previo_ms * 0.001 * self.tasa) as usize;
        for i in 0..LINEAS {
            let seg = RETARDOS_MS[i] * 0.001 * m.tamano;
            self.largos[i] = ((seg * self.tasa) as usize).max(1);
            self.ganancias[i] = 10f32.powf(-3.0 * seg / m.cola);
        }
        self.amortigua = 1.0 - (-std::f32::consts::TAU * m.agudos_hz / self.tasa).exp();
        self.nivel = m.nivel;
    }

    /// Solo la sala, sin el sonido directo.
    #[inline]
    pub fn muestra(&mut self, x: [f32; 2]) -> [f32; 2] {
        if self.tipo != self.siguiente {
            self.mezcla -= 1.0 / (0.04 * self.tasa);
            if self.mezcla <= 0.0 {
                self.mezcla = 0.0;
                self.tipo = self.siguiente;
                self.construir();
            }
        } else if self.mezcla < 1.0 {
            self.mezcla = (self.mezcla + 1.0 / (0.04 * self.tasa)).min(1.0);
        }
        let mut e = [0.0; 2];
        for k in 0..2 {
            self.previo[k].meter(x[k]);
            let v = self.previo[k].hace(self.previo_n);
            // Los graves de verdad no entran: una cola de graves embarra.
            self.hp[k] += (v - self.hp[k]) * (std::f32::consts::TAU * 120.0 / self.tasa);
            e[k] = v - self.hp[k];
        }
        for (i, d) in self.difusores.iter_mut().enumerate() {
            let n = (DIFUSORES_MS[i] * 0.001 * self.tasa) as usize;
            let k = i / 2;
            let r = d.hace(n);
            let v = e[k] - 0.6 * r;
            d.meter(v);
            e[k] = r + 0.6 * v;
        }
        let mut v = [0.0f32; LINEAS];
        for i in 0..LINEAS {
            let r = self.lineas[i].hace(self.largos[i]);
            self.lp[i] += (r - self.lp[i]) * self.amortigua;
            v[i] = self.lp[i] * self.ganancias[i];
        }
        let y = [v[0] - v[2] + v[4] - v[6], v[1] - v[3] + v[5] - v[7]];
        // Matriz de Hadamard: reparte cada eco entre todas las líneas sin perder
        // ni ganar energía.
        let mut paso = 1;
        while paso < LINEAS {
            for i in (0..LINEAS).step_by(paso * 2) {
                for j in i..i + paso {
                    let (a, b) = (v[j], v[j + paso]);
                    v[j] = a + b;
                    v[j + paso] = a - b;
                }
            }
            paso *= 2;
        }
        let norma = 1.0 / (LINEAS as f32).sqrt();
        for i in 0..LINEAS {
            self.lineas[i].meter(v[i] * norma + e[i % 2] * 0.5);
        }
        y.map(|v| v * self.nivel * self.mezcla)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f32 = 48_000.0;

    /// La cola de un golpe, medida como la medirían en una sala de verdad.
    fn cola(tipo: TipoSala) -> f32 {
        let mut s = Sala::nueva(tipo, T);
        let y: Vec<f32> = (0..(T * 8.0) as usize)
            .map(|i| {
                let x = if i == 0 { 1.0 } else { 0.0 };
                s.muestra([x, x])[0].powi(2)
            })
            .collect();
        // Integral de Schroeder, de −5 a −25 dB, por tres.
        let total: f32 = y.iter().sum();
        let (mut resto, mut t5, mut t25) = (total, 0.0, 0.0);
        for (i, e) in y.iter().enumerate() {
            resto -= e;
            let db = 10.0 * (resto / total).max(1e-9).log10();
            if db > -5.0 {
                t5 = i as f32 / T;
            }
            if db > -25.0 {
                t25 = i as f32 / T;
            }
        }
        (t25 - t5) * 3.0
    }

    #[test]
    fn cada_sala_dura_lo_suyo_y_se_apaga() {
        let c = [
            TipoSala::Estudio,
            TipoSala::Club,
            TipoSala::Teatro,
            TipoSala::Catedral,
        ]
        .map(cola);
        assert!(c.windows(2).all(|w| w[0] < w[1]), "{c:?}");
        assert!(
            (0.15..0.6).contains(&c[0]) && (2.0..6.0).contains(&c[3]),
            "{c:?}"
        );
    }

    #[test]
    fn la_sala_abre_el_estereo_y_no_se_dispara() {
        let mut s = Sala::nueva(TipoSala::Catedral, T);
        let (mut dif, mut max) = (0.0f32, 0.0f32);
        for i in 0..(T * 10.0) as usize {
            let x = 0.5 * (i as f32 * 0.031).sin();
            let y = s.muestra([x, x]);
            dif += (y[0] - y[1]).abs();
            max = max.max(y[0].abs());
        }
        assert!(dif > 100.0);
        assert!(max < 4.0, "{max}");
    }
}
