//! Lo que prepara el concierto mientras suena, y antes si se pide.
//!
//! Un hilo de prioridad baja va por delante del escenario: primero el guion
//! rápido de la canción que viene, que sale en segundos, y después la canción
//! separada en pistas, que tarda más y se guarda para siempre.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use ts_rs::TS;

use super::cartel::Cartel;
use super::guion::{self, Guion};
use super::publico::TASA_VOZ;
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::estudio::render::Stems;
use crate::estudio::versiones::Versiones;
use crate::inteligencia_musical::estructura::Estructura;
use crate::karaoke::{self, Estereo, TASA};
use crate::locutor::presentador::{self, Momento};
use crate::locutor::servicio::{voz_principal, Locutor};
use crate::paths::Rutas;
use crate::reproductor::{
    Buzon, ClipLocutor, EstadoConcierto, MaterialConcierto, Orden, OrdenConcierto,
};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PreparandoConcierto {
    #[ts(type = "number")]
    pub pista_id: i64,
    /// Cuántas de las pedidas ya están, y cuántas son.
    pub hechas: u32,
    pub total: u32,
    /// De 0 a 1, dentro de la canción.
    pub avance: f64,
}

pub enum Aviso {
    /// Avanza la preparación previa; `None` al acabar o pararla.
    Progreso(Option<PreparandoConcierto>),
    /// Hay guion nuevo de una canción.
    Guion(i64),
}

struct Interior {
    db: BaseDeDatos,
    rutas: Rutas,
    versiones: Versiones,
    avisar: Box<dyn Fn(Aviso) + Send + Sync>,
    /// Cambia al empezar o dejar cada concierto: el hilo del anterior se va.
    vuelta: AtomicU64,
    /// Lo mismo para la preparación previa.
    tanda: AtomicU64,
    preparando: Mutex<Option<PreparandoConcierto>>,
    cartel: Mutex<Option<Cartel>>,
    /// La canción por la que va el que suena.
    va_por: AtomicUsize,
}

#[derive(Clone)]
pub struct Concierto(Arc<Interior>);

/// Cuántas canciones se tienen listas, con la que suena.
const ADELANTE: usize = 3;

/// Si vale la pena seguir separando la canción `k`: el concierto sigue y el
/// escenario no ha pasado de ella. Sin concierto, separar es gastar el equipo.
fn hace_falta(por_donde: Option<usize>, k: usize) -> bool {
    por_donde.is_some_and(|a| (a..a + ADELANTE).contains(&k))
}

fn a_mono(x: &Estereo) -> Vec<f32> {
    x.0.iter().zip(&x.1).map(|(a, b)| (a + b) * 0.5).collect()
}

fn voz_ligera(s: &Stems) -> NsResult<Arc<[i16]>> {
    let m = a_mono(&s[3]);
    let (y, _) = karaoke::remuestrear_a(&m, &m, TASA, TASA_VOZ)?;
    Ok(y.iter()
        .map(|v| (v.clamp(-1.0, 1.0) * 32_767.0) as i16)
        .collect())
}

