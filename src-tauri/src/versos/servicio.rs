//! El hilo que mantiene al día el índice de versos y las búsquedas sobre él.
//!
//! * **Los versos** se indexan siempre: no necesitan ningún modelo. Un hilo de
//!   prioridad baja compara la versión de sincronización de la base (sube con
//!   cada letra que cambia) y solo entonces revisa qué canciones tocan.
//! * **El significado** necesita el agregado de búsqueda por significado. Sus
//!   vectores se calculan una vez, empezando por lo que más se escucha, y la
//!   búsqueda ya usa los que hay mientras se completan.
//! * Cero red: lo único que se descarga es el agregado, a petición.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::indice::{self, Hallado, Indice, Verso};
use super::modelo::{Modelo, DIMENSION};
use super::temas::{Tema, Temario};
use crate::agregados::{self, IdAgregado};
use crate::biblioteca::{self, PistaResumen};
use crate::db::BaseDeDatos;
use crate::descubrir::{Intencion, NivelEnergia};
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

/// La marca de los vectores guardados: otro modelo u otra forma de partir la
/// letra los rehace.
const MARCA: &str = "significado-1";
/// Canciones que devuelve una búsqueda como mucho.
pub const MAX_CANCIONES: usize = 60;
/// Versos que se enseñan de cada canción.
const VERSOS_POR_CANCION: usize = 3;
/// Canciones de un tema como mucho.
pub const MAX_TEMA: usize = 500;
/// Cada cuánto se mira si cambió alguna letra.
const REVISAR_CADA: Duration = Duration::from_secs(20);
/// Sin búsquedas durante este tiempo, el modelo deja la memoria.
const SOLTAR_TRAS: Duration = Duration::from_secs(120);

/// Canciones que se entienden de una vuelta antes de mirar si hay letras nuevas.
const POR_VUELTA: usize = 40;

/// Un trozo de verso y si es lo que se buscaba.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TrozoVerso {
    pub texto: String,
    pub coincide: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VersoHallado {
    /// Cota: los trozos de un verso.
    pub trozos: Vec<TrozoVerso>,
    /// Cota: los trozos de un verso. Vacío si lo que coincide es el original.
    pub traduccion: Vec<TrozoVerso>,
    /// Desde dónde suena; `None` si la letra no tiene tiempos.
    pub inicio_ms: Option<u32>,
}

/// Una canción encontrada por su letra.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CancionPorLetra {
    pub pista: PistaResumen,
    /// Cota: [`VERSOS_POR_CANCION`], o los versos de una estrofa.
    pub versos: Vec<VersoHallado>,
    /// Los temas que toca. Cota: tres.
    pub temas: Vec<Tema>,
}

/// Cómo está la búsqueda por significado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoVersos {
    /// El agregado está instalado.
    pub instalado: bool,
    /// Canciones con letra en el índice.
    pub con_letra: u32,
    /// De ellas, las que ya se pueden buscar por significado.
    pub entendidas: u32,
    /// Los idiomas de las letras, del más al menos usado. Cota: doce.
    pub idiomas: Vec<String>,
    /// Las décadas de la biblioteca, de la más reciente a la más antigua. Cota:
    /// veinte.
    pub decadas: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ResultadoVersos {
    /// Las que dicen lo escrito. Cota: [`MAX_CANCIONES`].
    pub exactas: Vec<CancionPorLetra>,
    /// Las que hablan de ello con otras palabras. Cota: [`MAX_CANCIONES`].
    pub por_significado: Vec<CancionPorLetra>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TemaResumen {
    pub tema: Tema,
    pub canciones: u32,
    /// Las canciones cuya portada lo ilustra, de álbumes distintos. Cota: cuatro.
    #[ts(type = "number[]")]
    pub mosaico: Vec<i64>,
}

/// Lo que acota una búsqueda por letra o un tema. Todo se combina.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct FiltrosVersos {
    pub tema: Option<Tema>,
    /// Código del idioma de la letra (`es`, `en`…).
    pub idioma: Option<String>,
    /// El primer año de una década (1990).
    pub decada: Option<u16>,
    /// Un ánimo de los que reconoce el análisis del sonido.
    pub animo: Option<Intencion>,
    /// Lo movida que es, frente al resto de la biblioteca.
    pub energia: Option<NivelEnergia>,
}

/// Lo que hay en memoria para buscar por significado.
struct Matriz {
    quien: Vec<(i64, u32)>,
    datos: Vec<i8>,
    temas: HashMap<i64, Vec<(Tema, f32)>>,
}

