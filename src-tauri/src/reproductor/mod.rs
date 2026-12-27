//! El servicio de reproducción: une la cola, el motor y la base.
//!
//! La cola decide qué suena; el motor lo toca; este servicio traduce lo uno en lo
//! otro, guarda la sesión, apunta el historial y cuenta a la interfaz lo que pasa.
//! Vive en su propio hilo y se le habla con órdenes, así que ningún comando del
//! puente espera al disco ni al audio.
//!
//! Para encadenar sin hueco, el servicio le dice siempre al motor cuál es la pista
//! prevista ([`Cola::prevista`]). Cuando el motor la empieza por su cuenta, el
//! servicio avanza la cola y comprueba que coincide.

mod concierto;
mod dj;
mod extras;
mod fragmento;
mod guardado;
mod mashup;
mod modos;
pub mod persistencia;
#[cfg(test)]
mod pruebas;
mod radio;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use kira::backend::Backend;
use serde::Serialize;
use ts_rs::TS;

use crate::audio::{ecualizador, EventoMotor, Motor, PistaEnCola};
use crate::cola::{Accion, Cola, Estado, Fila, Repeticion};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};

pub use self::concierto::{EstadoConcierto, FaseConcierto, MaterialConcierto, OrdenConcierto};
pub use self::dj::{EstadoDj, MezclaVisible, OrdenDj};
pub use self::extras::{EstadoSueno, Sueno};
pub use self::modos::{Peticion, Preparador, SinPreparador};
pub use self::persistencia::{carpeta_musica, leer_ecualizador, AjustesEcualizador};
pub use self::radio::{AbridorVivo, ClipLocutor, EstadoRadio};
use crate::modo_seguro::ajustes::{AjustesKaraoke, AjustesModoSeguro, EstadoModo};
use crate::modo_seguro::intervalos::Cobertura;

/// Lo que la interfaz puede pedir.
#[derive(Debug)]
pub enum Orden {
    ReproducirPistas {
        ids: Vec<i64>,
        desde: usize,
    },
    ReproducirPista(i64),
    ReproducirIndice(usize),
    PausarReanudar,
    Siguiente,
    Anterior,
    Buscar(f64),
    Volumen(f32),
    Aleatorio(bool),
    Repeticion(Repeticion),
    Agregar {
        ids: Vec<i64>,
        justo_despues: bool,
    },
    Quitar(usize),
    /// Una canción pedida por un invitado del Modo fiesta: se encola y se
    /// recuerda de dónde vino, para poder quitarlas todas juntas.
    AgregarDeFiesta(i64),
    /// Quita de la cola las que pidió la fiesta (salvo la que suena).
    QuitarDeFiesta,
    Mover {
        desde: usize,
        hasta: usize,
    },
    Vaciar {
        salvo_la_actual: bool,
    },
    Purgar(i64),
    Ecualizador(AjustesEcualizador),
    Normalizar(bool),
    /// Encender (solo esta canción) o apagar el karaoke: lo que piden el móvil
    /// y los controles que solo conocen dos estados.
    Karaoke(bool),
    /// Una pulsación del control de karaoke de la barra: 0 → 1 → 2 → 0.
    CiclarKaraoke,
    FijarKaraoke(EstadoModo),
    /// Una pulsación del control del Modo seguro.
    CiclarModoSeguro,
    FijarModoSeguro(EstadoModo),
    AjustesModoSeguro(AjustesModoSeguro),
    AjustesKaraoke(AjustesKaraoke),
    /// La cola de letras terminó esta pista.
    LetraLista(i64),
    /// El karaoke terminó de preparar esta pista: si es la que suena, el
    /// micrófono se puede usar sin esperar a la siguiente.
    InstrumentalListo(i64),
    /// Vuelve a leer la sesión y las preferencias: lo usa quien cambia la base con
    /// el reproductor ya en marcha (restaurar una copia).
    Recargar,
    /// Una sesión del DJ Privado.
    Dj(OrdenDj),
    /// Unos segundos de una canción sin decir cuál es (A ciegas).
    Fragmento {
        pista_id: i64,
        desde_seg: f64,
        segundos: f64,
    },
    /// Un mashup renderizado: suena por la barra de siempre.
    Mashup {
        mashup_id: i64,
        ruta: std::path::PathBuf,
        duracion_seg: f64,
        desde_seg: f64,
    },
    /// Deja de tocar el mashup (se borró) y devuelve la cola.
    DetenerMashup,
    /// Sintoniza una emisora propia (ADR-021): suena su directo.
    Emisora {
        id: i64,
        reloj: crate::radio::reloj::Reloj,
        color: crate::audio::efectos::Color,
    },
    /// Sintoniza una emisora en vivo, ya admitida por la puerta de red.
    EnVivo {
        uuid: String,
        abridor: AbridorVivo,
    },
    /// Deja la radio y devuelve la cola.
    SalirRadio,
    /// Lo que el locutor dirá en una emisión de la emisora que suena.
    ClipRadio(ClipLocutor),
    /// El locutor habla ya, suene lo que suene (dedicatorias, DJ Privado).
    Hablar(ClipLocutor),
    /// La prueba de una voz en Ajustes: suena siempre, aunque no haya nada
    /// reproduciéndose; si hay música, la atenúa mientras habla.
    ProbarVoz(ClipLocutor),
    /// Toca lo que hay abierto en el editor de Studio; la música se pausa.
    Mesa(Arc<crate::estudio::mesa::MandoMesa>),
    /// El concierto virtual (ADR-027).
    Concierto(OrdenConcierto),
    /// Transpone lo que suena, en semitonos (−6 a 6).
    Tono(f32),
    /// Repite un tramo de la canción que suena; `None` lo quita.
    Bucle(Option<(f64, f64)>),
    /// Pone o quita el temporizador de sueño; con el coro, dónde acaba.
    Sueno {
        modo: Option<Sueno>,
        fin_de_coro: Option<f64>,
        /// Con `Despedida`: lo que dice el locutor antes de apagar la radio.
        despedida: Option<ClipLocutor>,
    },
}

