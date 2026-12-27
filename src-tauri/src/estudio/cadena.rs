//! La cadena de efectos de Studio (ADR-025): lo que se ajusta y cómo suena.
//!
//! Hay **un solo procesador**, el mismo en directo que al crear una versión: lo
//! que se oye al ajustar es exactamente lo que se guarda. En reposo es la
//! identidad exacta: cada etapa apagada no toca ninguna muestra.
//!
//! El orden es el de un estudio: corregir (ecualizador), dar cuerpo (graves y
//! claridad), controlar (dinámica), colocar (anchura, espacio), dar carácter,
//! ambientar y, al final, limitar.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::espacio::Espacio;
use super::filtros::{a_db, a_lineal, Biquad, Coefs, Cruce, Linea, Suave};
use super::sala::Sala;

/// Bandas del ecualizador paramétrico como mucho.
pub const MAX_BANDAS: usize = 32;
/// Cada cuántas muestras se ponen al día los parámetros que se mueven.
const BLOQUE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoBanda {
    Campana,
    EstanteBajo,
    EstanteAlto,
    PasoAlto,
    PasoBajo,
    Ranura,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BandaEq {
    pub tipo: TipoBanda,
    pub hz: f32,
    pub db: f32,
    pub q: f32,
    pub activa: bool,
}

impl BandaEq {
    const NEUTRA: Self = Self {
        tipo: TipoBanda::Campana,
        hz: 1000.0,
        db: 0.0,
        q: 1.0,
        activa: false,
    };

    #[must_use]
    pub fn coefs(&self, tasa: f64) -> Coefs {
        let (hz, db, q) = (f64::from(self.hz), f64::from(self.db), f64::from(self.q));
        match self.tipo {
            _ if !self.activa => Coefs::IDENTIDAD,
            TipoBanda::Campana => Coefs::campana(hz, q, db, tasa),
            TipoBanda::EstanteBajo => Coefs::estante_bajo(hz, q, db, tasa),
            TipoBanda::EstanteAlto => Coefs::estante_alto(hz, q, db, tasa),
            TipoBanda::PasoAlto => Coefs::paso_alto(hz, q, tasa),
            TipoBanda::PasoBajo => Coefs::paso_bajo(hz, q, tasa),
            TipoBanda::Ranura => Coefs::ranura(hz, q, tasa),
        }
    }
}

/// Cómo se coloca la música alrededor de quien escucha con auriculares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum ModoEspacio {
    #[default]
    Apagado,
    /// Cada oído oye un poco del otro canal, como con altavoces.
    Cruzado,
    /// Dos altavoces virtuales delante, en una sala.
    Altavoces,
    /// La música gira alrededor de la cabeza.
    Giro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoSala {
    #[default]
    Intima,
    Estudio,
    Club,
    Teatro,
    Catedral,
    Estadio,
}

/// Todo lo que se puede ajustar. Las cantidades van de 0 (apagado) a 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct Cadena {
    pub entrada_db: f32,
    /// Cota: [`MAX_BANDAS`].
    pub bandas: Vec<BandaEq>,
    /// Cuerpo de graves, también en altavoces que no llegan a ellos.
    pub graves: f32,
    /// Detalle y aire.
    pub claridad: f32,
    /// Compresión en tres bandas: lo flojo sube y nada salta.
    pub pegada: f32,
    /// 0 es mono, 1 como el original, 2 el doble de ancho.
    pub anchura: f32,
    pub espacio: ModoEspacio,
    pub espacio_cantidad: f32,
    /// Vueltas por minuto de [`ModoEspacio::Giro`].
    pub giro_vpm: f32,
    pub sala: TipoSala,
    pub ambiente: f32,
    /// Saturación de cinta.
    pub cinta: f32,
    /// Vaivén de tono de un vinilo o una cinta gastada.
    pub vaiven: f32,
    /// Crujido de vinilo.
    pub crujido: f32,
    /// Soplo de una emisora lejana.
    pub soplo: f32,
    /// Menos resolución, como un muestreador antiguo.
    pub grano: f32,
    pub salida_db: f32,
}