impl Concierto {
    #[must_use]
    pub fn nuevo(
        db: BaseDeDatos,
        rutas: Rutas,
        versiones: Versiones,
        avisar: impl Fn(Aviso) + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(Interior {
            db,
            rutas,
            versiones,
            avisar: Box::new(avisar),
            vuelta: AtomicU64::new(0),
            tanda: AtomicU64::new(0),
            preparando: Mutex::new(None),
            cartel: Mutex::new(None),
            va_por: AtomicUsize::new(0),
        }))
    }

    /// El guion de una canción, si ya está hecho.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`]; los de la lectura.
    pub fn guion(&self, pista: i64) -> NsResult<Option<Guion>> {
        Ok(guion::leer(
            &self.0.rutas,
            &self.0.versiones.huella_de(pista)?,
        ))
    }

    /// El cartel del concierto en marcha.
    #[must_use]
    pub fn cartel(&self) -> Option<Cartel> {
        self.0
            .cartel
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    #[must_use]
    pub fn preparando(&self) -> Option<PreparandoConcierto> {
        self.0
            .preparando
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Cuántas de estas canciones están ya separadas y listas.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] con demasiadas.
    pub fn listas(&self, pistas: &[i64]) -> NsResult<u32> {
        if pistas.len() > super::cartel::MAX_CANCIONES {
            return Err(NsError::InvalidInput);
        }
        Ok(pistas
            .iter()
            .filter(|p| self.guion(**p).ok().flatten().is_some_and(|g| g.con_pistas))
            .count() as u32)
    }

    /// Deja preparadas todas las canciones antes de empezar, también para un concierto
    /// que se dará después del que suena: separadas, con su guion y sabiendo quién canta
    /// cada parte. Vuelve enseguida; el avance llega por los avisos.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] sin canciones o con demasiadas;
    /// [`NsError::ComponentUnavailable`] sin el agregado que separa.
    pub fn preparar_antes(&self, pistas: Vec<i64>) -> NsResult<()> {
        if pistas.is_empty() || pistas.len() > super::cartel::MAX_CANCIONES {
            return Err(NsError::InvalidInput);
        }
        if karaoke::modelo_instalado(&self.0.rutas).is_none() {
            return Err(NsError::ComponentUnavailable);
        }
        let i = Arc::clone(&self.0);
        let tanda = i.tanda.fetch_add(1, Ordering::AcqRel) + 1;
        std::thread::Builder::new()
            .name("concierto-antes".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                let total = pistas.len() as u32;
                for (k, p) in pistas.into_iter().enumerate() {
                    let sigue = |avance: f64| {
                        let vigente = i.tanda.load(Ordering::Acquire) == tanda;
                        if vigente {
                            i.progreso(Some(PreparandoConcierto {
                                pista_id: p,
                                hechas: k as u32,
                                total,
                                avance,
                            }));
                        }
                        vigente
                    };
                    if !sigue(0.0) {
                        return;
                    }
                    match i.completo(p, &mut { sigue }) {
                        Ok(_) => i.voces(p),
                        Err(NsError::Cancelled) => return,
                        Err(e) => {
                            tracing::warn!(pista = p, error = e.code(), "no se pudo preparar");
                        }
                    }
                }
                if i.tanda.load(Ordering::Acquire) == tanda {
                    i.progreso(None);
                }
            })
            .map_err(|_| NsError::Internal)?;
        Ok(())
    }

    /// Para la preparación previa; lo ya hecho se queda.
    pub fn parar(&self) {
        self.0.tanda.fetch_add(1, Ordering::AcqRel);
        self.0.progreso(None);
    }

    /// Acompaña a un concierto que empieza. `estado` dice por dónde va, o `None`
    /// si ya no suena.
    #[allow(clippy::too_many_arguments)]
    pub fn seguir(
        &self,
        id: u64,
        cartel: Cartel,
        locutor: Option<Locutor>,
        idioma: String,
        buzon: Buzon,
        estado: impl Fn() -> Option<EstadoConcierto> + Send + 'static,
    ) {
        let i = Arc::clone(&self.0);
        let vuelta = i.vuelta.fetch_add(1, Ordering::AcqRel) + 1;
        i.va_por.store(0, Ordering::Release);
        *i.cartel.lock().unwrap_or_else(PoisonError::into_inner) = Some(cartel.clone());
        if let Some(l) = locutor {
            presentaciones(&i, l, (vuelta, id), cartel.clone(), idioma, buzon.clone());
        }
        let lanzado = std::thread::Builder::new()
            .name("concierto".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                let pistas: Vec<i64> = cartel
                    .actos
                    .iter()
                    .flat_map(|a| &a.canciones)
                    .map(|c| c.pista_id)
                    .collect();
                i.acompanar(vuelta, id, &pistas, &buzon, &estado);
                if i.vuelta.load(Ordering::Acquire) == vuelta {
                    *i.cartel.lock().unwrap_or_else(PoisonError::into_inner) = None;
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo arrancar el hilo del concierto");
        }
    }
}

/// Canciones por delante de las que se guarda lo que se dirá.
const DICHO_ADELANTE: usize = 10;