impl Orden {
    /// Lo que se atiende sin dejar la radio, un mashup, un concierto o un
    /// fragmento: los ajustes de sonido, las peticiones de la fiesta, ordenar la
    /// cola que espera y los avisos de lo que se prepara en segundo plano.
    fn no_deja_el_modo(&self) -> bool {
        matches!(
            self,
            Self::Volumen(_)
                | Self::Ecualizador(_)
                | Self::Normalizar(_)
                | Self::Hablar(_)
                | Self::ProbarVoz(_)
                | Self::Tono(_)
                | Self::Sueno { .. }
                | Self::AgregarDeFiesta(_)
                | Self::QuitarDeFiesta
                | Self::Mover { .. }
                | Self::Vaciar {
                    salvo_la_actual: true,
                }
                | Self::LetraLista(_)
                | Self::InstrumentalListo(_)
                | Self::AjustesModoSeguro(_)
                | Self::AjustesKaraoke(_)
        )
    }
}

/// Lo que ve la interfaz. Se publica entera cada vez que cambia algo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Instantanea {
    /// `detenido`, `reproduciendo`, `pausado` o `finalizada`.
    pub estado: String,
    #[ts(type = "number | null")]
    pub pista_id: Option<i64>,
    pub posicion_seg: f64,
    pub duracion_seg: f64,
    pub indice_cola: Option<u32>,
    #[ts(type = "number[]")]
    pub cola: Vec<i64>,
    /// Las de la cola que pidió el Modo fiesta (para marcarlas y quitarlas).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, type = "number[]")]
    pub cola_fiesta: Vec<i64>,
    pub aleatorio: bool,
    /// `ninguno`, `todo` o `uno`.
    pub repeticion: String,
    pub volumen: f32,
    pub normalizar: bool,
    pub karaoke_disponible: bool,
    /// Suena el instrumental.
    pub karaoke_activo: bool,
    /// El estado del control de karaoke (lo que eligió la persona).
    pub karaoke_modo: EstadoModo,
    /// El estado del control del Modo seguro.
    pub modo_seguro: EstadoModo,
    /// Lo que el filtro puede hacer con lo que suena: lo elegido no es lo
    /// disponible, y la barra lo distingue.
    pub cobertura_segura: Option<Cobertura>,
    /// La canción espera a que se prepare su letra o su instrumental.
    pub esperando_preparacion: bool,
    /// Ninguna canción de la cola se puede sonar con los ajustes actuales.
    pub sin_canciones_aptas: bool,
    /// Con una sesión del DJ sonando: cuál, por dónde va y si está mezclando.
    pub dj: Option<EstadoDj>,
    /// Suena un fragmento a ciegas: la pista no se dice, y la posición y la
    /// duración son las del fragmento.
    pub ciego: bool,
    /// Suena un mashup: la barra enseña el mashup y no una pista. Solo viaja
    /// cuando lo hay: la instantánea se publica a cada cambio y entra en el
    /// arranque de la interfaz.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub mashup_id: Option<i64>,
    /// Suena la radio: qué emisora y qué emisión.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub radio: Option<EstadoRadio>,
    /// Suena un concierto: por dónde va.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub concierto: Option<EstadoConcierto>,
    /// El tono del karaoke, si no es el original.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tono: Option<f32>,
    /// El tramo que se repite, en segundos.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bucle: Option<(f64, f64)>,
    /// El temporizador de sueño.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sueno: Option<EstadoSueno>,
}

/// Un aviso para la interfaz: el código canónico del error y la pista.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AvisoReproductor {
    pub codigo: String,
    #[ts(type = "number | null")]
    pub pista_id: Option<i64>,
}

/// A quién contarle los cambios: en la aplicación, el emisor de eventos de Tauri.
pub trait Oyente: Send {
    fn instantanea(&self, i: &Instantanea);
    fn aviso(&self, a: &AvisoReproductor);
}

fn texto_estado(e: Estado) -> &'static str {
    match e {
        Estado::Detenido => "detenido",
        Estado::Reproduciendo => "reproduciendo",
        Estado::Pausado => "pausado",
        Estado::Finalizada => "finalizada",
    }
}

fn texto_repeticion(r: Repeticion) -> &'static str {
    match r {
        Repeticion::Ninguno => "ninguno",
        Repeticion::Todo => "todo",
        Repeticion::Uno => "uno",
    }
}

/// Lo que el motor está tocando, por ficha.
#[derive(Debug, Clone)]
struct Sonando {
    ficha: u64,
    fila: Fila,
    duracion_seg: f64,
    karaoke: bool,
    filtro: Option<Arc<[(u32, u32)]>>,
    cobertura: Cobertura,
}

pub struct Servicio<B: Backend> {
    motor: Motor<B>,
    cola: Cola,
    db: BaseDeDatos,
    stems: PathBuf,
    oyente: Box<dyn Oyente>,
    siguiente_ficha: u64,
    actual: Option<Sonando>,
    prevista: Option<Sonando>,
    fichas: HashMap<u64, Sonando>,
    volumen: f32,
    normalizar: bool,
    karaoke: bool,
    ultima: Option<Instantanea>,
    dj: Option<dj::ModoDj>,
    fragmento: Option<fragmento::Fragmento>,
    mashup: Option<mashup::MashupSonando>,
    radio: Option<radio::RadioSonando>,
    concierto: Option<concierto::ConciertoSonando>,
    /// Hasta cuándo habla el locutor (la música vuelve al acabar).
    voz_hasta: Option<Instant>,
    /// Las canciones que encoló el Modo fiesta y siguen en la cola.
    de_fiesta: std::collections::HashSet<i64>,
    sueno: Option<extras::Temporizador>,
    /// El tramo en bucle y la ficha en la que se pidió.
    bucle: Option<(u64, (f64, f64))>,
    /// El perfil del equipo para mezclar por capas.
    equipo: crate::dj::equipo::Equipo,
    /// La posición guardada de la cola, para devolverla tras una sesión del DJ que
    /// empezó antes de que la cola sonara.
    cola_seg_restaurada: f64,
    /// El Modo seguro y el karaoke de la barra.
    modos: modos::Modos,
    /// Escribe la sesión en segundo plano: guardar no frena las órdenes.
    guardado: guardado::Guardado,
}

