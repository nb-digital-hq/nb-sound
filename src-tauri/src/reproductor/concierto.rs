//! El concierto en el reproductor (ADR-027): un cartel que suena canción a
//! canción, con lo que pasa entre medias.
//!
//! Funciona como la radio y el mashup: la cola de la persona espera en pausa y
//! vuelve al salir. Aquí se lleva el tiempo de las fases (la cuenta atrás, los
//! aplausos, el cambio de artista, pedir otra) y se decide el ánimo del público a
//! partir del guion de la canción que suena.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use ts_rs::TS;

use super::{persistencia, ClipLocutor, Instantanea, Orden, Servicio};
use crate::concierto::caracter::Caracter;
use crate::concierto::cartel::{CancionConcierto, Cartel, PapelCancion};
use crate::concierto::guion::{Guion, TipoMomento};
use crate::concierto::publico::{Animo, Escena, MandoPublico};
use crate::concierto::{Escenario, VistaConcierto};
use crate::locutor::presentador::Momento;

const APERTURA_SEG: f64 = 12.0;
const ENTRE_SEG: f64 = 7.0;
const CAMBIO_SEG: f64 = 22.0;
const BIS_SEG: f64 = 15.0;
const FINAL_SEG: f64 = 14.0;

/// Lo que está pasando.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum FaseConcierto {
    /// La cuenta atrás.
    Apertura,
    Cancion,
    /// Los aplausos entre dos canciones.
    Entre,
    /// Se va un artista y viene otro.
    Cambio,
    /// Se han ido y el público pide otra.
    Bis,
    Final,
}

/// Lo que la interfaz sabe del concierto en marcha.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoConcierto {
    /// Distingue este concierto de otro anterior.
    #[ts(type = "number")]
    pub id: u64,
    pub fase: FaseConcierto,
    /// La canción que suena o la que viene, contando desde la primera del cartel.
    pub indice: u32,
    pub total: u32,
    pub acto: u32,
    /// Lo que queda de una fase sin canción, en segundos.
    pub restan: u32,
    pub publico: f32,
    pub vista: VistaConcierto,
    /// Lo que dice quien presenta.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subtitulo: Option<String>,
}

/// Lo que se prepara de una canción antes de que suene.
#[derive(Clone)]
pub struct MaterialConcierto {
    pub indice: usize,
    pub guion: Arc<Guion>,
    pub voz: Arc<[i16]>,
}

/// Lo que se le puede pedir al concierto.
#[derive(Clone)]
pub enum OrdenConcierto {
    Empezar {
        id: u64,
        cartel: Cartel,
        /// Volumen del público, de 0 a 1.
        publico: f32,
        vista: VistaConcierto,
        idioma: String,
    },
    /// Va a una canción del cartel.
    Ir(usize),
    Publico(f32),
    Material(MaterialConcierto),
    /// Algo que dirá quien presenta, y cuándo.
    Presentacion(Momento, ClipLocutor),
    /// Alguien de la fiesta reacciona: el público se anima.
    Reaccion,
    Salir,
}

impl std::fmt::Debug for OrdenConcierto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empezar { .. } => "Empezar",
            Self::Ir(_) => "Ir",
            Self::Publico(_) => "Publico",
            Self::Material(_) => "Material",
            Self::Presentacion(..) => "Presentacion",
            Self::Reaccion => "Reaccion",
            Self::Salir => "Salir",
        })
    }
}

pub(super) struct ConciertoSonando {
    id: u64,
    cartel: Cartel,
    /// El acto y la canción de cada posición.
    orden: Vec<(usize, usize)>,
    indice: usize,
    fase: FaseConcierto,
    /// Segundos que quedan y que lleva la fase.
    resta: f64,
    lleva: f64,
    ficha: u64,
    /// El motor ya la hizo sonar: solo entonces puede acabarse.
    sono: bool,
    pausado: bool,
    cola_seg: f64,
    tic: Instant,
    volumen: f32,
    vista: VistaConcierto,
    publico: Arc<MandoPublico>,
    escenario: Option<Escenario>,
    /// Cota: la que suena y las dos siguientes.
    materiales: HashMap<usize, MaterialConcierto>,
    /// Lo que queda por decir. Lo de canciones ya pasadas se suelta.
    clips: HashMap<Momento, ClipLocutor>,
    hablando: Option<(Instant, String)>,
    impulso: f32,
}

