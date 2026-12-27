//! La radio en el reproductor (ADR-021): una emisora propia o una en vivo suena
//! por la barra de siempre.
//!
//! Funciona como el mashup: la cola del usuario espera en pausa y vuelve al
//! dejar la radio. Una emisora propia **no se puede recorrer ni saltar**: lo que
//! suena lo decide su reloj. Pausar y reanudar vuelve al directo, como una radio
//! de verdad. Siguiente y anterior no hacen nada aquí: en la barra cambian de
//! emisora, y eso lo pide la interfaz.
//!
//! El locutor no se decide aquí: llega ya sintetizado ([`ClipLocutor`]) con el
//! instante de la canción en que debe entrar, que es lo que hace una radio con
//! las intros («hablar hasta que entra la voz»).

use std::sync::Arc;
use std::time::{Duration, Instant};

use kira::Frame;
use serde::Serialize;
use ts_rs::TS;

use super::{persistencia, Servicio};
use crate::audio::efectos::Color;
use crate::audio::flujo::{CompartidoFlujo, EstadoFlujo};
use crate::audio::PistaEnCola;
use crate::cola::Estado;
use crate::locutor::guiones::Linea;
use crate::radio::reloj::{Emision, Reloj};

/// Una intervención del locutor ya sintetizada.
#[derive(Clone)]
pub struct ClipLocutor {
    pub frames: Arc<[Frame]>,
    pub tasa: u32,
    /// La emisión a la que acompaña (0: ya, sin esperar a ninguna).
    pub inicio_ms: i64,
    /// En qué segundo de esa canción entra.
    pub en_seg: f64,
    pub atenuacion_db: f32,
    pub subtitulos: Vec<Linea>,
}

impl std::fmt::Debug for ClipLocutor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClipLocutor")
            .field("frames", &self.frames.len())
            .field("inicio_ms", &self.inicio_ms)
            .field("en_seg", &self.en_seg)
            .finish_non_exhaustive()
    }
}

/// Quien abre una emisora en vivo (la puerta de red).
pub struct AbridorVivo(pub crate::audio::flujo::Abridor);

impl std::fmt::Debug for AbridorVivo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AbridorVivo")
    }
}

/// Lo que la barra enseña de la radio.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoRadio {
    /// La emisora propia que suena.
    #[ts(type = "number | null")]
    pub emisora_id: Option<i64>,
    /// La emisora en vivo que suena.
    pub vivo: Option<String>,
    /// En vivo: `conectando`, `sonando`, `reconectando` o `caida`.
    pub estado_vivo: Option<String>,
    /// En vivo: lo que la emisora dice que suena.
    pub titulo_vivo: Option<String>,
    /// La emisión que suena en una emisora propia.
    pub emision: Option<Emision>,
    /// El locutor está hablando, y lo que dice (para el subtítulo discreto).
    pub subtitulo: Option<String>,
}

pub(super) enum ModoRadio {
    Propia {
        id: i64,
        reloj: Reloj,
        /// La emisión que suena y su ficha.
        actual: Option<(Emision, u64)>,
        prevista: Option<(Emision, u64)>,
    },
    Vivo {
        uuid: String,
        flujo: Arc<CompartidoFlujo>,
    },
}

pub(super) struct RadioSonando {
    modo: ModoRadio,
    cola_seg: f64,
    pausada: bool,
    /// Lo que el locutor tiene preparado, por emisión.
    clips: Vec<ClipLocutor>,
    /// Lo que está diciendo ahora y hasta cuándo.
    hablando: Option<(Instant, String)>,
}

fn ahora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

impl<B: kira::backend::Backend> Servicio<B> {
    pub(super) fn apartar_cola(&mut self) -> f64 {
        if let Some(s) = self.cerrar_concierto() {
            return s;
        }
        if let Some(r) = self.radio.take() {
            self.motor.dejar_flujo();
            self.motor.fin_de_voz();
            self.motor.color(Color::Ninguno);
            return r.cola_seg;
        }
        self.cortar_fragmento();
        self.cortar_mashup();
        self.salir_dj();
        let pos = self.motor.posicion();
        let s = if self.actual.as_ref().is_some_and(|s| s.ficha == pos.ficha) {
            pos.segundos
        } else {
            self.cola_seg_restaurada
        };
        if self.cola.estado() == Estado::Reproduciendo {
            let _ = self.cola.pausar_reanudar();
        }
        self.actual = None;
        self.prevista = None;
        self.karaoke = false;
        s
    }

    pub(super) fn pista_suelta(&mut self, pista_id: i64) -> Option<(PistaEnCola, u64)> {
        let conn = self.db.conexion().ok()?;
        let musica = persistencia::carpeta_musica(&conn).ok().flatten();
        let p = persistencia::resolver(&conn, pista_id, musica.as_deref(), &self.stems, true)
            .ok()
            .flatten()?;
        let ficha = self.siguiente_ficha;
        self.siguiente_ficha += 1;
        Some((
            PistaEnCola {
                ficha,
                ruta: p.ruta,
                instrumental: None,
                ganancia_db: p.ganancia_db,
                filtro: None,
            },
            ficha,
        ))
    }