impl<B: Backend> Servicio<B> {
    /// Abre el servicio sobre un motor y restaura la sesión guardada, sin empezar a
    /// sonar.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si no se puede leer la base.
    pub fn nuevo(
        motor: Motor<B>,
        cola: Cola,
        db: BaseDeDatos,
        stems: PathBuf,
        oyente: Box<dyn Oyente>,
    ) -> NsResult<Self> {
        let mut s = Self {
            motor,
            cola,
            db: db.clone(),
            stems,
            oyente,
            siguiente_ficha: 1,
            actual: None,
            prevista: None,
            fichas: HashMap::new(),
            volumen: 1.0,
            normalizar: true,
            karaoke: false,
            ultima: None,
            dj: None,
            fragmento: None,
            mashup: None,
            radio: None,
            concierto: None,
            voz_hasta: None,
            de_fiesta: std::collections::HashSet::new(),
            sueno: None,
            bucle: None,
            equipo: crate::dj::equipo::Equipo::default(),
            cola_seg_restaurada: 0.0,
            modos: modos::Modos::nuevos(Box::new(SinPreparador)),
            guardado: guardado::Guardado::arrancar(db.clone()),
        };
        s.restaurar()?;
        s.restaurar_modos();
        s.restaurar_dj();
        s.publicar();
        Ok(s)
    }

    /// Quién prepara lo que falta con "pausar y preparar".
    #[must_use]
    pub fn con_preparador(mut self, p: Box<dyn Preparador>) -> Self {
        self.modos.preparador = p;
        self
    }

    /// Comparte la medida del equipo con quien la hace.
    #[must_use]
    pub fn con_equipo(mut self, equipo: crate::dj::equipo::Equipo) -> Self {
        self.equipo = equipo;
        self
    }

    /// Lee la sesión guardada y las preferencias y las aplica sin empezar a sonar.
    fn restaurar(&mut self) -> NsResult<()> {
        let (sesion, mut eq) = {
            let conn = self.db.conexion()?;
            (
                persistencia::leer_sesion(&conn)?,
                persistencia::leer_ecualizador(&conn)?,
            )
        };
        self.volumen = sesion.volumen;
        self.normalizar = sesion.normalizar;
        self.motor.volumen(sesion.volumen);
        // Los dos a la vez se sumarían: si quedaron encendidos, sigue Estudio.
        if eq.activo && crate::estudio::control::leer(&self.db)?.encendido {
            eq.activo = false;
            persistencia::guardar_ecualizador(&self.db, &eq)?;
        }
        self.aplicar_ecualizador(&eq);
        self.cola.fijar_repeticion(sesion.repeticion);
        self.cola_seg_restaurada = sesion.posicion_seg;
        self.cola
            .restaurar(sesion.cola, sesion.posicion_cola, sesion.posicion_seg);
        if sesion.aleatorio {
            // El orden guardado ya es el barajado: se marca sin volver a barajar.
            self.cola.marcar_aleatorio();
        }
        if let Some(activa) = self.cola.activa() {
            if let Some((_, sonando)) = self.resolver(activa) {
                self.actual = Some(sonando);
            }
        }
        Ok(())
    }

    fn resolver(&mut self, fila: Fila) -> Option<(PistaEnCola, Sonando)> {
        let conn = self.db.conexion().ok()?;
        // La carpeta de la música se lee cada vez y no al arrancar: en una
        // instalación nueva se elige después, y lo importado en esa misma sesión no
        // sonaba hasta reiniciar. Cambiarla en
        // Ajustes tenía el mismo problema.
        let musica = persistencia::carpeta_musica(&conn).ok().flatten();
        let pista = persistencia::resolver(
            &conn,
            fila.pista_id,
            musica.as_deref(),
            &self.stems,
            self.normalizar,
        )
        .ok()
        .flatten()?;
        let ficha = self.siguiente_ficha;
        self.siguiente_ficha += 1;
        drop(conn);
        // Los intervalos viajan siempre que se puedan calcular (cuestan una
        // consulta y una búsqueda en memoria): encender el filtro a mitad de
        // canción tapa sin esperar a la siguiente.
        let (filtro, cobertura) = self.filtro_de(fila.pista_id);
        let sonando = Sonando {
            ficha,
            fila,
            duracion_seg: pista.duracion_seg,
            karaoke: pista.instrumental.is_some(),
            filtro: filtro.clone(),
            cobertura,
        };
        self.fichas.insert(ficha, sonando.clone());
        Some((
            PistaEnCola {
                ficha,
                ruta: pista.ruta,
                instrumental: pista.instrumental,
                ganancia_db: pista.ganancia_db,
                filtro,
            },
            sonando,
        ))
    }

    fn avisar(&self, error: NsError, pista_id: Option<i64>) {
        self.oyente.aviso(&AvisoReproductor {
            codigo: error.code().to_owned(),
            pista_id,
        });
    }

    /// Hace en el motor lo que la cola decidió.
    fn ejecutar(&mut self, accion: Accion) {
        match accion {
            Accion::Nada => {}
            Accion::Reproducir { fila, desde_seg } => match self.resolver(fila) {
                Some((pista, sonando)) => {
                    let decision = self.decidir(&sonando);
                    if decision == modos::Decision::Omitir {
                        let siguiente = self.omitir(fila);
                        self.ejecutar(siguiente);
                        return;
                    }
                    self.modos.omitidas = 0;
                    self.cola_seg_restaurada = 0.0;
                    let anterior = self.actual.as_ref().map(|s| s.fila.pista_id);
                    self.apuntar_lo_que_sonaba();
                    if let modos::Decision::Esperar(e) = decision {
                        // Cargada y en pausa hasta que esté lo que falta.
                        self.motor.pausar();
                        self.motor.preparar(pista, desde_seg);
                        self.actual = Some(sonando);
                        if self.cola.estado() == Estado::Reproduciendo {
                            let _ = self.cola.pausar_reanudar();
                        }
                        self.esperar(e);
                    } else {
                        self.motor.reproducir(pista, desde_seg);
                        self.actual = Some(sonando);
                    }
                    self.al_empezar(anterior);
                }
                None => {
                    // La pista ya no existe en la base: se dice y se sigue.
                    self.avisar(NsError::FileNotFound, Some(fila.pista_id));
                    let siguiente = self.cola.fin_de_pista();
                    if siguiente != accion {
                        self.ejecutar(siguiente);
                    }
                }
            },
            Accion::Pausar => self.motor.pausar(),
            Accion::Reanudar => self.motor.reanudar(),
            Accion::Detener => {
                self.apuntar_lo_que_sonaba();
                self.motor.detener();
                self.actual = None;
            }
        }
    }

