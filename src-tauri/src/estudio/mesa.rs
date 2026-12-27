//! La mesa de Studio: una canción abierta en pistas que se oye mientras se edita.
//!
//! Las pistas viven en memoria a 16 bits y una fuente de Kira las mezcla en
//! directo con la receta puesta: volumen, paneo y efectos de cada pista, cortes,
//! velocidad, tempo y tono. Lo que se exporta lo calcula [`super::render`] con la
//! misma receta; aquí el tempo y el tono usan la transposición sin latencia del
//! karaoke en lugar del vocoder.
//!
//! El hilo de audio no reserva, no libera y no espera: los planes se intercambian,
//! y el viejo lo suelta quien pone el siguiente.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use kira::info::Info;
use kira::sound::{Sound, SoundData};
use kira::Frame;
use serde::Serialize;
use ts_rs::TS;

use super::cadena::{Cadena, Compilada, Procesador};
use super::receta::{Receta, Tramo};
use super::render::{self, Stems};
use crate::audio::efectos::{EfectoTono, MandoTono};
use crate::error::{NsError, NsResult};
use crate::karaoke::{Estereo, TASA};

/// Más de esto no se abre: serían más de mil millones de octetos en memoria.
pub const MAX_SEGUNDOS: f64 = 20.0 * 60.0;
/// Picos por segundo que se dibujan, y su tope por pista.
const PICOS_SEG: f64 = 50.0;
pub const MAX_PICOS: usize = 60_000;
/// Fundido en cada corte, el mismo que en [`super::render`].
const UNION: f64 = 353.0;
const SUAVIZADO_SEG: f32 = 0.012;
const SIN_SALTO: u64 = u64::MAX;

type Pista = Vec<[i16; 2]>;

/// El sonido de la canción abierta.
pub struct Material {
    mezcla: Pista,
    /// Batería, bajo, otros y voz; `None` si no se pudo separar.
    stems: Option<[Pista; 4]>,
    /// El público a volumen 1, que solo se calcula si se pide.
    publico: OnceLock<Pista>,
}

fn guardar(x: &Estereo) -> Pista {
    let q = |v: f32| (v.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
    x.0.iter().zip(&x.1).map(|(a, b)| [q(*a), q(*b)]).collect()
}

fn abrir(x: &Pista) -> Estereo {
    let f = |v: i16| f32::from(v) / 32_767.0;
    x.iter().map(|m| (f(m[0]), f(m[1]))).unzip()
}

fn leer(x: &Pista, p: f64) -> [f32; 2] {
    if p < 0.0 {
        return [0.0; 2];
    }
    let i = p as usize;
    let Some(b) = x.get(i) else {
        return [0.0; 2];
    };
    let a = x.get(i.wrapping_sub(1)).unwrap_or(b);
    let c = x.get(i + 1).unwrap_or(b);
    let d = x.get(i + 2).unwrap_or(c);
    let t = (p - i as f64) as f32;
    std::array::from_fn(|k| {
        let [a, b, c, d] = [a, b, c, d].map(|m| f32::from(m[k]) / 32_767.0);
        // Hermite de cuatro puntos.
        let m = (c - a) * 0.5;
        let n = (d - b) * 0.5;
        let r = b - c;
        (((m + n + 2.0 * r) * t - (2.0 * m + n + 3.0 * r)) * t + m) * t + b
    })
}

fn picos(x: &Pista) -> Vec<u8> {
    if x.is_empty() {
        return Vec::new();
    }
    let seg = x.len() as f64 / f64::from(TASA);
    let n = ((seg * PICOS_SEG).ceil() as usize).clamp(1, MAX_PICOS);
    let paso = x.len() as f64 / n as f64;
    (0..n)
        .map(|i| {
            let a = (i as f64 * paso) as usize;
            let b = (((i + 1) as f64 * paso) as usize).clamp(a + 1, x.len());
            let m = x[a..b]
                .iter()
                .map(|m| m[0].unsigned_abs().max(m[1].unsigned_abs()))
                .max()
                .unwrap_or(0);
            (f32::from(m) / 32_768.0 * 255.0).round() as u8
        })
        .collect()
}

/// Las ondas para dibujar, de 0 a 255 y todas con la misma escala.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Ondas {
    pub por_segundo: f64,
    /// Cota: [`MAX_PICOS`].
    pub mezcla: Vec<u8>,
    /// Batería, bajo, otros y voz. Cota: cuatro, de [`MAX_PICOS`] cada una.
    pub pistas: Vec<Vec<u8>>,
}

impl Material {
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si está vacía o dura más de [`MAX_SEGUNDOS`].
    pub fn nuevo(mezcla: &Estereo, stems: Option<&Stems>) -> NsResult<Self> {
        let seg = mezcla.0.len() as f64 / f64::from(TASA);
        if mezcla.0.is_empty() || seg > MAX_SEGUNDOS {
            return Err(NsError::InvalidInput);
        }
        Ok(Self {
            mezcla: guardar(mezcla),
            stems: stems.map(|s| std::array::from_fn(|i| guardar(&s[i]))),
            publico: OnceLock::new(),
        })
    }

    #[must_use]
    pub fn segundos(&self) -> f64 {
        self.mezcla.len() as f64 / f64::from(TASA)
    }

    #[must_use]
    pub fn con_pistas(&self) -> bool {
        self.stems.is_some()
    }

    #[must_use]
    pub fn ondas(&self) -> Ondas {
        let mezcla = picos(&self.mezcla);
        Ondas {
            por_segundo: mezcla.len() as f64 / self.segundos(),
            pistas: self.stems.iter().flatten().map(picos).collect(),
            mezcla,
        }
    }