fn solemne(c: &CancionConcierto) -> bool {
    c.caracter == Caracter::Solemne
}

/// Tras una canción que se escuchó en silencio: un instante callados y un aplauso
/// largo, sin gritos.
fn ovacion(t: f64) -> Animo {
    let sube = ((t - 0.9) / 1.1).clamp(0.0, 1.0) * (1.0 - (t - 4.5) / 3.0).clamp(0.12, 1.0);
    let sube = sube as f32;
    Animo {
        murmullo: 0.35 * sube,
        rugido: 0.2 * sube,
        aplauso: 0.95 * sube,
        ..Animo::default()
    }
}

impl ConciertoSonando {
    fn cancion(&self) -> &CancionConcierto {
        let (a, c) = self.orden[self.indice.min(self.orden.len() - 1)];
        &self.cartel.actos[a].canciones[c]
    }

    fn acto(&self) -> usize {
        self.orden[self.indice.min(self.orden.len() - 1)].0
    }

    fn fase(&mut self, fase: FaseConcierto, dura: f64) {
        self.fase = fase;
        self.resta = dura;
        self.lleva = 0.0;
    }

    /// La que se acaba de tocar en esta actuación o en la anterior.
    fn anterior(&self) -> Option<&CancionConcierto> {
        let (a, c) = self.orden[self.indice.checked_sub(1)?];
        self.cartel.actos[a].canciones.get(c)
    }

    /// Cómo está el público ahora mismo.
    fn animo(&self, pos: f64) -> Animo {
        let c = self.cancion();
        let e = self.cartel.actos[self.acto()].escenario;
        let (t, queda) = (self.lleva, self.resta);
        let cae = |desde: f64, dura: f64| (1.0 - (t - desde) / dura).clamp(0.0, 1.0) as f32;
        let mut a = match self.fase {
            FaseConcierto::Apertura => Animo {
                murmullo: 1.0,
                rugido: if queda < 3.0 { 0.85 } else { 0.22 },
                aplauso: if queda < 3.0 { 0.6 } else { 0.1 },
                ..Animo::default()
            },
            FaseConcierto::Entre if self.anterior().is_some_and(solemne) => ovacion(t),
            FaseConcierto::Entre => Animo {
                murmullo: 0.9,
                rugido: 0.2 + 0.65 * cae(1.0, 3.5),
                aplauso: 0.15 + 0.85 * cae(2.0, 3.5),
                ..Animo::default()
            },
            FaseConcierto::Cambio if t < 7.0 && self.anterior().is_some_and(solemne) => ovacion(t),
            FaseConcierto::Cambio => Animo {
                murmullo: 1.0,
                rugido: if queda < 2.5 {
                    0.85
                } else {
                    0.12 + 0.8 * cae(2.0, 4.0)
                },
                aplauso: cae(3.0, 4.0),
                ..Animo::default()
            },
            FaseConcierto::Bis => Animo {
                murmullo: 0.8,
                rugido: if queda < 2.0 {
                    0.95
                } else {
                    0.15 + 0.7 * cae(1.0, 3.0)
                },
                aplauso: 0.2 + 0.7 * cae(1.0, 3.0),
                palmas: 0.0,
                otra: if t > 2.5 && queda > 1.5 { 1.0 } else { 0.0 },
                coro: 0.0,
            },
            FaseConcierto::Final => Animo {
                murmullo: 1.0,
                rugido: 0.95 * (queda / 6.0).clamp(0.2, 1.0) as f32,
                aplauso: (queda / 5.0).clamp(0.1, 1.0) as f32,
                ..Animo::default()
            },
            FaseConcierto::Cancion => self.animo_en_cancion(c, pos),
        };
        // Antes de una canción de las que se escuchan, la sala se va callando.
        let espera = !matches!(self.fase, FaseConcierto::Cancion | FaseConcierto::Final);
        if espera && solemne(c) {
            let calla = (queda / 3.0).clamp(0.0, 1.0) as f32;
            a.murmullo *= calla;
            a.rugido *= 0.5 * calla;
            a.aplauso *= calla;
            a.otra *= calla;
        }
        a.rugido = (a.rugido * (0.55 + 0.45 * e.aforo()) + self.impulso).min(1.0);
        if self.hablando.is_some() {
            a.rugido *= 0.4;
            a.aplauso *= 0.4;
        }
        a
    }