    /// Al cambiar de canción a mitad: si lo que sonaba se escuchó lo bastante, va
    /// al historial. Antes solo contaban las que sonaban hasta el final, y pasar
    /// de canción a los tres minutos no dejaba rastro en Tu música ni en el top.
    fn apuntar_lo_que_sonaba(&mut self) {
        let Some(s) = self.actual.take() else {
            return;
        };
        let pos = self.motor.posicion();
        if pos.ficha == s.ficha && persistencia::cuenta_como_escucha(pos.segundos, s.duracion_seg) {
            let completada = persistencia::casi_entera(pos.segundos, s.duracion_seg);
            let _ = persistencia::registrar_escucha(
                &self.db,
                s.fila.pista_id,
                pos.segundos,
                completada,
            );
        }
    }

    /// Mantiene informado al motor de lo que viene después.
    fn preparar_siguiente(&mut self) {
        // En una sesión del DJ, lo siguiente lo decide la mezcla; en un fragmento
        // o un mashup, no hay siguiente.
        if self.en_dj()
            || self.fragmento.is_some()
            || self.mashup.is_some()
            || self.radio.is_some()
            || self.concierto.is_some()
        {
            return;
        }
        // Detenida (la sesión recién restaurada), el motor tomaría lo siguiente
        // como lo primero y empezaría a sonar solo.
        if self.cola.estado() == Estado::Detenido {
            self.prevista = None;
            return;
        }
        // Las fichas viejas ya no van a volver en ningún evento que importe.
        let vivas = [&self.actual, &self.prevista].map(|s| s.as_ref().map(|s| s.ficha));
        self.fichas
            .retain(|f, _| vivas.contains(&Some(*f)) || *f + 8 > self.siguiente_ficha);
        let prevista = self.cola.prevista();
        if prevista.map(|f| f.pista_id) == self.prevista.as_ref().map(|s| s.fila.pista_id) {
            return;
        }
        match prevista.and_then(|f| self.resolver(f)) {
            Some((pista, sonando)) if self.prevista_apta(&sonando) => {
                self.motor.siguiente(Some(pista));
                self.prevista = Some(sonando);
            }
            Some(_) => {
                // No se encadena: al acabar la actual se decide qué hacer con ella.
                self.motor.siguiente(None);
                self.prevista = None;
            }
            None => {
                self.motor.siguiente(None);
                self.prevista = None;
            }
        }
    }

