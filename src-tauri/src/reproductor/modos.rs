//! El Modo seguro y el karaoke en la reproducción (ADR-020).
//!
//! Los dos controles de la barra tienen tres estados, como la repetición:
//! desactivado, solo esta canción y persistente. Son independientes: tocar uno
//! nunca cambia el otro. Lo que suena sale de combinarlos aquí, en el dominio
//! del reproductor, y no en la interfaz:
//!
//! | Seguro | Karaoke | Instrumental | Suena |
//! |---|---|---|---|
//! | no | no | - | el original |
//! | sí | no | - | el original filtrado |
//! | no | sí | sí | el instrumental |
//! | sí | sí | sí | el instrumental; se filtra también si el ajuste es estricto |
//! | sí | sí | no | lo que diga Ajustes del karaoke, y el filtro si toca |
//! | no | sí | no | lo que diga Ajustes del karaoke |
//!
//! Una canción a la que le falta algo (letra con tiempos para el filtro,
//! instrumental para el karaoke) se resuelve según Ajustes: omitirla, sonar el
//! original (con el aviso en la barra) o pausar y prepararla. Omitir nunca
//! entra en bucle: si ninguna canción de la cola es apta, se detiene.
//!
//! En una sesión del DJ, un mashup o un fragmento a ciegas el filtro no se
//! aplica (cada uno tiene su propio motor de mezcla) y los estados se conservan
//! para cuando vuelva la cola.

use std::sync::Arc;

use kira::backend::Backend;

use super::{Servicio, Sonando};
use crate::audio::filtro::Efecto;
use crate::cola::{Accion, Fila};
use crate::error::NsResult;
use crate::inteligencia_lirica::almacen;
use crate::modo_seguro::ajustes::{
    self, AjustesKaraoke, AjustesModoSeguro, EfectoSeguro, EstadoModo, SinInstrumental, SinPreparar,
};
use crate::modo_seguro::intervalos::{self, Cobertura};
use crate::modo_seguro::reglas::Reglas;

/// Los tramos a tapar de una pista, en milisegundos, como los lee el motor.
pub(super) type Intervalos = Arc<[(u32, u32)]>;

/// Lo que el reproductor pide preparar cuando el ajuste es "pausar y preparar".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peticion {
    Letra(i64),
    Instrumental(i64),
}

/// Quién atiende esas peticiones: en la aplicación, la cola de letras y la del
/// karaoke.
pub trait Preparador: Send {
    fn pedir(&self, p: Peticion);
}

/// Sin nadie que prepare (las pruebas que no lo necesitan).
pub struct SinPreparador;

impl Preparador for SinPreparador {
    fn pedir(&self, _: Peticion) {}
}

/// Una canción en pausa a la espera de lo que se pidió.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Espera {
    pub pista: i64,
    pub letra: bool,
    pub instrumental: bool,
}

/// Qué hacer con una canción al empezar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Decision {
    Sonar,
    Omitir,
    Esperar(Espera),
}

/// Las claves con que se recuerdan los estados persistentes.
const ESTADO_SEGURO: &str = "estado_modo_seguro";
const ESTADO_KARAOKE: &str = "estado_karaoke";

pub(super) struct Modos {
    pub seguro: EstadoModo,
    pub karaoke: EstadoModo,
    pub ajustes_seguro: AjustesModoSeguro,
    pub ajustes_karaoke: AjustesKaraoke,
    pub reglas: Arc<Reglas>,
    pub espera: Option<Espera>,
    /// Omitidas seguidas, para no girar sin fin en una cola sin canciones aptas.
    pub omitidas: usize,
    pub sin_aptas: bool,
    pub preparador: Box<dyn Preparador>,
}

impl Modos {
    pub fn nuevos(preparador: Box<dyn Preparador>) -> Self {
        let a = AjustesModoSeguro::default();
        Self {
            seguro: EstadoModo::Desactivado,
            karaoke: EstadoModo::Desactivado,
            reglas: Arc::new(reglas_de(&a)),
            ajustes_seguro: a,
            ajustes_karaoke: AjustesKaraoke::default(),
            espera: None,
            omitidas: 0,
            sin_aptas: false,
            preparador,
        }
    }
}