    fn animo_en_cancion(&self, c: &CancionConcierto, pos: f64) -> Animo {
        if solemne(c) {
            // Se escucha en silencio, y no se aplaude hasta que se apaga la última nota.
            return Animo {
                murmullo: 0.03,
                ..Animo::default()
            };
        }
        let balada = c.papel == PapelCancion::Balada || c.caracter.tranquila();
        let calma = match c.caracter {
            _ if balada => 0.5,
            Caracter::Explosiva => 1.35,
            _ => 1.0,
        };
        let mut a = Animo {
            murmullo: 0.35,
            rugido: 0.08 + 0.1 * c.energia * calma,
            ..Animo::default()
        };
        if pos < 3.5 {
            a.rugido = if balada { 0.35 } else { 0.7 };
            a.aplauso = 0.5;
        }
        if c.duracion_seg - pos < 4.0 {
            a.rugido = if balada { 0.3 } else { 0.65 };
            a.aplauso = 0.8;
        }
        let Some(m) = self.materiales.get(&self.indice) else {
            return a;
        };
        let g = &m.guion;
        let Some(i) = g
            .momentos
            .iter()
            .position(|x| pos >= x.desde && pos < x.hasta)
        else {
            return a;
        };
        let x = &g.momentos[i];
        let dentro = pos - x.desde;
        match x.tipo {
            TipoMomento::Coro => {
                a.coro = if balada { 0.8 } else { 1.0 };
                if dentro < 2.5 {
                    a.rugido = a.rugido.max(0.5 * calma);
                }
            }
            // Al final de una estrofa la gente ya se sabe lo que viene.
            TipoMomento::Verso if balada => a.coro = 0.35,
            TipoMomento::Final => a.coro = 0.6,
            _ => {}
        }
        if x.climax {
            a.rugido = a.rugido.max(0.45 * calma);
        }
        // Las palmas, donde no se canta y el compás lo pide; nunca en una balada.
        let ritmo = g.bpm.is_some_and(|b| (70.0..165.0).contains(&b));
        let canta = g
            .voz
            .as_bytes()
            .get((pos * f64::from(crate::concierto::guion::POR_SEG)) as usize)
            .is_some_and(|b| *b > 48 + 20);
        if ritmo && !balada && pos > 6.0 {
            a.palmas = match x.tipo {
                TipoMomento::Intro | TipoMomento::Puente if !canta => 0.8,
                TipoMomento::Coro if x.climax => 0.55,
                TipoMomento::Coro if c.energia > 0.6 => 0.35,
                _ => 0.0,
            };
        }
        a
    }
}

impl<B: kira::backend::Backend> Servicio<B> {
    pub(super) fn atender_concierto(&mut self, orden: OrdenConcierto) {
        if let OrdenConcierto::Empezar {
            id,
            cartel,
            publico,
            vista,
            idioma,
        } = orden
        {
            self.empezar_concierto(id, cartel, publico, vista, &idioma);
            return;
        }
        let Some(c) = self.concierto.as_mut() else {
            return;
        };
        match orden {
            OrdenConcierto::Empezar { .. } => {}
            OrdenConcierto::Ir(i) => {
                if i < c.orden.len() {
                    self.apuntar_cancion(false);
                    self.tocar_cancion(i);
                }
            }
            OrdenConcierto::Publico(v) => {
                c.volumen = v.clamp(0.0, 1.0);
                c.publico.volumen(c.volumen);
            }
            OrdenConcierto::Material(m) => {
                let indice = m.indice;
                c.materiales.insert(indice, m);
                let ahora = c.indice;
                c.materiales.retain(|i, _| (ahora..ahora + 3).contains(i));
                if indice == ahora && c.fase == FaseConcierto::Cancion {
                    self.poner_escena();
                }
            }
            OrdenConcierto::Presentacion(cual, clip) => {
                c.clips.insert(cual, clip);
            }
            OrdenConcierto::Reaccion => c.impulso = (c.impulso + 0.25).min(0.7),
            OrdenConcierto::Salir => self.salir_concierto(),
        }
    }