    /// Atiende una orden de la interfaz.
    pub fn atender(&mut self, orden: Orden) {
        if let Orden::Mesa(m) = orden {
            // Suene lo que suene, en cualquier modo, se pausa como desde la barra.
            if self.instantanea().estado == "reproduciendo" {
                self.atender(Orden::PausarReanudar);
            }
            self.motor.mesa(m);
            return;
        }
        if let Orden::Concierto(o) = orden {
            self.atender_concierto(o);
            self.publicar();
            return;
        }
        if self.interceptar_concierto(&orden) {
            self.publicar();
            return;
        }
        if self.interceptar_radio(&orden) {
            self.publicar();
            return;
        }
        if self.interceptar_mashup(&orden) {
            self.publicar();
            return;
        }
        if self.interceptar_fragmento(&orden) {
            self.publicar();
            return;
        }
        if self.interceptar_dj(&orden) {
            self.guardar();
            self.publicar();
            return;
        }
        let accion = match orden {
            Orden::Dj(o) => {
                self.atender_dj(o);
                Accion::Nada
            }
            Orden::Fragmento {
                pista_id,
                desde_seg,
                segundos,
            } => {
                self.tocar_fragmento(pista_id, desde_seg, segundos);
                Accion::Nada
            }
            Orden::Mashup {
                mashup_id,
                ruta,
                duracion_seg,
                desde_seg,
            } => {
                self.tocar_mashup(mashup_id, ruta, duracion_seg, desde_seg);
                Accion::Nada
            }
            Orden::DetenerMashup
            | Orden::SalirRadio
            | Orden::ClipRadio(_)
            | Orden::Mesa(_)
            | Orden::Concierto(_) => Accion::Nada,
            Orden::Emisora { id, reloj, color } => {
                self.tocar_emisora(id, reloj, color);
                self.publicar();
                return;
            }
            Orden::EnVivo { uuid, abridor } => {
                self.tocar_vivo(uuid, abridor.0);
                self.publicar();
                return;
            }
            Orden::Hablar(clip) => {
                self.decir(&clip);
                Accion::Nada
            }
            Orden::ProbarVoz(clip) => {
                let dura =
                    self.motor
                        .probar_voz(Arc::clone(&clip.frames), clip.tasa, clip.atenuacion_db);
                self.voz_hasta = Some(Instant::now() + dura + Duration::from_millis(150));
                Accion::Nada
            }
            Orden::Tono(t) => {
                self.fijar_tono(t);
                Accion::Nada
            }
            Orden::Bucle(t) => {
                self.fijar_bucle(t);
                Accion::Nada
            }
            Orden::Sueno {
                modo,
                fin_de_coro,
                despedida,
            } => {
                self.fijar_sueno(modo, fin_de_coro, despedida);
                Accion::Nada
            }
            // Poner otra cosa no se lleva las peticiones de la fiesta que faltan:
            // vuelven a quedar justo después de lo que empieza.
            Orden::ReproducirPistas { ids, desde } => {
                let pendientes = self.fiesta_pendiente();
                let a = self.cola.reproducir_cola(
                    ids.into_iter().map(|pista_id| Fila { pista_id }).collect(),
                    desde,
                );
                self.reponer_fiesta(&pendientes);
                a
            }
            Orden::ReproducirPista(pista_id) => {
                let pendientes = self.fiesta_pendiente();
                let a = self.cola.reproducir_pista(Fila { pista_id });
                self.reponer_fiesta(&pendientes);
                a
            }
            Orden::ReproducirIndice(i) => self.cola.reproducir_indice(i).unwrap_or(Accion::Nada),
            Orden::PausarReanudar => self.cola.pausar_reanudar(),
            Orden::Siguiente => self.cola.siguiente(),
            Orden::Anterior => self.cola.anterior(),
            Orden::Buscar(segundos) => {
                let duracion = self.actual.as_ref().map_or(0.0, |s| s.duracion_seg);
                if duracion > 0.0 {
                    self.motor.buscar(segundos.clamp(0.0, duracion));
                }
                Accion::Nada
            }
            Orden::Volumen(v) => {
                self.volumen = v.clamp(0.0, 1.0);
                self.motor.volumen(self.volumen);
                Accion::Nada
            }
            Orden::Aleatorio(a) => {
                self.cola.fijar_aleatorio(a);
                Accion::Nada
            }
            Orden::Repeticion(r) => {
                self.cola.fijar_repeticion(r);
                Accion::Nada
            }
            Orden::Agregar { ids, justo_despues } => {
                let filas: Vec<Fila> = ids.into_iter().map(|pista_id| Fila { pista_id }).collect();
                if justo_despues {
                    // Una a una y en orden inverso, para que queden en el orden pedido.
                    for f in filas.iter().rev() {
                        self.cola.agregar(*f, true);
                    }
                } else {
                    self.cola.agregar_varias(&filas);
                }
                Accion::Nada
            }
            Orden::Quitar(i) => self.cola.quitar(i),
            Orden::AgregarDeFiesta(id) => {
                self.agregar_de_fiesta(id);
                Accion::Nada
            }
            Orden::QuitarDeFiesta => {
                let fiesta = std::mem::take(&mut self.de_fiesta);
                self.cola.quitar_si(|f| fiesta.contains(&f.pista_id));
                Accion::Nada
            }
            Orden::Mover { desde, hasta } => {
                self.cola.mover(desde, hasta);
                Accion::Nada
            }
            Orden::Vaciar { salvo_la_actual } => {
                if salvo_la_actual {
                    self.cola.vaciar_salvo_la_actual()
                } else {
                    self.cola.limpiar();
                    Accion::Nada
                }
            }
            Orden::Purgar(id) => self.cola.purgar(id),
            Orden::Ecualizador(a) if a.activo && self.motor.estudio().en_uso() => {
                self.avisar(NsError::InvalidInput, None);
                Accion::Nada
            }
            Orden::Ecualizador(a) => {
                self.aplicar_ecualizador(&a);
                if let Err(e) = persistencia::guardar_ecualizador(&self.db, &a) {
                    self.avisar(e, None);
                }
                Accion::Nada
            }
            Orden::Normalizar(n) => {
                // Se aplica desde la próxima pista: cambiarla a mitad sería un salto.
                self.normalizar = n;
                self.prevista = None;
                Accion::Nada
            }
            Orden::Recargar => {
                // Solo si no suena nada: lo que el usuario ya eligió manda.
                if self.actual.is_none() && self.cola.filas().is_empty() {
                    if let Err(e) = self.restaurar() {
                        self.avisar(e, None);
                    }
                    self.publicar();
                    return;
                }
                Accion::Nada
            }
            Orden::Karaoke(k) => {
                self.fijar_karaoke(if k {
                    EstadoModo::Cancion
                } else {
                    EstadoModo::Desactivado
                });
                Accion::Nada
            }
            Orden::CiclarKaraoke => {
                self.fijar_karaoke(self.modos.karaoke.siguiente());
                Accion::Nada
            }
            Orden::FijarKaraoke(e) => {
                self.fijar_karaoke(e);
                Accion::Nada
            }
            Orden::CiclarModoSeguro => {
                self.fijar_seguro(self.modos.seguro.siguiente());
                Accion::Nada
            }
            Orden::FijarModoSeguro(e) => {
                self.fijar_seguro(e);
                Accion::Nada
            }
            Orden::AjustesModoSeguro(a) => {
                self.cambiar_ajustes_seguro(a);
                Accion::Nada
            }
            Orden::AjustesKaraoke(a) => {
                self.cambiar_ajustes_karaoke(a);
                Accion::Nada
            }
            Orden::LetraLista(pista) => {
                self.letra_lista(pista);
                Accion::Nada
            }
            Orden::InstrumentalListo(pista) => {
                let ruta = self
                    .actual
                    .as_ref()
                    .filter(|s| s.fila.pista_id == pista && !s.karaoke)
                    .and_then(|_| self.db.conexion().ok())
                    .and_then(|conn| {
                        let musica = persistencia::carpeta_musica(&conn).ok().flatten();
                        persistencia::resolver(
                            &conn,
                            pista,
                            musica.as_deref(),
                            &self.stems,
                            self.normalizar,
                        )
                        .ok()
                        .flatten()
                    })
                    .and_then(|p| p.instrumental);
                if let (Some(ruta), Some(s)) = (ruta, self.actual.as_mut()) {
                    s.karaoke = true;
                    if let Some(f) = self.fichas.get_mut(&s.ficha) {
                        f.karaoke = true;
                    }
                    self.motor.instrumental_listo(s.ficha, ruta);
                }
                self.instrumental_listo_para_espera(pista);
                Accion::Nada
            }
        };
        self.ejecutar(accion);
        self.preparar_siguiente();
        self.guardar();
        self.publicar();
    }

    fn aplicar_ecualizador(&mut self, a: &AjustesEcualizador) {
        self.motor.estudio().con_sencillo(a.activo);
        if !a.activo {
            self.motor.sin_ecualizador();
            return;
        }
        match a
            .preseleccion
            .and_then(|i| ecualizador::PRESELECCIONES.get(i as usize))
        {
            Some(p) => self.motor.ecualizador(p.bandas_db, p.preamp_db),
            None => self.motor.ecualizador(a.bandas, a.preamp),
        }
    }