fn reglas_de(a: &AjustesModoSeguro) -> Reglas {
    Reglas::con_lexico(
        &a.categorias,
        &a.propias,
        &a.excepciones,
        a.suaves,
        &a.regiones,
    )
}

fn efecto(e: EfectoSeguro) -> Efecto {
    match e {
        EfectoSeguro::Silencio => Efecto::Silencio,
        EfectoSeguro::Atenuar => Efecto::Atenuar,
        EfectoSeguro::Pitido => Efecto::Pitido,
    }
}

fn leer_estado(conn: &rusqlite::Connection, clave: &str) -> EstadoModo {
    crate::preferencias::leer(conn, clave)
        .ok()
        .flatten()
        .and_then(|v| serde_json::from_value(v).ok())
        .filter(|e| *e == EstadoModo::Persistente)
        .unwrap_or_default()
}

impl<B: Backend> Servicio<B> {
    /// Lee los ajustes y, si se recuerdan, los estados persistentes.
    pub(super) fn restaurar_modos(&mut self) {
        if let Ok(a) = ajustes::leer_seguro(&self.db) {
            self.modos.reglas = Arc::new(reglas_de(&a));
            self.modos.ajustes_seguro = a;
        }
        if let Ok(a) = ajustes::leer_karaoke(&self.db) {
            self.modos.ajustes_karaoke = a;
        }
        if let Ok(conn) = self.db.conexion() {
            if self.modos.ajustes_seguro.recordar {
                self.modos.seguro = leer_estado(&conn, ESTADO_SEGURO);
            }
            if self.modos.ajustes_karaoke.recordar {
                self.modos.karaoke = leer_estado(&conn, ESTADO_KARAOKE);
            }
        }
        self.motor
            .rampa_karaoke(f64::from(self.modos.ajustes_karaoke.transicion_ms) / 1000.0);
        self.aplicar_seguro();
    }

    /// Guarda los estados: el persistente, si se recuerda; si no, desactivado.
    /// "Solo esta canción" nunca sobrevive a un cierre.
    fn guardar_modos(&self) {
        let guardar = |clave: &str, e: EstadoModo, recordar: bool| -> NsResult<()> {
            let e = if recordar && e == EstadoModo::Persistente {
                e
            } else {
                EstadoModo::Desactivado
            };
            let mut conn = self.db.conexion()?;
            let tx = crate::db::transaccion_de_escritura(&mut conn)?;
            tx.execute(
                "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
                 ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
                     actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
                rusqlite::params![clave, serde_json::to_string(&e).unwrap_or_default()],
            )
            .map_err(|_| crate::error::NsError::StorageFailure)?;
            tx.commit()
                .map_err(|_| crate::error::NsError::StorageFailure)
        };
        let _ = guardar(
            ESTADO_SEGURO,
            self.modos.seguro,
            self.modos.ajustes_seguro.recordar,
        );
        let _ = guardar(
            ESTADO_KARAOKE,
            self.modos.karaoke,
            self.modos.ajustes_karaoke.recordar,
        );
    }

    /// Si suena algo que no es la cola: ahí el filtro no se aplica.
    fn otro_contexto(&self) -> bool {
        self.en_dj()
            || self.fragmento.is_some()
            || self.mashup.is_some()
            || self.concierto.is_some()
    }

    /// Lleva al motor el estado del filtro.
    pub(super) fn aplicar_seguro(&mut self) {
        let a = &self.modos.ajustes_seguro;
        let activo = self.modos.seguro.activo() && !self.otro_contexto();
        self.motor.modo_seguro(
            activo,
            efecto(a.efecto),
            a.atenuacion_db,
            a.estricto_sobre_instrumental,
            a.usar_instrumental,
        );
    }

    /// Lleva al motor el estado del karaoke para lo que suena.
    pub(super) fn aplicar_karaoke(&mut self) {
        self.karaoke = self.modos.karaoke.activo()
            && !self.otro_contexto()
            && self.actual.as_ref().is_some_and(|s| s.karaoke);
        self.motor.karaoke(self.karaoke);
    }