#[derive(Default)]
struct Memoria {
    modelo: Option<Modelo>,
    usado: Option<Instant>,
}

#[derive(Clone)]
pub struct Buscador {
    tx: Sender<()>,
    indice: Arc<OnceLock<Indice>>,
    memoria: Arc<Mutex<Memoria>>,
    matriz: Arc<Mutex<Option<Arc<Matriz>>>>,
    /// Búsquedas que esperan al modelo: el hilo de fondo les cede el turno.
    esperando: Arc<AtomicU32>,
    db: BaseDeDatos,
    rutas: Rutas,
}

/// Una línea que nombra la parte de la canción (`[Coro]`) no es un verso.
fn es_rotulo(l: &str) -> bool {
    let l = l.trim();
    (l.starts_with('[') && l.ends_with(']')) || !l.chars().any(char::is_alphabetic)
}

/// La letra de una canción como se busca: las mismas líneas que se ven, con su
/// tiempo si lo tienen y su traducción si ya está hecha.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
fn versos_de(db: &BaseDeDatos, rutas: &Rutas, pista: i64) -> NsResult<Vec<Verso>> {
    let mut lineas: Vec<(String, Option<u32>)> = Vec::new();
    if let Some(p) = crate::inteligencia_lirica::almacen::de_pista(db, pista)? {
        lineas = p
            .lineas
            .iter()
            .filter(|l| l.inicio_ms.is_some())
            .map(|l| {
                let t: Vec<&str> = l.palabras.iter().map(|p| p.texto.as_str()).collect();
                (t.join(" "), l.inicio_ms)
            })
            .collect();
    }
    if lineas.is_empty() {
        let l = crate::letras::de_pista(db, pista)?;
        lineas = if l.sincronizada.is_empty() {
            l.plana.into_iter().map(|t| (t, None)).collect()
        } else {
            l.sincronizada
                .into_iter()
                .map(|l| (l.texto, Some(l.ms)))
                .collect()
        };
    }
    let textos: Vec<String> = lineas.iter().map(|l| l.0.clone()).collect();
    let traducida = crate::traduccion::servicio::ya_traducida(db, rutas, pista, &textos)?
        .filter(|t| t.len() == lineas.len());
    Ok(lineas
        .into_iter()
        .enumerate()
        .filter(|(_, (t, _))| !es_rotulo(t))
        .map(|(i, (texto, inicio_ms))| Verso {
            texto,
            inicio_ms,
            traduccion: traducida
                .as_ref()
                .map(|t| t[i].clone())
                .filter(|t| !t.is_empty()),
        })
        .take(indice::MAX_VERSOS)
        .collect())
}

fn trozos(v: Vec<(String, bool)>) -> Vec<TrozoVerso> {
    v.into_iter()
        .map(|(texto, coincide)| TrozoVerso { texto, coincide })
        .collect()
}

