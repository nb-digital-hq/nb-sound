//! La traducción de letras en segundo plano: un hilo de prioridad baja, una cola que
//! sobrevive al cierre (`cola_de_letra`) y una traducción guardada por idioma
//! ([`almacen`]).
//!
//! * **Qué se traduce:** las mismas líneas que ve la vista de Letras (las
//!   preparadas con tiempo; si no hay, las de la LRC). Cada línea se traduce desde
//!   **su** idioma, detectado por verso.
//! * **A qué idioma:** al que se pide o, si no se dice, al elegido en Ajustes (de
//!   fábrica, el de la interfaz).
//! * **Sin letra:** si es la canción que se mira y hay un modelo de Whisper activo, se
//!   pide a la cola de Letras y la traducción sigue sola cuando la letra queda lista.
//!   Un lote no transcribe nada: dice cuántas canciones se quedaron sin letra.
//! * **Cuánto vale:** mientras no cambien las líneas. Con un traductor mejor instalado,
//!   lo que se mira se enseña ya y se rehace por detrás.
//! * **Cancelable:** cancelar quita la canción de la cola y corta la que está en
//!   curso entre una línea y la siguiente.
//! * Los modelos se cargan al empezar y se liberan tras un minuto sin trabajo.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use serde::Serialize;
use ts_rs::TS;

use super::almacen::{self, Guardada, TraduccionHecha};
use super::deteccion;
use super::modelos::{self, MotorTraduccion};
use super::motor::{Archivos, Motor};
use crate::agregados::{self, IdAgregado};
use crate::cola_de_letra::{self as cola, GrupoPistas, Paso, ResumenCola, Tarea, Turno};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::inteligencia_lirica::servicio::{self as letras, Letras};
use crate::paths::Rutas;

/// Tope de líneas que se traducen de una canción (el mismo que admite una letra).
pub const MAX_LINEAS: usize = 2000;

/// Lo que la vista de Letras sabe de la traducción de una canción.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", tag = "estado")]
pub enum EstadoTraduccion {
    /// Lista: una traducción por línea, vacía donde el verso ya está en el idioma
    /// de destino o no se pudo traducir.
    Lista {
        /// Cota: [`MAX_LINEAS`].
        lineas: Vec<String>,
        /// El idioma detectado de cada línea (`es`, `en`…), si lo tiene.
        /// Cota: [`MAX_LINEAS`].
        idiomas: Vec<Option<String>>,
        motor: MotorTraduccion,
        destino: String,
    },
    /// Traduciéndose ahora.
    Traduciendo { fraccion: f64 },
    /// Esperando turno.
    EnCola,
    /// Esperando a que Letras la transcriba o la sincronice.
    Transcribiendo,
    /// No hay ningún motor instalado; `descargando` si el básico está bajando.
    SinMotor { descargando: bool },
    /// No hay letra con tiempos ni modelo de Whisper con que sacarla.
    SinLetra,
    /// Toda la letra está ya en el idioma de destino.
    MismoIdioma,
    /// No se pudo: se vuelve a intentar al pedirla.
    Fallida,
}

/// La que se traduce ahora.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TraduciendoAhora {
    #[ts(type = "number")]
    pub pista: i64,
    pub destino: String,
    pub fraccion: f64,
}

/// La cola de traducción, para la consola de Letras.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ColaTraduccion {
    pub ahora: Option<TraduciendoAhora>,
    pub cola: ResumenCola,
}

/// De qué idioma viene la letra de una canción y a cuáles está traducida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct IdiomasDeLetra {
    pub con_tiempos: bool,
    /// El principal primero. Cota: los que se reconocen.
    pub origen: Vec<String>,
    /// Cota: los idiomas a los que se traduce.
    pub hechas: Vec<TraduccionHecha>,
}

/// Lo que pasó al pedir un grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PedidoTraduccion {
    pub entraron: u32,
    pub ya_estaban: u32,
    pub sin_letra: u32,
}