    /// Los intervalos y la cobertura de una pista con los ajustes vigentes.
    pub(super) fn filtro_de(&self, pista: i64) -> (Option<Intervalos>, Cobertura) {
        let Ok(conn) = self.db.conexion() else {
            return (None, Cobertura::SinPreparar);
        };
        if almacen::instrumental(&conn, pista).unwrap_or(false) {
            return (None, Cobertura::Instrumental);
        }
        match almacen::leer(&conn, pista).ok().flatten() {
            Some(l) => {
                let f = intervalos::calcular(
                    &l.lineas,
                    &self.modos.reglas,
                    self.modos.ajustes_seguro.linea_completa,
                );
                let iv = (!f.intervalos.is_empty()).then(|| Arc::from(f.intervalos));
                (iv, f.cobertura)
            }
            None => (None, Cobertura::SinPreparar),
        }
    }

    /// Qué hacer con una canción que va a empezar.
    pub(super) fn decidir(&self, s: &Sonando) -> Decision {
        let mut espera = Espera {
            pista: s.fila.pista_id,
            letra: false,
            instrumental: false,
        };
        let mut omitir = false;
        if self.modos.seguro.activo() && !s.cobertura.apta() {
            match self.modos.ajustes_seguro.sin_preparar {
                SinPreparar::Omitir => omitir = true,
                SinPreparar::OriginalConAviso => {}
                SinPreparar::PausarYPreparar => espera.letra = true,
            }
        }
        if self.modos.karaoke.activo() && !s.karaoke {
            match self.modos.ajustes_karaoke.sin_instrumental {
                SinInstrumental::Omitir => omitir = true,
                SinInstrumental::Original => {}
                SinInstrumental::PausarYPreparar => espera.instrumental = true,
            }
        }
        if omitir {
            Decision::Omitir
        } else if espera.letra || espera.instrumental {
            Decision::Esperar(espera)
        } else {
            Decision::Sonar
        }
    }

    /// Tras decidir que una canción no suena: la siguiente, sin bucles.
    pub(super) fn omitir(&mut self, fila: Fila) -> Accion {
        self.modos.omitidas += 1;
        if self.modos.omitidas > self.cola.filas().len().max(1) {
            // Ninguna es apta: se detiene en lugar de girar.
            self.modos.sin_aptas = true;
            self.modos.omitidas = 0;
            tracing::info!("ninguna canción de la cola es apta con los ajustes actuales");
            return Accion::Detener;
        }
        let siguiente = self.cola.siguiente();
        match siguiente {
            Accion::Reproducir { fila: f, .. } if f == fila && self.cola.filas().len() <= 1 => {
                self.modos.sin_aptas = true;
                self.modos.omitidas = 0;
                Accion::Detener
            }
            Accion::Reproducir { .. } => siguiente,
            // La cola se acabó omitiendo: no queda nada apto que tocar, y la
            // interfaz lo dice en lugar de quedarse callada.
            otra => {
                self.modos.sin_aptas = true;
                self.modos.omitidas = 0;
                otra
            }
        }
    }

    /// Pide lo que falta y deja la canción cargada y en pausa.
    pub(super) fn esperar(&mut self, e: Espera) {
        if e.letra {
            self.modos.preparador.pedir(Peticion::Letra(e.pista));
        }
        if e.instrumental {
            self.modos.preparador.pedir(Peticion::Instrumental(e.pista));
        }
        self.modos.espera = Some(e);
    }

    /// Una canción empezó a sonar: se apaga lo que era "solo esta canción" si es
    /// otra canción, y se aplica lo demás.
    pub(super) fn al_empezar(&mut self, anterior: Option<i64>) {
        let nueva = self.actual.as_ref().map(|s| s.fila.pista_id);
        if anterior.is_some() && anterior != nueva {
            let (s, k) = (self.modos.seguro, self.modos.karaoke);
            self.modos.seguro = s.al_cambiar_de_cancion();
            self.modos.karaoke = k.al_cambiar_de_cancion();
            if (s, k) != (self.modos.seguro, self.modos.karaoke) {
                self.guardar_modos();
            }
        }
        if self.modos.espera.is_some_and(|e| Some(e.pista) != nueva) {
            self.modos.espera = None;
        }
        self.modos.sin_aptas = false;
        self.aplicar_seguro();
        self.aplicar_karaoke();
    }