impl Default for Cadena {
    fn default() -> Self {
        Self {
            entrada_db: 0.0,
            bandas: Vec::new(),
            graves: 0.0,
            claridad: 0.0,
            pegada: 0.0,
            anchura: 1.0,
            espacio: ModoEspacio::Apagado,
            espacio_cantidad: 1.0,
            giro_vpm: 6.0,
            sala: TipoSala::Intima,
            ambiente: 0.0,
            cinta: 0.0,
            vaiven: 0.0,
            crujido: 0.0,
            soplo: 0.0,
            grano: 0.0,
            salida_db: 0.0,
        }
    }
}

fn acotar(x: f32, min: f32, max: f32, si_no: f32) -> f32 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        si_no
    }
}

impl Cadena {
    /// La misma cadena con cada valor dentro de su margen: lo que llega de la
    /// interfaz o de un archivo no puede romper el sonido.
    #[must_use]
    pub fn saneada(mut self) -> Self {
        self.bandas.truncate(MAX_BANDAS);
        for b in &mut self.bandas {
            b.hz = acotar(b.hz, 20.0, 20_000.0, 1000.0);
            b.db = acotar(b.db, -24.0, 24.0, 0.0);
            b.q = acotar(b.q, 0.1, 18.0, 1.0);
        }
        for x in [&mut self.entrada_db, &mut self.salida_db] {
            *x = acotar(*x, -24.0, 24.0, 0.0);
        }
        for x in [
            &mut self.graves,
            &mut self.claridad,
            &mut self.pegada,
            &mut self.espacio_cantidad,
            &mut self.ambiente,
            &mut self.cinta,
            &mut self.vaiven,
            &mut self.crujido,
            &mut self.soplo,
            &mut self.grano,
        ] {
            *x = acotar(*x, 0.0, 1.0, 0.0);
        }
        self.anchura = acotar(self.anchura, 0.0, 2.0, 1.0);
        self.giro_vpm = acotar(self.giro_vpm, 1.0, 30.0, 6.0);
        self
    }

    /// Lo que el hilo de audio copia: tamaño fijo, sin memoria que reservar.
    #[must_use]
    pub fn compilada(self) -> Compilada {
        let c = self.saneada();
        let mut bandas = [BandaEq::NEUTRA; MAX_BANDAS];
        for (a, b) in bandas.iter_mut().zip(&c.bandas) {
            *a = *b;
        }
        Compilada {
            entrada: a_lineal(c.entrada_db),
            bandas,
            cuantas: c.bandas.len(),
            graves: c.graves,
            claridad: c.claridad,
            pegada: c.pegada,
            anchura: c.anchura,
            espacio: c.espacio,
            espacio_cantidad: c.espacio_cantidad,
            giro_vpm: c.giro_vpm,
            sala: c.sala,
            ambiente: c.ambiente,
            cinta: c.cinta,
            vaiven: c.vaiven,
            crujido: c.crujido,
            soplo: c.soplo,
            grano: c.grano,
            salida: a_lineal(c.salida_db),
        }
    }