    /// Sintoniza una emisora propia en el directo.
    pub(super) fn tocar_emisora(&mut self, id: i64, reloj: Reloj, color: Color) {
        let cola_seg = self.apartar_cola();
        self.motor.dejar_flujo();
        self.motor.color(color);
        self.radio = Some(RadioSonando {
            modo: ModoRadio::Propia {
                id,
                reloj,
                actual: None,
                prevista: None,
            },
            cola_seg,
            pausada: false,
            clips: Vec::new(),
            hablando: None,
        });
        self.al_directo();
    }

    /// Lleva la emisora propia a lo que suena ahora mismo.
    fn al_directo(&mut self) {
        let Some(RadioSonando {
            modo: ModoRadio::Propia { reloj, .. },
            ..
        }) = self.radio.as_ref()
        else {
            return;
        };
        let reloj = reloj.clone();
        // Hasta tres intentos: una pista que ya no se puede abrir no deja la
        // emisora muda, se pasa a la siguiente emisión.
        let mut t = ahora_ms();
        for _ in 0..3 {
            let (emision, dentro_ms) = reloj.en(t);
            if let Some((pista, ficha)) = self.pista_suelta(emision.pista_id) {
                self.motor.reproducir(pista, dentro_ms as f64 / 1000.0);
                if let Some(RadioSonando {
                    modo:
                        ModoRadio::Propia {
                            actual, prevista, ..
                        },
                    pausada,
                    ..
                }) = self.radio.as_mut()
                {
                    *actual = Some((emision, ficha));
                    *prevista = None;
                    *pausada = false;
                }
                self.prever_radio();
                return;
            }
            t = emision.fin_ms();
        }
    }

    /// Prepara en el motor la emisión que sigue, para encadenarla sin hueco.
    fn prever_radio(&mut self) {
        let Some(RadioSonando {
            modo:
                ModoRadio::Propia {
                    reloj,
                    actual,
                    prevista,
                    ..
                },
            ..
        }) = self.radio.as_ref()
        else {
            return;
        };
        let Some((emision, _)) = actual else { return };
        if prevista.is_some() {
            return;
        }
        let (siguiente, _) = reloj.en(emision.fin_ms());
        if let Some((pista, ficha)) = self.pista_suelta(siguiente.pista_id) {
            self.motor.siguiente(Some(pista));
            if let Some(RadioSonando {
                modo: ModoRadio::Propia { prevista, .. },
                ..
            }) = self.radio.as_mut()
            {
                *prevista = Some((siguiente, ficha));
            }
        }
    }

    /// Sintoniza una emisora en vivo.
    pub(super) fn tocar_vivo(&mut self, uuid: String, abridor: crate::audio::flujo::Abridor) {
        let cola_seg = self.apartar_cola();
        self.motor.color(Color::Ninguno);
        match self.motor.sintonizar(abridor) {
            Ok(flujo) => {
                self.radio = Some(RadioSonando {
                    modo: ModoRadio::Vivo { uuid, flujo },
                    cola_seg,
                    pausada: false,
                    clips: Vec::new(),
                    hablando: None,
                });
            }
            Err(e) => {
                self.avisar(e, None);
                self.devolver_cola(cola_seg);
            }
        }
    }

    /// Deja la radio y devuelve la cola.
    pub(super) fn salir_radio(&mut self) {
        if let Some(r) = self.radio.take() {
            self.motor.dejar_flujo();
            self.motor.fin_de_voz();
            self.motor.color(Color::Ninguno);
            self.motor.detener();
            self.devolver_cola(r.cola_seg);
        }
    }

    /// Guarda el clip del locutor para su emisión, o lo dice ya si es inmediato.
    pub(super) fn recibir_clip(&mut self, clip: ClipLocutor) {
        if clip.inicio_ms == 0 {
            self.decir(&clip);
            return;
        }
        if let Some(r) = self.radio.as_mut() {
            r.clips.retain(|c| c.inicio_ms != clip.inicio_ms);
            r.clips.push(clip);
            // Los de emisiones que ya pasaron no se dirán.
            let corte = ahora_ms() - 15 * 60_000;
            r.clips.retain(|c| c.inicio_ms > corte);
        }
    }