    /// El público no depende de los mandos: se calcula una vez y se escala.
    fn preparar_publico(&self) {
        let Some(s) = &self.stems else { return };
        self.publico.get_or_init(|| {
            let seco = abrir(&self.mezcla);
            let mut x = seco.clone();
            render::publico(&mut x, &abrir(&s[3]), 1.0);
            for (v, s) in x.0.iter_mut().zip(&seco.0) {
                *v -= s;
            }
            for (v, s) in x.1.iter_mut().zip(&seco.1) {
                *v -= s;
            }
            guardar(&x)
        });
    }
}

/// Lo que cuesta calcular de una receta, hecho fuera del hilo de audio.
struct Plan {
    /// Principio en la edición, y principio y fin en la canción, en muestras.
    tramos: Vec<(f64, f64, f64)>,
    total: f64,
    /// Muestras de la canción por cada una que suena.
    paso: f64,
    centesimas: i32,
    /// Cuánto entra de la mezcla y de cada pista tratada y sin tratar.
    mezcla: f32,
    suma: [[f32; 2]; 4],
    resta: [f32; 4],
    cadenas: [Option<Compilada>; 4],
    publico: f32,
    maestra: Compilada,
    /// Fundidos, en muestras que suenan.
    entrada: f64,
    salida: f64,
    repetir: Option<(f64, f64)>,
}

impl Plan {
    fn nuevo(r: Receta, m: &Material, repetir: Option<Tramo>) -> NsResult<Self> {
        let r = r.saneada();
        let t = f64::from(TASA);
        let n = m.mezcla.len() as f64;
        let mut tramos = Vec::with_capacity(r.tramos.len().max(1));
        let mut total = 0.0;
        if r.tramos.is_empty() {
            tramos.push((0.0, 0.0, n));
            total = n;
        }
        for x in &r.tramos {
            let (a, b) = ((x.desde * t).clamp(0.0, n), (x.hasta * t).clamp(0.0, n));
            if b > a {
                tramos.push((total, a, b));
                total += b - a;
            }
        }
        if total <= 0.0 || (r.necesita_pistas() && m.stems.is_none()) {
            return Err(NsError::InvalidInput);
        }
        let ajustes = [
            &r.pistas.bateria,
            &r.pistas.bajo,
            &r.pistas.otros,
            &r.pistas.voz,
        ];
        // El mismo reparto que `render::pistas`: con una o ninguna callada se
        // corrige la mezcla; con más, se suman solo las que quedan.
        let desde_mezcla = ajustes.iter().filter(|a| a.volumen == 0.0).count() < 2;
        let paso = r.paso();
        Ok(Self {
            total,
            paso,
            centesimas: (f64::from(r.semitonos) * 100.0 - 1200.0 * r.tempo.log2()).round() as i32,
            mezcla: if desde_mezcla { 1.0 } else { 0.0 },
            suma: ajustes.map(|a| {
                if desde_mezcla && a.intacta() {
                    [0.0; 2]
                } else {
                    [
                        a.volumen * (1.0 - a.paneo.max(0.0)),
                        a.volumen * (1.0 + a.paneo.min(0.0)),
                    ]
                }
            }),
            resta: ajustes.map(|a| {
                if desde_mezcla && !a.intacta() {
                    1.0
                } else {
                    0.0
                }
            }),
            cadenas: ajustes.map(|a| {
                a.cadena
                    .clone()
                    .filter(|c| *c != Cadena::default())
                    .map(Cadena::compilada)
            }),
            publico: r.publico,
            maestra: r.cadena.clone().compilada(),
            entrada: r.fundido_entrada * t,
            salida: r.fundido_salida * t,
            repetir: repetir
                .map(|x| {
                    let a = (x.desde * t * paso).clamp(0.0, total);
                    (a, (x.hasta * t * paso).clamp(a, total))
                })
                .filter(|(a, b)| b - a > t * 0.05),
            tramos,
        })
    }
}

/// Pulsos de una canción que puede marcar el metrónomo.
pub const MAX_CLICS: usize = 12_000;
/// Pulsos de una cuenta atrás como mucho.
pub const MAX_CUENTA: u8 = 14;
/// Lo más alto que suena el metrónomo: el doble de lo normal, para oírlo por encima
/// de una canción muy cargada.
pub const MAX_CLIC: f32 = 2.0;

/// El metrónomo de la práctica (ADR-026): suena en los pulsos de la canción, a
/// la velocidad a la que se esté oyendo.
#[derive(Default)]
struct Clics {
    /// Dónde, en muestras de la canción, y si es el primer tiempo.
    en: Vec<(f64, bool)>,
    volumen: f32,
}

/// Lo que comparten la aplicación y el hilo de audio.
pub struct MandoMesa {
    material: Arc<Material>,
    plan: Mutex<Plan>,
    clics: Mutex<Clics>,
    version_clics: AtomicU64,
    /// Los pulsos que se cuentan antes de empezar, y cada cuántos va el fuerte.
    cuenta: AtomicU64,
    /// Los que faltan por contar ahora mismo.
    contando: AtomicU64,
    version: AtomicU64,
    sonando: AtomicBool,
    cerrada: AtomicBool,
    /// En microsegundos de lo que suena.
    salto: AtomicU64,
    posicion: AtomicU64,
}

impl std::fmt::Debug for MandoMesa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MandoMesa").finish_non_exhaustive()
    }
}

/// Dónde va la mesa.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoMesa {
    pub sonando: bool,
    /// En segundos de la edición, tal como quedará.
    pub posicion_seg: f64,
    /// Pulsos que faltan de la cuenta atrás; 0 si no se está contando.
    pub contando: u32,
}

