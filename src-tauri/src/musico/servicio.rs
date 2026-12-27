//! La cola del modo músico.
//!
//! Un hilo de prioridad baja prepara una canción cada vez. La que está abierta
//! en pantalla va primero y en dos vueltas: los acordes salen de la mezcla en
//! segundos, y las partes, cuando la canción está separada.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::analisis::{self, Analisis};
use super::hoja::{self, CorreccionMusico, Correcciones, Hoja, Lectura};
use super::notas::{Modelo, ARCHIVO};
use super::partitura::CompasNotado;
use super::{midi, musicxml, Parte};
use crate::agregados::{self, IdAgregado};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::estudio::versiones::Versiones;
use crate::karaoke::{self, TASA};
use crate::paths::Rutas;

/// Canciones de una sola petición.
pub const MAX_LOTE: usize = 500;

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la base del modo músico");
        NsError::StorageFailure
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum FaseMusico {
    /// Oye la canción entera.
    Escuchando,
    /// La separa en pistas: la parte larga.
    Separando,
    /// Lee las notas de cada pista.
    Leyendo,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PreparandoMusico {
    #[ts(type = "number")]
    pub pista_id: i64,
    pub fase: FaseMusico,
    /// 0 a 1, dentro de su fase.
    pub avance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoMusico {
    /// El agregado que lee las notas.
    pub modelo: bool,
    /// El agregado que separa en pistas.
    pub separador: bool,
    pub preparando: Option<PreparandoMusico>,
    /// Las que esperan.
    pub en_cola: u32,
    /// Las que fallaron.
    pub fallidas: u32,
}

pub enum Aviso {
    Progreso(PreparandoMusico),
    /// Cambió lo que se sabe de una canción, o la cola.
    Cambio(Option<i64>),
}

/// Los archivos que se pueden sacar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum ArchivoMusico {
    MusicXml,
    Midi,
}

struct Interior {
    db: BaseDeDatos,
    rutas: Rutas,
    versiones: Versiones,
    avisar: Box<dyn Fn(Aviso) + Send + Sync>,
    preparando: Mutex<Option<PreparandoMusico>>,
    cancelar: AtomicBool,
    timbre: Mutex<Sender<()>>,
}

/// El servicio. Clonable.
#[derive(Clone)]
pub struct Musico(Arc<Interior>);

impl Musico {
    pub fn arrancar(
        db: BaseDeDatos,
        rutas: Rutas,
        versiones: Versiones,
        avisar: impl Fn(Aviso) + Send + Sync + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let s = Self(Arc::new(Interior {
            db,
            rutas,
            versiones,
            avisar: Box::new(avisar),
            preparando: Mutex::new(None),
            cancelar: AtomicBool::new(false),
            timbre: Mutex::new(tx),
        }));
        let hilo = Arc::downgrade(&s.0);
        let r = std::thread::Builder::new()
            .name("musico".into())
            .spawn(move || {
                crate::prioridad::bajar_hilo_actual();
                loop {
                    let Some(i) = hilo.upgrade() else { return };
                    let hubo = i.una().unwrap_or(false);
                    drop(i);
                    if !hubo
                        && rx.recv_timeout(Duration::from_secs(60))
                            == Err(mpsc::RecvTimeoutError::Disconnected)
                    {
                        return;
                    }
                }
            });
        if r.is_err() {
            tracing::error!("no se pudo arrancar el hilo del modo músico");
        }
        s
    }

    pub fn despertar(&self) {
        let _ = self
            .0
            .timbre
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(());
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn estado(&self) -> NsResult<EstadoMusico> {
        let conn = self.0.db.conexion()?;
        let (en_cola, fallidas) = bd(conn.query_row(
            "SELECT count(*) FILTER (WHERE error IS NULL), count(error) FROM musico_cola",
            [],
            |f| Ok((f.get(0)?, f.get(1)?)),
        ))?;
        Ok(EstadoMusico {
            modelo: self.0.modelo().is_some(),
            separador: karaoke::modelo_instalado(&self.0.rutas).is_some(),
            preparando: self
                .0
                .preparando
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
            en_cola,
            fallidas,
        })
    }

    /// Pone canciones en la cola. Con `urgente` (la que está abierta), va
    /// delante e interrumpe la que se preparaba en lote. Las que ya están al día
    /// no entran. Devuelve cuántas entraron.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] sin canciones o con demasiadas;
    /// [`NsError::StorageFailure`].
    pub fn pedir(&self, pistas: &[i64], urgente: bool) -> NsResult<u32> {
        if pistas.is_empty() || pistas.len() > MAX_LOTE {
            return Err(NsError::InvalidInput);
        }
        let faltan: Vec<i64> = pistas
            .iter()
            .copied()
            .filter(|p| !self.0.al_dia(*p))
            .collect();
        let mut conn = self.0.db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        if urgente {
            bd(tx.execute("UPDATE musico_cola SET urgente = 0", []))?;
        }
        let mut n = 0;
        for p in &faltan {
            n += bd(tx.execute(
                "INSERT INTO musico_cola (pista_id, urgente)
                 SELECT id, ?2 FROM pistas WHERE id = ?1
                 ON CONFLICT (pista_id) DO UPDATE SET
                     urgente = max(urgente, excluded.urgente), error = NULL",
                params![p, urgente],
            ))? as u32;
        }
        bd(tx.commit())?;
        if n > 0 {
            let otra = self
                .0
                .preparando
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .is_some_and(|x| !faltan.contains(&x.pista_id));
            if urgente && otra {
                self.0.cancelar.store(true, Ordering::Release);
            }
            self.despertar();
            (self.0.avisar)(Aviso::Cambio(None));
        }
        Ok(n)
    }

    /// Vacía la cola y para lo que se esté preparando.
    ///
    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn cancelar(&self) -> NsResult<()> {
        {
            let conn = self.0.db.conexion()?;
            bd(conn.execute("DELETE FROM musico_cola", []))?;
        }
        self.0.cancelar.store(true, Ordering::Release);
        (self.0.avisar)(Aviso::Cambio(None));
        Ok(())
    }

    /// La canción lista para leerse; `None` si aún no se ha preparado.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`]; [`NsError::StorageFailure`].
    pub fn hoja(&self, pista: i64, semitonos: i32) -> NsResult<Option<Hoja>> {
        let Some(a) = self.0.analisis(pista)? else {
            return Ok(None);
        };
        let c = self.0.correcciones(pista)?;
        let (titulo, artista, _) = self.0.versiones.datos_de(pista)?;
        hoja::armar(titulo, artista, &a, &c, semitonos).map(Some)
    }

    /// Una parte escrita. Con `cuerdas`, también dónde se toca.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`] si aún no se ha preparado; los de
    /// [`hoja::parte`].
    pub fn parte(
        &self,
        pista: i64,
        parte: Parte,
        semitonos: i32,
        cuerdas: Option<&[u8]>,
    ) -> NsResult<Vec<CompasNotado>> {
        let a = self.0.analisis(pista)?.ok_or(NsError::FileNotFound)?;
        let palabras = if parte == Parte::Voz {
            self.0.palabras(pista)?
        } else {
            Vec::new()
        };
        hoja::parte(
            &a,
            &self.0.correcciones(pista)?,
            parte,
            &Lectura {
                semitonos,
                cuerdas,
                palabras: &palabras,
            },
        )
    }

    /// Guarda una corrección.
    ///
    /// # Errors
    ///
    /// [`NsError::FileNotFound`] si aún no se ha preparado;
    /// [`NsError::InvalidInput`]; [`NsError::StorageFailure`].
    pub fn corregir(&self, pista: i64, c: CorreccionMusico) -> NsResult<()> {
        let a = self.0.analisis(pista)?.ok_or(NsError::FileNotFound)?;
        let mut conn = self.0.db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        let mut todas = leer_correcciones(&tx, pista)?;
        todas.poner(c, &a)?;
        if todas.hay() {
            let datos = serde_json::to_string(&todas).map_err(|_| NsError::Internal)?;
            bd(tx.execute(
                "INSERT INTO musico_correcciones (pista_id, datos) VALUES (?1, ?2)
                 ON CONFLICT (pista_id) DO UPDATE SET datos = excluded.datos,
                     cambiado_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
                params![pista, datos],
            ))?;
        } else {
            bd(tx.execute(
                "DELETE FROM musico_correcciones WHERE pista_id = ?1",
                [pista],
            ))?;
        }
        bd(tx.commit())?;
        drop(conn);
        (self.0.avisar)(Aviso::Cambio(Some(pista)));
        Ok(())
    }

    /// El archivo de las partes pedidas, en el tono pedido. `nombre` da el
    /// nombre visible de cada parte.
    ///
    /// # Errors
    ///
    /// Los de [`Musico::hoja`] y [`Musico::parte`]; [`NsError::InvalidInput`]
    /// si ninguna de las partes se puede leer.
    pub fn archivo(
        &self,
        pista: i64,
        que: ArchivoMusico,
        partes: &[Parte],
        semitonos: i32,
        nombre: &dyn Fn(Parte) -> &'static str,
    ) -> NsResult<Vec<u8>> {
        let h = self.hoja(pista, semitonos)?.ok_or(NsError::FileNotFound)?;
        let mut escritas = Vec::new();
        for p in Parte::TODAS {
            if partes.contains(&p) && h.partes.contains(&p) {
                escritas.push((p, self.parte(pista, p, semitonos, None)?));
            }
        }
        if escritas.is_empty() {
            return Err(NsError::InvalidInput);
        }
        let por_compas = usize::from(h.metrica.por_compas);
        Ok(match que {
            ArchivoMusico::Midi => {
                let voces: Vec<midi::Voz> = escritas
                    .iter()
                    .map(|(p, c)| midi::Voz {
                        parte: *p,
                        nombre: nombre(*p),
                        compases: hoja::eventos(c),
                    })
                    .collect();
                midi::escribir(
                    &h.titulo,
                    &h.pulsos,
                    por_compas,
                    h.tonalidad.quintas(),
                    h.tonalidad.menor,
                    &voces,
                )
            }
            ArchivoMusico::MusicXml => {
                let acordes = hoja::acordes_en_compas(&h);
                let pentagramas: Vec<musicxml::Pentagrama> = escritas
                    .iter()
                    .map(|(p, c)| musicxml::Pentagrama {
                        parte: *p,
                        nombre: nombre(*p),
                        compases: c,
                        octava_arriba: hoja::octava_arriba(*p, false),
                    })
                    .collect();
                musicxml::escribir(&musicxml::Obra {
                    titulo: &h.titulo,
                    artista: &h.artista,
                    bpm: h.bpm,
                    por_compas,
                    tonalidad: h.tonalidad,
                    acordes: &acordes,
                    partes: &pentagramas,
                })
                .into_bytes()
            }
        })
    }
}

fn leer_correcciones(conn: &rusqlite::Connection, pista: i64) -> NsResult<Correcciones> {
    let datos: Option<String> = bd(conn
        .query_row(
            "SELECT datos FROM musico_correcciones WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional())?;
    match datos {
        // Si no se entienden, se dice: guardar encima las perdería.
        Some(d) => serde_json::from_str(&d).map_err(|_| {
            tracing::error!("no se entienden las correcciones de una canción");
            NsError::StorageFailure
        }),
        None => Ok(Correcciones::default()),
    }
}

impl Interior {
    fn modelo(&self) -> Option<PathBuf> {
        let dir = agregados::carpeta(&self.rutas, IdAgregado::Notas);
        (agregados::instalado(&self.rutas, IdAgregado::Notas).is_some()
            && dir.join(ARCHIVO).is_file())
        .then_some(dir)
    }

    fn analisis(&self, pista: i64) -> NsResult<Option<Analisis>> {
        Ok(analisis::leer(
            &self.rutas,
            &self.versiones.huella_de(pista)?,
        ))
    }

    fn correcciones(&self, pista: i64) -> NsResult<Correcciones> {
        leer_correcciones(&*self.db.conexion()?, pista)
    }

    /// Si ya se sabe de ella todo lo que se puede saber con lo instalado.
    fn al_dia(&self, pista: i64) -> bool {
        self.analisis(pista).ok().flatten().is_some_and(|a| {
            (a.con_pistas || karaoke::modelo_instalado(&self.rutas).is_none())
                && (a.con_modelo || self.modelo().is_none())
        })
    }

    /// Las palabras de la letra con su instante, si están sincronizadas.
    fn palabras(&self, pista: i64) -> NsResult<Vec<(f64, String)>> {
        Ok(
            crate::inteligencia_lirica::almacen::de_pista(&self.db, pista)?
                .map(|l| {
                    l.lineas
                        .into_iter()
                        .flat_map(|l| l.palabras)
                        .filter_map(|p| Some((f64::from(p.inicio_ms?) / 1000.0, p.texto)))
                        .collect()
                })
                .unwrap_or_default(),
        )
    }

    /// Prepara la siguiente. `false` si no había ninguna.
    fn una(&self) -> NsResult<bool> {
        let siguiente: Option<(i64, bool)> = {
            let conn = self.db.conexion()?;
            bd(conn
                .query_row(
                    "SELECT pista_id, urgente FROM musico_cola WHERE error IS NULL
                     ORDER BY urgente DESC, pedida_en, pista_id LIMIT 1",
                    [],
                    |f| Ok((f.get(0)?, f.get(1)?)),
                )
                .optional())?
        };
        let Some((pista, urgente)) = siguiente else {
            return Ok(false);
        };
        self.cancelar.store(false, Ordering::Release);
        let r = self.preparar(pista, urgente);
        *self
            .preparando
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        {
            let conn = self.db.conexion()?;
            match &r {
                Ok(()) => {
                    bd(conn.execute("DELETE FROM musico_cola WHERE pista_id = ?1", [pista]))?;
                }
                // Se apartó para dejar pasar a otra: sigue en la cola.
                Err(NsError::Cancelled) => {}
                Err(e) => {
                    tracing::warn!(pista, error = e.code(), "no se pudo leer una canción");
                    bd(conn.execute(
                        "UPDATE musico_cola SET error = ?2 WHERE pista_id = ?1",
                        params![pista, e.code()],
                    ))?;
                }
            }
        }
        (self.avisar)(Aviso::Cambio(Some(pista)));
        Ok(true)
    }

    fn avanza(&self, pista_id: i64, fase: FaseMusico, avance: f64) -> bool {
        let p = PreparandoMusico {
            pista_id,
            fase,
            avance,
        };
        let mut g = self
            .preparando
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let nuevo = g.as_ref().is_none_or(|v| {
            v.pista_id != pista_id || v.fase != fase || (avance - v.avance).abs() >= 0.01
        });
        if nuevo {
            *g = Some(p.clone());
            drop(g);
            (self.avisar)(Aviso::Progreso(p));
        }
        !self.cancelar.load(Ordering::Acquire)
    }

    fn preparar(&self, pista: i64, urgente: bool) -> NsResult<()> {
        if self.al_dia(pista) {
            return Ok(());
        }
        if !self.avanza(pista, FaseMusico::Escuchando, 0.0) {
            return Err(NsError::Cancelled);
        }
        let sha = self.versiones.huella_de(pista)?;
        let mezcla = self.versiones.mezcla_de(pista)?;
        if mezcla.0.len() as f64 / f64::from(TASA) > crate::estudio::mesa::MAX_SEGUNDOS {
            return Err(NsError::InvalidInput);
        }
        let mut modelo = match self.modelo() {
            Some(d) => Some(Modelo::abrir(&d, karaoke::hilos_cola())?),
            None => None,
        };
        let guardada = crate::mashup::persistencia::leer_estructura(&self.db, pista, &sha)?;
        let estructura = match guardada {
            Some((e, _)) => e,
            None => {
                let m: Vec<f32> = mezcla
                    .0
                    .iter()
                    .zip(&mezcla.1)
                    .map(|(a, b)| (a + b) * 0.5)
                    .collect();
                let (y, _) = karaoke::remuestrear_a(&m, &m, TASA, super::notas::TASA)?;
                let e = crate::inteligencia_musical::estructura::de_senal(&y)?;
                // Es la misma que usan el DJ y los mashups: se deja hecha.
                let _ = crate::mashup::persistencia::guardar_estructura(&self.db, pista, &sha, &e);
                e
            }
        };
        let mut pistas = self.versiones.pistas_guardadas(pista, &mezcla);
        let separador = karaoke::modelo_instalado(&self.rutas).is_some();
        if urgente && modelo.is_some() && analisis::leer(&self.rutas, &sha).is_none() {
            // Los acordes salen en un momento; oír las notas tarda medio minuto.
            let a = analisis::analizar(
                &mezcla,
                pistas.as_ref(),
                None,
                estructura.clone(),
                &mut |_| self.avanza(pista, FaseMusico::Escuchando, 0.0),
            )?;
            analisis::guardar(&self.rutas, &sha, &a)?;
            (self.avisar)(Aviso::Cambio(Some(pista)));
        }
        if pistas.is_none() {
            // Abierta en pantalla, los acordes no esperan a la separación.
            let previa =
                analisis::leer(&self.rutas, &sha).is_some_and(|a| a.con_modelo || modelo.is_none());
            if (urgente && !previa) || !separador {
                let a = analisis::analizar(
                    &mezcla,
                    None,
                    modelo.as_mut(),
                    estructura.clone(),
                    &mut |p| self.avanza(pista, FaseMusico::Escuchando, p),
                )?;
                analisis::guardar(&self.rutas, &sha, &a)?;
                (self.avisar)(Aviso::Cambio(Some(pista)));
            }
            if !separador {
                return Ok(());
            }
            // Cargar el separador ya es parte de separar: tarda unos segundos.
            if !self.avanza(pista, FaseMusico::Separando, 0.0) {
                return Err(NsError::Cancelled);
            }
            let (_, s) = self
                .versiones
                .pistas_de(pista, &mut |p| self.avanza(pista, FaseMusico::Separando, p))?;
            pistas = Some(s);
        }
        let a = analisis::analizar(
            &mezcla,
            pistas.as_ref(),
            modelo.as_mut(),
            estructura,
            &mut |p| self.avanza(pista, FaseMusico::Leyendo, p),
        )?;
        analisis::guardar(&self.rutas, &sha, &a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::musico::acordes::Tonalidad;
    use crate::musico::analisis::pruebas::ejemplo;

    struct Caso {
        dir: PathBuf,
        rutas: Rutas,
        m: Musico,
        avisos: mpsc::Receiver<Option<i64>>,
    }

    impl Drop for Caso {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn caso(nombre: &str) -> Caso {
        let dir = std::env::temp_dir().join(format!("ns-musico-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let ruta = dir.join("a.wav");
        let x: Vec<f32> = (0..TASA as usize * 12)
            .map(|i| {
                let s = i as f32 / TASA as f32;
                let golpe = (-(s % 0.5) * 20.0).exp();
                [261.63f32, 329.63, 392.0]
                    .iter()
                    .map(|h| (h * s * std::f32::consts::TAU).sin() * 0.1)
                    .sum::<f32>()
                    + golpe * 0.3 * (s * 70.0 * std::f32::consts::TAU).sin()
            })
            .collect();
        karaoke::escribir_wav(&ruta, &x, &x).unwrap();
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO pistas (id, titulo, artista_nombre, album_titulo, ruta, duracion_seg)
                 VALUES (1, 'Canción', 'Alguien', 'Disco', ?1, 12)",
                [ruta.to_string_lossy()],
            )
            .unwrap();
        let v = Versiones::arrancar(db.clone(), rutas.clone(), |_| {});
        let (tx, avisos) = mpsc::channel();
        let tx = Mutex::new(tx);
        let m = Musico::arrancar(db, rutas.clone(), v, move |a| {
            if let Aviso::Cambio(p) = a {
                let _ = tx.lock().unwrap().send(p);
            }
        });
        Caso {
            dir,
            rutas,
            m,
            avisos,
        }
    }

    #[test]
    fn sin_agregados_salen_los_acordes_y_la_cola_se_vacia() {
        let c = caso("acordes");
        assert_eq!(c.m.hoja(1, 0).unwrap(), None);
        assert_eq!(c.m.pedir(&[1, 99], true).unwrap(), 1);
        while c.avisos.recv_timeout(Duration::from_secs(60)).unwrap() != Some(1) {}
        for _ in 0..200 {
            if c.m.estado().unwrap().en_cola == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let e = c.m.estado().unwrap();
        assert_eq!((e.en_cola, e.fallidas, e.modelo), (0, 0, false));
        let h = c.m.hoja(1, 0).unwrap().unwrap();
        assert!(h.partes.is_empty() && !h.con_pistas);
        assert_eq!(
            h.tonalidad,
            Tonalidad {
                tonica: 0,
                menor: false
            }
        );
        let a = h.acordes.iter().find_map(|a| a.acorde).unwrap();
        assert_eq!(a.raiz, 0);
        // Ya está: pedirla otra vez no hace nada.
        assert_eq!(c.m.pedir(&[1], false).unwrap(), 0);
        assert!(c.m.pedir(&[], false).is_err());
    }

    #[test]
    fn se_corrige_se_exporta_y_se_olvida() {
        let c = caso("corregir");
        let sha = c.m.0.versiones.huella_de(1).unwrap();
        analisis::guardar(&c.rutas, &sha, &ejemplo()).unwrap();
        let sol = Tonalidad {
            tonica: 7,
            menor: false,
        };
        c.m.corregir(
            1,
            CorreccionMusico::Tonalidad {
                tonalidad: Some(sol),
                semitonos: 0,
            },
        )
        .unwrap();
        let h = c.m.hoja(1, 0).unwrap().unwrap();
        assert!(h.corregida);
        assert_eq!(h.tonalidad, sol);
        let nombre = |_: Parte| "Parte";
        let xml =
            c.m.archivo(1, ArchivoMusico::MusicXml, &Parte::TODAS, 0, &nombre)
                .unwrap();
        let xml = String::from_utf8(xml).unwrap();
        assert_eq!(xml.matches("<score-part ").count(), 4);
        assert!(xml.contains("<fifths>1</fifths>"));
        // El bajo suena en do2 aunque se escriba una octava más arriba.
        assert!(xml.contains("<step>C</step><octave>2</octave>"));
        let m =
            c.m.archivo(1, ArchivoMusico::Midi, &[Parte::Bajo], 2, &nombre)
                .unwrap();
        assert!(m.windows(3).any(|w| w == [0x90, 38, 88]));
        c.m.corregir(1, CorreccionMusico::Todo).unwrap();
        assert!(!c.m.hoja(1, 0).unwrap().unwrap().corregida);
        assert!(c.m.corregir(99, CorreccionMusico::Todo).is_err());
    }
}