    fn empezar_concierto(
        &mut self,
        id: u64,
        cartel: Cartel,
        volumen: f32,
        vista: VistaConcierto,
        idioma: &str,
    ) {
        let orden: Vec<_> = cartel
            .actos
            .iter()
            .enumerate()
            .flat_map(|(a, x)| (0..x.canciones.len()).map(move |c| (a, c)))
            .collect();
        if orden.is_empty() {
            return;
        }
        let cola_seg = self.apartar_cola();
        self.motor.detener();
        let publico = Arc::new(MandoPublico::nuevo(volumen, idioma));
        self.motor.publico(Arc::clone(&publico));
        self.motor.reanudar();
        let mut c = ConciertoSonando {
            id,
            cartel,
            orden,
            indice: 0,
            fase: FaseConcierto::Apertura,
            resta: APERTURA_SEG,
            lleva: 0.0,
            ficha: 0,
            sono: false,
            pausado: false,
            cola_seg,
            tic: Instant::now(),
            volumen: volumen.clamp(0.0, 1.0),
            vista,
            publico,
            escenario: None,
            materiales: HashMap::new(),
            clips: HashMap::new(),
            hablando: None,
            impulso: 0.0,
        };
        self.acustica(&mut c);
        self.concierto = Some(c);
    }

    fn acustica(&self, c: &mut ConciertoSonando) {
        let e = c.cartel.actos[c.acto()].escenario;
        if c.escenario != Some(e) {
            c.escenario = Some(e);
            self.motor.estudio().prestar(e.acustica());
        }
    }

    /// Deja el concierto y devuelve la cola.
    pub(super) fn salir_concierto(&mut self) {
        if let Some(cola_seg) = self.cerrar_concierto() {
            self.motor.detener();
            self.devolver_cola(cola_seg);
        }
    }

    /// Recoge el escenario sin tocar la cola; devuelve por dónde iba.
    pub(super) fn cerrar_concierto(&mut self) -> Option<f64> {
        self.apuntar_cancion(false);
        let c = self.concierto.take()?;
        c.publico.cerrar();
        self.motor.estudio().devolver();
        self.motor.fin_de_voz();
        Some(c.cola_seg)
    }

    /// Lo escuchado de la canción que se deja cuenta como cualquier escucha.
    fn apuntar_cancion(&mut self, entera: bool) {
        let Some(c) = self.concierto.as_ref() else {
            return;
        };
        if c.fase != FaseConcierto::Cancion || !c.sono {
            return;
        }
        let x = c.cancion();
        let seg = if entera {
            x.duracion_seg
        } else {
            self.motor.posicion().segundos
        };
        let completada = entera || persistencia::casi_entera(seg, x.duracion_seg);
        let _ = persistencia::registrar_escucha(&self.db, x.pista_id, seg, completada);
    }

    fn tocar_cancion(&mut self, desde: usize) {
        let Some(mut c) = self.concierto.take() else {
            return;
        };
        // Una canción que ya no se puede abrir no para el concierto.
        for i in desde..c.orden.len() {
            c.indice = i;
            let id = c.cancion().pista_id;
            if let Some((pista, ficha)) = self.pista_suelta(id) {
                self.acustica(&mut c);
                c.materiales.retain(|k, _| (i..i + 3).contains(k));
                c.clips
                    .retain(|m, _| !matches!(m, Momento::Cancion(k) if *k <= i));
                c.fase(FaseConcierto::Cancion, 0.0);
                c.ficha = ficha;
                c.sono = false;
                c.pausado = false;
                self.motor.reproducir(pista, 0.0);
                self.motor.siguiente(None);
                self.concierto = Some(c);
                self.poner_escena();
                return;
            }
        }
        c.fase(FaseConcierto::Final, FINAL_SEG);
        self.concierto = Some(c);
    }

