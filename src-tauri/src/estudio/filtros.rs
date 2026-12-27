//! Las piezas pequeñas de la cadena: filtros de segundo orden, cruces, líneas de
//! retardo y seguidores. Nada reserva memoria al procesar.

use std::f64::consts::TAU;

/// Coeficientes de un filtro de segundo orden, ya divididos por `a0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coefs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Coefs {
    pub const IDENTIDAD: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    fn de(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// Frecuencia angular y `alfa` de las fórmulas de Bristow-Johnson. La
    /// frecuencia se queda por debajo de Nyquist, donde los filtros existen.
    fn base(hz: f64, q: f64, tasa: f64) -> (f64, f64) {
        let w = TAU * hz.clamp(5.0, tasa * 0.49) / tasa;
        (w.cos(), w.sin() / (2.0 * q.max(0.05)))
    }

    #[must_use]
    pub fn campana(hz: f64, q: f64, db: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        let g = 10f64.powf(db / 40.0);
        Self::de(
            1.0 + a * g,
            -2.0 * c,
            1.0 - a * g,
            1.0 + a / g,
            -2.0 * c,
            1.0 - a / g,
        )
    }

    #[must_use]
    pub fn estante_bajo(hz: f64, q: f64, db: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        let g = 10f64.powf(db / 40.0);
        let r = 2.0 * g.sqrt() * a;
        Self::de(
            g * ((g + 1.0) - (g - 1.0) * c + r),
            2.0 * g * ((g - 1.0) - (g + 1.0) * c),
            g * ((g + 1.0) - (g - 1.0) * c - r),
            (g + 1.0) + (g - 1.0) * c + r,
            -2.0 * ((g - 1.0) + (g + 1.0) * c),
            (g + 1.0) + (g - 1.0) * c - r,
        )
    }

    #[must_use]
    pub fn estante_alto(hz: f64, q: f64, db: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        let g = 10f64.powf(db / 40.0);
        let r = 2.0 * g.sqrt() * a;
        Self::de(
            g * ((g + 1.0) + (g - 1.0) * c + r),
            -2.0 * g * ((g - 1.0) + (g + 1.0) * c),
            g * ((g + 1.0) + (g - 1.0) * c - r),
            (g + 1.0) - (g - 1.0) * c + r,
            2.0 * ((g - 1.0) - (g + 1.0) * c),
            (g + 1.0) - (g - 1.0) * c - r,
        )
    }

    #[must_use]
    pub fn paso_bajo(hz: f64, q: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        let b = 1.0 - c;
        Self::de(b / 2.0, b, b / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    #[must_use]
    pub fn paso_alto(hz: f64, q: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        let b = 1.0 + c;
        Self::de(b / 2.0, -b, b / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    #[must_use]
    pub fn ranura(hz: f64, q: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        Self::de(1.0, -2.0 * c, 1.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    /// Solo lo que hay alrededor de `hz`, con el pico a 0 dB.
    #[must_use]
    pub fn paso_banda(hz: f64, q: f64, tasa: f64) -> Self {
        let (c, a) = Self::base(hz, q, tasa);
        Self::de(a, 0.0, -a, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    /// La respuesta en decibelios a una frecuencia.
    #[must_use]
    pub fn db_en(&self, hz: f64, tasa: f64) -> f64 {
        let w = TAU * hz / tasa;
        let (s1, c1) = w.sin_cos();
        let (s2, c2) = (2.0 * w).sin_cos();
        let num =
            (self.b0 + self.b1 * c1 + self.b2 * c2).powi(2) + (self.b1 * s1 + self.b2 * s2).powi(2);
        let den =
            (1.0 + self.a1 * c1 + self.a2 * c2).powi(2) + (self.a1 * s1 + self.a2 * s2).powi(2);
        10.0 * (num / den).max(1e-12).log10()
    }
}

/// Un filtro de segundo orden en estéreo (forma directa II traspuesta). En doble
/// precisión: a 20 Hz con Q alta, en simple, el error de redondeo se oye.
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    pub c: Coefs,
    z: [[f64; 2]; 2],
}

impl Biquad {
    #[must_use]
    pub fn nuevo(c: Coefs) -> Self {
        Self {
            c,
            z: [[0.0; 2]; 2],
        }
    }

    #[inline]
    pub fn canal(&mut self, k: usize, x: f32) -> f32 {
        let x = f64::from(x);
        let z = &mut self.z[k];
        let y = self.c.b0 * x + z[0];
        z[0] = self.c.b1 * x - self.c.a1 * y + z[1];
        z[1] = self.c.b2 * x - self.c.a2 * y;
        y as f32
    }

    #[inline]
    pub fn par(&mut self, x: [f32; 2]) -> [f32; 2] {
        [self.canal(0, x[0]), self.canal(1, x[1])]
    }

    /// Los restos ínfimos de una cola se ponen a cero: en algunos procesadores
    /// los números denormales cuestan cien veces más.
    pub fn asentar(&mut self) {
        for z in self.z.iter_mut().flatten() {
            if z.abs() < 1e-20 {
                *z = 0.0;
            }
        }
    }
}

/// Un cruce Linkwitz-Riley de cuarto orden: las dos bandas suman plano.
#[derive(Debug, Clone, Copy)]
pub struct Cruce {
    bajo: [Biquad; 2],
    alto: [Biquad; 2],
}

impl Cruce {
    #[must_use]
    pub fn nuevo(hz: f64, tasa: f64) -> Self {
        let q = std::f64::consts::FRAC_1_SQRT_2;
        Self {
            bajo: [Biquad::nuevo(Coefs::paso_bajo(hz, q, tasa)); 2],
            alto: [Biquad::nuevo(Coefs::paso_alto(hz, q, tasa)); 2],
        }
    }

    #[inline]
    pub fn partir(&mut self, x: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        let b = self.bajo[0].par(x);
        let a = self.alto[0].par(x);
        (self.bajo[1].par(b), self.alto[1].par(a))
    }
}

/// Una línea de retardo con lectura fraccionaria. La longitud es una potencia de
/// dos para que dar la vuelta sea una máscara.
#[derive(Debug, Clone)]
pub struct Linea {
    datos: Vec<f32>,
    mascara: usize,
    pos: usize,
}

impl Linea {
    #[must_use]
    pub fn nueva(maximo: usize) -> Self {
        let n = (maximo + 4).next_power_of_two();
        Self {
            datos: vec![0.0; n],
            mascara: n - 1,
            pos: 0,
        }
    }

    #[inline]
    pub fn meter(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mascara;
        self.datos[self.pos] = x;
    }

    /// La muestra de hace `n`; 0 es la última que entró.
    #[inline]
    #[must_use]
    pub fn hace(&self, n: usize) -> f32 {
        self.datos[self.pos.wrapping_sub(n) & self.mascara]
    }

    /// Lectura entre muestras, lineal.
    #[inline]
    #[must_use]
    pub fn hace_fraccion(&self, n: f32) -> f32 {
        let e = n as usize;
        let f = n - e as f32;
        self.hace(e) * (1.0 - f) + self.hace(e + 1) * f
    }
}

/// Un valor que va hacia su objetivo sin saltos.
#[derive(Debug, Clone, Copy)]
pub struct Suave {
    pub valor: f32,
    pub objetivo: f32,
}

impl Suave {
    #[must_use]
    pub fn en(v: f32) -> Self {
        Self {
            valor: v,
            objetivo: v,
        }
    }

    /// Avanza un paso de `k` (0–1) y dice si todavía se mueve.
    #[inline]
    pub fn avanzar(&mut self, k: f32) -> bool {
        let d = self.objetivo - self.valor;
        if d.abs() < 1e-5 * self.objetivo.abs().max(1.0) {
            self.valor = self.objetivo;
            return false;
        }
        self.valor += d * k;
        true
    }
}

#[inline]
#[must_use]
pub fn a_lineal(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[inline]
#[must_use]
pub fn a_db(x: f32) -> f32 {
    20.0 * x.max(1e-7).log10()
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_1_SQRT_2;

    use super::*;

    const T: f64 = 48_000.0;

    #[test]
    fn cada_filtro_responde_lo_que_dice() {
        let cerca = |a: f64, b: f64| assert!((a - b).abs() < 0.1, "{a} ≠ {b}");
        cerca(Coefs::campana(1000.0, 1.0, 6.0, T).db_en(1000.0, T), 6.0);
        cerca(Coefs::campana(1000.0, 1.0, 6.0, T).db_en(20.0, T), 0.0);
        cerca(Coefs::estante_bajo(200.0, 0.7, 5.0, T).db_en(20.0, T), 5.0);
        cerca(
            Coefs::estante_alto(5000.0, 0.7, -5.0, T).db_en(20_000.0, T),
            -5.0,
        );
        cerca(
            Coefs::paso_bajo(1000.0, FRAC_1_SQRT_2, T).db_en(1000.0, T),
            -3.0,
        );
        assert!(Coefs::paso_alto(1000.0, FRAC_1_SQRT_2, T).db_en(100.0, T) < -39.0);
        assert!(Coefs::ranura(1000.0, 2.0, T).db_en(1000.0, T) < -100.0);
    }

    #[test]
    fn el_cruce_suma_plano() {
        for hz in [60.0, 500.0, 1000.0, 2000.0, 9000.0] {
            let mut c = Cruce::nuevo(1000.0, T);
            let (mut e, mut s) = (0.0f64, 0.0f64);
            for i in 0..48_000 {
                let x = (TAU * hz * f64::from(i) / T).sin() as f32;
                let (b, a) = c.partir([x, x]);
                if i > 24_000 {
                    e += f64::from(x * x);
                    s += f64::from((b[0] + a[0]).powi(2));
                }
            }
            assert!((10.0 * (s / e).log10()).abs() < 0.05, "{hz}");
        }
    }

    #[test]
    fn la_linea_devuelve_lo_que_entro_hace_n() {
        let mut l = Linea::nueva(10);
        for i in 0..40 {
            l.meter(i as f32);
        }
        assert_eq!(l.hace(0), 39.0);
        assert_eq!(l.hace(10), 29.0);
        assert!((l.hace_fraccion(2.25) - 36.75).abs() < 1e-5);
    }
}