    /// Encola una petición de la fiesta. Suenan en el orden en que llegan y antes
    /// que el resto de la cola: detrás de la última petición pendiente.
    ///
    /// La cola reconoce la canción que suena por su pista: con la misma canción
    /// dos veces, al pasar a la siguiente volvía a sonar la misma y la marca de la
    /// fiesta se iba a la que acababa de sonar. Por eso una petición nunca
    /// duplica una fila: la que ya suena no se vuelve a encolar, la ya pedida no
    /// se pide dos veces y la que ya está en la cola se mueve a su turno.
    fn agregar_de_fiesta(&mut self, id: i64) {
        let pendientes = self.fiesta_pendiente();
        if pendientes.iter().any(|(_, f)| f.pista_id == id) {
            return;
        }
        let actual = self.cola.indice();
        if actual
            .and_then(|i| self.cola.filas().get(i))
            .is_some_and(|f| f.pista_id == id)
        {
            return;
        }
        let tras = pendientes
            .last()
            .map(|(i, _)| i + 1)
            .or_else(|| actual.map(|i| i + 1))
            .unwrap_or(0);
        self.podar_fiesta();
        self.de_fiesta.insert(id);
        match self.cola.filas().iter().position(|f| f.pista_id == id) {
            // Al sacarla de antes de su turno, el turno se corre una fila.
            Some(p) => self.cola.mover(p, if p < tras { tras - 1 } else { tras }),
            None => self.cola.agregar_en(tras, Fila { pista_id: id }),
        }
    }

    /// Olvida las peticiones que ya sonaron: una canción que se vuelva a añadir a
    /// mano después no cuenta como de la fiesta.
    fn podar_fiesta(&mut self) {
        if self.de_fiesta.is_empty() {
            return;
        }
        let desde = self.cola.indice().unwrap_or(0);
        let vigentes: std::collections::HashSet<i64> = self
            .cola
            .filas()
            .iter()
            .skip(desde)
            .map(|f| f.pista_id)
            .collect();
        self.de_fiesta.retain(|id| vigentes.contains(id));
    }

    /// Las peticiones de la fiesta que aún no han sonado: (índice en la cola, fila).
    fn fiesta_pendiente(&self) -> Vec<(usize, Fila)> {
        if self.de_fiesta.is_empty() {
            return Vec::new();
        }
        let desde = self.cola.indice().map_or(0, |i| i + 1);
        self.cola
            .filas()
            .iter()
            .enumerate()
            .skip(desde)
            .filter(|(_, f)| self.de_fiesta.contains(&f.pista_id))
            .map(|(i, f)| (i, *f))
            .collect()
    }

    /// Vuelve a poner `pendientes` (en su orden) justo después de lo que suena.
    fn reponer_fiesta(&mut self, pendientes: &[(usize, Fila)]) {
        let ya = self.fiesta_pendiente();
        let mut tras = self.cola.indice().map_or(0, |i| i + 1);
        for (_, f) in pendientes {
            if ya.iter().any(|(_, g)| g.pista_id == f.pista_id) {
                continue;
            }
            self.cola.agregar_en(tras, *f);
            tras += 1;
        }
    }

    /// Con la radio, una sesión del DJ o un mashup, una petición aceptada de la
    /// fiesta no se queda esperando para siempre: al cambiar de canción (o al
    /// acabar el modo) se deja ese modo y suena la primera petición.
    fn pasar_a_la_fiesta(&mut self) -> bool {
        let Some((indice, _)) = self.fiesta_pendiente().first().copied() else {
            return false;
        };
        if self.radio.is_some() {
            self.salir_radio();
        }
        if self.dj.is_some() {
            self.salir_dj();
        }
        if self.mashup.is_some() {
            self.cortar_mashup();
        }
        if let Some(a) = self.cola.reproducir_indice(indice) {
            self.ejecutar(a);
        }
        true
    }

    /// Atiende lo que contó el motor. Se llama a menudo desde el hilo del servicio.
    pub fn atender_motor(&mut self) {
        let eventos: Vec<EventoMotor> = self.motor.eventos().collect();
        if self.tic_extras() {
            self.publicar();
        }
        if self.concierto.is_some() {
            let terminada = self.acabo_la_del_concierto(&eventos);
            if self.tic_concierto(terminada) {
                self.pasar_a_la_fiesta();
                self.guardar();
            }
            self.publicar();
            return;
        }
        if self.radio.is_some() {
            let terminada = eventos.iter().any(|e| {
                matches!(
                    e,
                    EventoMotor::ColaTerminada | EventoMotor::PistaIlegible { .. }
                )
            });
            let empezo = eventos.iter().find_map(|e| match e {
                EventoMotor::PistaEmpieza { ficha } => Some(*ficha),
                _ => None,
            });
            self.tic_radio(empezo, terminada);
            if (empezo.is_some() || self.radio.is_none()) && self.pasar_a_la_fiesta() {
                self.guardar();
            }
            self.publicar();
            return;
        }
        if self.mashup.is_some() {
            let terminada = eventos.iter().any(|e| {
                matches!(
                    e,
                    EventoMotor::ColaTerminada | EventoMotor::PistaIlegible { .. }
                )
            });
            if self.tic_mashup(terminada) {
                self.pasar_a_la_fiesta();
                self.guardar();
            }
            self.publicar();
            return;
        }
        if self.fragmento.is_some() {
            let terminada = eventos.iter().any(|e| {
                matches!(
                    e,
                    EventoMotor::ColaTerminada | EventoMotor::PistaIlegible { .. }
                )
            });
            if self.tic_fragmento(terminada) {
                self.guardar();
            }
            self.publicar();
            return;
        }
        if self.en_dj() {
            let hubo = !eventos.is_empty();
            let antes = self.dj.as_ref().map(|d| d.indice);
            self.eventos_dj(eventos);
            let cambio = self.tic_dj();
            // Empezó otra pista de la sesión (o la sesión acabó): turno de la fiesta.
            let otra = self.dj.as_ref().map(|d| d.indice) != antes;
            // (`pasar_a_la_fiesta` va primero: tiene efecto aunque no haga falta guardar.)
            if (otra && self.pasar_a_la_fiesta()) || cambio || hubo {
                self.guardar();
            }
            self.publicar();
            return;
        }
        let mut cambio = false;
        for evento in eventos {
            cambio = true;
            match evento {
                EventoMotor::PistaEmpieza { ficha } => {
                    if self.actual.as_ref().is_some_and(|s| s.ficha == ficha) {
                        continue;
                    }
                    // Fuera de una sesión, solo la prevista empieza sola. Cualquier otra
                    // ficha es un aviso atrasado de una sesión del DJ o de un fragmento
                    // que ya se dejó: tomarlo por el final de la canción adelantaba la
                    // cola del usuario al salir del DJ (prueba de regresión).
                    if self.prevista.as_ref().is_none_or(|p| p.ficha != ficha) {
                        continue;
                    }
                    // El motor encadenó la prevista: la anterior acabó entera.
                    let anterior_pista = self.actual.as_ref().map_or(-1, |s| s.fila.pista_id);
                    if let Some(anterior) = self.actual.take() {
                        let _ = persistencia::registrar_escucha(
                            &self.db,
                            anterior.fila.pista_id,
                            anterior.duracion_seg,
                            true,
                        );
                    }
                    let anterior_id = Some(anterior_pista);
                    let accion = self.cola.fin_de_pista();
                    let empezada = self.fichas.get(&ficha).cloned();
                    match (accion, empezada) {
                        (Accion::Reproducir { fila, .. }, Some(s)) if fila == s.fila => {
                            self.actual = Some(s);
                            self.prevista = None;
                            self.al_empezar(anterior_id);
                        }
                        // La cola cambió después de preparar la siguiente: manda la cola.
                        (otra, _) => self.ejecutar(otra),
                    }
                }
                EventoMotor::ColaTerminada => {
                    if let Some(anterior) = self.actual.take() {
                        let _ = persistencia::registrar_escucha(
                            &self.db,
                            anterior.fila.pista_id,
                            anterior.duracion_seg,
                            true,
                        );
                    }
                    let accion = self.cola.fin_de_pista();
                    self.ejecutar(accion);
                }
                EventoMotor::PistaIlegible { ficha, error } => {
                    let pista = self.fichas.get(&ficha).map(|s| s.fila.pista_id);
                    self.avisar(error, pista);
                    if self.actual.as_ref().is_some_and(|s| s.ficha == ficha) {
                        // El motor sigue con la prevista si la tiene; la cola, también.
                        self.actual = None;
                    }
                }
            }
        }
        if cambio {
            self.preparar_siguiente();
            self.guardar();
        }
        self.publicar();
    }

