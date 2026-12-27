//! Las manos del público: aplausos y palmas al compás.
//!
//! Una palmada no es un chasquido: es un soplo de aire de unos milisegundos que
//! resuena en el hueco de las manos, y cada persona tiene el suyo. Un chasquido suelto
//! repetido al azar suena a leña ardiendo, y mil a la vez, a lluvia. Contrastado con
//! grabaciones de aplausos: casi todo queda entre 500 y 2500 Hz, y va a oleadas. Hay dos
//! planos:
//!
//! * **Cerca**, unas cuantas personas, cada una con su tono y su ritmo, que empiezan y
//!   se cansan por su cuenta.
//! * **Lejos**, todas las demás: tantas palmadas a la vez que solo queda su rumor.
//!
//! La sala las junta. Corre en el hilo de audio: no reserva ni bloquea.

use crate::estudio::filtros::{Biquad, Coefs};

const CERCA: usize = 30;
/// Palmadas por segundo de los de lejos, aplaudiendo todos.
const LEJOS_POR_SEG: f32 = 420.0;
/// Las mismas al compás: caben en unas centésimas.
const LEJOS_A_UNA: f32 = 2600.0;
/// Cuántas veces por segundo cambia de fuerza el conjunto: nunca suena parejo.
const OLAS_POR_SEG: f32 = 5.0;
/// Lo que tarda en apagarse una palmada en las manos y lo que deja alrededor.
const GOLPE_SEG: f32 = 0.0042;
const ESTELA_SEG: f32 = 0.017;
/// Menos que esto entre dos palmadas de la misma persona no puede ser.
const DESCANSO_SEG: f32 = 0.24;
/// Los rebotes de la sala, en segundos: ninguno es múltiplo de otro.
const REBOTES: [f32; 4] = [0.0047, 0.0113, 0.0193, 0.0317];
/// Lo que ocupan a la mayor tasa que se admite.
const MAX_REBOTE: usize = 6400;

#[derive(Clone, Copy)]
struct Persona {
    /// Segundos entre palmadas y hasta la próxima.
    cada: f32,
    falta: f32,
    /// A partir de cuánto ánimo se suma.
    pide: f32,
    lado: f32,
    fuerza: f32,
    golpe: f32,
    estela: f32,
    manos: Biquad,
}

/// Un rebote que no cambia el color: solo reparte el sonido en el tiempo.
struct Rebote {
    linea: Box<[[f32; 2]]>,
    n: usize,
    i: usize,
}

impl Rebote {
    fn par(&mut self, x: [f32; 2]) -> [f32; 2] {
        const G: f32 = 0.58;
        let viejo = self.linea[self.i];
        let mete = [x[0] + viejo[0] * G, x[1] + viejo[1] * G];
        // Cruzados: lo de un lado vuelve por el otro.
        self.linea[self.i] = [mete[1], mete[0]];
        self.i = (self.i + 1) % self.n;
        [viejo[0] - mete[0] * G, viejo[1] - mete[1] * G]
    }
}

pub struct Palmas {
    dt: f32,
    semilla: u32,
    cerca: [Persona; CERCA],
    /// Cuántas palmadas de lejos hay en el aire, a cada lado.
    lejos: [f32; 2],
    rumor: [Biquad; 2],
    /// El aire y las filas de delante se comen lo agudo.
    techo: [Biquad; 2],
    suelo: Biquad,
    sala: [Rebote; 4],
    /// El aplauso va a oleadas: por dónde va y hacia dónde.
    ola: [f32; 2],
    /// Sigue sonando algo: si no, no hay nada que calcular.
    vivas: f32,
}