/// Las líneas que muestra la vista de Letras para una pista: las preparadas con
/// tiempo o, sin ellas, las de la LRC.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn lineas_de(db: &BaseDeDatos, pista: i64) -> NsResult<Vec<String>> {
    if let Some(p) = crate::inteligencia_lirica::almacen::de_pista(db, pista)? {
        let l: Vec<String> = p
            .lineas
            .iter()
            .filter(|l| l.inicio_ms.is_some())
            .map(|l| {
                l.palabras
                    .iter()
                    .map(|p| p.texto.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        if !l.is_empty() {
            return Ok(l);
        }
    }
    Ok(crate::letras::de_pista(db, pista)?
        .sincronizada
        .into_iter()
        .map(|l| l.texto)
        .collect())
}

/// Si la cola de Letras tiene la pista pendiente o preparándose.
fn letras_en_marcha(db: &BaseDeDatos, pista: i64) -> NsResult<bool> {
    use rusqlite::OptionalExtension;
    let estado: Option<String> = db
        .conexion()?
        .query_row(
            "SELECT estado FROM letras_preparacion WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(matches!(
        estado.as_deref(),
        Some("pendiente" | "preparando")
    ))
}

fn lineas_acotadas(db: &BaseDeDatos, pista: i64) -> NsResult<Vec<String>> {
    let mut l = lineas_de(db, pista)?;
    l.truncate(MAX_LINEAS);
    Ok(l)
}

/// La traducción ya hecha de unas líneas al idioma elegido, si sigue valiendo. Para
/// el teléfono y para buscar por lo que dicen las letras.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn ya_traducida(
    db: &BaseDeDatos,
    rutas: &Rutas,
    pista: i64,
    lineas: &[String],
) -> NsResult<Option<Vec<String>>> {
    let destino = modelos::destino(db, rutas)?;
    Ok(almacen::leer(db, pista, &destino)?
        .filter(|g| g.huella == almacen::huella(lineas))
        .filter(|g| g.lineas.iter().any(|l| !l.is_empty()))
        .map(|g| g.lineas))
}

/// De qué idioma viene una letra y a cuáles está traducida.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn idiomas_de(db: &BaseDeDatos, pista: i64) -> NsResult<IdiomasDeLetra> {
    let lineas = lineas_acotadas(db, pista)?;
    Ok(IdiomasDeLetra {
        con_tiempos: !lineas.is_empty(),
        origen: almacen::origen(&deteccion::por_linea(&lineas)),
        hechas: almacen::de_pista(db, pista, &almacen::huella(&lineas))?,
    })
}

#[derive(Clone)]
pub struct Traductor {
    tx: Sender<()>,
    ahora: Arc<Mutex<Option<TraduciendoAhora>>>,
    /// La que está en curso tiene que cortarse.
    cortar: Arc<AtomicBool>,
    letras: Arc<OnceLock<Letras>>,
    db: BaseDeDatos,
    rutas: Rutas,
}

/// Los modelos cargados en el hilo.
#[derive(Default)]
struct Cargados {
    motor: Option<MotorTraduccion>,
    romance_en: Option<Motor>,
    en_romance: Option<Motor>,
    mul_en: Option<Motor>,
    madlad: Option<Motor>,
}

const ROMANCES: [&str; 5] = ["es", "pt", "fr", "it", "ca"];

impl Cargados {
    fn cargar(rutas: &Rutas, id: IdAgregado, prefijo: &str, hilos: usize) -> NsResult<Motor> {
        let c = agregados::carpeta(rutas, id);
        Motor::cargar(
            &Archivos {
                carpeta: &c,
                prefijo,
            },
            hilos,
        )
    }

    /// Carga lo que hace falta para ir de esos idiomas a `destino`, y nada más.
    fn preparar(
        &mut self,
        rutas: &Rutas,
        motor: MotorTraduccion,
        origenes: &[&str],
        destino: &str,
    ) -> NsResult<()> {
        if self.motor != Some(motor) {
            *self = Self::default();
            self.motor = Some(motor);
        }
        let h = motor.hilos();
        match motor {
            MotorTraduccion::Madlad => {
                if self.madlad.is_none() {
                    self.madlad = Some(Self::cargar(rutas, IdAgregado::TraduccionMadlad, "", h)?);
                }
            }
            MotorTraduccion::Basico | MotorTraduccion::Amplio => {
                let de = |o: &&str| ROMANCES.contains(o);
                if self.romance_en.is_none() && origenes.iter().any(de) {
                    self.romance_en = Some(Self::cargar(
                        rutas,
                        IdAgregado::TraduccionBasica,
                        "romance-en.",
                        h,
                    )?);
                }
                if self.en_romance.is_none() && destino != "en" {
                    self.en_romance = Some(Self::cargar(
                        rutas,
                        IdAgregado::TraduccionBasica,
                        "en-romance.",
                        h,
                    )?);
                }
                let otros = origenes.iter().any(|o| *o != "en" && !de(o));
                if motor == MotorTraduccion::Amplio && self.mul_en.is_none() && otros {
                    self.mul_en = Some(Self::cargar(rutas, IdAgregado::TraduccionAmplia, "", h)?);
                }
            }
        }
        Ok(())
    }