    fn guardar(&mut self) {
        let pos = self.motor.posicion();
        // Con una sesión del DJ, lo que suena no es la cola: la cola guarda donde se
        // quedó, y la sesión, por dónde va.
        // Recién abierta, la canción restaurada aún no está en el motor (su posición es
        // la de nada, 0): se guarda la restaurada. Si no, cerrar sin haber pulsado
        // reproducir perdía el minuto.
        let de_la_cola = match self.actual.as_ref() {
            Some(s) if s.ficha == pos.ficha => pos.segundos,
            Some(_) if self.cola.estado() == Estado::Detenido => self.cola_seg_restaurada,
            _ => pos.segundos,
        };
        let posicion_seg = self
            .cola_seg_mashup()
            .or_else(|| self.cola_seg_fragmento())
            .or_else(|| self.cola_seg_radio())
            .or_else(|| self.cola_seg_concierto())
            .or_else(|| self.guardar_dj())
            .unwrap_or(de_la_cola);
        let sesion = persistencia::Sesion {
            cola: self.cola.filas().to_vec(),
            posicion_cola: self.cola.indice().unwrap_or(0),
            posicion_seg,
            volumen: self.volumen,
            aleatorio: self.cola.aleatorio(),
            repeticion: self.cola.repeticion(),
            normalizar: self.normalizar,
        };
        let pista = self.cola.activa().map(|f| f.pista_id);
        self.guardado.guardar(sesion, pista);
    }

    /// Guarda la posición exacta: al cerrar, para volver al mismo segundo. Espera
    /// a que esté escrita.
    pub fn guardar_al_cerrar(&mut self) {
        self.guardar();
        self.guardado.vaciar();
        self.motor.detener();
    }

    pub fn instantanea(&self) -> Instantanea {
        let pos = self.motor.posicion();
        let actual = self.actual.as_ref();
        let mut i = Instantanea {
            estado: texto_estado(self.cola.estado()).to_owned(),
            pista_id: self.cola.activa().map(|f| f.pista_id),
            posicion_seg: if actual.is_some_and(|s| s.ficha == pos.ficha) {
                pos.segundos
            } else if actual.is_some() && self.cola.estado() == Estado::Detenido {
                self.cola_seg_restaurada
            } else {
                0.0
            },
            duracion_seg: actual.map_or(0.0, |s| s.duracion_seg),
            indice_cola: self.cola.indice().map(|i| i as u32),
            cola: self.cola.filas().iter().map(|f| f.pista_id).collect(),
            cola_fiesta: {
                let mut v: Vec<i64> = self
                    .cola
                    .filas()
                    .iter()
                    .map(|f| f.pista_id)
                    .filter(|id| self.de_fiesta.contains(id))
                    .collect();
                v.sort_unstable();
                v.dedup();
                v
            },
            aleatorio: self.cola.aleatorio(),
            repeticion: texto_repeticion(self.cola.repeticion()).to_owned(),
            volumen: self.volumen,
            normalizar: self.normalizar,
            karaoke_disponible: actual.is_some_and(|s| s.karaoke),
            karaoke_activo: self.karaoke,
            karaoke_modo: self.modos.karaoke,
            modo_seguro: self.modos.seguro,
            cobertura_segura: actual.map(|s| s.cobertura),
            esperando_preparacion: self.modos.espera.is_some(),
            sin_canciones_aptas: self.modos.sin_aptas,
            dj: None,
            ciego: false,
            mashup_id: None,
            radio: None,
            concierto: None,
            tono: Some(self.motor.semitonos()).filter(|t| t.abs() > 0.01),
            bucle: self.bucle_visible(),
            sueno: self.estado_sueno(),
        };
        self.instantanea_dj(&mut i);
        self.instantanea_fragmento(&mut i);
        self.instantanea_mashup(&mut i);
        self.instantanea_radio(&mut i);
        self.instantanea_concierto(&mut i);
        i
    }

    fn publicar(&mut self) {
        self.podar_fiesta();
        let i = self.instantanea();
        if self.ultima.as_ref() != Some(&i) {
            self.oyente.instantanea(&i);
            self.ultima = Some(i);
        }
    }

