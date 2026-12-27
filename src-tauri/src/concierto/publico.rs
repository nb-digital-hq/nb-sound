//! El público que se oye. Todo se calcula mientras suena: no hay grabaciones.
//!
//! * El **murmullo** y el **rugido** son ruido con la forma de muchas gargantas.
//! * El **aplauso** y las **palmas** al compás son manos, una por una ([`super::palmas`]).
//! * El **coro** es la voz de la canción repetida desde muchos sitios.
//! * El **«otra»** son voces inventadas a partir de vocales.
//!
//! Corre en el hilo de audio: ni bloquea, ni reserva, ni libera memoria.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use kira::info::Info;
use kira::sound::{Sound, SoundData};
use kira::Frame;

use super::palmas::Palmas;
use crate::audio::Compartido;
use crate::estudio::filtros::{Biquad, Coefs};

/// Tasa de la voz que canta el público.
pub const TASA_VOZ: u32 = 22_050;
const GENTE: usize = 14;
const SILBIDOS: usize = 4;
const VOCES_OTRA: usize = 9;
/// Lo que dura un «otra» con su pausa.
const OTRA_SEG: f32 = 1.15;

/// Cuánto se reparten las palmas alrededor del pulso.
const CAMPANA_SEG: f32 = 0.019;

/// Lo que el público sabe de la canción que suena.
#[derive(Default)]
pub struct Escena {
    /// La ficha con la que suena en el motor.
    pub ficha: u64,
    /// En segundos.
    pub pulsos: Arc<[f64]>,
    /// La voz en mono a [`TASA_VOZ`]; vacía si no está separada.
    pub voz: Arc<[i16]>,
}

/// Lo que se le pide al público; cada valor va de 0 a 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Animo {
    pub murmullo: f32,
    pub rugido: f32,
    pub aplauso: f32,
    pub palmas: f32,
    pub coro: f32,
    pub otra: f32,
}

#[derive(Default)]
pub struct MandoPublico {
    animo: [AtomicU32; 6],
    volumen: AtomicU32,
    /// 0 «otra», 1 «encore», 2 «mais um».
    idioma: AtomicU32,
    cerrado: AtomicBool,
    version: AtomicU64,
    escena: Mutex<Arc<Escena>>,
}

impl MandoPublico {
    #[must_use]
    pub fn nuevo(volumen: f32, idioma: &str) -> Self {
        let m = Self::default();
        m.volumen(volumen);
        m.idioma.store(
            match idioma {
                "en" => 1,
                "pt" => 2,
                _ => 0,
            },
            Ordering::Relaxed,
        );
        m
    }