impl Buscador {
    /// `avisar` corre en el hilo de fondo cada vez que avanza el índice.
    pub fn arrancar(db: BaseDeDatos, rutas: Rutas, avisar: impl Fn() + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let s = Self {
            tx,
            indice: Arc::default(),
            memoria: Arc::default(),
            matriz: Arc::default(),
            esperando: Arc::default(),
            db,
            rutas,
        };
        let hilo = s.clone();
        let lanzado = std::thread::Builder::new()
            .name("versos".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                let mut version = None;
                loop {
                    let quedan = hilo.ronda(&mut version, &avisar).unwrap_or_else(|e| {
                        tracing::warn!(codigo = e.code(), "el índice de versos no avanzó");
                        false
                    });
                    hilo.soltar_si_no_se_usa();
                    let espera = if quedan { Duration::ZERO } else { REVISAR_CADA };
                    match rx.recv_timeout(espera) {
                        Ok(()) => version = None,
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar el índice de versos");
        }
        s
    }

    /// Algo cambió fuera de la base (el agregado, una traducción): se revisa ya.
    pub fn despertar(&self) {
        let _ = self.tx.send(());
    }

    fn indice(&self) -> NsResult<&Indice> {
        if self.indice.get().is_none() {
            let i = Indice::abrir(&self.rutas.cache)?;
            let _ = self.indice.set(i);
        }
        self.indice.get().ok_or(NsError::StorageFailure)
    }

    fn instalado(&self) -> bool {
        agregados::instalado(&self.rutas, IdAgregado::Significado).is_some()
    }

    fn version(&self) -> NsResult<i64> {
        self.db
            .conexion()?
            .query_row("SELECT version FROM sincronizacion", [], |f| f.get(0))
            .map_err(|_| NsError::StorageFailure)
    }

    /// Una vuelta: letras cambiadas y unas cuantas por entender. Devuelve si
    /// quedan más.
    fn ronda(&self, vista: &mut Option<i64>, avisar: &dyn Fn()) -> NsResult<bool> {
        let actual = self.version()?;
        if *vista != Some(actual) {
            if self.poner_al_dia()? {
                self.olvidar_matriz();
                avisar();
            }
            *vista = Some(actual);
        }
        if !self.instalado() || !crate::onnx::ruta_fijada() {
            return Ok(false);
        }
        self.entender(avisar)
    }

    /// Añade las letras nuevas o cambiadas y quita las que ya no están. Devuelve
    /// si cambió algo.
    fn poner_al_dia(&self) -> NsResult<bool> {
        let indice = self.indice()?;
        let destino = crate::traduccion::modelos::destino(&self.db, &self.rutas)?;
        let pistas: Vec<(i64, i64)> = {
            let conn = self.db.conexion()?;
            let mut s = conn
                .prepare(
                    "SELECT p.id, p.sync_version FROM pistas p WHERE p.estado = 'biblioteca'
                       AND (EXISTS (SELECT 1 FROM letras l WHERE l.pista_id = p.id)
                         OR EXISTS (SELECT 1 FROM letras_tiempos t WHERE t.pista_id = p.id))",
                )
                .map_err(|_| NsError::StorageFailure)?;
            let r = s
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?)))
                .map_err(|_| NsError::StorageFailure)?
                .collect::<rusqlite::Result<_>>()
                .map_err(|_| NsError::StorageFailure)?;
            r
        };
        let mut sobran = indice.sellos()?;
        let mut cambio = false;
        for (pista, version) in pistas {
            // Una traducción nueva también sube la versión de su canción.
            let sello = format!("{version}:{destino}");
            if sobran.get(&pista).is_some_and(|v| v.0 == sello) {
                sobran.remove(&pista);
                continue;
            }
            let versos = versos_de(&self.db, &self.rutas, pista)?;
            if versos.is_empty() {
                continue;
            }
            if sobran
                .remove(&pista)
                .is_some_and(|v| v.1 == indice::huella(&versos))
            {
                indice.resellar(pista, &sello)?;
                continue;
            }
            let idioma = idioma_de(&versos);
            indice.poner(pista, &sello, idioma, &versos)?;
            cambio = true;
        }
        for pista in sobran.into_keys() {
            indice.quitar(pista)?;
            cambio = true;
        }
        Ok(cambio)
    }

    fn con_modelo<T>(&self, f: impl FnOnce(&mut Modelo) -> NsResult<T>) -> NsResult<T> {
        let mut m = self.memoria.lock().unwrap_or_else(PoisonError::into_inner);
        if m.modelo.is_none() {
            // Una cuarta parte de los hilos: el resto es del audio y de la interfaz.
            let hilos = std::thread::available_parallelism().map_or(1, |n| n.get() / 4);
            m.modelo = Some(Modelo::abrir(
                &agregados::carpeta(&self.rutas, IdAgregado::Significado),
                hilos,
            )?);
        }
        m.usado = Some(Instant::now());
        f(m.modelo.as_mut().ok_or(NsError::ComponentUnavailable)?)
    }

    fn soltar_si_no_se_usa(&self) {
        let mut m = self.memoria.lock().unwrap_or_else(PoisonError::into_inner);
        if m.usado.is_some_and(|u| u.elapsed() > SOLTAR_TRAS) {
            *m = Memoria::default();
        }
    }

    fn olvidar_matriz(&self) {
        *self.matriz.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Calcula los vectores que falten, empezando por lo más escuchado. Devuelve
    /// si quedan más.
    fn entender(&self, avisar: &dyn Fn()) -> NsResult<bool> {
        let indice = self.indice()?;
        let pendientes: HashSet<i64> = indice.sin_vectores(MARCA)?.into_iter().collect();
        if pendientes.is_empty() {
            return Ok(false);
        }
        let orden: Vec<i64> = {
            let conn = self.db.conexion()?;
            let mut s = conn
                .prepare("SELECT id FROM pistas ORDER BY favorita DESC, reproducciones DESC, id")
                .map_err(|_| NsError::StorageFailure)?;
            let r = s
                .query_map([], |f| f.get::<_, i64>(0))
                .map_err(|_| NsError::StorageFailure)?
                .filter_map(Result::ok)
                .filter(|id| pendientes.contains(id))
                .collect();
            r
        };
        let mut aviso = Instant::now();
        let quedan = orden.len() > POR_VUELTA;
        for pista in orden.into_iter().take(POR_VUELTA) {
            if !self.instalado() {
                return Ok(false);
            }
            let versos = indice.versos(pista)?;
            let huella = indice::huella(&versos);
            let estrofas = indice::estrofas(&versos);
            let mut vectores = Vec::with_capacity(estrofas.len());
            // De pocas en pocas: una búsqueda se cuela entre lote y lote.
            for lote in estrofas.chunks(4) {
                while self.esperando.load(Ordering::Acquire) > 0 {
                    std::thread::sleep(Duration::from_millis(5));
                }
                let textos: Vec<&str> = lote.iter().map(|e| e.1.as_str()).collect();
                let v = self.con_modelo(|m| m.vectores(&textos))?;
                vectores.extend(lote.iter().map(|e| e.0).zip(v));
            }
            indice.poner_vectores(pista, &huella, MARCA, &vectores)?;
            if aviso.elapsed() > Duration::from_secs(5) {
                aviso = Instant::now();
                self.olvidar_matriz();
                avisar();
            }
        }
        self.olvidar_matriz();
        avisar();
        Ok(quedan)
    }

    /// Como [`Self::con_modelo`], pero pasando por delante del hilo de fondo.
    fn con_modelo_ya<T>(&self, f: impl FnOnce(&mut Modelo) -> NsResult<T>) -> NsResult<T> {
        self.esperando.fetch_add(1, Ordering::AcqRel);
        let r = self.con_modelo(f);
        self.esperando.fetch_sub(1, Ordering::AcqRel);
        r
    }

    fn matriz(&self) -> NsResult<Arc<Matriz>> {
        if let Some(m) = &*self.matriz.lock().unwrap_or_else(PoisonError::into_inner) {
            return Ok(Arc::clone(m));
        }
        let (quien, datos) = self.indice()?.vectores(MARCA)?;
        let mut temas = HashMap::new();
        if !quien.is_empty() {
            let temario = self.con_modelo_ya(Temario::nuevo)?;
            let nombran = self.indice()?.nombran()?;
            // Un mashup cose versos de muchas canciones: hablaría de todo a la vez.
            let mashups: HashSet<i64> = {
                let conn = self.db.conexion()?;
                let mut s = conn
                    .prepare("SELECT pista_id FROM mashups WHERE pista_id IS NOT NULL")
                    .map_err(|_| NsError::StorageFailure)?;
                let r = s
                    .query_map([], |f| f.get(0))
                    .map_err(|_| NsError::StorageFailure)?
                    .collect::<rusqlite::Result<_>>()
                    .map_err(|_| NsError::StorageFailure)?;
                r
            };
            let mut i = 0;
            while i < quien.len() {
                let pista = quien[i].0;
                let fin = i + quien[i..].iter().take_while(|q| q.0 == pista).count();
                let t = super::temas::elegir(
                    &temario.notas(&datos[i * DIMENSION..fin * DIMENSION]),
                    nombran.get(&pista).unwrap_or(&[0; 14]),
                );
                if !t.is_empty() && !mashups.contains(&pista) {
                    temas.insert(pista, t);
                }
                i = fin;
            }
        }
        let m = Arc::new(Matriz {
            quien,
            datos,
            temas,
        });
        *self.matriz.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&m));
        Ok(m)
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn estado(&self) -> NsResult<EstadoVersos> {
        let (con_letra, entendidas) = self.indice()?.cuenta(MARCA)?;
        let mut por_idioma: HashMap<String, u32> = HashMap::new();
        for i in self.indice()?.idiomas()?.into_values() {
            *por_idioma.entry(i).or_default() += 1;
        }
        let mut idiomas: Vec<(String, u32)> = por_idioma.into_iter().collect();
        idiomas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let decadas = {
            let conn = self.db.conexion()?;
            let mut s = conn
                .prepare_cached(
                    "SELECT DISTINCT anio / 10 * 10 FROM pistas
                     WHERE estado = 'biblioteca' AND anio BETWEEN 1900 AND 2100
                     ORDER BY 1 DESC LIMIT 20",
                )
                .map_err(|_| NsError::StorageFailure)?;
            let r = s
                .query_map([], |f| f.get(0))
                .map_err(|_| NsError::StorageFailure)?
                .collect::<rusqlite::Result<_>>()
                .map_err(|_| NsError::StorageFailure)?;
            r
        };
        Ok(EstadoVersos {
            instalado: self.instalado(),
            con_letra,
            entendidas,
            idiomas: idiomas.into_iter().map(|x| x.0).collect(),
            decadas,
        })
    }

    /// Las canciones que pasan unos filtros; `None` si no hay ninguno puesto.
    fn admitidas(&self, f: &FiltrosVersos) -> NsResult<Option<HashSet<i64>>> {
        let mut quedan: Option<HashSet<i64>> = None;
        let mut cruzar = |nuevas: HashSet<i64>| {
            quedan = Some(match quedan.take() {
                Some(q) => q.intersection(&nuevas).copied().collect(),
                None => nuevas,
            });
        };
        if let Some(t) = f.tema {
            let m = self.matriz()?;
            cruzar(
                m.temas
                    .iter()
                    .filter(|(_, v)| v.iter().any(|x| x.0 == t))
                    .map(|(p, _)| *p)
                    .collect(),
            );
        }
        if let Some(i) = &f.idioma {
            cruzar(
                self.indice()?
                    .idiomas()?
                    .into_iter()
                    .filter(|(_, x)| x == i)
                    .map(|(p, _)| p)
                    .collect(),
            );
        }
        if let Some(d) = f.decada {
            let conn = self.db.conexion()?;
            let mut s = conn
                .prepare_cached("SELECT id FROM pistas WHERE anio BETWEEN ?1 AND ?1 + 9")
                .map_err(|_| NsError::StorageFailure)?;
            let r = s
                .query_map([d], |f| f.get(0))
                .map_err(|_| NsError::StorageFailure)?
                .collect::<rusqlite::Result<_>>()
                .map_err(|_| NsError::StorageFailure)?;
            cruzar(r);
        }
        if let Some(a) = f.animo {
            cruzar(
                crate::descubrir::con_animo(&self.db, a)?
                    .into_iter()
                    .collect(),
            );
        }
        if let Some(n) = f.energia {
            cruzar(crate::descubrir::con_energia(&self.db, n)?);
        }
        Ok(quedan)
    }

    /// Busca en las letras: lo que se dice tal cual y, con el agregado, lo que se
    /// dice con otras palabras.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn buscar(&self, texto: &str, filtros: &FiltrosVersos) -> NsResult<ResultadoVersos> {
        let admitidas = self.admitidas(filtros)?;
        let pasa = |p: i64| admitidas.as_ref().is_none_or(|a| a.contains(&p));
        let mut orden: Vec<i64> = Vec::new();
        let mut por_pista: HashMap<i64, Vec<Hallado>> = HashMap::new();
        let mut hallados = self.indice()?.buscar(texto, 600)?;
        let limpio = super::temas::sin_rodeos(texto);
        if hallados.is_empty() && limpio != texto.trim() {
            // «Canciones sobre despedidas» también busca «despedidas».
            hallados = self.indice()?.buscar(&limpio, 600)?;
        }
        for h in hallados {
            if !pasa(h.pista) {
                continue;
            }
            let v = por_pista.entry(h.pista).or_default();
            if v.is_empty() {
                if orden.len() == MAX_CANCIONES {
                    continue;
                }
                orden.push(h.pista);
            }
            // El estribillo se enseña una vez.
            if v.len() < VERSOS_POR_CANCION && !v.iter().any(|x| x.trozos == h.trozos) {
                v.push(h);
            }
        }
        let exactas = self.vestir(
            orden
                .iter()
                .filter_map(|p| por_pista.remove(p).map(|v| (*p, v)))
                .map(|(p, v)| {
                    let versos = v
                        .into_iter()
                        .map(|h| VersoHallado {
                            trozos: trozos(h.trozos),
                            traduccion: h.traduccion.map(trozos).unwrap_or_default(),
                            inicio_ms: h.inicio_ms,
                        })
                        .collect();
                    (p, versos)
                })
                .collect(),
        )?;
        let ya: HashSet<i64> = orden.into_iter().collect();
        let por_significado = if self.instalado() && texto.chars().count() >= 3 {
            self.por_significado(texto, &|p| pasa(p) && !ya.contains(&p))?
        } else {
            Vec::new()
        };
        Ok(ResultadoVersos {
            exactas,
            por_significado,
        })
    }

    fn por_significado(
        &self,
        texto: &str,
        pasa: &dyn Fn(i64) -> bool,
    ) -> NsResult<Vec<CancionPorLetra>> {
        let m = self.matriz()?;
        if m.quien.is_empty() {
            return Ok(Vec::new());
        }
        let limpio = super::temas::sin_rodeos(texto);
        let q = self
            .con_modelo_ya(|x| x.vectores(&[&limpio]))?
            .pop()
            .ok_or(NsError::Internal)?;
        let raices = raices(&limpio);
        let mut r = Vec::new();
        for (nota, pista, orden) in puntuar(&m, &q)
            .into_iter()
            .filter(|x| pasa(x.1))
            .take(REPASO)
        {
            let versos: Vec<Verso> = self
                .indice()?
                .versos(pista)?
                .into_iter()
                .skip(orden as usize)
                .take(indice::ESTROFA)
                .collect();
            r.push((nota + repaso(&versos, &raices), pista, versos));
        }
        r.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let corte = r.first().map_or(0.0, |x| x.0 * DE_LA_MEJOR).max(MINIMO);
        r.retain(|x| x.0 >= corte);
        r.truncate(MAX_CANCIONES);
        let mut elegidas = Vec::with_capacity(r.len());
        for (_, pista, versos) in r {
            let versos = versos
                .into_iter()
                .map(|v| VersoHallado {
                    trozos: vec![TrozoVerso {
                        texto: v.texto,
                        coincide: false,
                    }],
                    traduccion: Vec::new(),
                    inicio_ms: v.inicio_ms,
                })
                .collect();
            elegidas.push((pista, versos));
        }
        self.vestir(elegidas)
    }

    /// Le pone a cada hallazgo los datos de su canción y sus temas, en su orden.
    fn vestir(&self, h: Vec<(i64, Vec<VersoHallado>)>) -> NsResult<Vec<CancionPorLetra>> {
        let ids: Vec<i64> = h.iter().map(|x| x.0).collect();
        let mut pistas: HashMap<i64, PistaResumen> = biblioteca::resumenes(&self.db, &ids)?
            .into_iter()
            .map(|p| (p.id, p))
            .collect();
        let m = self
            .matriz
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Ok(h.into_iter()
            .filter_map(|(id, versos)| {
                Some(CancionPorLetra {
                    pista: pistas.remove(&id)?,
                    versos,
                    temas: m
                        .as_ref()
                        .and_then(|m| m.temas.get(&id))
                        .map(|t| t.iter().map(|x| x.0).collect())
                        .unwrap_or_default(),
                })
            })
            .collect())
    }

    /// Los temas de la biblioteca con sus canciones, del más al menos cantado.
    /// Vacío sin el agregado.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn temas(&self) -> NsResult<Vec<TemaResumen>> {
        if !self.instalado() {
            return Ok(Vec::new());
        }
        let m = self.matriz()?;
        let mut r = Vec::new();
        for tema in Tema::TODOS {
            let mut suyas: Vec<(f32, i64)> = m
                .temas
                .iter()
                .filter_map(|(p, v)| v.iter().find(|x| x.0 == tema).map(|x| (x.1, *p)))
                .collect();
            if suyas.is_empty() {
                continue;
            }
            suyas.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let primeras: Vec<i64> = suyas.iter().take(24).map(|x| x.1).collect();
            let mut albumes = HashSet::new();
            r.push(TemaResumen {
                tema,
                canciones: suyas.len() as u32,
                mosaico: biblioteca::resumenes(&self.db, &primeras)?
                    .into_iter()
                    .filter(|p| p.tiene_portada && albumes.insert(p.album.clone()))
                    .take(4)
                    .map(|p| p.id)
                    .collect(),
            });
        }
        r.sort_by_key(|t| std::cmp::Reverse(t.canciones));
        Ok(r)
    }

    /// Las canciones de un tema (con los demás filtros), las más claras primero.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`] si la consulta falla.
    pub fn de_tema(&self, tema: Tema, filtros: &FiltrosVersos) -> NsResult<Vec<i64>> {
        if !self.instalado() {
            return Ok(Vec::new());
        }
        let admitidas = self.admitidas(&FiltrosVersos {
            tema: None,
            ..filtros.clone()
        })?;
        let m = self.matriz()?;
        let mut r: Vec<(f32, i64)> = m
            .temas
            .iter()
            .filter(|(p, _)| admitidas.as_ref().is_none_or(|a| a.contains(p)))
            .filter_map(|(p, v)| v.iter().find(|x| x.0 == tema).map(|x| (x.1, *p)))
            .collect();
        r.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        r.truncate(MAX_TEMA);
        Ok(r.into_iter().map(|x| x.1).collect())
    }
}