impl MandoMesa {
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si la receta no deja nada o pide pistas que no
    /// hay.
    pub fn nuevo(material: Arc<Material>, receta: Receta) -> NsResult<Self> {
        if receta.publico > 0.0 {
            material.preparar_publico();
        }
        Ok(Self {
            plan: Mutex::new(Plan::nuevo(receta, &material, None)?),
            material,
            clics: Mutex::default(),
            version_clics: AtomicU64::new(0),
            cuenta: AtomicU64::new(0),
            contando: AtomicU64::new(0),
            version: AtomicU64::new(1),
            sonando: AtomicBool::new(false),
            cerrada: AtomicBool::new(false),
            salto: AtomicU64::new(SIN_SALTO),
            posicion: AtomicU64::new(0),
        })
    }

    /// Cambia lo que se oye, sin cortarlo.
    ///
    /// # Errors
    ///
    /// Los de [`MandoMesa::nuevo`]; lo que sonaba sigue igual.
    pub fn fijar(&self, receta: Receta, repetir: Option<Tramo>) -> NsResult<()> {
        if receta.publico > 0.0 {
            self.material.preparar_publico();
        }
        let nuevo = Plan::nuevo(receta, &self.material, repetir)?;
        // El plan que se retira se suelta aquí, ya sin el cerrojo.
        let _viejo = std::mem::replace(
            &mut *self.plan.lock().unwrap_or_else(PoisonError::into_inner),
            nuevo,
        );
        self.version.fetch_add(1, Ordering::Release);
        Ok(())
    }

    /// Fija el metrónomo: los pulsos de la canción en segundos (cada `compas`
    /// es fuerte, desde el primero), su volumen (0 lo calla, hasta [`MAX_CLIC`]) y los pulsos que se
    /// cuentan antes de empezar.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si los pulsos no van en orden o son demasiados.
    pub fn metronomo(&self, pulsos: &[f64], compas: u8, volumen: f32, cuenta: u8) -> NsResult<()> {
        let bien = pulsos.len() <= MAX_CLICS
            && pulsos.iter().all(|p| p.is_finite())
            && pulsos.windows(2).all(|w| w[1] > w[0])
            && compas > 0
            && cuenta <= MAX_CUENTA
            && volumen.is_finite();
        if !bien {
            return Err(NsError::InvalidInput);
        }
        let nuevo = Clics {
            en: pulsos
                .iter()
                .enumerate()
                .map(|(i, p)| (p * f64::from(TASA), i % usize::from(compas) == 0))
                .collect(),
            volumen: volumen.clamp(0.0, MAX_CLIC),
        };
        // Los que se retiran se sueltan aquí, no en el hilo de audio.
        let _viejos = std::mem::replace(
            &mut *self.clics.lock().unwrap_or_else(PoisonError::into_inner),
            nuevo,
        );
        self.version_clics.fetch_add(1, Ordering::Release);
        self.cuenta.store(
            u64::from(cuenta) << 8 | u64::from(compas),
            Ordering::Release,
        );
        Ok(())
    }

    pub fn tocar(&self, si: bool) {
        if si && !self.sonando.load(Ordering::Acquire) {
            let n = self.cuenta.load(Ordering::Acquire) >> 8;
            self.contando.store(n, Ordering::Release);
        } else if !si {
            self.contando.store(0, Ordering::Release);
        }
        self.sonando.store(si, Ordering::Release);
    }

    pub fn buscar(&self, seg: f64) {
        let us = (seg.clamp(0.0, 1e6) * 1e6) as u64;
        self.posicion.store(us, Ordering::Relaxed);
        self.salto.store(us, Ordering::Release);
    }

    /// La fuente desaparece del motor.
    pub fn cerrar(&self) {
        self.tocar(false);
        self.cerrada.store(true, Ordering::Release);
    }

    #[must_use]
    pub fn estado(&self) -> EstadoMesa {
        EstadoMesa {
            sonando: self.sonando.load(Ordering::Acquire),
            posicion_seg: self.posicion.load(Ordering::Relaxed) as f64 / 1e6,
            contando: self.contando.load(Ordering::Acquire) as u32,
        }
    }
}

/// La mesa como sonido de Kira.
pub struct DatosMesa(pub Arc<MandoMesa>);

impl SoundData for DatosMesa {
    type Error = ();
    type Handle = ();

    fn into_sound(self) -> Result<(Box<dyn Sound>, ()), ()> {
        let tasa = super::vivo::compartido().tasa();
        Ok((Box::new(Fuente::nueva(self.0, tasa)), ()))
    }
}

/// Golpes que caben en un bloque de audio.
const GOLPES: usize = 8;

struct Fuente {
    mando: Arc<MandoMesa>,
    clics: Clics,
    version_clics: u64,
    /// El siguiente pulso por sonar.
    siguiente: usize,
    /// Los golpes de este bloque: en qué muestra y si es fuerte.
    golpes: [Option<(usize, bool)>; GOLPES],
    /// El golpe que suena: cuánto lleva, en segundos, y si es fuerte.
    golpe: Option<(f32, bool)>,
    /// Muestras que faltan para el próximo pulso de la cuenta atrás.
    espera: f64,
    /// Los pulsos ya contados, y los que quedaban al acabar el último bloque.
    contados: u64,
    quedaban: u64,
    /// El plan en uso; se intercambia con el del mando.
    plan: Plan,
    version: u64,
    tasa: u32,
    procesadores: [Procesador; 4],
    maestra: Procesador,
    tono: EfectoTono,
    mando_tono: Arc<MandoTono>,
    /// En muestras de la edición.
    p: f64,
    tramo: usize,
    ganancia: f32,
    mezcla: f32,
    suma: [[f32; 2]; 4],
    resta: [f32; 4],
    tratada: [f32; 4],
    publico: f32,
}