    fn con(m: &mut Option<Motor>, prefijo: Option<&str>, texto: &str) -> NsResult<String> {
        let m = m.as_mut().ok_or(NsError::ComponentUnavailable)?;
        let pre: Vec<u32> = prefijo.and_then(|p| m.tok.id(p)).into_iter().collect();
        let ids = m.tok.codificar(texto);
        if ids.is_empty() {
            return Ok(String::new());
        }
        let salida = m.traducir_ids(&pre, &ids)?;
        Ok(m.tok.decodificar(&salida, &m.especiales()))
    }

    /// Traduce una línea de `origen` a `destino`; `None` si este motor no sabe.
    fn traducir(&mut self, texto: &str, origen: &str, destino: &str) -> NsResult<Option<String>> {
        let Some(motor) = self.motor else {
            return Ok(None);
        };
        if motor == MotorTraduccion::Madlad {
            let etiqueta = format!("<2{destino}>");
            return Self::con(&mut self.madlad, Some(&etiqueta), texto).map(Some);
        }
        // Primero al inglés, si no lo es ya.
        let ingles = if origen == "en" {
            texto.to_owned()
        } else if ROMANCES.contains(&origen) {
            Self::con(&mut self.romance_en, None, texto)?
        } else if motor == MotorTraduccion::Amplio {
            Self::con(&mut self.mul_en, None, texto)?
        } else {
            return Ok(None);
        };
        if destino == "en" {
            return Ok(Some(ingles));
        }
        let etiqueta = format!(">>{destino}<<");
        Self::con(&mut self.en_romance, Some(&etiqueta), &ingles).map(Some)
    }
}