/// Por debajo de esta nota no se enseña: ya no habla de lo que se pide.
const MINIMO: f32 = 0.42;
/// Qué parte de la nota de la mejor tienen que alcanzar las demás.
const DE_LA_MEJOR: f32 = 0.72;
/// Canciones que se repasan con su texto antes de elegir.
const REPASO: usize = 200;

/// La nota de cada canción para una petición, de mayor a menor, con la estrofa
/// que mejor responde.
///
/// Los vectores de un modelo comparten una dirección común, y hay estrofas que
/// por eso se parecen a cualquier cosa. Se quita esa media antes de comparar.
fn puntuar(m: &Matriz, q: &[f32]) -> Vec<(f32, i64, u32)> {
    let vectores = m.datos.as_chunks::<DIMENSION>().0;
    let mut media = vec![0f32; DIMENSION];
    for v in vectores {
        for (a, b) in media.iter_mut().zip(v) {
            *a += f32::from(*b);
        }
    }
    let n = vectores.len().max(1) as f32 * indice::UNIDAD;
    media.iter_mut().for_each(|x| *x /= n);
    let punto = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let mm = punto(&media, &media);
    let qm = punto(q, &media);
    let qn = (1.0 - 2.0 * qm + mm).max(1e-3).sqrt();
    // La mejor estrofa de cada canción, y la siguiente para desempatar: una
    // canción que habla de algo lo dice más de una vez.
    let mut notas: HashMap<i64, (f32, f32, u32)> = HashMap::new();
    for ((pista, orden), v) in m.quien.iter().zip(vectores) {
        let vm = indice::parecido(&media, v);
        let vn = (1.0 - 2.0 * vm + mm).max(1e-3).sqrt();
        let s = (indice::parecido(q, v) - qm - vm + mm) / (qn * vn);
        let n = notas.entry(*pista).or_insert((-1.0, -1.0, 0));
        if s > n.0 {
            *n = (s, n.0, *orden);
        } else if s > n.1 {
            n.1 = s;
        }
    }
    let mut r: Vec<(f32, i64, u32)> = notas
        .into_iter()
        .map(|(p, n)| (n.0 * 0.85 + n.1.max(0.0) * 0.15, p, n.2))
        .collect();
    r.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    r
}