impl Fuente {
    fn nueva(mando: Arc<MandoMesa>, tasa: u32) -> Self {
        let mando_tono = Arc::new(MandoTono::default());
        Self {
            plan: Plan {
                tramos: Vec::new(),
                total: 0.0,
                paso: 1.0,
                centesimas: 0,
                mezcla: 0.0,
                suma: [[0.0; 2]; 4],
                resta: [0.0; 4],
                cadenas: [None; 4],
                publico: 0.0,
                maestra: Cadena::default().compilada(),
                entrada: 0.0,
                salida: 0.0,
                repetir: None,
            },
            version: 0,
            tasa,
            procesadores: std::array::from_fn(|_| Procesador::nuevo(Cadena::default(), tasa)),
            maestra: Procesador::nuevo(Cadena::default(), tasa),
            tono: EfectoTono::nuevo(Arc::clone(&mando_tono), tasa),
            mando_tono,
            mando,
            clics: Clics::default(),
            version_clics: 0,
            siguiente: 0,
            golpes: [None; GOLPES],
            golpe: None,
            espera: 0.0,
            contados: 0,
            quedaban: 0,
            p: 0.0,
            tramo: 0,
            ganancia: 0.0,
            mezcla: 0.0,
            suma: [[0.0; 2]; 4],
            resta: [0.0; 4],
            tratada: [0.0; 4],
            publico: 0.0,
        }
    }

    fn clics_al_dia(&mut self) {
        let v = self.mando.version_clics.load(Ordering::Acquire);
        if v == self.version_clics {
            return;
        }
        let cambio = match self.mando.clics.try_lock() {
            Ok(mut n) => {
                std::mem::swap(&mut self.clics, &mut *n);
                true
            }
            Err(_) => false,
        };
        if cambio {
            self.version_clics = v;
            self.colocar_clics();
        }
    }

    /// El primer pulso que queda por delante de donde se está.
    fn colocar_clics(&mut self) {
        let (aqui, _) = self.lugar();
        // Media centésima de margen: al empezar justo en un pulso, suena.
        let margen = f64::from(TASA) * 0.005;
        self.siguiente = self.clics.en.partition_point(|(t, _)| *t < aqui - margen);
    }

    fn golpear(&mut self, en: usize, fuerte: bool) {
        if let Some(g) = self.golpes.iter_mut().find(|g| g.is_none()) {
            *g = Some((en, fuerte));
        }
    }

    /// Lo que dura un pulso donde se está, en muestras de salida.
    fn pulso(&self) -> f64 {
        let c = &self.clics.en;
        let i = self.siguiente.min(c.len().saturating_sub(2));
        let d = match (c.get(i), c.get(i + 1)) {
            (Some(a), Some(b)) => b.0 - a.0,
            _ => f64::from(TASA) * 0.5,
        };
        d / self.plan.paso * f64::from(self.tasa) / f64::from(TASA)
    }