    fn poner_escena(&self) {
        let Some(c) = self.concierto.as_ref() else {
            return;
        };
        let m = c.materiales.get(&c.indice);
        c.publico.escena(Escena {
            ficha: c.ficha,
            pulsos: m.map_or_else(|| Arc::from([]), |m| m.guion.pulsos.as_slice().into()),
            voz: m.map_or_else(|| Arc::from([]), |m| Arc::clone(&m.voz)),
        });
    }

    /// Acabó una canción: qué viene.
    fn tras_la_cancion(&mut self) {
        let Some(c) = self.concierto.as_mut() else {
            return;
        };
        let antes = c.acto();
        if c.indice + 1 >= c.orden.len() {
            c.fase(FaseConcierto::Final, FINAL_SEG);
            return;
        }
        c.indice += 1;
        if c.acto() != antes {
            c.fase(FaseConcierto::Cambio, CAMBIO_SEG);
        } else if c.cancion().papel == PapelCancion::Bis {
            c.fase(FaseConcierto::Bis, BIS_SEG);
        } else {
            c.fase(FaseConcierto::Entre, ENTRE_SEG);
        }
    }

    /// Quien presenta habla en cuanto baja el griterío, y la fase espera a que acabe.
    fn presentar(&mut self) {
        let Some(c) = self.concierto.as_mut() else {
            return;
        };
        let cual = match c.fase {
            FaseConcierto::Apertura => Momento::Acto(c.acto()),
            FaseConcierto::Cambio if c.lleva > 8.0 => Momento::Acto(c.acto()),
            FaseConcierto::Entre if c.lleva > 2.5 => Momento::Cancion(c.indice),
            // Primero lo pide el público.
            FaseConcierto::Bis if c.lleva > 7.0 => Momento::Cancion(c.indice),
            FaseConcierto::Final if c.lleva > 2.5 => Momento::Final,
            _ => return,
        };
        if c.lleva < 1.5 || c.hablando.is_some() {
            return;
        }
        let Some(clip) = c.clips.remove(&cual) else {
            return;
        };
        let dura = clip.frames.len() as f64 / f64::from(clip.tasa.max(1));
        let aire = if c.fase == FaseConcierto::Entre {
            1.0
        } else {
            3.5
        };
        c.resta = c.resta.max(dura + aire);
        let texto = clip
            .subtitulos
            .iter()
            .map(|l| l.texto.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        self.decir(&clip);
        if let Some(c) = self.concierto.as_mut() {
            c.hablando = Some((Instant::now() + Duration::from_secs_f64(dura), texto));
        }
    }

    /// Lo periódico. `terminada`: el motor acabó la pista. Devuelve `true` si el
    /// concierto terminó.
    pub(super) fn tic_concierto(&mut self, terminada: bool) -> bool {
        let pos = self.motor.posicion();
        let Some(c) = self.concierto.as_mut() else {
            return false;
        };
        let dt = c.tic.elapsed().as_secs_f64().min(1.0);
        c.tic = Instant::now();
        if c.pausado {
            return false;
        }
        c.lleva += dt;
        c.impulso = (c.impulso - dt as f32 * 0.25).max(0.0);
        if c.hablando
            .as_ref()
            .is_some_and(|(t, _)| Instant::now() >= *t)
        {
            c.hablando = None;
        }
        if c.fase == FaseConcierto::Cancion {
            if terminada {
                self.apuntar_cancion(true);
                self.tras_la_cancion();
            }
        } else {
            c.resta -= dt;
            if c.resta <= 0.0 {
                if c.fase == FaseConcierto::Final {
                    self.salir_concierto();
                    return true;
                }
                let i = c.indice;
                self.tocar_cancion(i);
            } else {
                self.presentar();
            }
        }
        if let Some(c) = self.concierto.as_ref() {
            let seg = if pos.ficha == c.ficha {
                pos.segundos
            } else {
                0.0
            };
            c.publico.animo(c.animo(seg));
        }
        false
    }

    /// Si acabó la canción del concierto. Los avisos se leen en orden: un final
    /// anterior a que ella empezara es el de lo que sonaba antes.
    pub(super) fn acabo_la_del_concierto(&mut self, eventos: &[crate::audio::EventoMotor]) -> bool {
        use crate::audio::EventoMotor as E;
        let Some(c) = self.concierto.as_mut() else {
            return false;
        };
        let mut acabo = false;
        for e in eventos {
            match e {
                E::PistaEmpieza { ficha } => c.sono |= *ficha == c.ficha,
                E::ColaTerminada => acabo |= c.sono,
                E::PistaIlegible { ficha, .. } => acabo |= *ficha == c.ficha,
            }
        }
        acabo
    }

    /// Lo que la barra pide durante el concierto.
    pub(super) fn interceptar_concierto(&mut self, orden: &Orden) -> bool {
        let Some(c) = self.concierto.as_mut() else {
            return false;
        };
        match orden {
            Orden::PausarReanudar => {
                c.pausado = !c.pausado;
                c.tic = Instant::now();
                if c.pausado {
                    self.motor.pausar();
                } else {
                    self.motor.reanudar();
                }
                true
            }
            Orden::Siguiente => {
                if c.pausado {
                    c.pausado = false;
                    self.motor.reanudar();
                }
                if c.fase == FaseConcierto::Cancion {
                    self.apuntar_cancion(false);
                    self.motor.detener();
                    self.tras_la_cancion();
                } else {
                    // En una pausa, saltar es no esperar más.
                    c.resta = 0.0;
                }
                true
            }
            Orden::Anterior => {
                let i = c.indice;
                let en_cancion = c.fase == FaseConcierto::Cancion;
                if en_cancion && self.motor.posicion().segundos > 3.0 {
                    self.motor.buscar(0.0);
                } else {
                    self.apuntar_cancion(false);
                    self.tocar_cancion(i.saturating_sub(1));
                }
                true
            }
            Orden::Buscar(s) => {
                if c.fase == FaseConcierto::Cancion {
                    let s = s.clamp(0.0, c.cancion().duracion_seg);
                    self.motor.buscar(s);
                }
                true
            }
            Orden::Karaoke(_) | Orden::CiclarKaraoke | Orden::Tono(_) | Orden::Bucle(_) => true,
            o if o.no_deja_el_modo() => false,
            _ => {
                self.salir_concierto();
                false
            }
        }
    }

    pub(super) fn instantanea_concierto(&self, i: &mut Instantanea) {
        let Some(c) = &self.concierto else {
            return;
        };
        let pos = self.motor.posicion();
        let x = c.cancion();
        i.pista_id = Some(x.pista_id);
        i.estado = if c.pausado {
            "pausado"
        } else {
            "reproduciendo"
        }
        .to_owned();
        i.duracion_seg = x.duracion_seg;
        i.posicion_seg = if c.fase == FaseConcierto::Cancion && pos.ficha == c.ficha {
            pos.segundos.clamp(0.0, x.duracion_seg)
        } else {
            0.0
        };
        i.karaoke_disponible = false;
        i.karaoke_activo = false;
        i.concierto = Some(EstadoConcierto {
            id: c.id,
            fase: c.fase,
            indice: c.indice as u32,
            total: c.orden.len() as u32,
            acto: c.acto() as u32,
            restan: c.resta.max(0.0).ceil() as u32,
            publico: c.volumen,
            vista: c.vista,
            subtitulo: c.hablando.as_ref().map(|(_, t)| t.clone()),
        });
    }

    pub(super) fn cola_seg_concierto(&self) -> Option<f64> {
        self.concierto.as_ref().map(|c| c.cola_seg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tras_el_silencio_llega_un_aplauso_sin_gritos() {
        assert_eq!(ovacion(0.5), Animo::default());
        let a = ovacion(3.0);
        assert!(a.aplauso > 0.9 && a.rugido < 0.25, "{a:?}");
        assert!(ovacion(7.4).aplauso < 0.2);
        assert_eq!(a.palmas + a.coro + a.otra, 0.0);
    }
}
