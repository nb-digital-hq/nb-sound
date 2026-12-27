//! Lo que se suma a cualquier modo de la barra: el tono del karaoke, el bucle
//! por sección, el temporizador de sueño y la voz del locutor fuera de la radio
//! (dedicatorias de la fiesta, entrada y cierre del DJ Privado).

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Servicio;
use crate::cola::Estado;

/// Cuándo se duerme la música.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", tag = "tipo")]
pub enum Sueno {
    /// Dentro de tantos minutos (1 a 600).
    Minutos { minutos: u32 },
    /// Al acabar la canción que suena.
    FinDeCancion,
    /// Al acabar el próximo coro (si la estructura está analizada; si no, al
    /// acabar la canción).
    TrasCoro,
    /// DJ Privado: al acabar la sesión (cuando el DJ deja de pinchar).
    FinDeSesion,
    /// Radio propia: al acabar la canción que suena, con la despedida del
    /// locutor encima de su final.
    Despedida,
}

/// Lo que la barra enseña del temporizador.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoSueno {
    pub modo: Sueno,
    /// Segundos que faltan, si se saben.
    pub quedan_seg: Option<f64>,
    /// Ya está bajando el volumen.
    pub apagando: bool,
}

/// Segundos del fundido final del sueño.
const FUNDIDO_SUENO: f64 = 12.0;

pub(super) struct Temporizador {
    modo: Sueno,
    /// Para los minutos: cuándo vence.
    vence: Option<Instant>,
    /// Para el coro: en qué segundo de qué ficha vence.
    en_ficha: Option<(u64, f64)>,
    apagando: Option<Instant>,
    /// La despedida del locutor y si ya se dijo.
    despedida: Option<super::ClipLocutor>,
    dicha: bool,
}

impl<B: kira::backend::Backend> Servicio<B> {
    /// Pone o quita el temporizador de sueño. Con el coro, `fin_de_coro` es el
    /// segundo en que acaba el próximo coro de lo que suena (lo calcula quien
    /// manda la orden, que tiene la estructura).
    pub(super) fn fijar_sueno(
        &mut self,
        modo: Option<Sueno>,
        fin_de_coro: Option<f64>,
        despedida: Option<super::ClipLocutor>,
    ) {
        self.motor.volumen(self.volumen);
        let Some(modo) = modo else {
            self.sueno = None;
            return;
        };
        let pos = self.motor.posicion();
        let duracion = self.duracion_de_lo_que_suena();
        let (vence, en_ficha) = match modo {
            Sueno::Minutos { minutos } => (
                Some(Instant::now() + Duration::from_secs(u64::from(minutos.clamp(1, 600)) * 60)),
                None,
            ),
            // En el DJ, «al acabar la pista» es donde empieza la mezcla (lo manda
            // la orden en `fin_de_coro`); fuera, el final de la canción.
            Sueno::FinDeCancion | Sueno::Despedida => {
                (None, Some((pos.ficha, fin_de_coro.unwrap_or(duracion))))
            }
            Sueno::TrasCoro => (None, Some((pos.ficha, fin_de_coro.unwrap_or(duracion)))),
            Sueno::FinDeSesion => (None, None),
        };
        self.sueno = Some(Temporizador {
            modo,
            vence,
            en_ficha,
            apagando: None,
            despedida: despedida.filter(|_| modo == Sueno::Despedida),
            dicha: false,
        });
    }

    fn duracion_de_lo_que_suena(&self) -> f64 {
        let pos = self.motor.posicion();
        self.fichas
            .get(&pos.ficha)
            .map(|s| s.duracion_seg)
            .or_else(|| self.actual.as_ref().map(|s| s.duracion_seg))
            .unwrap_or(0.0)
    }

    fn quedan_sueno(&self) -> Option<f64> {
        let t = self.sueno.as_ref()?;
        if t.modo == Sueno::FinDeSesion {
            // Mientras el DJ pincha no se sabe; al acabar la sesión, ya.
            return (!self.en_dj()).then_some(0.0);
        }
        if let Some(v) = t.vence {
            return Some(v.saturating_duration_since(Instant::now()).as_secs_f64());
        }
        let (ficha, en) = t.en_ficha?;
        let pos = self.motor.posicion();
        (pos.ficha == ficha).then(|| (en - pos.segundos).max(0.0))
    }