impl Palmas {
    #[must_use]
    pub fn nuevas(tasa: u32) -> Self {
        let d = f64::from(tasa);
        let u = |i: usize, k: f32| ((i as f32 + 1.0) * k).fract();
        Self {
            dt: 1.0 / tasa as f32,
            semilla: 0x1f3d_5b79,
            cerca: std::array::from_fn(|i| {
                // Con la palma plana suena agudo; ahuecándola, grave.
                let hz = 520.0 * (3.1f32).powf(u(i, 0.618_034));
                Persona {
                    cada: 0.19 + 0.12 * u(i, 0.414_214),
                    falta: 0.3 * u(i, 0.732_051),
                    pide: 0.04 + 0.8 * u(i, 0.236_068),
                    lado: 0.08 + 0.84 * u(i, 0.259_921),
                    // Unas pocas están al lado; las demás, varias filas más allá.
                    fuerza: 0.14 + 0.86 * u(i, 0.442_249).powi(5),
                    golpe: 0.0,
                    estela: 0.0,
                    manos: Biquad::nuevo(Coefs::paso_banda(
                        f64::from(hz),
                        1.1 + f64::from(u(i, 0.324_718)),
                        d,
                    )),
                }
            }),
            lejos: [0.0; 2],
            rumor: [
                Biquad::nuevo(Coefs::paso_banda(820.0, 0.8, d)),
                Biquad::nuevo(Coefs::paso_banda(1500.0, 0.9, d)),
            ],
            techo: [2300.0, 8000.0].map(|hz| Biquad::nuevo(Coefs::paso_bajo(hz, 0.6, d))),
            suelo: Biquad::nuevo(Coefs::paso_alto(330.0, 0.7, d)),
            sala: REBOTES.map(|s| Rebote {
                linea: vec![[0.0; 2]; MAX_REBOTE].into_boxed_slice(),
                n: ((s * tasa as f32) as usize).clamp(1, MAX_REBOTE),
                i: 0,
            }),
            ola: [1.0; 2],
            vivas: 0.0,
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

    /// Una muestra. `aplauso` y `palmas` van de 0 a 1; `pulso`, lo cerca que está el
    /// golpe del compás, de 0 a 1 y con la forma de una campana de ancho `campana`.
    pub fn muestra(&mut self, aplauso: f32, palmas: f32, pulso: f32, campana: f32) -> [f32; 2] {
        let suena = aplauso.max(palmas);
        if suena < 1e-4 && self.vivas < 1e-5 {
            return [0.0; 2];
        }
        let dt = self.dt;
        let mut s = [0.0f32; 2];
        // Con la campana entera, cada quien da una palmada, un poco antes o después.
        let a_una = palmas * pulso / (campana * 2.506_6) * dt;
        for i in 0..CERCA {
            let r = self.azar();
            let p = &mut self.cerca[i];
            p.falta -= dt;
            let aplaude = aplauso > p.pide * 0.6 && p.falta <= 0.0;
            let acompana = p.falta <= p.cada - DESCANSO_SEG && r < a_una;
            if aplaude || acompana {
                let (vaiven, fuerza) = (self.azar(), self.azar());
                let p = &mut self.cerca[i];
                p.falta = p.cada * (0.88 + 0.24 * vaiven);
                if acompana && !aplaude {
                    p.falta = p.cada;
                }
                p.golpe = 0.65 + 0.35 * fuerza;
                p.estela = p.golpe * 0.2;
            }
            let p = &mut self.cerca[i];
            if p.golpe + p.estela < 1e-4 {
                continue;
            }
            p.golpe -= p.golpe * dt / GOLPE_SEG;
            p.estela -= p.estela * dt / ESTELA_SEG;
            let aire = (r * 2.0 - 1.0) * (p.golpe + p.estela) * p.fuerza;
            let v = p.manos.par([aire * (1.0 - p.lado), aire * p.lado]);
            s[0] += v[0];
            s[1] += v[1];
        }
        if self.azar() < dt * OLAS_POR_SEG {
            self.ola[1] = 0.45 + 1.1 * self.azar();
        }
        self.ola[0] += (self.ola[1] - self.ola[0]) * dt * 14.0;
        let cuantas = (aplauso * aplauso * LEJOS_POR_SEG + palmas * pulso * LEJOS_A_UNA) * dt;
        let mut rumor = [0.0f32; 2];
        for lado in 0..2 {
            if self.azar() < cuantas * 0.5 {
                self.lejos[lado] += 0.6 + 0.8 * self.azar();
            }
            self.lejos[lado] -= self.lejos[lado] * dt / 0.0075;
            rumor[lado] = (self.azar() * 2.0 - 1.0) * self.lejos[lado];
        }
        let (a, b) = (self.rumor[0].par(rumor), self.rumor[1].par(rumor));
        for lado in 0..2 {
            s[lado] = (s[lado] * 2.7 + (a[lado] + b[lado] * 0.5) * 0.2) * self.ola[0];
        }
        let mut lejos = s;
        for r in &mut self.sala {
            lejos = r.par(lejos);
        }
        let s = [s[0] * 0.55 + lejos[0] * 0.6, s[1] * 0.55 + lejos[1] * 0.6];
        let s = self.techo[0].par(s);
        let s = self.techo[1].par(s);
        let s = self.suelo.par(s);
        self.vivas += (s[0].abs() + s[1].abs() - self.vivas) * dt * 20.0;
        s
    }

    pub fn asentar(&mut self) {
        for b in self
            .cerca
            .iter_mut()
            .map(|p| &mut p.manos)
            .chain(&mut self.rumor)
            .chain(&mut self.techo)
            .chain([&mut self.suelo])
        {
            b.asentar();
        }
    }
}