impl Traductor {
    pub fn arrancar(db: BaseDeDatos, rutas: Rutas, avisar: impl Fn(i64) + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let s = Self {
            tx,
            ahora: Arc::default(),
            cortar: Arc::default(),
            letras: Arc::default(),
            db,
            rutas,
        };
        let hilo = s.clone();
        let lanzado = std::thread::Builder::new()
            .name("traduccion".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                almacen::adoptar_cache(&hilo.db, &hilo.rutas.cache.join("traducciones"));
                let _ = cola::retomar(&hilo.db, Tarea::Traduccion);
                let mut cargados = Cargados::default();
                loop {
                    // Hasta que ONNX Runtime está localizado no se puede cargar nada:
                    // se vuelve a mirar en un momento.
                    let listo = crate::onnx::ruta_fijada();
                    if listo {
                        loop {
                            let turno = crate::karaoke::turno_si_falta_memoria();
                            let hubo = hilo.una(&mut cargados, &avisar);
                            // Quien espera el turno necesita la memoria de este modelo.
                            if turno.as_ref().is_some_and(crate::karaoke::Turno::esperan) {
                                cargados = Cargados::default();
                            }
                            if !hubo {
                                break;
                            }
                        }
                    }
                    let espera = if listo { 60_000 } else { 250 };
                    match rx.recv_timeout(Duration::from_millis(espera)) {
                        Ok(()) => {}
                        Err(RecvTimeoutError::Timeout) if listo => cargados = Cargados::default(),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar la cola de traducción");
        }
        s
    }

    /// La cola de Letras, para pedirle una letra que falta.
    pub fn conectar_letras(&self, l: Letras) {
        let _ = self.letras.set(l);
    }

    #[must_use]
    pub fn ahora(&self) -> Option<TraduciendoAhora> {
        self.ahora
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn fijar(&self, a: Option<TraduciendoAhora>) {
        *self.ahora.lock().unwrap_or_else(PoisonError::into_inner) = a;
    }

    /// Hace la siguiente; `false` si no hay nada que hacer ahora.
    fn una(&self, cargados: &mut Cargados, avisar: &dyn Fn(i64)) -> bool {
        let Ok(Some(motor)) = modelos::activo(&self.db, &self.rutas) else {
            return false;
        };
        let Ok(Some(t)) = cola::siguiente(&self.db, Tarea::Traduccion) else {
            return false;
        };
        self.cortar.store(false, Ordering::Relaxed);
        if cola::marcar(&self.db, Tarea::Traduccion, &t, Paso::EnCurso, None).is_err() {
            return false;
        }
        let poner = |fraccion| {
            self.fijar(Some(TraduciendoAhora {
                pista: t.pista,
                destino: t.destino.clone(),
                fraccion,
            }));
            avisar(t.pista);
        };
        poner(0.0);
        let r = self.traducir_pista(&t, motor, cargados, &mut |f| {
            poner(f);
            !self.cortar.load(Ordering::Relaxed)
        });
        self.fijar(None);
        let fin = match r {
            Ok(()) => cola::quitar(&self.db, Tarea::Traduccion, t.pista, Some(&t.destino)),
            // Pausar la devuelve a la cola; si se canceló, su fila ya no está.
            Err(NsError::Cancelled) => {
                cola::marcar(&self.db, Tarea::Traduccion, &t, Paso::Pendiente, None)
            }
            Err(e) => {
                tracing::warn!(codigo = e.code(), "no se pudo traducir una letra");
                let codigo = Some(e.code());
                cola::marcar(&self.db, Tarea::Traduccion, &t, Paso::Fallida, codigo)
            }
        };
        avisar(t.pista);
        fin.is_ok()
    }

    fn traducir_pista(
        &self,
        t: &Turno,
        motor: MotorTraduccion,
        cargados: &mut Cargados,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<()> {
        let destino = t.destino.as_str();
        let lineas = lineas_acotadas(&self.db, t.pista)?;
        // Un idioma pedido con otro traductor, que este no sabe, no se inventa.
        if lineas.is_empty() || !motor.destinos().contains(&destino) {
            return Ok(());
        }
        let huella = almacen::huella(&lineas);
        if almacen::leer(&self.db, t.pista, destino)?
            .is_some_and(|g| g.huella == huella && g.motor == motor)
        {
            return Ok(());
        }
        let idiomas = deteccion::por_linea(&lineas);
        // Los estribillos se repiten: cada texto distinto se traduce una vez.
        let mut hechas: HashMap<(&str, &str), String> = HashMap::new();
        let pendientes: Vec<usize> = (0..lineas.len())
            .filter(|i| idiomas[*i].is_some_and(|o| o != destino))
            .collect();
        if !pendientes.is_empty() {
            let origenes: Vec<&str> = pendientes.iter().filter_map(|i| idiomas[*i]).collect();
            cargados.preparar(&self.rutas, motor, &origenes, destino)?;
        }
        let total = pendientes.len().max(1);
        let mut salida = vec![String::new(); lineas.len()];
        for (k, i) in pendientes.iter().enumerate() {
            let (texto, origen) = (lineas[*i].as_str(), idiomas[*i].unwrap_or("und"));
            if let Some(t) = hechas.get(&(texto, origen)) {
                salida[*i].clone_from(t);
                continue;
            }
            if !seguir(k as f64 / total as f64) {
                return Err(NsError::Cancelled);
            }
            let t = cargados
                .traducir(texto, origen, destino)?
                .unwrap_or_default();
            // Una "traducción" idéntica al original no aporta una segunda línea.
            let t = if t.trim().eq_ignore_ascii_case(texto.trim()) {
                String::new()
            } else {
                t
            };
            hechas.insert((texto, origen), t.clone());
            salida[*i] = t;
        }
        almacen::guardar(
            &self.db,
            t.pista,
            destino,
            &Guardada {
                huella,
                motor,
                lineas: salida,
                idiomas: idiomas.iter().map(|x| x.map(str::to_owned)).collect(),
            },
        )
    }

    /// El estado de una canción en un idioma (sin él, el elegido) y, con `pedir`, lo
    /// necesario para que acabe traducida: entrar en la cola o, sin letra, pedírsela
    /// a Letras.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si nadie sabe ese idioma; [`NsError::StorageFailure`]
    /// si la consulta falla.
    pub fn estado(
        &self,
        pista: i64,
        destino: Option<&str>,
        pedir: bool,
        descargando_basico: bool,
    ) -> NsResult<EstadoTraduccion> {
        let destino = self.destino(destino)?;
        let motor = modelos::activo(&self.db, &self.rutas)?;
        let lineas = lineas_acotadas(&self.db, pista)?;
        // Lo ya hecho se enseña aunque el traductor ya no esté.
        if let Some(e) = self.hecha(pista, &destino, &lineas, motor, pedir)? {
            return Ok(e);
        }
        if motor.is_none() {
            return Ok(EstadoTraduccion::SinMotor {
                descargando: descargando_basico,
            });
        }
        if lineas.is_empty() {
            return self.sin_letra(pista, &destino, pedir);
        }
        if let Some(a) = self.ahora().filter(|a| es(a, pista, &destino)) {
            return Ok(EstadoTraduccion::Traduciendo {
                fraccion: a.fraccion,
            });
        }
        match cola::paso(&self.db, Tarea::Traduccion, pista, &destino)? {
            Some(Paso::Fallida) => Ok(EstadoTraduccion::Fallida),
            Some(_) => Ok(EstadoTraduccion::EnCola),
            None => {
                if pedir {
                    self.encolar(pista, &destino)?;
                }
                Ok(EstadoTraduccion::EnCola)
            }
        }
    }

    fn destino(&self, pedido: Option<&str>) -> NsResult<String> {
        match pedido {
            Some(d) if modelos::es_destino(d) => Ok(d.to_owned()),
            Some(_) => Err(NsError::InvalidInput),
            None => modelos::destino(&self.db, &self.rutas),
        }
    }

    fn hecha(
        &self,
        pista: i64,
        destino: &str,
        lineas: &[String],
        motor: Option<MotorTraduccion>,
        pedir: bool,
    ) -> NsResult<Option<EstadoTraduccion>> {
        let Some(g) = almacen::leer(&self.db, pista, destino)?
            .filter(|g| g.huella == almacen::huella(lineas))
        else {
            return Ok(None);
        };
        if g.lineas.iter().all(String::is_empty) && g.idiomas.iter().flatten().all(|i| i == destino)
        {
            return Ok(Some(EstadoTraduccion::MismoIdioma));
        }
        let mejor = motor.is_some_and(|m| m.mejora(g.motor) && m.destinos().contains(&destino));
        if pedir && mejor && cola::paso(&self.db, Tarea::Traduccion, pista, destino)?.is_none() {
            self.encolar(pista, destino)?;
        }
        Ok(Some(EstadoTraduccion::Lista {
            lineas: g.lineas,
            idiomas: g.idiomas,
            motor: g.motor,
            destino: destino.to_owned(),
        }))
    }

    /// Sin letra con tiempos: con `pedir`, se la pide a Letras y se queda esperando.
    fn sin_letra(&self, pista: i64, destino: &str, pedir: bool) -> NsResult<EstadoTraduccion> {
        if cola::paso(&self.db, Tarea::Traduccion, pista, destino)? == Some(Paso::Espera) {
            if letras_en_marcha(&self.db, pista)? {
                return Ok(EstadoTraduccion::Transcribiendo);
            }
            // Letras ya no la tiene en marcha (instrumental, fallida o cancelada desde
            // su consola): no hay nada que esperar.
            cola::quitar(&self.db, Tarea::Traduccion, pista, Some(destino))?;
            return Ok(EstadoTraduccion::SinLetra);
        }
        if !pedir || !letras::hay_modelo(&self.db, &self.rutas) {
            return Ok(EstadoTraduccion::SinLetra);
        }
        letras::pedir(&self.db, &[pista], letras::Operacion::Auto)?;
        cola::pedir(&self.db, Tarea::Traduccion, &[pista], destino, true)?;
        let t = Turno {
            pista,
            destino: destino.to_owned(),
        };
        cola::marcar(&self.db, Tarea::Traduccion, &t, Paso::Espera, None)?;
        if let Some(l) = self.letras.get() {
            l.despertar();
        }
        Ok(EstadoTraduccion::Transcribiendo)
    }

    fn encolar(&self, pista: i64, destino: &str) -> NsResult<()> {
        cola::pedir(&self.db, Tarea::Traduccion, &[pista], destino, true)?;
        self.despertar();
        Ok(())
    }

    /// Pide un grupo en un idioma. Una canción suelta va antes que todo, se vuelve a
    /// intentar si falló y se rehace si la hizo otro traductor.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si el traductor en uso no sabe ese idioma;
    /// [`NsError::ComponentUnavailable`] sin ninguno; [`NsError::StorageFailure`].
    pub fn pedir(&self, grupo: GrupoPistas, destino: Option<&str>) -> NsResult<PedidoTraduccion> {
        let destino = self.destino(destino)?;
        let motor = modelos::activo(&self.db, &self.rutas)?.ok_or(NsError::ComponentUnavailable)?;
        if !motor.destinos().contains(&destino.as_str()) {
            return Err(NsError::InvalidInput);
        }
        let suelta = matches!(grupo, GrupoPistas::Pista { .. });
        let mut p = PedidoTraduccion::default();
        let mut ids = Vec::new();
        for id in cola::pistas_de(&self.db, grupo)? {
            let lineas = lineas_acotadas(&self.db, id)?;
            if lineas.is_empty() {
                p.sin_letra += 1;
                continue;
            }
            let hecha = almacen::leer(&self.db, id, &destino)?
                .filter(|g| g.huella == almacen::huella(&lineas));
            let rehacer = |g: &Guardada| motor.mejora(g.motor) || (suelta && motor != g.motor);
            if hecha.as_ref().is_some_and(|g| !rehacer(g)) {
                p.ya_estaban += 1;
            } else {
                ids.push(id);
            }
        }
        if suelta && p.sin_letra == 1 {
            let GrupoPistas::Pista { id } = grupo else {
                return Ok(p);
            };
            let e = self.sin_letra(id, &destino, true)?;
            if e == EstadoTraduccion::Transcribiendo {
                return Ok(PedidoTraduccion {
                    entraron: 1,
                    ..PedidoTraduccion::default()
                });
            }
        }
        p.entraron = cola::pedir(&self.db, Tarea::Traduccion, &ids, &destino, suelta)?;
        self.despertar();
        Ok(p)
    }

    /// Letras terminó una pista: si esperaba su letra, ahora se traduce.
    pub fn letra_lista(&self, pista: i64) {
        if matches!(cola::letra_lista(&self.db, pista), Ok(true)) {
            self.despertar();
        }
    }

    /// Quita una canción de la cola (en un idioma, o en todos) y corta su traducción
    /// si está en curso.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn cancelar(&self, pista: i64, destino: Option<&str>) -> NsResult<()> {
        cola::quitar(&self.db, Tarea::Traduccion, pista, destino)?;
        if self
            .ahora()
            .is_some_and(|a| a.pista == pista && destino.is_none_or(|d| a.destino == d))
        {
            self.cortar.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn vaciar(&self) -> NsResult<()> {
        cola::vaciar(&self.db, Tarea::Traduccion)?;
        self.cortar.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn pausar(&self, si: bool) -> NsResult<()> {
        cola::pausar(&self.db, Tarea::Traduccion, si)?;
        if si {
            self.cortar.store(true, Ordering::Relaxed);
        }
        self.despertar();
        Ok(())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn resumen(&self) -> NsResult<ColaTraduccion> {
        Ok(ColaTraduccion {
            ahora: self.ahora(),
            cola: cola::resumen(&self.db, Tarea::Traduccion)?,
        })
    }

    /// Hay algo nuevo que mirar: un traductor, un pedido, una letra.
    pub fn despertar(&self) {
        let _ = self.tx.send(());
    }
}

fn es(a: &TraduciendoAhora, pista: i64, destino: &str) -> bool {
    a.pista == pista && a.destino == destino
}

/// Descarga el motor básico en segundo plano si falta y ya hay permiso para
/// descargar agregados. Sin permiso no se pide nada: la vista de Letras ofrece
/// descargarlo, y ese gesto es el consentimiento.
pub fn predescargar(app: &tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    let estado = app.state::<crate::Estado>();
    if agregados::instalado(&estado.rutas, IdAgregado::TraduccionBasica).is_some()
        || estado
            .red
            .politica()
            .comprobar(crate::net::Servicio::Agregados)
            .is_err()
    {
        return;
    }
    let (traductor, app) = (estado.traduccion.clone(), app.clone());
    let r = estado.agregados.instalar(
        estado.rutas.clone(),
        Arc::clone(&estado.red),
        IdAgregado::TraduccionBasica,
        move || {
            let _ = app.emit("agregados:cambio", ());
            let _ = app.emit("traduccion:cambio", 0i64);
            traductor.despertar();
        },
    );
    if let Err(e) = r {
        tracing::warn!(codigo = e.code(), "no se pudo pedir la traducción básica");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Con los modelos de verdad: `NB_ORT` (ONNX Runtime) y `NB_TRAD_BASICA` (la
    /// carpeta del agregado «traducción básica»). Recorre el camino del servicio:
    /// al inglés y del inglés al portugués (pivote).
    /// `cargo test --lib traduce_al_portugues_con_los_modelos_reales -- --ignored --nocapture`.
    #[test]
    #[ignore = "necesita ONNX Runtime y el traductor básico descargado"]
    fn traduce_al_portugues_con_los_modelos_reales() {
        let ort = std::env::var("NB_ORT").expect("NB_ORT");
        let carpeta = PathBuf::from(std::env::var("NB_TRAD_BASICA").expect("NB_TRAD_BASICA"));
        crate::onnx::fijar_ruta(std::path::Path::new(&ort));
        let cargar = |prefijo| {
            Motor::cargar(
                &Archivos {
                    carpeta: &carpeta,
                    prefijo,
                },
                2,
            )
            .expect("carga")
        };
        let mut c = Cargados {
            motor: Some(MotorTraduccion::Basico),
            romance_en: Some(cargar("romance-en.")),
            en_romance: Some(cargar("en-romance.")),
            ..Cargados::default()
        };
        let casos = [
            ("I want to dance with you tonight", "en"),
            ("Quiero bailar contigo esta noche", "es"),
            ("Je veux danser avec toi ce soir", "fr"),
        ];
        for (texto, origen) in casos {
            let pt = c
                .traducir(texto, origen, "pt")
                .expect("traduce")
                .expect("sabe");
            eprintln!("{origen}→pt: {texto} ⇒ {pt}");
            let min = pt.to_lowercase();
            assert!(
                min.contains("dançar") || min.contains("dancar"),
                "{origen}: {pt}"
            );
            assert!(!min.contains(">>"), "la etiqueta de idioma se coló: {pt}");
        }
        // Los demás destinos del básico: cada uno sale en su idioma y sin etiqueta.
        for (d, voces) in [
            ("fr", ["danser", "danse"]),
            ("it", ["ballare", "danzare"]),
            ("ca", ["ballar", "dansar"]),
        ] {
            let x = c
                .traducir("I want to dance with you tonight", "en", d)
                .unwrap()
                .unwrap();
            eprintln!("en→{d}: {x}");
            let min = x.to_lowercase();
            assert!(voces.iter().any(|v| min.contains(v)), "{d}: {x}");
        }
        let es = c
            .traducir("I want to dance with you tonight", "en", "es")
            .unwrap()
            .unwrap();
        eprintln!("en→es: {es}");
        assert!(es.to_lowercase().contains("bailar"), "{es}");
    }

    fn con_basico(nombre: &str) -> (Traductor, BaseDeDatos, PathBuf) {
        let d = std::env::temp_dir().join(format!("ns-trad-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let rutas = Rutas::bajo(&d).unwrap();
        let db = BaseDeDatos::en_memoria().unwrap();
        let c = agregados::carpeta(&rutas, IdAgregado::TraduccionBasica);
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(c.join("agregado.json"), r#"{"version":"1"}"#).unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, titulo, ruta, duracion_seg, favorita) VALUES
                   (1, 'a', 'a.flac', 60.0, 1), (2, 'b', 'b.flac', 60.0, 1);",
            )
            .unwrap();
        crate::idioma::fijar(crate::idioma::Idioma::Es);
        // Sin el hilo: aquí se mira lo que se pide y lo que se enseña.
        let t = Traductor {
            tx: mpsc::channel().0,
            ahora: Arc::default(),
            cortar: Arc::default(),
            letras: Arc::default(),
            db: db.clone(),
            rutas,
        };
        (t, db, d)
    }

    fn con_letra(db: &BaseDeDatos) -> Vec<String> {
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO letras (pista_id, sincronizadas)
                 VALUES (1, '[00:01.00]Hello my love\n[00:03.00]Hola')",
                [],
            )
            .unwrap();
        lineas_de(db, 1).unwrap()
    }

    fn hecha(lineas: &[String], texto: &str) -> Guardada {
        Guardada {
            huella: almacen::huella(lineas),
            motor: MotorTraduccion::Basico,
            lineas: vec![texto.into(), String::new()],
            idiomas: vec![Some("en".into()), Some("es".into())],
        }
    }

    #[test]
    fn cada_idioma_tiene_su_traduccion_y_su_turno() {
        let (t, db, d) = con_basico("idiomas");
        // Sin letra y sin Whisper no hay de dónde sacarla.
        assert_eq!(
            t.estado(1, None, true, false),
            Ok(EstadoTraduccion::SinLetra)
        );
        let lineas = con_letra(&db);
        assert_eq!(lineas, ["Hello my love", "Hola"]);
        almacen::guardar(&db, 1, "es", &hecha(&lineas, "Hola mi amor")).unwrap();
        let primera = |destino| match t.estado(1, destino, true, false).unwrap() {
            EstadoTraduccion::Lista { lineas, .. } => Some(lineas[0].clone()),
            _ => None,
        };
        assert_eq!(primera(None).as_deref(), Some("Hola mi amor"));
        // Otro idioma se pide sin perder el primero.
        assert_eq!(primera(Some("pt")), None);
        let r = t.resumen().unwrap().cola;
        assert_eq!((r.pendientes, r.cola[0].destino.as_str()), (1, "pt"));
        almacen::guardar(&db, 1, "pt", &hecha(&lineas, "Olá meu amor")).unwrap();
        assert_eq!(primera(Some("pt")).as_deref(), Some("Olá meu amor"));
        assert_eq!(primera(Some("es")).as_deref(), Some("Hola mi amor"));
        assert_eq!(idiomas_de(&db, 1).unwrap().hechas.len(), 2);
        // El teléfono recibe la del idioma elegido.
        modelos::elegir_destino(&db, Some("pt")).unwrap();
        let movil = ya_traducida(&db, &t.rutas, 1, &lineas).unwrap().unwrap();
        assert_eq!(movil[0], "Olá meu amor");
        assert_eq!(
            t.estado(1, Some("xx"), true, false),
            Err(NsError::InvalidInput)
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_grupo_dice_lo_que_entra_y_lo_que_no() {
        let (t, db, d) = con_basico("grupo");
        let lineas = con_letra(&db);
        let pedir = |g, destino| t.pedir(g, destino).unwrap();
        assert_eq!(
            pedir(GrupoPistas::Favoritas, Some("fr")),
            PedidoTraduccion {
                entraron: 1,
                ya_estaban: 0,
                sin_letra: 1
            }
        );
        almacen::guardar(&db, 1, "es", &hecha(&lineas, "Hola")).unwrap();
        assert_eq!(pedir(GrupoPistas::Biblioteca, None).ya_estaban, 1);
        assert_eq!(
            t.pedir(GrupoPistas::Biblioteca, Some("ja")),
            Err(NsError::InvalidInput)
        );
        // Lo que falló se dice, y pedirlo otra vez lo reintenta.
        let turno = Turno {
            pista: 1,
            destino: "fr".into(),
        };
        cola::marcar(&db, Tarea::Traduccion, &turno, Paso::Fallida, Some("X")).unwrap();
        let estado = || t.estado(1, Some("fr"), true, false).unwrap();
        assert_eq!(estado(), EstadoTraduccion::Fallida);
        assert_eq!(pedir(GrupoPistas::Pista { id: 1 }, Some("fr")).entraron, 1);
        assert_eq!(estado(), EstadoTraduccion::EnCola);
        t.cancelar(1, Some("fr")).unwrap();
        assert_eq!(t.resumen().unwrap().cola.pendientes, 0);
        let _ = std::fs::remove_dir_all(&d);
    }
}