/// Las voces de quien presenta, en su propio hilo: la primera tiene que llegar durante
/// la cuenta atrás, y las demás, antes de su canción.
fn presentaciones(
    i: &Arc<Interior>,
    locutor: Locutor,
    (vuelta, id): (u64, u64),
    cartel: Cartel,
    idioma: String,
    buzon: Buzon,
) {
    let i = Arc::clone(i);
    let _ = std::thread::Builder::new()
        .name("concierto-voz".into())
        .spawn(move || {
            let Some(voz) = voz_principal(&locutor, &i.db) else {
                return;
            };
            let idioma = if voz.dialecto.idioma() == idioma {
                idioma
            } else {
                voz.dialecto.idioma().to_owned()
            };
            // Si ya se dejó ese concierto, no es para el que empieza.
            let vigente = || i.vuelta.load(Ordering::Acquire) == vuelta;
            for (cual, guion) in presentador::guion(&idioma, &cartel, id) {
                if let Momento::Cancion(k) = cual {
                    // En un concierto largo no se guarda todo desde el principio.
                    while vigente() && k > i.va_por.load(Ordering::Acquire) + DICHO_ADELANTE {
                        std::thread::sleep(Duration::from_secs(2));
                    }
                    if k < i.va_por.load(Ordering::Acquire) {
                        continue;
                    }
                }
                let clip = locutor.sintetizar(&guion, &[voz], 1.0);
                if !vigente() {
                    return;
                }
                match clip {
                    Ok((frames, tasa)) => {
                        buzon.enviar(Orden::Concierto(OrdenConcierto::Presentacion(
                            cual,
                            ClipLocutor {
                                frames,
                                tasa,
                                inicio_ms: 0,
                                en_seg: 0.0,
                                atenuacion_db: 0.0,
                                subtitulos: guion,
                            },
                        )));
                    }
                    Err(e) => tracing::warn!(codigo = e.code(), "no se pudo presentar"),
                }
            }
        });
}

impl Interior {
    fn progreso(&self, p: Option<PreparandoConcierto>) {
        let mut g = self
            .preparando
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let nuevo = match (g.as_ref(), &p) {
            (Some(a), Some(b)) => {
                a.pista_id != b.pista_id
                    || a.hechas != b.hechas
                    || (a.avance - b.avance).abs() >= 0.01
            }
            (a, b) => a.is_some() != b.is_some(),
        };
        if nuevo {
            g.clone_from(&p);
            drop(g);
            (self.avisar)(Aviso::Progreso(p));
        }
    }

    fn estructura(&self, pista: i64, sha: &str, mezcla: &Estereo) -> NsResult<Estructura> {
        if let Some((e, _)) = crate::mashup::persistencia::leer_estructura(&self.db, pista, sha)? {
            return Ok(e);
        }
        let m = a_mono(mezcla);
        let (y, _) = karaoke::remuestrear_a(&m, &m, TASA, crate::musico::notas::TASA)?;
        let e = crate::inteligencia_musical::estructura::de_senal(&y)?;
        // Es la misma que usan el DJ, los mashups y el modo músico.
        let _ = crate::mashup::persistencia::guardar_estructura(&self.db, pista, sha, &e);
        Ok(e)
    }

    /// Lo que se puede saber ya: con las pistas si están separadas, y si no, de la
    /// mezcla.
    fn rapido(&self, pista: i64) -> NsResult<(Guion, Arc<[i16]>)> {
        let sha = self.versiones.huella_de(pista)?;
        let guardado = guion::leer(&self.rutas, &sha);
        if let Some(g) = guardado.as_ref().filter(|g| !g.con_pistas) {
            if karaoke::modelo_instalado(&self.rutas).is_none() {
                return Ok((g.clone(), Arc::from([])));
            }
        }
        let mezcla = self.versiones.mezcla_de(pista)?;
        let pistas = self.versiones.pistas_guardadas(pista, &mezcla);
        let voz = match &pistas {
            Some(s) => voz_ligera(s)?,
            None => Arc::from([]),
        };
        if let Some(g) = guardado.filter(|g| g.con_pistas == pistas.is_some()) {
            return Ok((g, voz));
        }
        let e = self.estructura(pista, &sha, &mezcla)?;
        let mut g = guion::hacer(&mezcla, pistas.as_ref(), &e)?;
        // Un arpa tampoco tiene graves: solo son voces si el análisis las oye.
        if !g.con_pistas && !g.suenan.otros {
            let p = super::caracter::profundo(&self.db, pista)?;
            g.suenan.otros = !p.is_some_and(|p| p.con_voces());
        }
        guion::guardar(&self.rutas, &sha, &g)?;
        (self.avisar)(Aviso::Guion(pista));
        Ok((g, voz))
    }

    /// Con la voz ya separada se sabe quién canta cada parte (ADR-028). Si no se
    /// puede, el concierto sigue igual, con quien firma la canción al frente.
    fn voces(&self, pista: i64) {
        // Si ya se sabía, quien mira ya lo tiene.
        if !matches!(crate::quien_canta::leer(&self.db, pista), Ok(None)) {
            return;
        }
        let r = crate::quien_canta::averiguar(
            &self.db,
            &self.rutas,
            &self.versiones,
            pista,
            false,
            &mut |_| true,
        );
        match r {
            Ok(Some(_)) => (self.avisar)(Aviso::Guion(pista)),
            Ok(None) | Err(NsError::ComponentUnavailable) => {}
            Err(e) => tracing::warn!(pista, error = e.code(), "sin saber quién canta"),
        }
    }