    pub fn animo(&self, a: Animo) {
        for (d, v) in self
            .animo
            .iter()
            .zip([a.murmullo, a.rugido, a.aplauso, a.palmas, a.coro, a.otra])
        {
            d.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn volumen(&self, v: f32) {
        self.volumen
            .store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn escena(&self, e: Escena) {
        *self.escena.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(e);
        self.version.fetch_add(1, Ordering::Release);
    }

    /// Se va todo el mundo: el sonido se apaga y desaparece.
    pub fn cerrar(&self) {
        self.cerrado.store(true, Ordering::Release);
    }
}

pub struct DatosPublico {
    pub mando: Arc<MandoPublico>,
    /// De donde se sabe por dónde va la canción.
    pub platos: [Arc<Compartido>; 2],
    pub tasa: u32,
}

impl SoundData for DatosPublico {
    type Error = ();
    type Handle = ();

    fn into_sound(self) -> Result<(Box<dyn Sound>, ()), ()> {
        Ok((
            Box::new(Publico::nuevo(self.mando, self.platos, self.tasa)),
            (),
        ))
    }
}

#[derive(Clone, Copy, Default)]
struct Silbido {
    /// Segundos que lleva; negativo, callado.
    t: f32,
    dura: f32,
    hz: f32,
    sube: f32,
    fase: f32,
    lado: f32,
    fuerza: f32,
}

struct Publico {
    mando: Arc<MandoPublico>,
    platos: [Arc<Compartido>; 2],
    tasa: u32,
    version: u64,
    escena: Arc<Escena>,
    /// Lo que suena ahora de cada cosa, que va detrás de lo pedido.
    ahora: [f32; 6],
    volumen: f32,
    semilla: u32,
    /// Segundo de la canción, si suena la de la escena.
    pos: Option<f64>,
    pulso: usize,
    reloj: f32,
    ola: f32,
    formantes: [Biquad; 3],
    techo: [Biquad; 2],
    manos: Palmas,
    gente: [(f32, f32, f32, f32); GENTE],
    paso_coro: [Biquad; 2],
    silbidos: [Silbido; SILBIDOS],
    otra: [(f32, f32, f32); VOCES_OTRA],
    boca: [Biquad; 3],
    /// La vocal que forma la boca: se retoca al cambiar.
    vocal: usize,
}

/// Los formantes de cada vocal: a, o, u, e.
const VOCALES: [[f64; 3]; 4] = [
    [760.0, 1250.0, 2600.0],
    [470.0, 860.0, 2450.0],
    [340.0, 720.0, 2300.0],
    [480.0, 1850.0, 2550.0],
];
/// Las dos vocales de cada idioma.
const LLAMADA: [[usize; 2]; 3] = [[1, 0], [1, 1], [0, 2]];

impl Publico {
    fn nuevo(mando: Arc<MandoPublico>, platos: [Arc<Compartido>; 2], tasa: u32) -> Self {
        let tasa = tasa.max(8000);
        let d = f64::from(tasa);
        let u = |i: usize, k: f32| ((i as f32 + 1.0) * k).fract();
        Self {
            mando,
            platos,
            tasa,
            version: 0,
            escena: Arc::default(),
            ahora: [0.0; 6],
            volumen: 0.0,
            semilla: 0x2545_f491,
            pos: None,
            pulso: 0,
            reloj: 0.0,
            ola: 1.0,
            formantes: [
                Biquad::nuevo(Coefs::paso_banda(620.0, 1.1, d)),
                Biquad::nuevo(Coefs::paso_banda(1150.0, 1.5, d)),
                Biquad::nuevo(Coefs::paso_banda(2600.0, 1.6, d)),
            ],
            techo: [
                Biquad::nuevo(Coefs::paso_alto(260.0, 0.7, d)),
                Biquad::nuevo(Coefs::paso_bajo(4200.0, 0.6, d)),
            ],
            manos: Palmas::nuevas(tasa),
            gente: std::array::from_fn(|i| {
                (
                    0.02 + 0.1 * u(i, 0.618_034),
                    0.0012 + 0.0016 * u(i, 0.414_214),
                    0.11 + 0.5 * u(i, 0.732_051),
                    u(i, 0.259_921),
                )
            }),
            paso_coro: [
                Biquad::nuevo(Coefs::paso_alto(260.0, 0.7, d)),
                Biquad::nuevo(Coefs::paso_bajo(3000.0, 0.7, d)),
            ],
            silbidos: [Silbido {
                t: -1.0,
                ..Silbido::default()
            }; SILBIDOS],
            otra: std::array::from_fn(|i| {
                // Tono, retraso y lado: hombres, mujeres y quien no afina.
                let base = if i % 3 == 0 { 210.0 } else { 122.0 };
                (
                    base * (0.92 + 0.18 * u(i, 0.618_034)),
                    0.07 * u(i, 0.732_051),
                    u(i, 0.259_921),
                )
            }),
            boca: VOCALES[0].map(|hz| Biquad::nuevo(Coefs::paso_banda(hz, 5.0, d))),
            vocal: 0,
        }
    }

    fn azar(&mut self) -> f32 {
        let mut s = self.semilla;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.semilla = s;
        s as f32 / u32::MAX as f32
    }

    fn al_dia(&mut self) {
        let v = self.mando.version.load(Ordering::Acquire);
        if v == self.version {
            return;
        }
        // Se intercambian: la vieja se queda en el mando y la suelta quien ponga
        // la próxima, nunca este hilo.
        if let Ok(mut e) = self.mando.escena.try_lock() {
            std::mem::swap(&mut *e, &mut self.escena);
            self.version = v;
            self.pos = None;
        };
    }

    /// Por dónde va la canción de la escena, si es la que suena.
    fn colocar(&mut self) {
        let leido = self.platos.iter().find_map(|p| {
            (self.escena.ficha != 0 && p.pista.load(Ordering::Relaxed) == self.escena.ficha).then(
                || {
                    p.frame.load(Ordering::Relaxed) as f64
                        / f64::from(p.tasa.load(Ordering::Relaxed).max(1))
                },
            )
        });
        match (leido, self.pos) {
            (Some(l), Some(p)) if (l - p).abs() < 0.08 => {
                // La cuenta propia es más fina que la del plato: se corrige poco a
                // poco para que nada salte.
                self.pos = Some(p + (l - p) * 0.05);
            }
            (l, _) => {
                self.pos = l;
                self.pulso = l.map_or(0, |l| self.escena.pulsos.partition_point(|t| *t < l));
            }
        }
    }

    /// Cuánta gente da palmas en este instante: se juntan alrededor del pulso,
    /// casi todas un poco tarde.
    fn pulso_ahora(&mut self) -> f32 {
        let Some(p) = self.pos else { return 0.0 };
        let v = &self.escena.pulsos;
        while v.get(self.pulso).is_some_and(|t| p > *t + 0.12) {
            self.pulso += 1;
        }
        let Some(t) = v.get(self.pulso) else {
            return 0.0;
        };
        let x = (p - t - 0.012) as f32 / CAMPANA_SEG;
        if x.abs() > 4.0 {
            0.0
        } else {
            (-0.5 * x * x).exp()
        }
    }

    fn cantar(&self) -> [f32; 2] {
        let Some(p) = self.pos else { return [0.0; 2] };
        let voz = &self.escena.voz;
        let mut s = [0.0f32; 2];
        for (retardo, hondura, ritmo, lado) in &self.gente {
            let baile = hondura * (TAU * ritmo * p as f32 + lado * 9.0).sin();
            let q = (p - f64::from(retardo + baile)) * f64::from(TASA_VOZ);
            if q < 0.0 {
                continue;
            }
            let k = q as usize;
            let f = (q - k as f64) as f32;
            if let (Some(a), Some(b)) = (voz.get(k), voz.get(k + 1)) {
                let v = (f32::from(*a) * (1.0 - f) + f32::from(*b) * f) / 32_768.0;
                s[0] += v * (1.0 - lado);
                s[1] += v * lado;
            }
        }
        s
    }

    fn silbar(&mut self, ganas: f32) -> [f32; 2] {
        let dt = 1.0 / self.tasa as f32;
        // De media, uno o dos por segundo con todo el mundo gritando.
        if self.azar() < ganas * 1.6 * dt {
            let r = [0; 5].map(|_| self.azar());
            if let Some(s) = self.silbidos.iter_mut().find(|s| s.t < 0.0) {
                *s = Silbido {
                    t: 0.0,
                    dura: 0.25 + 0.5 * r[0],
                    hz: 1500.0 + 1100.0 * r[1],
                    sube: if r[2] > 0.4 { 0.35 } else { -0.25 },
                    fase: 0.0,
                    lado: r[3],
                    fuerza: 0.3 + 0.7 * r[4],
                };
            }
        }
        let mut out = [0.0; 2];
        for s in self.silbidos.iter_mut().filter(|s| s.t >= 0.0) {
            let x = s.t / s.dura;
            if x >= 1.0 {
                s.t = -1.0;
                continue;
            }
            let hz = s.hz * (1.0 + s.sube * x) * (1.0 + 0.012 * (TAU * 6.0 * s.t).sin());
            s.fase = (s.fase + hz * dt).fract();
            let v = (s.fase * TAU).sin() * (x * std::f32::consts::PI).sin().powf(0.7) * s.fuerza;
            out[0] += v * (1.0 - s.lado);
            out[1] += v * s.lado;
            s.t += dt;
        }
        out
    }

    /// «¡O-tra! ¡O-tra!»: gargantas (pulsos) por una boca (formantes).
    fn corear(&mut self) -> [f32; 2] {
        let t = self.reloj % OTRA_SEG;
        let idioma = (self.mando.idioma.load(Ordering::Relaxed) as usize).min(2);
        let segunda = t > 0.3;
        let vocal = LLAMADA[idioma][usize::from(segunda)];
        if vocal != self.vocal {
            self.vocal = vocal;
            for (b, hz) in self.boca.iter_mut().zip(VOCALES[vocal]) {
                b.c = Coefs::paso_banda(hz, 5.0, f64::from(self.tasa));
            }
        }
        let mut s = [0.0f32; 2];
        for i in 0..VOCES_OTRA {
            let (hz, tarde, lado) = self.otra[i];
            let u = t - tarde;
            // Dos sílabas: corta la primera, larga la segunda.
            let e = if (0.0..0.24).contains(&u) {
                (u / 0.03).min(1.0) * ((0.24 - u) / 0.05).min(1.0) * 0.75
            } else if (0.3..0.82).contains(&u) {
                ((u - 0.3) / 0.03).min(1.0) * ((0.82 - u) / 0.22).min(1.0)
            } else {
                continue;
            };
            let tono = hz * if u < 0.3 { 1.0 } else { 1.12 - 0.12 * u };
            // Una sierra suave, como unas cuerdas vocales.
            let f = (self.reloj * tono + lado).fract();
            let v = (1.0 - 2.0 * f) * e;
            s[0] += v * (1.0 - lado);
            s[1] += v * lado;
        }
        let soplo = (self.azar() - 0.5) * 0.6;
        // Ya sin voces (la pausa), la boca calla.
        let x = if t < 0.9 {
            [s[0] + soplo * s[0].abs(), s[1] + soplo * s[1].abs()]
        } else {
            [0.0; 2]
        };
        let mut y = [0.0f32; 2];
        for (b, g) in self.boca.iter_mut().zip([1.0f32, 0.7, 0.35]) {
            let v = b.par(x);
            y[0] += v[0] * g;
            y[1] += v[1] * g;
        }
        y
    }

    fn muestra(&mut self, dt: f32) -> [f32; 2] {
        let [murmullo, rugido, aplauso, palmas, coro, otra] = self.ahora;
        self.reloj = (self.reloj + dt) % (OTRA_SEG * 600.0);
        let mut s = [0.0f32; 2];

        // Gargantas.
        let r = [self.azar() * 2.0 - 1.0, self.azar() * 2.0 - 1.0];
        let mut g = [0.0f32; 2];
        for (f, k) in self.formantes.iter_mut().zip([1.0f32, 0.8, 0.45]) {
            let v = f.par(r);
            g[0] += v[0] * k;
            g[1] += v[1] * k;
        }
        let g = self.techo[0].par(g);
        let g = self.techo[1].par(g);
        // La gente respira: nunca es un ruido plano.
        self.ola += (self.azar() - 0.5) * 0.02 * (dt * 48_000.0).sqrt();
        self.ola += (1.0 - self.ola) * dt * 1.5;
        self.ola = self.ola.clamp(0.6, 1.5);
        let k = (murmullo * 0.045 + rugido * rugido * 0.55) * self.ola;
        s[0] += g[0] * k;
        s[1] += g[1] * k;

        let pulso = if palmas > 0.0 {
            self.pulso_ahora()
        } else {
            0.0
        };
        let m = self.manos.muestra(aplauso, palmas, pulso, CAMPANA_SEG);
        s[0] += m[0];
        s[1] += m[1];

        let v = self.silbar(rugido * rugido);
        s[0] += v[0] * 0.035;
        s[1] += v[1] * 0.035;

        if coro > 0.001 && !self.escena.voz.is_empty() {
            let c = self.cantar();
            let c = self.paso_coro[0].par(c);
            let c = self.paso_coro[1].par(c);
            s[0] += c[0] * 0.26 * coro;
            s[1] += c[1] * 0.26 * coro;
        }
        if otra > 0.001 {
            let o = self.corear();
            s[0] += o[0] * 0.75 * otra;
            s[1] += o[1] * 0.75 * otra;
        }
        s
    }
}

impl Sound for Publico {
    fn process(&mut self, out: &mut [Frame], dt: f64, _info: &Info) {
        let tasa = (1.0 / dt.max(1e-6)).round() as u32;
        if tasa != self.tasa {
            // Cambió el dispositivo de salida: los filtros se rehacen a su tasa.
            let mut otro = Self::nuevo(Arc::clone(&self.mando), self.platos.clone(), tasa);
            std::mem::swap(&mut otro.escena, &mut self.escena);
            otro.version = self.version;
            otro.ahora = self.ahora;
            otro.volumen = self.volumen;
            *self = otro;
        }
        self.al_dia();
        self.colocar();
        let cerrado = self.mando.cerrado.load(Ordering::Acquire);
        let pedido: [f32; 6] =
            std::array::from_fn(|i| f32::from_bits(self.mando.animo[i].load(Ordering::Relaxed)));
        let volumen = if cerrado {
            0.0
        } else {
            f32::from_bits(self.mando.volumen.load(Ordering::Relaxed))
        };
        // Al cerrar se calla dentro del fundido de la pausa: si quedara un resto,
        // se oiría al reanudar otra cosa.
        let fundido = if cerrado { 0.008 } else { 0.25 };
        let d = dt as f32;
        // Un grito sube de golpe y se apaga despacio.
        let sube = [0.8, 0.22, 0.35, 0.25, 0.4, 0.2];
        let baja = [1.2, 1.7, 1.4, 0.4, 0.5, 0.5];
        for f in out.iter_mut() {
            for i in 0..6 {
                let falta = pedido[i] - self.ahora[i];
                self.ahora[i] += falta * (d / if falta > 0.0 { sube[i] } else { baja[i] });
            }
            self.volumen += (volumen - self.volumen) * (d / fundido);
            let s = self.muestra(d);
            f.left = s[0] * self.volumen;
            f.right = s[1] * self.volumen;
            if let Some(p) = &mut self.pos {
                *p += dt;
            }
        }
        for b in self
            .formantes
            .iter_mut()
            .chain(&mut self.techo)
            .chain(&mut self.paso_coro)
            .chain(&mut self.boca)
        {
            b.asentar();
        }
        self.manos.asentar();
    }

    fn finished(&self) -> bool {
        self.mando.cerrado.load(Ordering::Acquire) && self.volumen < 1e-3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u32 = 48_000;

    fn publico(a: Animo) -> Publico {
        let m = Arc::new(MandoPublico::nuevo(1.0, "es"));
        m.animo(a);
        Publico::nuevo(m, Default::default(), T)
    }

    /// Lo que suena, después de asentarse cinco segundos.
    fn oir(p: &mut Publico, seg: f32) -> Vec<f32> {
        let mut v = Vec::new();
        let mut b = [Frame::ZERO; 128];
        let info = kira::info::MockInfoBuilder::new().build();
        for _ in 0..(seg * T as f32 / 128.0) as usize {
            p.process(&mut b, 1.0 / f64::from(T), &info);
            v.extend(b.iter().map(|f| (f.left + f.right) * 0.5));
        }
        v
    }

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn cada_cosa_suena_a_su_nivel_y_nada_se_pasa() {
        let db = |a: Animo| {
            let mut p = publico(a);
            oir(&mut p, 5.0);
            let v = oir(&mut p, 6.0);
            let pico = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(pico < 0.8, "{a:?}: {pico}");
            20.0 * rms(&v).max(1e-9).log10()
        };
        let cero = Animo::default();
        assert!(db(cero) < -100.0);
        let murmullo = db(Animo {
            murmullo: 1.0,
            ..cero
        });
        let rugido = db(Animo {
            rugido: 1.0,
            ..cero
        });
        let aplauso = db(Animo {
            aplauso: 1.0,
            ..cero
        });
        let otra = db(Animo { otra: 1.0, ..cero });
        println!("murmullo {murmullo} rugido {rugido} aplauso {aplauso} otra {otra}");
        assert!((-52.0..-38.0).contains(&murmullo), "{murmullo}");
        assert!((-28.0..-16.0).contains(&rugido), "{rugido}");
        assert!((-36.0..-20.0).contains(&aplauso), "{aplauso}");
        assert!((-34.0..-18.0).contains(&otra), "{otra}");
    }

    /// Cuánto pesan los picos sueltos: 3 en un ruido parejo; en una hoguera, cientos.
    fn picos(v: &[f32]) -> f32 {
        let n = v.len() as f32;
        let m2 = v.iter().map(|x| x * x).sum::<f32>() / n;
        v.iter().map(|x| x.powi(4)).sum::<f32>() / n / (m2 * m2)
    }

    #[test]
    fn el_aplauso_no_chisporrotea() {
        let mut p = publico(Animo {
            aplauso: 1.0,
            ..Animo::default()
        });
        oir(&mut p, 5.0);
        let v = oir(&mut p, 5.0);
        let k = picos(&v);
        println!("picos {k}");
        assert!((3.0..9.0).contains(&k), "{k}");
        if let Some(d) = std::env::var_os("NS_SALIDA") {
            for (nombre, a) in [
                ("aplauso", (1.0, 0.0)),
                ("aplauso-suave", (0.3, 0.0)),
                ("grito", (0.85, 0.85)),
            ] {
                let mut p = publico(Animo {
                    aplauso: a.0,
                    rugido: a.1,
                    ..Animo::default()
                });
                let b: Vec<u8> = oir(&mut p, 9.0)
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect();
                std::fs::write(std::path::Path::new(&d).join(nombre), b).unwrap();
            }
        }
    }

    #[test]
    fn las_palmas_caen_en_el_pulso_y_el_coro_sigue_a_la_voz() {
        let mut p = publico(Animo {
            palmas: 1.0,
            ..Animo::default()
        });
        let plato = Arc::new(Compartido::default());
        plato.tasa.store(T, Ordering::Relaxed);
        plato.pista.store(7, Ordering::Relaxed);
        p.platos[0] = Arc::clone(&plato);
        // La voz canta solo a partir del segundo 6.
        let voz: Vec<i16> = (0..TASA_VOZ * 12)
            .map(|i| {
                let s = i as f32 / TASA_VOZ as f32;
                if s < 6.0 {
                    0
                } else {
                    ((TAU * 440.0 * s).sin() * 8000.0) as i16
                }
            })
            .collect();
        p.mando.escena(Escena {
            ficha: 7,
            pulsos: (0..24).map(|i| f64::from(i) * 0.5).collect(),
            voz: voz.into(),
        });
        let info = kira::info::MockInfoBuilder::new().build();
        let tocar = |p: &mut Publico, desde: f32, hasta: f32| {
            let mut v = Vec::new();
            let mut b = [Frame::ZERO; 128];
            let mut n = (desde * T as f32) as u64;
            while (n as f32) < hasta * T as f32 {
                plato.frame.store(n, Ordering::Relaxed);
                p.process(&mut b, 1.0 / f64::from(T), &info);
                v.extend(b.iter().map(|f| f.left + f.right));
                n += 128;
            }
            v
        };
        let v = tocar(&mut p, 0.0, 6.0);
        let (mut cerca, mut lejos) = (0.0f32, 0.0f32);
        for (i, x) in v.iter().enumerate().skip(T as usize * 2) {
            let f = (i as f32 / T as f32 + 0.05) % 0.5;
            if f < 0.13 {
                cerca += x * x;
            } else if f > 0.2 {
                lejos += x * x;
            }
        }
        // Entre golpe y golpe solo queda la cola de la sala, a más de 11 dB.
        assert!(cerca > lejos * 14.0, "{cerca} {lejos}");
        p.mando.animo(Animo {
            coro: 1.0,
            ..Animo::default()
        });
        let v = tocar(&mut p, 3.0, 8.0);
        let (antes, despues) = (
            rms(&v[T as usize * 2..T as usize * 3]),
            rms(&v[T as usize * 4..]),
        );
        assert!(
            despues > 0.01 && despues > antes * 20.0,
            "{antes} {despues}"
        );
        p.mando.cerrar();
        tocar(&mut p, 8.0, 11.0);
        assert!(p.finished());
    }
}