    /// La curva del ecualizador en `hz`, para dibujarla: la misma que suena.
    #[must_use]
    pub fn curva(&self, hz: &[f32], tasa: f64) -> Vec<f32> {
        let coefs: Vec<Coefs> = self.bandas.iter().map(|b| b.coefs(tasa)).collect();
        hz.iter()
            .map(|h| {
                coefs
                    .iter()
                    .map(|c| c.db_en(f64::from(*h), tasa))
                    .sum::<f64>() as f32
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Compilada {
    entrada: f32,
    bandas: [BandaEq; MAX_BANDAS],
    cuantas: usize,
    graves: f32,
    claridad: f32,
    pegada: f32,
    anchura: f32,
    espacio: ModoEspacio,
    espacio_cantidad: f32,
    giro_vpm: f32,
    sala: TipoSala,
    ambiente: f32,
    cinta: f32,
    vaiven: f32,
    crujido: f32,
    soplo: f32,
    grano: f32,
    salida: f32,
}

/// Un compresor de una banda, con los dos canales enlazados: si cada uno
/// comprimiera por su cuenta, la imagen estéreo se movería.
#[derive(Debug, Clone, Copy)]
struct Compresor {
    nivel: f32,
    ataque: f32,
    caida: f32,
    umbral_db: f32,
}

impl Compresor {
    fn nuevo(ataque_ms: f32, caida_ms: f32, umbral_db: f32, tasa: f32) -> Self {
        let k = |ms: f32| 1.0 - (-1.0 / (ms * 0.001 * tasa)).exp();
        Self {
            nivel: 0.0,
            ataque: k(ataque_ms),
            caida: k(caida_ms),
            umbral_db,
        }
    }

    /// La ganancia para esta muestra. `cantidad` sube la proporción hasta 3:1 y
    /// lo que se recupera después.
    #[inline]
    fn ganancia(&mut self, x: [f32; 2], cantidad: f32) -> f32 {
        let p = x[0].abs().max(x[1].abs());
        let k = if p > self.nivel {
            self.ataque
        } else {
            self.caida
        };
        self.nivel += (p - self.nivel) * k;
        let db = a_db(self.nivel);
        let sobra = db - self.umbral_db;
        // Rodilla de 8 dB: la compresión entra sin que se note cuándo.
        let efectiva = if sobra <= -4.0 {
            0.0
        } else if sobra < 4.0 {
            (sobra + 4.0).powi(2) / 16.0
        } else {
            sobra
        };
        let proporcion = 1.0 + 2.0 * cantidad;
        let reduce = efectiva * (1.0 - 1.0 / proporcion);
        a_lineal(6.0 * cantidad - reduce)
    }
}

/// Limitador con anticipación y picos verdaderos: mira 2,5 ms por delante y baja
/// el volumen antes del pico en vez de recortarlo. Los picos entre muestras, que
/// solo aparecen al convertir a analógico, se buscan a cuatro veces la tasa.
struct Limitador {
    linea: [Linea; 2],
    historia: [[f32; 12]; 2],
    /// Los picos de la ventana, de mayor a menor: el primero es el máximo.
    cola: std::collections::VecDeque<(u64, f32)>,
    t: u64,
    ventana: usize,
    ganancia: f32,
    vuelta: f32,
    baja: f32,
    fases: [[f32; 12]; 3],
}

/// −1 dB de pico verdadero, lo que piden las normas de sonoridad.
const TECHO: f32 = 0.891;

impl Limitador {
    fn nuevo(tasa: f32) -> Self {
        let ventana = (tasa * 0.0025) as usize;
        let mut fases = [[0.0; 12]; 3];
        for (f, fase) in fases.iter_mut().enumerate() {
            let d = (f + 1) as f32 / 4.0;
            let mut suma = 0.0;
            for (n, h) in fase.iter_mut().enumerate() {
                let x = n as f32 - 5.0 - d;
                let s = if x.abs() < 1e-6 {
                    1.0
                } else {
                    (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x)
                };
                *h = s * (std::f32::consts::PI * x / 13.0).cos().powi(2);
                suma += *h;
            }
            for h in fase.iter_mut() {
                *h /= suma;
            }
        }
        Self {
            linea: [Linea::nueva(ventana + 16), Linea::nueva(ventana + 16)],
            historia: [[0.0; 12]; 2],
            cola: std::collections::VecDeque::with_capacity(ventana + 2),
            t: 0,
            ventana,
            ganancia: 1.0,
            vuelta: 1.0 - (-1.0 / (0.08 * tasa)).exp(),
            baja: 1.0 - (-5.0 / ventana as f32).exp(),
            fases,
        }
    }

    fn latencia(&self) -> usize {
        self.ventana + 6
    }

    #[inline]
    fn procesar(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mut pico = 0.0f32;
        for (k, v) in x.iter().enumerate() {
            let h = &mut self.historia[k];
            h.copy_within(0..11, 1);
            h[0] = *v;
            pico = pico.max(h[5].abs()).max(h[6].abs());
            // Entre muestras solo puede haber un pico mayor si ya se está cerca.
            if pico > TECHO * 0.6 {
                for f in &self.fases {
                    let y: f32 = f.iter().zip(h.iter()).map(|(a, b)| a * b).sum();
                    pico = pico.max(y.abs());
                }
            }
            self.linea[k].meter(*v);
        }
        self.t += 1;
        while self.cola.back().is_some_and(|b| b.1 <= pico) {
            self.cola.pop_back();
        }
        self.cola.push_back((self.t, pico));
        while self
            .cola
            .front()
            .is_some_and(|f| f.0 + self.ventana as u64 <= self.t)
        {
            self.cola.pop_front();
        }
        let maximo = self.cola.front().map_or(0.0, |f| f.1);
        let objetivo = if maximo > TECHO { TECHO / maximo } else { 1.0 };
        let k = if objetivo < self.ganancia {
            self.baja
        } else {
            self.vuelta
        };
        self.ganancia += (objetivo - self.ganancia) * k;
        if self.ganancia > 0.999_999 {
            self.ganancia = 1.0;
        }
        let n = self.latencia();
        let mut y = [0.0; 2];
        for (y, linea) in y.iter_mut().zip(&self.linea) {
            // La bajada es exponencial y le falta un 0,7 % al llegar: el resto se
            // recorta suave, muy por debajo de lo audible.
            *y = (linea.hace(n) * self.ganancia).clamp(-0.9, 0.9);
        }
        y
    }
}

/// Un generador propio y determinista: la misma versión de una canción suena
/// igual cada vez que se crea.
#[derive(Clone, Copy)]
struct Azar(u32);

impl Azar {
    #[inline]
    fn uno(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

pub struct Procesador {
    tasa: f32,
    meta: Compilada,
    /// Si la meta cambió y algo sigue moviéndose hacia ella.
    moviendo: bool,
    entrada: Suave,
    salida: Suave,
    eq: [Biquad; MAX_BANDAS],
    eq_valor: [BandaEq; MAX_BANDAS],
    graves: Suave,
    graves_bajo: Biquad,
    graves_banda: [Biquad; 2],
    graves_estante: Biquad,
    claridad: Suave,
    claridad_alto: Biquad,
    claridad_salida: Biquad,
    pegada: Suave,
    cruces: [Cruce; 2],
    /// Compensa en los graves la fase que el segundo cruce da a lo demás.
    fase: Cruce,
    compresores: [Compresor; 3],
    anchura: Suave,
    espacio: Espacio,
    ambiente: Suave,
    sala: Sala,
    cinta: Suave,
    cinta_techo: Biquad,
    vaiven: Suave,
    vaiven_linea: [Linea; 2],
    vaiven_fase: [f32; 2],
    crujido: Suave,
    crujido_resto: [f32; 2],
    crujido_filtro: Biquad,
    soplo: Suave,
    soplo_filtro: [Biquad; 2],
    grano: Suave,
    grano_cuenta: f32,
    grano_valor: [f32; 2],
    azar: Azar,
    limitador: Limitador,
    n: usize,
}

impl Procesador {
    #[must_use]
    pub fn nuevo(cadena: Cadena, tasa: u32) -> Self {
        let t = tasa.max(8000) as f32;
        let d = f64::from(t);
        let q = std::f64::consts::FRAC_1_SQRT_2;
        let meta = cadena.compilada();
        let mut p = Self {
            tasa: t,
            meta,
            moviendo: false,
            entrada: Suave::en(meta.entrada),
            salida: Suave::en(meta.salida),
            eq: [Biquad::nuevo(Coefs::IDENTIDAD); MAX_BANDAS],
            eq_valor: meta.bandas,
            graves: Suave::en(meta.graves),
            graves_bajo: Biquad::nuevo(Coefs::paso_bajo(110.0, q, d)),
            graves_banda: [
                Biquad::nuevo(Coefs::paso_alto(70.0, q, d)),
                Biquad::nuevo(Coefs::paso_bajo(420.0, q, d)),
            ],
            graves_estante: Biquad::nuevo(Coefs::estante_bajo(
                90.0,
                q,
                f64::from(meta.graves) * 5.0,
                d,
            )),
            claridad: Suave::en(meta.claridad),
            claridad_alto: Biquad::nuevo(Coefs::paso_alto(3200.0, q, d)),
            claridad_salida: Biquad::nuevo(Coefs::paso_alto(5000.0, q, d)),
            pegada: Suave::en(meta.pegada),
            cruces: [Cruce::nuevo(140.0, d), Cruce::nuevo(2600.0, d)],
            fase: Cruce::nuevo(2600.0, d),
            compresores: [
                Compresor::nuevo(25.0, 180.0, -20.0, t),
                Compresor::nuevo(12.0, 140.0, -22.0, t),
                Compresor::nuevo(4.0, 90.0, -28.0, t),
            ],
            anchura: Suave::en(meta.anchura),
            espacio: Espacio::nuevo(meta.espacio, t),
            ambiente: Suave::en(meta.ambiente),
            sala: Sala::nueva(meta.sala, t),
            cinta: Suave::en(meta.cinta),
            cinta_techo: Biquad::nuevo(Coefs::paso_bajo(11_000.0, q, d)),
            vaiven: Suave::en(meta.vaiven),
            vaiven_linea: [
                Linea::nueva((t * 0.03) as usize),
                Linea::nueva((t * 0.03) as usize),
            ],
            vaiven_fase: [0.0; 2],
            crujido: Suave::en(meta.crujido),
            crujido_resto: [0.0; 2],
            crujido_filtro: Biquad::nuevo(Coefs::paso_alto(900.0, q, d)),
            soplo: Suave::en(meta.soplo),
            soplo_filtro: [
                Biquad::nuevo(Coefs::paso_alto(500.0, q, d)),
                Biquad::nuevo(Coefs::paso_bajo(5000.0, q, d)),
            ],
            grano: Suave::en(meta.grano),
            grano_cuenta: 0.0,
            grano_valor: [0.0; 2],
            azar: Azar(0x9e37_79b9),
            limitador: Limitador::nuevo(t),
            n: 0,
        };
        for (f, b) in p.eq.iter_mut().zip(&meta.bandas) {
            f.c = b.coefs(d);
        }
        p
    }

    /// Las muestras de retraso de la salida, para compensarlas al crear un
    /// archivo.
    #[must_use]
    pub fn latencia(&self) -> usize {
        self.limitador.latencia()
    }

    /// Cambia los ajustes sin cortes: cada valor va al suyo en unas centésimas.
    pub fn fijar(&mut self, c: Compilada) {
        for (v, m) in self.eq_valor.iter_mut().zip(&c.bandas) {
            // Una banda que se enciende o cambia de tipo entra desde plana.
            if v.activa != m.activa || v.tipo != m.tipo {
                *v = BandaEq { db: 0.0, ..*m };
            }
        }
        self.espacio.fijar(c.espacio);
        self.sala.fijar(c.sala);
        self.meta = c;
        self.entrada.objetivo = c.entrada;
        self.salida.objetivo = c.salida;
        self.graves.objetivo = c.graves;
        self.claridad.objetivo = c.claridad;
        self.pegada.objetivo = c.pegada;
        self.anchura.objetivo = c.anchura;
        self.ambiente.objetivo = c.ambiente;
        self.cinta.objetivo = c.cinta;
        self.vaiven.objetivo = c.vaiven;
        self.crujido.objetivo = c.crujido;
        self.soplo.objetivo = c.soplo;
        self.grano.objetivo = c.grano;
        self.moviendo = true;
    }

    fn poner_al_dia(&mut self) {
        let k = 1.0 - (-(BLOQUE as f32) / (0.02 * self.tasa)).exp();
        let d = f64::from(self.tasa);
        let mut mueve = false;
        for i in 0..MAX_BANDAS {
            let (v, m) = (&mut self.eq_valor[i], &self.meta.bandas[i]);
            if v == m {
                continue;
            }
            // La frecuencia se mueve en octavas, como se oye.
            v.hz *= (m.hz / v.hz).powf(k);
            v.db += (m.db - v.db) * k;
            v.q += (m.q - v.q) * k;
            if (v.hz / m.hz - 1.0).abs() < 1e-3
                && (v.db - m.db).abs() < 1e-2
                && (v.q - m.q).abs() < 1e-3
            {
                *v = *m;
            }
            self.eq[i].c = v.coefs(d);
            mueve = true;
        }
        if self.graves.avanzar(k) {
            let db = f64::from(self.graves.valor) * 5.0;
            self.graves_estante.c =
                Coefs::estante_bajo(90.0, std::f64::consts::FRAC_1_SQRT_2, db, d);
            mueve = true;
        }
        for s in [
            &mut self.entrada,
            &mut self.salida,
            &mut self.claridad,
            &mut self.pegada,
            &mut self.anchura,
            &mut self.ambiente,
            &mut self.cinta,
            &mut self.vaiven,
            &mut self.crujido,
            &mut self.soplo,
            &mut self.grano,
        ] {
            mueve |= s.avanzar(k);
        }
        self.moviendo = mueve;
    }

    /// Procesa una muestra de los dos canales.
    pub fn muestra(&mut self, x: [f32; 2]) -> [f32; 2] {
        if self.n.is_multiple_of(BLOQUE) {
            if self.moviendo {
                self.poner_al_dia();
            }
            if self.n.is_multiple_of(4096) {
                for f in &mut self.eq[..self.meta.cuantas] {
                    f.asentar();
                }
            }
        }
        self.n = self.n.wrapping_add(1);
        let mut x = x.map(|v| {
            if v.is_finite() {
                v * self.entrada.valor
            } else {
                0.0
            }
        });

        for (f, b) in self.eq.iter_mut().zip(&self.eq_valor) {
            if b.activa {
                x = f.par(x);
            }
        }
        let g = self.graves.valor;
        if g > 0.0 {
            // Los graves se doblan en sus armónicos: el oído reconstruye la nota
            // aunque el altavoz no llegue a ella.
            let bajo = self.graves_bajo.par(x);
            let armonicos = bajo.map(|b| {
                let y = (b * 3.0).tanh();
                y + 0.5 * y * y
            });
            let armonicos = self.graves_banda[0].par(armonicos);
            let armonicos = self.graves_banda[1].par(armonicos);
            x = self.graves_estante.par(x);
            x = [
                x[0] + armonicos[0] * 0.22 * g,
                x[1] + armonicos[1] * 0.22 * g,
            ];
        }
        let c = self.claridad.valor;
        if c > 0.0 {
            let agudos = self.claridad_alto.par(x);
            let nuevos = agudos.map(|a| {
                let y = (a * 4.0).tanh();
                y + 0.35 * y * y
            });
            let nuevos = self.claridad_salida.par(nuevos);
            x = [
                x[0] + (nuevos[0] * 0.16 + agudos[0] * 0.3) * c,
                x[1] + (nuevos[1] * 0.16 + agudos[1] * 0.3) * c,
            ];
        }
        let p = self.pegada.valor;
        if p > 0.0 {
            let (b, resto) = self.cruces[0].partir(x);
            let (m, a) = self.cruces[1].partir(resto);
            let (b1, b2) = self.fase.partir(b);
            let b = [b1[0] + b2[0], b1[1] + b2[1]];
            let gs = [
                self.compresores[0].ganancia(b, p),
                self.compresores[1].ganancia(m, p),
                self.compresores[2].ganancia(a, p),
            ];
            for k in 0..2 {
                x[k] = b[k] * gs[0] + m[k] * gs[1] + a[k] * gs[2];
            }
        }
        let w = self.anchura.valor;
        if (w - 1.0).abs() > 1e-6 {
            let centro = (x[0] + x[1]) * 0.5;
            let lado = (x[0] - x[1]) * 0.5 * w;
            x = [centro + lado, centro - lado];
        }
        x = self
            .espacio
            .muestra(x, self.meta.espacio_cantidad, self.meta.giro_vpm);
        x = self.caracter(x);
        let a = self.ambiente.valor;
        // La cola sigue sonando al apagarla; en reposo la sala no trabaja.
        if a > 0.0 {
            let r = self.sala.muestra(x);
            x = [
                x[0] * (1.0 - 0.35 * a) + r[0] * a,
                x[1] * (1.0 - 0.35 * a) + r[1] * a,
            ];
        }
        x = x.map(|v| v * self.salida.valor);
        self.limitador.procesar(x)
    }

    fn caracter(&mut self, mut x: [f32; 2]) -> [f32; 2] {
        let t = self.cinta.valor;
        if t > 0.0 {
            let empuje = 1.0 + 4.0 * t;
            let techo = self.cinta_techo.par(x);
            for k in 0..2 {
                let blando = x[k] + (techo[k] - x[k]) * t * 0.7;
                let y = (blando * empuje).tanh() / empuje.sqrt();
                x[k] += (y - x[k]) * t.sqrt();
            }
        }
        let v = self.vaiven.valor;
        for (l, x) in self.vaiven_linea.iter_mut().zip(&x) {
            l.meter(*x);
        }
        if v > 0.0 {
            // El plato que no gira redondo (0,55 Hz) y el temblor del motor (6,3).
            for (f, hz) in self.vaiven_fase.iter_mut().zip([0.55, 6.3]) {
                *f = (*f + hz / self.tasa).fract();
            }
            let s = |f: f32| (std::f32::consts::TAU * f).sin();
            let ms = 4.0 + 2.4 * s(self.vaiven_fase[0]) + 0.10 * s(self.vaiven_fase[1]);
            let n = ms * v * 0.001 * self.tasa;
            x = [
                self.vaiven_linea[0].hace_fraccion(n),
                self.vaiven_linea[1].hace_fraccion(n),
            ];
        }
        let g = self.grano.valor;
        if g > 0.0 {
            self.grano_cuenta += 1.0;
            let paso = 1.0 + 7.0 * g;
            if self.grano_cuenta >= paso {
                self.grano_cuenta -= paso;
                let niveles = 2f32.powf(15.0 - 8.0 * g);
                self.grano_valor = x.map(|v| (v * niveles).round() / niveles);
            }
            for k in 0..2 {
                x[k] += (self.grano_valor[k] - x[k]) * g.sqrt();
            }
        }
        let c = self.crujido.valor;
        if c > 0.0 {
            // Unos cuantos chasquidos por segundo, a cada lado los suyos.
            for resto in &mut self.crujido_resto {
                if self.azar.uno().abs() > 1.0 - 14.0 * c / self.tasa {
                    *resto = self.azar.uno() * 0.5;
                }
                *resto *= -0.72;
            }
            let ruido = self.crujido_filtro.par(self.crujido_resto);
            let polvo = self.azar.uno() * 0.0016;
            x = [
                x[0] + (ruido[0] + polvo) * c * 0.5,
                x[1] + (ruido[1] + polvo) * c * 0.5,
            ];
        }
        let h = self.soplo.valor;
        if h > 0.0 {
            let r = self.azar.uno();
            let r = self.soplo_filtro[0].canal(0, r);
            let r = self.soplo_filtro[1].canal(0, r) * 0.035 * h;
            x = [x[0] + r, x[1] + r];
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u32 = 48_000;

    fn tono(hz: f32, amp: f32, seg: f32) -> Vec<[f32; 2]> {
        (0..(seg * T as f32) as usize)
            .map(|i| [amp * (std::f32::consts::TAU * hz * i as f32 / T as f32).sin(); 2])
            .collect()
    }

    fn pasar(c: Cadena, x: &[[f32; 2]]) -> Vec<[f32; 2]> {
        let mut p = Procesador::nuevo(c, T);
        x.iter().map(|m| p.muestra(*m)).collect()
    }

    fn rms(x: &[[f32; 2]]) -> f32 {
        (x.iter().map(|m| m[0] * m[0]).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// Qué parte de un núcleo pide la cadena con todo encendido. A mano y en
    /// `--release`: `cargo test --release coste_de_la_cadena -- --ignored --nocapture`.
    #[test]
    #[ignore = "mide tiempo: solo tiene sentido a mano y optimizada"]
    fn coste_de_la_cadena() {
        let x = tono(440.0, 0.3, 10.0);
        let banda = |i: usize| BandaEq {
            tipo: TipoBanda::Campana,
            hz: 40.0 * 1.2f32.powi(i as i32),
            db: 2.0,
            q: 1.0,
            activa: true,
        };
        let llena = Cadena {
            bandas: (0..MAX_BANDAS).map(banda).collect(),
            graves: 0.5,
            claridad: 0.5,
            pegada: 0.5,
            anchura: 1.3,
            espacio: ModoEspacio::Altavoces,
            sala: TipoSala::Estadio,
            ambiente: 0.4,
            cinta: 0.4,
            vaiven: 0.3,
            crujido: 0.2,
            soplo: 0.2,
            grano: 0.2,
            ..Cadena::default()
        };
        for (n, c) in [("en reposo", Cadena::default()), ("todo encendido", llena)] {
            let t = std::time::Instant::now();
            std::hint::black_box(pasar(c, &x));
            println!(
                "{n}: {:.2} % de un núcleo",
                t.elapsed().as_secs_f64() * 10.0
            );
        }
    }

    #[test]
    fn en_reposo_es_la_identidad_exacta_con_su_retraso() {
        let x = tono(440.0, 0.5, 0.2);
        let l = Procesador::nuevo(Cadena::default(), T).latencia();
        let y = pasar(Cadena::default(), &x);
        assert!((l as f32) < 0.01 * T as f32, "menos de 10 ms");
        for i in l..x.len() {
            assert_eq!(y[i][0].to_bits(), x[i - l][0].to_bits(), "{i}");
        }
    }

    #[test]
    fn nada_supera_el_techo_ni_entre_muestras() {
        let c = Cadena {
            entrada_db: 24.0,
            graves: 1.0,
            claridad: 1.0,
            pegada: 1.0,
            ambiente: 1.0,
            ..Cadena::default()
        };
        // Un cuarto de la tasa con fase de 45 grados: su pico cae entre muestras.
        let x: Vec<[f32; 2]> = (0..48_000)
            .map(|i| {
                let a = std::f32::consts::FRAC_PI_2 * i as f32 + std::f32::consts::FRAC_PI_4;
                let golpe = if i % 9000 < 300 { 1.0 } else { 0.1 };
                [a.sin() * golpe; 2]
            })
            .collect();
        for m in pasar(c, &x) {
            assert!(m[0].abs() <= 0.9 && m[1].abs() <= 0.9, "{m:?}");
        }
        let solo = pasar(
            Cadena {
                entrada_db: 6.0,
                ..Cadena::default()
            },
            &x,
        );
        // El seno verdadero de esas muestras es raíz de dos veces mayor.
        let m = solo[24_000..].iter().fold(0.0f32, |a, m| a.max(m[0].abs()));
        assert!(m * std::f32::consts::SQRT_2 < 0.93, "{m}");
    }

    #[test]
    fn el_ecualizador_suena_como_su_curva() {
        let c = Cadena {
            bandas: vec![
                BandaEq {
                    tipo: TipoBanda::Campana,
                    hz: 1000.0,
                    db: -9.0,
                    q: 1.4,
                    activa: true,
                },
                BandaEq {
                    tipo: TipoBanda::PasoAlto,
                    hz: 200.0,
                    db: 0.0,
                    q: 0.7,
                    activa: true,
                },
            ],
            ..Cadena::default()
        };
        for hz in [100.0, 400.0, 1000.0, 5000.0] {
            let x = tono(hz, 0.3, 0.5);
            let y = pasar(c.clone(), &x);
            let medido = a_db(rms(&y[12_000..]) / rms(&x[12_000..]));
            let curva = c.curva(&[hz], f64::from(T))[0];
            assert!((medido - curva).abs() < 0.15, "{hz}: {medido} {curva}");
        }
    }

    #[test]
    fn cambiar_los_ajustes_sonando_no_da_un_chasquido() {
        let x = tono(220.0, 0.4, 1.0);
        let mut p = Procesador::nuevo(Cadena::default(), T);
        let mut previa = 0.0f32;
        for (i, m) in x.iter().enumerate() {
            if i == 20_000 {
                p.fijar(
                    Cadena {
                        entrada_db: -6.0,
                        graves: 0.6,
                        anchura: 1.6,
                        bandas: vec![BandaEq {
                            tipo: TipoBanda::EstanteAlto,
                            hz: 4000.0,
                            db: 8.0,
                            q: 0.7,
                            activa: true,
                        }],
                        ..Cadena::default()
                    }
                    .compilada(),
                );
            }
            let y = p.muestra(*m)[0];
            assert!((y - previa).abs() < 0.035, "salto en {i}: {}", y - previa);
            previa = y;
        }
    }

    #[test]
    fn la_pegada_acerca_lo_flojo_a_lo_fuerte() {
        let c = Cadena {
            pegada: 1.0,
            ..Cadena::default()
        };
        let nivel = |amp: f32| a_db(rms(&pasar(c.clone(), &tono(600.0, amp, 1.0))[24_000..]));
        let antes = a_db(0.4 / 0.02);
        let despues = nivel(0.4) - nivel(0.02);
        assert!(despues < antes - 6.0, "{antes} → {despues}");
    }

    #[test]
    fn todo_a_la_vez_con_valores_absurdos_sigue_sonando() {
        let c = Cadena {
            entrada_db: f32::NAN,
            graves: 9.0,
            claridad: f32::INFINITY,
            pegada: 1.0,
            anchura: 50.0,
            espacio: ModoEspacio::Giro,
            giro_vpm: -3.0,
            sala: TipoSala::Estadio,
            ambiente: 1.0,
            cinta: 1.0,
            vaiven: 1.0,
            crujido: 1.0,
            soplo: 1.0,
            grano: 1.0,
            bandas: vec![
                BandaEq {
                    tipo: TipoBanda::Campana,
                    hz: f32::NAN,
                    db: 900.0,
                    q: 0.0,
                    activa: true
                };
                80
            ],
            ..Cadena::default()
        };
        let y = pasar(c, &tono(300.0, 0.5, 2.0));
        assert!(y.iter().flatten().all(|v| v.is_finite() && v.abs() <= 0.9));
        assert!(rms(&y[48_000..]) > 0.01);
    }
}