    /// Separa la canción si hace falta y rehace su guion con las pistas.
    fn completo(
        &self,
        pista: i64,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<(Guion, Arc<[i16]>)> {
        let sha = self.versiones.huella_de(pista)?;
        let (mezcla, s) = self.versiones.pistas_de(pista, seguir)?;
        let voz = voz_ligera(&s)?;
        if let Some(g) = guion::leer(&self.rutas, &sha).filter(|g| g.con_pistas) {
            return Ok((g, voz));
        }
        let e = self.estructura(pista, &sha, &mezcla)?;
        let g = guion::hacer(&mezcla, Some(&s), &e)?;
        guion::guardar(&self.rutas, &sha, &g)?;
        (self.avisar)(Aviso::Guion(pista));
        Ok((g, voz))
    }

    fn acompanar(
        &self,
        vuelta: u64,
        id: u64,
        pistas: &[i64],
        buzon: &Buzon,
        estado: &dyn Fn() -> Option<EstadoConcierto>,
    ) {
        #[derive(Clone, Copy, PartialEq)]
        enum Hecho {
            Nada,
            Rapido,
            Completo,
            /// No se puede: no se insiste.
            Imposible,
        }
        let mut hecho = vec![Hecho::Nada; pistas.len()];
        // Al empezar, el reproductor tarda un momento en publicar el concierto.
        let mut paciencia = 20;
        let vigente = || self.vuelta.load(Ordering::Acquire) == vuelta;
        let por_donde = || estado().filter(|e| e.id == id).map(|e| e.indice as usize);
        let enviar = |indice: usize, (g, voz): (Guion, Arc<[i16]>)| {
            if !vigente() {
                return;
            }
            buzon.enviar(Orden::Concierto(OrdenConcierto::Material(
                MaterialConcierto {
                    indice,
                    guion: Arc::new(g),
                    voz,
                },
            )));
        };
        let separa = karaoke::modelo_instalado(&self.rutas).is_some();
        while vigente() {
            let Some(ahora) = por_donde() else {
                paciencia -= 1;
                if paciencia == 0 {
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
                continue;
            };
            paciencia = 4;
            self.va_por.store(ahora, Ordering::Release);
            let cerca = ahora..(ahora + ADELANTE).min(pistas.len());
            // Volver atrás pide otra vez lo que ya se soltó.
            for (k, h) in hecho.iter_mut().enumerate() {
                if !cerca.contains(&k) && *h != Hecho::Imposible {
                    *h = Hecho::Nada;
                }
            }
            if let Some(k) = cerca.clone().find(|k| hecho[*k] == Hecho::Nada) {
                hecho[k] = match self.rapido(pistas[k]) {
                    Ok(m) => {
                        let completo = m.0.con_pistas;
                        enviar(k, m);
                        if completo {
                            self.voces(pistas[k]);
                        }
                        if completo {
                            Hecho::Completo
                        } else {
                            Hecho::Rapido
                        }
                    }
                    Err(e) => {
                        tracing::warn!(pista = pistas[k], error = e.code(), "sin guion");
                        Hecho::Imposible
                    }
                };
                continue;
            }
            let falta = cerca.clone().find(|k| separa && hecho[*k] == Hecho::Rapido);
            if let Some(k) = falta {
                let mut seguir = |_: f64| vigente() && hace_falta(por_donde(), k);
                hecho[k] = match self.completo(pistas[k], &mut seguir) {
                    Ok(m) => {
                        enviar(k, m);
                        self.voces(pistas[k]);
                        Hecho::Completo
                    }
                    Err(NsError::Cancelled) => Hecho::Nada,
                    Err(e) => {
                        tracing::warn!(pista = pistas[k], error = e.code(), "sin separar");
                        Hecho::Completo
                    }
                };
                continue;
            }
            std::thread::sleep(Duration::from_millis(400));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn al_acabar_el_concierto_se_deja_de_separar() {
        assert!(!hace_falta(None, 0));
        assert!(hace_falta(Some(4), 4) && hace_falta(Some(4), 6));
        assert!(!hace_falta(Some(4), 3) && !hace_falta(Some(4), 7));
    }
}