    #[cfg(test)]
    fn motor(&mut self) -> &mut Motor<B> {
        &mut self.motor
    }
}

/// El hilo del servicio y su buzón. Es lo que guarda el estado de Tauri.
pub struct Reproductor {
    ordenes: Sender<Mensaje>,
    instantanea: Arc<RwLock<Option<Instantanea>>>,
}

/// Un buzón clonable del reproductor.
#[derive(Clone)]
pub struct Buzon(Sender<Mensaje>);

impl Buzon {
    pub fn enviar(&self, orden: Orden) {
        let _ = self.0.send(Mensaje::Orden(orden));
    }
}

enum Mensaje {
    Orden(Orden),
    Cerrar(Sender<()>),
}

/// Cada cuánto, como mucho, sale una instantánea en la que solo avanzó la
/// posición. La interfaz, el móvil y la fiesta interpolan entre una y otra.
const AVANCE_CADA: Duration = Duration::from_secs(1);
/// Una posición que se separa más que esto de la esperada es un salto (buscar):
/// sale ya.
const SALTO_SEG: f64 = 0.75;

/// Reenvía al oyente de verdad y se queda con la última instantánea para quien
/// la pida. Mientras suena, la posición cambia en cada vuelta del servicio
/// (cada 40 ms): mandar la instantánea entera (cola incluida) tantas veces
/// tenía la ventana y WebKit ocupados sin que nada nuevo se viera. Lo que no es
/// solo avance sale al momento; el avance, una vez por segundo.
struct Guardian {
    interior: Box<dyn Oyente>,
    ultima: Arc<RwLock<Option<Instantanea>>>,
    enviada: std::sync::Mutex<Option<(Instant, Instantanea)>>,
}

/// Si `nueva` solo difiere de `antes` en un avance normal de la posición.
fn solo_avance(antes: &Instantanea, desde: Duration, nueva: &Instantanea) -> bool {
    let esperada = if antes.estado == "reproduciendo" {
        antes.posicion_seg + desde.as_secs_f64()
    } else {
        antes.posicion_seg
    };
    if (nueva.posicion_seg - esperada).abs() > SALTO_SEG {
        return false;
    }
    let mut igual = nueva.clone();
    igual.posicion_seg = antes.posicion_seg;
    igual == *antes
}

impl Oyente for Guardian {
    fn instantanea(&self, i: &Instantanea) {
        if let Ok(mut u) = self.ultima.write() {
            *u = Some(i.clone());
        }
        let mut enviada = self
            .enviada
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((cuando, antes)) = enviada.as_ref() {
            let desde = cuando.elapsed();
            if desde < AVANCE_CADA && solo_avance(antes, desde, i) {
                return;
            }
        }
        *enviada = Some((Instant::now(), i.clone()));
        drop(enviada);
        self.interior.instantanea(i);
    }

    fn aviso(&self, a: &AvisoReproductor) {
        self.interior.aviso(a);
    }
}

impl Reproductor {
    /// Arranca el hilo del reproductor con la salida de audio del sistema.
    ///
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si no hay salida de audio;
    /// [`NsError::StorageFailure`] si no se puede leer la sesión.
    pub fn arrancar(
        db: BaseDeDatos,
        stems: PathBuf,
        oyente: Box<dyn Oyente>,
        equipo: crate::dj::equipo::Equipo,
        preparador: Box<dyn Preparador>,
    ) -> NsResult<Self> {
        let instantanea = Arc::new(RwLock::new(None));
        let guardian = Guardian {
            interior: oyente,
            ultima: Arc::clone(&instantanea),
            enviada: std::sync::Mutex::new(None),
        };
        let (tx, rx) = mpsc::channel::<Mensaje>();
        let (listo_tx, listo_rx) = mpsc::channel::<NsResult<()>>();
        std::thread::Builder::new()
            .name("reproductor".into())
            .spawn(move || {
                // El motor se crea en su hilo: el de Kira no es `Sync`, y así nunca
                // cruza entre hilos.
                let servicio = Motor::nuevo().and_then(|motor| {
                    Servicio::nuevo(motor, Cola::default(), db, stems, Box::new(guardian))
                        .map(|s| s.con_equipo(equipo).con_preparador(preparador))
                });
                match servicio {
                    Ok(s) => {
                        let _ = listo_tx.send(Ok(()));
                        bucle(s, &rx);
                    }
                    Err(e) => {
                        let _ = listo_tx.send(Err(e));
                    }
                }
            })
            .map_err(|_| NsError::Internal)?;
        listo_rx.recv().map_err(|_| NsError::Internal)??;
        Ok(Self {
            ordenes: tx,
            instantanea,
        })
    }

    pub fn enviar(&self, orden: Orden) {
        let _ = self.ordenes.send(Mensaje::Orden(orden));
    }

    /// Un buzón para mandar órdenes desde otro hilo.
    pub fn buzon(&self) -> Buzon {
        Buzon(self.ordenes.clone())
    }

    pub fn instantanea(&self) -> Option<Instantanea> {
        self.instantanea.read().ok().and_then(|i| i.clone())
    }

    /// Guarda la sesión, detiene el audio y espera a que el hilo lo confirme. Es la
    /// prueba de cierre: cerrar no deja audio sonando.
    pub fn cerrar(&self) {
        let (tx, rx) = mpsc::channel();
        if self.ordenes.send(Mensaje::Cerrar(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(2));
        }
    }
}

fn bucle<B: Backend>(mut s: Servicio<B>, rx: &Receiver<Mensaje>) {
    let mut ultima_vez = Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(Mensaje::Orden(o)) => s.atender(o),
            Ok(Mensaje::Cerrar(confirmar)) => {
                s.guardar_al_cerrar();
                let _ = confirmar.send(());
                return;
            }
            Err(RecvTimeoutError::Disconnected) => {
                s.guardar_al_cerrar();
                return;
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        s.atender_motor();
        // La posición se guarda cada pocos segundos, por si la aplicación muere sin
        // cerrarse: al volver, se pierde como mucho eso.
        if ultima_vez.elapsed() > Duration::from_secs(5) {
            s.guardar();
            ultima_vez = Instant::now();
        }
    }
}