    pub(super) fn decir(&mut self, clip: &ClipLocutor) {
        let dura = self
            .motor
            .hablar(Arc::clone(&clip.frames), clip.tasa, clip.atenuacion_db);
        let texto = clip
            .subtitulos
            .iter()
            .map(|l| l.texto.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let fin = Instant::now() + dura + Duration::from_millis(150);
        self.voz_hasta = Some(fin);
        if let Some(r) = self.radio.as_mut() {
            r.hablando = Some((fin, texto));
        }
    }

    /// Lo periódico de la radio: avanzar la emisión, soltar al locutor a su
    /// tiempo y devolver la música al acabar.
    pub(super) fn tic_radio(&mut self, empezo: Option<u64>, terminada: bool) {
        let Some(r) = self.radio.as_mut() else {
            return;
        };
        if let Some((fin, _)) = &r.hablando {
            if Instant::now() >= *fin {
                r.hablando = None;
            }
        }
        if let ModoRadio::Propia {
            actual, prevista, ..
        } = &mut r.modo
        {
            if let Some(ficha) = empezo {
                if prevista.is_some_and(|(_, f)| f == ficha) {
                    let anterior = actual.take();
                    *actual = prevista.take();
                    if let Some((e, _)) = anterior {
                        let _ = persistencia::registrar_escucha(
                            &self.db,
                            e.pista_id,
                            e.duracion_ms as f64 / 1000.0,
                            true,
                        );
                    }
                }
            }
        }
        if terminada && !r.pausada {
            // Sin prevista (la siguiente no se pudo abrir): al directo.
            self.al_directo();
            return;
        }
        if !r.pausada {
            self.prever_radio();
            self.soltar_clip();
        }
    }

    fn soltar_clip(&mut self) {
        let pos = self.motor.posicion();
        let Some(r) = self.radio.as_mut() else { return };
        let ModoRadio::Propia {
            actual: Some((emision, ficha)),
            ..
        } = &r.modo
        else {
            return;
        };
        if pos.ficha != *ficha || r.hablando.is_some() {
            return;
        }
        let Some(i) = r
            .clips
            .iter()
            .position(|c| c.inicio_ms == emision.inicio_ms && pos.segundos >= c.en_seg)
        else {
            return;
        };
        let clip = r.clips.remove(i);
        // Si se llegó tarde (se sintonizó a mitad de canción), no se habla.
        if pos.segundos > clip.en_seg + 3.0 {
            return;
        }
        self.decir(&clip);
    }

    /// Lo que la barra pide mientras suena la radio.
    pub(super) fn interceptar_radio(&mut self, orden: &super::Orden) -> bool {
        use super::Orden;
        let Some(r) = self.radio.as_mut() else {
            return false;
        };
        match orden {
            Orden::PausarReanudar => {
                if r.pausada {
                    r.pausada = false;
                    match &r.modo {
                        ModoRadio::Propia { .. } => self.al_directo(),
                        ModoRadio::Vivo { .. } => self.motor.reanudar(),
                    }
                } else {
                    r.pausada = true;
                    self.motor.pausar();
                }
                true
            }
            Orden::Siguiente | Orden::Anterior | Orden::Buscar(_) | Orden::Karaoke(_) => true,
            Orden::SalirRadio => {
                self.salir_radio();
                true
            }
            Orden::ClipRadio(c) => {
                let c = c.clone();
                self.recibir_clip(c);
                true
            }
            Orden::Emisora { .. } | Orden::EnVivo { .. } => false,
            o if o.no_deja_el_modo() => false,
            _ => {
                self.salir_radio();
                false
            }
        }
    }

    pub(super) fn instantanea_radio(&self, i: &mut super::Instantanea) {
        let Some(r) = &self.radio else {
            return;
        };
        let subtitulo = r.hablando.as_ref().map(|(_, t)| t.clone());
        let mut estado = EstadoRadio {
            emisora_id: None,
            vivo: None,
            estado_vivo: None,
            titulo_vivo: None,
            emision: None,
            subtitulo,
        };
        i.estado = if r.pausada {
            "pausado"
        } else {
            "reproduciendo"
        }
        .to_owned();
        i.karaoke_disponible = false;
        i.karaoke_activo = false;
        match &r.modo {
            ModoRadio::Propia { id, actual, .. } => {
                estado.emisora_id = Some(*id);
                if let Some((e, ficha)) = actual {
                    let pos = self.motor.posicion();
                    i.pista_id = Some(e.pista_id);
                    i.duracion_seg = e.duracion_ms as f64 / 1000.0;
                    i.posicion_seg = if pos.ficha == *ficha {
                        pos.segundos
                    } else {
                        0.0
                    };
                    estado.emision = Some(*e);
                }
            }
            ModoRadio::Vivo { uuid, flujo } => {
                i.pista_id = None;
                i.duracion_seg = 0.0;
                i.posicion_seg = 0.0;
                estado.vivo = Some(uuid.clone());
                estado.estado_vivo = Some(
                    match flujo.estado() {
                        EstadoFlujo::Conectando => "conectando",
                        EstadoFlujo::Sonando => "sonando",
                        EstadoFlujo::Reconectando => "reconectando",
                        EstadoFlujo::Caida => "caida",
                    }
                    .to_owned(),
                );
                estado.titulo_vivo = flujo.titulo();
            }
        }
        i.radio = Some(estado);
    }

    pub(super) fn cola_seg_radio(&self) -> Option<f64> {
        self.radio.as_ref().map(|r| r.cola_seg)
    }

    /// El nombre de la emisora propia que suena, para la despedida del sueño.
    pub(super) fn en_radio(&self) -> bool {
        self.radio.is_some()
    }
}