/// El principio de las palabras con peso de una petición: «despedidas» y
/// «despedida» empiezan igual.
fn raices(texto: &str) -> Vec<String> {
    use crate::inteligencia_lirica::texto::normalizar;
    texto
        .split(|c: char| !c.is_alphanumeric())
        .map(normalizar)
        .filter(|p| p.chars().count() >= 4)
        .map(|p| p.chars().take(5).collect())
        .collect()
}

/// Lo que el texto suma o resta: nombrar lo que se pide ayuda, y una estrofa que
/// repite tres palabras no habla de nada.
fn repaso(versos: &[Verso], raices: &[String]) -> f32 {
    use crate::inteligencia_lirica::texto::normalizar;
    let palabras: HashSet<String> = versos
        .iter()
        .flat_map(|v| v.texto.split(|c: char| !c.is_alphanumeric()))
        .map(normalizar)
        .filter(|p| p.chars().count() >= 3)
        .collect();
    let dichas = raices
        .iter()
        .filter(|r| palabras.iter().any(|p| p.starts_with(r.as_str())))
        .count()
        .min(2);
    let hueca = 1.0 - (palabras.len() as f32 / 11.0).min(1.0);
    0.07 * dichas as f32 - 0.35 * hueca
}

/// El idioma de la letra, decidido con un puñado de versos seguidos.
fn idioma_de(versos: &[Verso]) -> Option<&'static str> {
    let texto: String = versos
        .iter()
        .take(12)
        .map(|v| v.texto.as_str())
        .collect::<Vec<_>>()
        .join(". ");
    crate::traduccion::deteccion::de_linea(&texto)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versos(l: &[&str]) -> Vec<Verso> {
        l.iter()
            .map(|t| Verso {
                texto: (*t).to_owned(),
                inicio_ms: None,
                traduccion: None,
            })
            .collect()
    }

    #[test]
    fn una_estrofa_vacia_de_contenido_pierde_y_nombrar_lo_pedido_gana() {
        let r = raices("despedidas");
        let llena = versos(&[
            "Llego la despedida en contra de nuestra voluntad",
            "hay que decir adiós y seguir caminando",
        ]);
        let hueca = versos(&["Esto está rico", "Tú sabes que esto está rico"]);
        assert!(repaso(&llena, &r) > 0.06);
        assert!(repaso(&hueca, &r) < -0.05);
    }

    #[test]
    fn lo_que_se_parece_a_todo_no_gana_por_eso() {
        // Tres estrofas con una gran dirección común; la segunda es la que responde.
        let v = |a: f32, b: f32, c: f32| -> Vec<i8> {
            // Repartido en muchas componentes, como un vector de verdad.
            let mut v = vec![0f32; DIMENSION];
            for i in 0..DIMENSION {
                v[i] = [a, b, c][i % 3];
            }
            crate::versos::modelo::normalizar(&mut v);
            indice::comprimir(&v).into_iter().map(|x| x as i8).collect()
        };
        let m = Matriz {
            quien: vec![(1, 0), (2, 0), (3, 0)],
            datos: [v(1.0, 0.1, 0.0), v(0.8, 0.0, 0.6), v(0.95, 0.0, -0.3)].concat(),
            temas: HashMap::new(),
        };
        let mut q: Vec<f32> = (0..DIMENSION).map(|i| [0.9, 0.0, 0.3][i % 3]).collect();
        crate::versos::modelo::normalizar(&mut q);
        let r = puntuar(&m, &q);
        assert_eq!(r[0].1, 2);
        assert!(r[0].0 <= 1.0 && r[2].0 < 0.2, "{r:?}");
    }

    /// Juicio a ojo sobre un índice real, que nunca entra en el repositorio:
    /// `NS_VERSOS_INDICE`, `NS_VERSOS_BASE`, `NS_VERSOS_MODELO` y `NS_ONNX`.
    #[test]
    #[ignore = "necesita el modelo y un índice real"]
    fn juicio_con_un_indice_real() {
        let e = |n: &str| std::env::var(n).unwrap();
        crate::onnx::fijar_ruta(std::path::Path::new(&e("NS_ONNX")));
        let mut modelo = Modelo::abrir(std::path::Path::new(&e("NS_VERSOS_MODELO")), 4).unwrap();
        let ind = Indice::abrir(std::path::Path::new(&e("NS_VERSOS_INDICE"))).unwrap();
        let base = rusqlite::Connection::open(e("NS_VERSOS_BASE")).unwrap();
        let titulo = |p: i64| -> String {
            base.query_row(
                "SELECT substr(titulo,1,28) || '/' || substr(artista_nombre,1,12) FROM pistas WHERE id=?1",
                [p],
                |f| f.get(0),
            )
            .unwrap_or_default()
        };
        let (quien, datos) = ind.vectores(MARCA).unwrap();
        let temario = Temario::nuevo(&mut modelo).unwrap();
        let mut por: HashMap<Tema, Vec<(f32, i64)>> = HashMap::new();
        let mut i = 0;
        while i < quien.len() {
            let p = quien[i].0;
            let fin = i + quien[i..].iter().take_while(|q| q.0 == p).count();
            let dice = super::super::temas::nombra(&ind.versos(p).unwrap());
            for (t, n) in super::super::temas::elegir(
                &temario.notas(&datos[i * DIMENSION..fin * DIMENSION]),
                &dice,
            ) {
                por.entry(t).or_default().push((n, p));
            }
            i = fin;
        }
        for t in Tema::TODOS {
            let mut v = por.remove(&t).unwrap_or_default();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("\n#{t:?} {}", v.len());
            for parte in [0.0, 0.5, 0.85] {
                let d = (v.len() as f32 * parte) as usize;
                let l: Vec<String> = v.iter().skip(d).take(7).map(|x| titulo(x.1)).collect();
                println!("  {parte}: {}", l.join(" · "));
            }
        }
        let m = Matriz {
            quien,
            datos,
            temas: HashMap::new(),
        };
        for q in e("NS_VERSOS_CONSULTAS").split('|') {
            let limpio = super::super::temas::sin_rodeos(q);
            let v = modelo.vectores(&[&limpio]).unwrap().remove(0);
            let rs = raices(&limpio);
            let mut r: Vec<(f32, i64, String)> = puntuar(&m, &v)
                .into_iter()
                .take(REPASO)
                .map(|(n, p, o)| {
                    let vs: Vec<Verso> = ind
                        .versos(p)
                        .unwrap()
                        .into_iter()
                        .skip(o as usize)
                        .take(indice::ESTROFA)
                        .collect();
                    let texto: Vec<&str> = vs.iter().map(|v| v.texto.as_str()).collect();
                    (n + repaso(&vs, &rs), p, texto.join(" / "))
                })
                .collect();
            r.sort_by(|a, b| b.0.total_cmp(&a.0));
            let corte = (r[0].0 * DE_LA_MEJOR).max(MINIMO);
            r.retain(|x| x.0 >= corte);
            println!("\n? {q} «{limpio}» → {}", r.len());
            let ultimo = r.len().saturating_sub(2);
            for (k, (n, p, t)) in r.iter().enumerate() {
                if k < 6 || k >= ultimo {
                    let t: String = t.chars().take(105).collect();
                    println!("   {n:.2} {} — {t}", titulo(*p));
                }
            }
        }
    }
}