    pub(super) fn fijar_seguro(&mut self, e: EstadoModo) {
        self.modos.seguro = e;
        self.modos.sin_aptas = false;
        self.guardar_modos();
        self.aplicar_seguro();
        // Con el filtro recién encendido, la siguiente se vuelve a comprobar.
        self.prevista = None;
    }

    pub(super) fn fijar_karaoke(&mut self, e: EstadoModo) {
        self.modos.karaoke = e;
        self.modos.sin_aptas = false;
        self.guardar_modos();
        self.aplicar_karaoke();
        self.prevista = None;
    }

    pub(super) fn cambiar_ajustes_seguro(&mut self, a: AjustesModoSeguro) {
        let a = a.validado();
        self.modos.reglas = Arc::new(reglas_de(&a));
        self.modos.ajustes_seguro = a;
        self.guardar_modos();
        self.aplicar_seguro();
        self.refiltrar_actual();
        self.prevista = None;
    }

    pub(super) fn cambiar_ajustes_karaoke(&mut self, a: AjustesKaraoke) {
        let a = a.validado();
        self.motor
            .rampa_karaoke(f64::from(a.transicion_ms) / 1000.0);
        self.modos.ajustes_karaoke = a;
        self.guardar_modos();
        self.prevista = None;
    }

    /// Recalcula el filtro de lo que suena (cambiaron los ajustes o se acaba de
    /// preparar su letra) y se lo da al motor.
    pub(super) fn refiltrar_actual(&mut self) {
        let Some(pista) = self.actual.as_ref().map(|s| s.fila.pista_id) else {
            return;
        };
        let (filtro, cobertura) = self.filtro_de(pista);
        if let Some(s) = self.actual.as_mut() {
            s.cobertura = cobertura;
            s.filtro = filtro.clone();
            if let Some(f) = self.fichas.get_mut(&s.ficha) {
                f.cobertura = cobertura;
                f.filtro = filtro.clone();
            }
            self.motor.filtro(s.ficha, filtro);
        }
    }

    /// La letra de una pista quedó lista.
    pub(super) fn letra_lista(&mut self, pista: i64) {
        if self
            .actual
            .as_ref()
            .is_some_and(|s| s.fila.pista_id == pista)
        {
            self.refiltrar_actual();
        }
        if self
            .prevista
            .as_ref()
            .is_some_and(|s| s.fila.pista_id == pista)
        {
            self.prevista = None;
        }
        if let Some(e) = self.modos.espera.as_mut().filter(|e| e.pista == pista) {
            e.letra = false;
        }
        self.reanudar_si_listo();
    }

    /// El instrumental de una pista quedó listo (después de engancharlo).
    pub(super) fn instrumental_listo_para_espera(&mut self, pista: i64) {
        if let Some(e) = self.modos.espera.as_mut().filter(|e| e.pista == pista) {
            e.instrumental = false;
        }
        self.aplicar_karaoke();
        self.reanudar_si_listo();
    }

    fn reanudar_si_listo(&mut self) {
        let Some(e) = self.modos.espera else {
            return;
        };
        if e.letra || e.instrumental {
            return;
        }
        self.modos.espera = None;
        // Si lo que hay sigue sin servir (la letra salió instrumental, por
        // ejemplo), se vuelve a decidir al reanudar.
        let accion = self.cola.pausar_reanudar();
        self.ejecutar(accion);
    }

    /// Si la prevista se puede encadenar sin hueco. Si no, el motor no la
    /// precarga: al acabar la actual se decide con calma. Con "pausar y
    /// preparar", se pide ya lo que le falta para que esté a tiempo.
    pub(super) fn prevista_apta(&mut self, s: &Sonando) -> bool {
        match self.decidir(s) {
            Decision::Sonar => true,
            Decision::Omitir => false,
            Decision::Esperar(e) => {
                if e.letra {
                    self.modos.preparador.pedir(Peticion::Letra(e.pista));
                }
                if e.instrumental {
                    self.modos.preparador.pedir(Peticion::Instrumental(e.pista));
                }
                false
            }
        }
    }
}