    /// Cuenta en silencio antes de empezar. `true` mientras no haya que tocar.
    fn contar(&mut self, muestras: usize) -> bool {
        let falta = self.mando.contando.load(Ordering::Acquire);
        // Se empezó, se paró o se volvió a empezar desde la última vez.
        if falta != self.quedaban {
            self.quedaban = falta;
            self.contados = 0;
            self.espera = 0.0;
        }
        if falta == 0 {
            return false;
        }
        let cuenta = self.mando.cuenta.load(Ordering::Acquire);
        let (total, compas) = (cuenta >> 8, (cuenta & 0xff).max(1));
        let largo = muestras as f64;
        while self.espera < largo {
            if self.contados >= total {
                self.quedaban = 0;
                break;
            }
            self.golpear(self.espera as usize, self.contados.is_multiple_of(compas));
            self.quedaban = total - self.contados;
            self.contados += 1;
            self.espera += self.pulso();
        }
        self.espera -= largo;
        // Si mientras tanto se paró, manda la parada.
        let _ = self.mando.contando.compare_exchange(
            falta,
            self.quedaban,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        self.quedaban > 0
    }

    /// Una muestra del golpe del metrónomo.
    fn clic(&mut self, i: usize) -> f32 {
        for g in &mut self.golpes {
            if g.is_some_and(|(en, _)| en <= i) {
                self.golpe = g.take().map(|(_, fuerte)| (0.0, fuerte));
            }
        }
        let Some((t, fuerte)) = &mut self.golpe else {
            return 0.0;
        };
        let hz = if *fuerte { 1_760.0 } else { 1_174.66 };
        let y = (*t * hz * std::f32::consts::TAU).sin() * (-*t * 60.0).exp();
        *t += 1.0 / self.tasa as f32;
        if *t > 0.12 {
            self.golpe = None;
        }
        y * 0.5
    }

    fn poner_al_dia(&mut self) {
        let v = self.mando.version.load(Ordering::Acquire);
        if v == self.version {
            return;
        }
        let Ok(mut nuevo) = self.mando.plan.try_lock() else {
            return;
        };
        std::mem::swap(&mut self.plan, &mut *nuevo);
        drop(nuevo);
        let primera = self.version == 0;
        self.version = v;
        self.aplicar(primera);
    }

    /// Lleva el plan a los procesadores; la primera vez, sin rampas.
    fn aplicar(&mut self, primera: bool) {
        self.tramo = 0;
        for (p, c) in self.procesadores.iter_mut().zip(&self.plan.cadenas) {
            if let Some(c) = c {
                p.fijar(*c);
            }
        }
        self.maestra.fijar(self.plan.maestra);
        self.mando_tono
            .centesimas
            .store(self.plan.centesimas, Ordering::Relaxed);
        if primera {
            self.mezcla = self.plan.mezcla;
            self.suma = self.plan.suma;
            self.resta = self.plan.resta;
            self.publico = self.plan.publico;
            self.tratada = self
                .plan
                .cadenas
                .each_ref()
                .map(|c| f32::from(u8::from(c.is_some())));
        }
    }

    /// Dónde leer en la canción, y desde dónde se viene si hay que fundir.
    fn lugar(&mut self) -> (f64, Option<(f64, f32)>) {
        let t = &self.plan.tramos;
        let dentro = |i: usize| {
            t.get(i)
                .is_some_and(|(e, a, b)| self.p >= *e && self.p < e + b - a)
        };
        if !dentro(self.tramo) {
            self.tramo = if dentro(self.tramo + 1) {
                self.tramo + 1
            } else {
                t.partition_point(|(e, _, _)| *e <= self.p)
                    .saturating_sub(1)
            };
        }
        let Some((e, a, _)) = t.get(self.tramo).copied() else {
            return (0.0, None);
        };
        let d = self.p - e;
        let previo = self
            .tramo
            .checked_sub(1)
            .and_then(|i| t.get(i))
            .filter(|(_, _, fin)| d < UNION && (fin - a).abs() > 0.5)
            .map(|(_, _, fin)| (fin + d, (d / UNION) as f32));
        (a + d, previo)
    }

    fn muestra(&mut self, k: f32) -> [f32; 2] {
        let (aqui, previo) = self.lugar();
        let m = Arc::clone(&self.mando.material);
        let sacar = |x: &Pista, extra: f64| {
            let y = leer(x, aqui + extra);
            let Some((antes, f)) = previo else { return y };
            let (s, c) = (f * std::f32::consts::FRAC_PI_2).sin_cos();
            let z = leer(x, antes + extra);
            [y[0] * s + z[0] * c, y[1] * s + z[1] * c]
        };
        let ir = |v: &mut f32, a: f32| *v += (a - *v) * k;
        ir(&mut self.mezcla, self.plan.mezcla);
        ir(&mut self.publico, self.plan.publico);
        let mut y = [0.0; 2];
        if self.mezcla > 1e-5 {
            y = sacar(&m.mezcla, 0.0).map(|v| v * self.mezcla);
        }
        for (i, s) in m.stems.iter().flatten().enumerate() {
            for j in 0..2 {
                ir(&mut self.suma[i][j], self.plan.suma[i][j]);
            }
            ir(&mut self.resta[i], self.plan.resta[i]);
            let con = self.plan.cadenas[i].is_some();
            ir(&mut self.tratada[i], f32::from(u8::from(con)));
            let suma = self.suma[i];
            if suma[0].max(suma[1]).max(self.resta[i]) < 1e-5 {
                continue;
            }
            let seca = sacar(s, 0.0);
            let mut z = seca;
            if self.tratada[i] > 1e-4 {
                // La cadena retrasa: se le da la canción un poco por delante.
                let l = self.procesadores[i].latencia() as f64 * self.plan.paso * f64::from(TASA)
                    / f64::from(self.tasa.max(1));
                let t = self.procesadores[i].muestra(sacar(s, l));
                for j in 0..2 {
                    z[j] += (t[j] - z[j]) * self.tratada[i];
                }
            }
            for j in 0..2 {
                y[j] += z[j] * suma[j] - seca[j] * self.resta[i];
            }
        }
        if self.publico > 1e-5 {
            if let Some(g) = m.publico.get() {
                let g = sacar(g, 0.0);
                y[0] += g[0] * self.publico;
                y[1] += g[1] * self.publico;
            }
        }
        y
    }

    fn fundido(&self) -> f32 {
        let sale = self.p / self.plan.paso;
        let queda = (self.plan.total - self.p) / self.plan.paso;
        let g = |d: f64, n: f64| {
            if n > 0.0 {
                (d / n).clamp(0.0, 1.0).powi(2) as f32
            } else {
                1.0
            }
        };
        g(sale, self.plan.entrada) * g(queda, self.plan.salida)
    }
}

impl Sound for Fuente {
    fn process(&mut self, out: &mut [Frame], dt: f64, info: &Info) {
        out.fill(Frame::ZERO);
        let tasa = (1.0 / dt).round() as u32;
        if tasa != self.tasa && dt > 0.0 {
            // Cambió el dispositivo de salida: se rehace todo a su tasa.
            let mut otra = Self::nueva(Arc::clone(&self.mando), tasa);
            std::mem::swap(&mut otra.plan, &mut self.plan);
            otra.p = self.p;
            std::mem::swap(&mut otra.clics, &mut self.clics);
            otra.version_clics = self.version_clics;
            otra.version = self.version;
            otra.aplicar(true);
            *self = otra;
        }
        self.poner_al_dia();
        self.clics_al_dia();
        if self.plan.total <= 0.0 {
            return;
        }
        let salto = self.mando.salto.swap(SIN_SALTO, Ordering::AcqRel);
        if salto != SIN_SALTO {
            let p = salto as f64 / 1e6 * f64::from(TASA) * self.plan.paso;
            self.p = p.clamp(0.0, self.plan.total);
            self.ganancia = 0.0;
            self.colocar_clics();
        }
        let suena = self.mando.sonando.load(Ordering::Acquire);
        let volumen_clic = self.clics.volumen;
        if !suena && self.ganancia <= 1e-4 {
            self.ganancia = 0.0;
            self.golpes = [None; GOLPES];
            return;
        }
        if suena && self.contar(out.len()) {
            // La cuenta atrás se oye aunque el metrónomo esté callado.
            let v = if volumen_clic > 0.0 {
                volumen_clic
            } else {
                0.6
            };
            for (i, f) in out.iter_mut().enumerate() {
                *f = Frame::from_mono(self.clic(i) * v);
            }
            return;
        }
        let k = 1.0 / (SUAVIZADO_SEG * self.tasa as f32);
        let paso = f64::from(TASA) * dt * self.plan.paso;
        for (i, f) in out.iter_mut().enumerate() {
            let objetivo = if suena { 1.0 } else { 0.0 };
            self.ganancia += (objetivo - self.ganancia) * k;
            let g = self.fundido();
            let y = self.muestra(k);
            *f = Frame::new(y[0] * g, y[1] * g);
            if volumen_clic > 0.0 {
                let (aqui, _) = self.lugar();
                while let Some((t, fuerte)) = self.clics.en.get(self.siguiente).copied() {
                    if t > aqui {
                        break;
                    }
                    self.siguiente += 1;
                    self.golpear(i, fuerte);
                }
            }
            self.p += paso;
            if let Some((a, b)) = self.plan.repetir {
                if self.p >= b && self.p - paso < b {
                    self.p = a + (self.p - b);
                    self.colocar_clics();
                }
            }
            if self.p >= self.plan.total {
                self.p = 0.0;
                self.ganancia = 0.0;
                self.mando.tocar(false);
                break;
            }
        }
        kira::effect::Effect::process(&mut self.tono, out, dt, info);
        for (i, f) in out.iter_mut().enumerate() {
            let y = self.maestra.muestra([f.left, f.right]);
            *f = Frame::new(y[0], y[1]) * self.ganancia.max(0.0);
            // El metrónomo va aparte: ni el tono ni los efectos lo tocan.
            let c = self.clic(i);
            if volumen_clic > 0.0 {
                // La música cede lo que ocupa el golpe: al 200 % no satura.
                let c = c * volumen_clic;
                *f = *f * (1.0 - c.abs()).max(0.0) + Frame::from_mono(c);
            }
        }
        // Un salto pedido mientras tanto manda sobre la posición de este bloque.
        if self.mando.salto.load(Ordering::Acquire) == SIN_SALTO {
            let seg = self.p / f64::from(TASA) / self.plan.paso;
            self.mando
                .posicion
                .store((seg * 1e6) as u64, Ordering::Relaxed);
        }
    }