    /// Lo periódico: vencer el sueño con un fundido y soltar la música cuando el
    /// locutor termina.
    pub(super) fn tic_extras(&mut self) -> bool {
        let mut cambio = false;
        if self.voz_hasta.is_some_and(|t| Instant::now() >= t) {
            self.voz_hasta = None;
            self.motor.fin_de_voz();
            cambio = true;
        }
        let Some(quedan) = self.quedan_sueno() else {
            // La canción del «al acabar» cambió sin pasar por el final (salto):
            // el temporizador pasa a la que suena.
            if let Some(t) = self.sueno.as_mut() {
                if let (Some((_, _)), Sueno::FinDeCancion | Sueno::Despedida) = (t.en_ficha, t.modo)
                {
                    let pos = self.motor.posicion();
                    let d = self.fichas.get(&pos.ficha).map_or(0.0, |s| s.duracion_seg);
                    if let Some(t) = self.sueno.as_mut() {
                        t.en_ficha = Some((pos.ficha, d));
                    }
                }
            }
            return cambio;
        };
        let Some(t) = self.sueno.as_mut() else {
            return cambio;
        };
        // La despedida entra para acabar justo cuando acaba la canción: suena en
        // la pista libre, así el fundido de la música no la apaga.
        if let Some(clip) = t.despedida.as_ref().filter(|_| !t.dicha) {
            let dura = clip.frames.len() as f64 / f64::from(clip.tasa.max(1));
            if quedan <= dura + 0.5 {
                let clip = clip.clone();
                t.dicha = true;
                let d = self
                    .motor
                    .probar_voz(clip.frames, clip.tasa, clip.atenuacion_db);
                self.voz_hasta = Some(Instant::now() + d + Duration::from_millis(150));
                cambio = true;
            }
        }
        let Some(t) = self.sueno.as_mut() else {
            return cambio;
        };
        if quedan <= FUNDIDO_SUENO && t.apagando.is_none() {
            t.apagando = Some(Instant::now());
            cambio = true;
        }
        if let Some(desde) = t.apagando {
            let pasado = desde.elapsed().as_secs_f64();
            let k = (1.0 - pasado / FUNDIDO_SUENO.min(quedan + pasado).max(0.5)).clamp(0.0, 1.0);
            self.motor.volumen(self.volumen * k as f32);
            // Con la despedida aún sonando, la música espera en silencio a que acabe.
            let hablando = self.voz_hasta.is_some_and(|v| Instant::now() < v);
            if (k <= 0.0 || quedan <= 0.05) && !(hablando && t.despedida.is_some()) {
                self.sueno = None;
                self.dormir();
                return true;
            }
        }
        cambio
    }

    fn dormir(&mut self) {
        if self.en_radio() {
            self.salir_radio();
        } else if self.concierto.is_some() {
            self.salir_concierto();
        } else if self.cola.estado() == Estado::Reproduciendo {
            let accion = self.cola.pausar_reanudar();
            self.ejecutar(accion);
        } else {
            self.motor.pausar();
        }
        // El volumen vuelve a su sitio para cuando se reanude.
        self.motor.volumen(self.volumen);
    }

    pub(super) fn estado_sueno(&self) -> Option<EstadoSueno> {
        self.sueno.as_ref().map(|t| EstadoSueno {
            modo: t.modo,
            quedan_seg: self.quedan_sueno(),
            apagando: t.apagando.is_some(),
        })
    }

    /// Transpone lo que suena.
    pub(super) fn fijar_tono(&mut self, semitonos: f32) {
        self.motor.tono(semitonos.clamp(-6.0, 6.0));
    }

    /// Repite un tramo de la canción que suena; `None` lo quita.
    pub(super) fn fijar_bucle(&mut self, tramo: Option<(f64, f64)>) {
        let pos = self.motor.posicion();
        let tramo = tramo.filter(|(a, b)| b > a && *a >= 0.0);
        self.motor.bucle(pos.ficha, tramo);
        self.bucle = tramo.map(|t| (pos.ficha, t));
    }

    pub(super) fn bucle_visible(&self) -> Option<(f64, f64)> {
        let pos = self.motor.posicion();
        self.bucle.filter(|(f, _)| *f == pos.ficha).map(|(_, t)| t)
    }
}