    fn finished(&self) -> bool {
        self.mando.cerrada.load(Ordering::Acquire)
    }
}

/// Lo que la interfaz necesita para dibujar la canción abierta.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Proyecto {
    #[ts(type = "number")]
    pub pista_id: i64,
    pub segundos: f64,
    /// `false` sin el separador: se edita la canción entera, sin sus pistas.
    pub con_pistas: bool,
    pub ondas: Ondas,
}

#[derive(Default)]
struct Abierta {
    pista: i64,
    mando: Option<Arc<MandoMesa>>,
}

/// La canción abierta en el editor. Solo hay una.
#[derive(Default)]
pub struct Mesa {
    abierta: Mutex<Abierta>,
    /// Abrir otra, o cerrar, cancela la que se estuviera abriendo.
    turno: AtomicU64,
    /// Cancela la exportación en curso.
    cancelar: AtomicBool,
}

impl Mesa {
    /// Crea la canción editada a toda calidad. `seguir` recibe el avance.
    ///
    /// # Errors
    ///
    /// [`NsError::Cancelled`]; los de la lectura, la separación y el render.
    pub fn exportar(
        &self,
        versiones: &super::versiones::Versiones,
        pista: i64,
        receta: Receta,
        avisar: &dyn Fn(f64),
    ) -> NsResult<Estereo> {
        self.cancelar.store(false, Ordering::Release);
        let sigue = || !self.cancelar.load(Ordering::Acquire);
        let receta = receta.saneada();
        let parte = if receta.necesita_pistas() { 0.5 } else { 0.0 };
        let (mezcla, stems) = if receta.necesita_pistas() {
            let (m, s) = versiones.pistas_de(pista, &mut |p| {
                avisar(p * parte);
                sigue()
            })?;
            (m, Some(s))
        } else {
            (versiones.mezcla_de(pista)?, None)
        };
        render::crear(&mezcla, stems.as_ref(), &receta, &mut |p| {
            avisar(parte + (1.0 - parte) * p);
            sigue()
        })
    }

    pub fn cancelar_exportacion(&self) {
        self.cancelar.store(true, Ordering::Release);
    }

    /// Lee la canción y la separa en pistas si se puede. `seguir` recibe el avance.
    ///
    /// # Errors
    ///
    /// [`NsError::Cancelled`] si se abre otra o se cierra; los de la lectura y la
    /// separación.
    pub fn abrir(
        &self,
        versiones: &super::versiones::Versiones,
        pista: i64,
        separar: bool,
        receta: Receta,
        avisar: &dyn Fn(f64),
    ) -> NsResult<Proyecto> {
        let turno = self.cerrar();
        let sigue = || self.turno.load(Ordering::Acquire) == turno;
        let material = if separar {
            let (mezcla, stems) = versiones.pistas_de(pista, &mut |p| {
                avisar(p);
                sigue()
            })?;
            Material::nuevo(&mezcla, Some(&stems))?
        } else {
            Material::nuevo(&versiones.mezcla_de(pista)?, None)?
        };
        let material = Arc::new(material);
        let ondas = material.ondas();
        // Una receta que pide pistas, sin ellas, se abre como la canción entera.
        let mando = MandoMesa::nuevo(Arc::clone(&material), receta)
            .or_else(|_| MandoMesa::nuevo(Arc::clone(&material), Receta::default()))?;
        let mut g = self.abierta.lock().unwrap_or_else(PoisonError::into_inner);
        if !sigue() {
            return Err(NsError::Cancelled);
        }
        *g = Abierta {
            pista,
            mando: Some(Arc::new(mando)),
        };
        Ok(Proyecto {
            pista_id: pista,
            segundos: material.segundos(),
            con_pistas: material.con_pistas(),
            ondas,
        })
    }

    /// Suelta la canción abierta y devuelve el turno nuevo.
    pub fn cerrar(&self) -> u64 {
        let mut g = self.abierta.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(m) = std::mem::take(&mut *g).mando {
            m.cerrar();
        }
        self.turno.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// La mesa de esa canción.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si la abierta es otra o no hay.
    pub fn de(&self, pista: i64) -> NsResult<Arc<MandoMesa>> {
        let g = self.abierta.lock().unwrap_or_else(PoisonError::into_inner);
        g.mando
            .as_ref()
            .filter(|_| g.pista == pista)
            .map(Arc::clone)
            .ok_or(NsError::InvalidInput)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estudio::receta::{AjustePista, Pistas};
    use kira::info::MockInfoBuilder;

    fn tono(hz: f32, seg: f32, nivel: f32) -> Estereo {
        let n = (seg * TASA as f32) as usize;
        let v: Vec<f32> = (0..n)
            .map(|i| (i as f32 / TASA as f32 * hz * std::f32::consts::TAU).sin() * nivel)
            .collect();
        (v.clone(), v)
    }

    fn material() -> Arc<Material> {
        let s: Stems = [
            tono(200.0, 4.0, 0.1),
            tono(80.0, 4.0, 0.1),
            tono(500.0, 4.0, 0.1),
            tono(1000.0, 4.0, 0.1),
        ];
        let mut m = s[0].clone();
        for x in &s[1..] {
            for (v, s) in m.0.iter_mut().zip(&x.0) {
                *v += s;
            }
            for (v, s) in m.1.iter_mut().zip(&x.1) {
                *v += s;
            }
        }
        Arc::new(Material::nuevo(&m, Some(&s)).unwrap())
    }

    #[test]
    fn el_metronomo_marca_los_pulsos_a_cualquier_velocidad_y_cuenta_antes() {
        let callada = Receta {
            tempo: 0.5,
            pistas: Pistas {
                voz: AjustePista {
                    volumen: 0.0,
                    ..AjustePista::default()
                },
                bateria: AjustePista {
                    volumen: 0.0,
                    ..AjustePista::default()
                },
                bajo: AjustePista {
                    volumen: 0.0,
                    ..AjustePista::default()
                },
                otros: AjustePista {
                    volumen: 0.0,
                    ..AjustePista::default()
                },
            },
            ..Receta::default()
        };
        let mando = Arc::new(MandoMesa::nuevo(material(), callada.clone()).unwrap());
        let pulsos: Vec<f64> = (0..8).map(|i| f64::from(i) * 0.5).collect();
        assert!(mando.metronomo(&[1.0, 0.5], 4, 1.0, 0).is_err());
        // Al doble se oye más y nunca se pasa del tope.
        let pico = |volumen: f32| {
            let mando = Arc::new(MandoMesa::nuevo(material(), callada.clone()).unwrap());
            mando.metronomo(&pulsos, 4, volumen, 2).unwrap();
            mando.tocar(true);
            let mut f = Fuente::nueva(Arc::clone(&mando), 48_000);
            let y = sonar(&mut f, 1.0, 48_000);
            y.iter().fold(0.0_f32, |m, v| m.max(v.abs()))
        };
        let (normal, doble, pasado) = (pico(1.0), pico(MAX_CLIC), pico(9.0));
        assert!(doble > normal * 1.3 && doble <= 1.0, "{normal} {doble}");
        assert!((pasado - doble).abs() < 0.05);
        mando.metronomo(&pulsos, 4, 1.0, 2).unwrap();
        mando.tocar(true);
        assert_eq!(mando.estado().contando, 2);
        let mut f = Fuente::nueva(Arc::clone(&mando), 48_000);
        let y = sonar(&mut f, 5.0, 48_000);
        // A media velocidad hay un golpe por segundo; los dos primeros cuentan.
        let mut golpes = Vec::new();
        let mut calla = 0;
        for (i, v) in y.iter().enumerate() {
            if v.abs() > 0.05 {
                if calla > 20_000 || golpes.is_empty() {
                    golpes.push(i as f64 / 48_000.0);
                }
                calla = 0;
            } else {
                calla += 1;
            }
        }
        assert_eq!(golpes.len(), 5, "{golpes:?}");
        for (i, g) in golpes.iter().enumerate() {
            assert!((g - i as f64).abs() < 0.01, "{golpes:?}");
        }
        let e = mando.estado();
        assert_eq!(e.contando, 0);
        assert!((e.posicion_seg - 3.0).abs() < 0.02, "{e:?}");
    }

    fn sonar(f: &mut Fuente, seg: f64, tasa: u32) -> Vec<f32> {
        let info = MockInfoBuilder::new().build();
        let mut todo = Vec::new();
        for _ in 0..(seg * f64::from(tasa) / 128.0) as usize {
            let mut b = [Frame::ZERO; 128];
            f.process(&mut b, 1.0 / f64::from(tasa), &info);
            todo.extend(b.iter().map(|f| f.left));
        }
        todo
    }

    fn nivel(x: &[f32], hz: f32, tasa: u32) -> f32 {
        let (mut a, mut b) = (0.0f32, 0.0f32);
        for (i, v) in x.iter().enumerate() {
            let w = i as f32 / tasa as f32 * hz * std::f32::consts::TAU;
            a += v * w.cos();
            b += v * w.sin();
        }
        a.hypot(b) * 2.0 / x.len() as f32
    }

    fn callada() -> AjustePista {
        AjustePista {
            volumen: 0.0,
            ..AjustePista::default()
        }
    }

    #[test]
    fn se_oye_cada_pista_con_su_volumen_y_cambia_sin_parar() {
        let m = Arc::new(MandoMesa::nuevo(material(), Receta::default()).unwrap());
        let mut f = Fuente::nueva(Arc::clone(&m), 48_000);
        assert!(sonar(&mut f, 0.2, 48_000).iter().all(|v| *v == 0.0));
        m.tocar(true);
        let x = sonar(&mut f, 1.0, 48_000);
        assert!((nivel(&x[24_000..], 1000.0, 48_000) - 0.1).abs() < 0.01);

        let mut r = Receta::default();
        r.pistas.voz = callada();
        m.fijar(r.clone(), None).unwrap();
        let x = sonar(&mut f, 1.0, 48_000);
        assert!(nivel(&x[24_000..], 1000.0, 48_000) < 0.003);
        assert!((nivel(&x[24_000..], 500.0, 48_000) - 0.1).abs() < 0.01);

        // Con tres calladas deja de partir de la mezcla.
        r.pistas.bateria = callada();
        r.pistas.bajo = callada();
        m.fijar(r, None).unwrap();
        let x = sonar(&mut f, 1.0, 48_000);
        assert!(nivel(&x[24_000..], 200.0, 48_000) < 0.003);
        assert!((nivel(&x[24_000..], 500.0, 48_000) - 0.1).abs() < 0.01);
    }

    #[test]
    fn los_cortes_cambian_la_duracion_y_al_acabar_vuelve_al_principio() {
        let r = Receta {
            tramos: vec![
                Tramo {
                    desde: 2.0,
                    hasta: 2.5,
                },
                Tramo {
                    desde: 0.0,
                    hasta: 0.5,
                },
            ],
            ..Receta::default()
        };
        let m = Arc::new(MandoMesa::nuevo(material(), r).unwrap());
        let mut f = Fuente::nueva(Arc::clone(&m), TASA);
        m.tocar(true);
        sonar(&mut f, 0.75, TASA);
        assert!((m.estado().posicion_seg - 0.75).abs() < 0.01);
        assert!(m.estado().sonando);
        sonar(&mut f, 0.5, TASA);
        assert_eq!(
            m.estado(),
            EstadoMesa {
                sonando: false,
                posicion_seg: 0.0,
                contando: 0,
            }
        );
    }

    #[test]
    fn repite_el_tramo_elegido_y_salta_donde_se_pide() {
        let m = Arc::new(MandoMesa::nuevo(material(), Receta::default()).unwrap());
        let mut f = Fuente::nueva(Arc::clone(&m), TASA);
        m.fijar(
            Receta::default(),
            Some(Tramo {
                desde: 1.0,
                hasta: 1.5,
            }),
        )
        .unwrap();
        m.buscar(1.2);
        assert!((m.estado().posicion_seg - 1.2).abs() < 1e-3);
        m.tocar(true);
        sonar(&mut f, 3.0, TASA);
        let p = m.estado().posicion_seg;
        assert!((1.0..1.5).contains(&p), "{p}");
    }

    #[test]
    fn el_tempo_conserva_el_tono() {
        let r = Receta {
            tempo: 1.25,
            ..Receta::default()
        };
        let m = Arc::new(MandoMesa::nuevo(material(), r).unwrap());
        let mut f = Fuente::nueva(Arc::clone(&m), TASA);
        m.tocar(true);
        let x = sonar(&mut f, 1.5, TASA);
        let x = &x[TASA as usize / 2..];
        assert!(nivel(x, 1000.0, TASA) > 3.0 * nivel(x, 1250.0, TASA));
        assert!((m.estado().posicion_seg - 1.5).abs() < 0.02);
    }

    #[test]
    fn cambiar_de_salida_no_la_deja_muda() {
        let m = Arc::new(MandoMesa::nuevo(material(), Receta::default()).unwrap());
        let mut f = Fuente::nueva(Arc::clone(&m), TASA);
        m.tocar(true);
        sonar(&mut f, 0.5, TASA);
        let x = sonar(&mut f, 1.0, 96_000);
        assert!((nivel(&x[48_000..], 1000.0, 96_000) - 0.1).abs() < 0.01);
    }

    #[test]
    fn sin_pistas_no_acepta_una_receta_que_las_pide() {
        let solo = Arc::new(Material::nuevo(&tono(300.0, 2.0, 0.2), None).unwrap());
        let mut r = Receta::default();
        let m = MandoMesa::nuevo(Arc::clone(&solo), r.clone()).unwrap();
        r.pistas.voz = callada();
        assert_eq!(m.fijar(r, None), Err(NsError::InvalidInput));
        let o = solo.ondas();
        assert!(o.pistas.is_empty());
        assert_eq!(o.mezcla.len(), 100);
        assert!((i32::from(o.mezcla[50]) - 51).abs() <= 1);
        assert!(Material::nuevo(&(vec![], vec![]), None).is_err());
    }
}
