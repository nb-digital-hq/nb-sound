//! Una sesión a la que se le borró una canción se repara sola.
//!
//! **Qué lo detecta.** Al borrar una pista de la biblioteca, la base saca sus
//! filas de las sesiones por la cascada y un disparador las apunta en
//! `dj_replanificar` (V14): que la fila de la pista ya no exista es lo que
//! distingue un borrado de verdad de un archivo que no se puede abrir un rato
//! (un disco sin montar), que solo se salta al sonar y no cambia la sesión.
//!
//! **Qué se hace.** Para cada hueco se busca una sustituta entre las candidatas
//! de la biblioteca: que no esté ya en la sesión, que no sea del mismo artista
//! que sus vecinas y que pase bien desde la anterior y hacia la siguiente
//! ([`transiciones::planificar`]). Si ninguna llega al mínimo, el hueco se queda
//! sin rellenar y se apunta la degradación: llenar un sitio con cualquier
//! canción estropea más la sesión que acortarla. Un hueco en lo ya escuchado no
//! se rellena. Después se reinterpretan las transiciones afectadas y se pone al
//! día la playlist de la sesión (y con ella su revisión, que el teléfono ve).

use std::collections::HashSet;

use rusqlite::params;

use super::planificador::{self, Candidata};
use super::transiciones;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Lo mínimo que una sustituta tiene que sumar entre sus dos transiciones,
/// de media: por debajo, el hueco suena peor relleno que vacío.
const MINIMO: f64 = 0.55;
/// Candidatas que se miran: las primeras de la biblioteca por su puntuación de
/// carga, de sobra para encontrar una vecina compatible.
const CANDIDATAS: usize = 1500;

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la reparación de una sesión");
        NsError::StorageFailure
    })
}

/// Lo que se hizo con una sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reparada {
    pub sesion: i64,
    pub sustituidas: u32,
    pub sin_sustituta: u32,
}

/// Repara las sesiones con huecos apuntados. Devuelve lo hecho en cada una.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn atender(db: &BaseDeDatos) -> NsResult<Vec<Reparada>> {
    let huecos: Vec<(i64, u32)> = {
        let conn = db.conexion()?;
        let mut s = bd(conn.prepare(
            "SELECT sesion_id, posicion FROM dj_replanificar ORDER BY sesion_id, posicion",
        ))?;
        let v = bd(s.query_map([], |f| Ok((f.get(0)?, f.get(1)?))))?;
        bd(v.collect::<rusqlite::Result<Vec<_>>>())?
    };
    if huecos.is_empty() {
        return Ok(Vec::new());
    }
    let pool = planificador::cargar(db, CANDIDATAS, &[], false)?;
    let mut hechas = Vec::new();
    let mut sesiones: Vec<i64> = huecos.iter().map(|h| h.0).collect();
    sesiones.dedup();
    for sesion in sesiones {
        let posiciones: Vec<u32> = huecos
            .iter()
            .filter(|h| h.0 == sesion)
            .map(|h| h.1)
            .collect();
        hechas.push(reparar(db, sesion, &posiciones, &pool)?);
    }
    Ok(hechas)
}

/// Una pista de la sesión con su estado.
struct Fila {
    posicion: u32,
    pista_id: i64,
    escuchada: bool,
}

fn reparar(
    db: &BaseDeDatos,
    sesion: i64,
    huecos: &[u32],
    pool: &[Candidata],
) -> NsResult<Reparada> {
    let s = super::sesiones::una(db, sesion)?;
    let filas: Vec<Fila> = {
        let conn = db.conexion()?;
        let mut q = bd(conn.prepare(
            "SELECT posicion, pista_id, estado <> 'planificada' FROM dj_sesion_pistas
             WHERE sesion_id = ?1 ORDER BY posicion",
        ))?;
        let v = bd(q.query_map([sesion], |f| {
            Ok(Fila {
                posicion: f.get(0)?,
                pista_id: f.get(1)?,
                escuchada: f.get(2)?,
            })
        }))?;
        bd(v.collect::<rusqlite::Result<Vec<_>>>())?
    };
    let estilo = s
        .as_ref()
        .and_then(|s| serde_json::from_str::<super::intencion::Intencion>(&s.intencion).ok())
        .map_or_else(
            || "smooth".to_owned(),
            |i| transiciones::estilo(&i.estilo_transicion),
        );
    let en_sesion: HashSet<i64> = filas.iter().map(|f| f.pista_id).collect();
    let por_id = |id: i64| pool.iter().find(|c| c.id == id);
    let mut usadas: HashSet<i64> = HashSet::new();
    let mut sustituciones: Vec<(u32, &Candidata, f64)> = Vec::new();
    let mut sin = 0u32;
    // Lo que ya sonó (o se saltó) delante del hueco: ahí no se rellena.
    let ultima_oida = filas
        .iter()
        .filter(|f| f.escuchada)
        .map(|f| f.posicion)
        .max();
    for &p in huecos {
        if s.is_none() || ultima_oida.is_some_and(|u| p < u) {
            continue;
        }
        let antes = filas
            .iter()
            .rev()
            .find(|f| f.posicion < p)
            .and_then(|f| por_id(f.pista_id));
        let despues = filas
            .iter()
            .find(|f| f.posicion > p)
            .and_then(|f| por_id(f.pista_id));
        let mut mejor: Option<(&Candidata, f64)> = None;
        for c in pool {
            if en_sesion.contains(&c.id) || usadas.contains(&c.id) {
                continue;
            }
            let mismo_artista = [antes, despues]
                .into_iter()
                .flatten()
                .any(|v| v.artista_id.is_some() && v.artista_id == c.artista_id);
            if mismo_artista {
                continue;
            }
            let mut suma = 0.0;
            let mut n = 0.0;
            if let Some(a) = antes {
                suma += transiciones::planificar(a, c, &estilo).puntuacion;
                n += 1.0;
            }
            if let Some(b) = despues {
                suma += transiciones::planificar(c, b, &estilo).puntuacion;
                n += 1.0;
            }
            let media = if n > 0.0 { suma / n } else { 0.5 };
            if mejor.is_none_or(|m| media > m.1) {
                mejor = Some((c, media));
            }
        }
        match mejor {
            Some((c, m)) if m >= MINIMO => {
                usadas.insert(c.id);
                sustituciones.push((p, c, m));
            }
            _ => sin += 1,
        }
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (p, c, m) in &sustituciones {
        let antes = filas
            .iter()
            .rev()
            .find(|f| f.posicion < *p)
            .and_then(|f| por_id(f.pista_id));
        let t = antes.map_or_else(
            || serde_json::json!({}),
            |a| transiciones::planificar(a, c, &estilo).a_json(),
        );
        bd(tx.execute(
            "INSERT OR REPLACE INTO dj_sesion_pistas (sesion_id, posicion, pista_id, puntuacion,
                 puntuacion_transicion, razones, transicion)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![
                sesion,
                p,
                c.id,
                m,
                serde_json::json!(["sustituta de una pista borrada"]).to_string(),
                t.to_string()
            ],
        ))?;
        // La transición hacia la siguiente también cambia.
        if let Some(sig) = filas.iter().find(|f| f.posicion > *p) {
            if let Some(b) = por_id(sig.pista_id) {
                let t = transiciones::planificar(c, b, &estilo);
                bd(tx.execute(
                    "UPDATE dj_sesion_pistas SET transicion = ?3, puntuacion_transicion = ?4
                     WHERE sesion_id = ?1 AND posicion = ?2",
                    params![sesion, sig.posicion, t.a_json().to_string(), t.puntuacion],
                ))?;
            }
        }
    }
    bd(tx.execute(
        "INSERT INTO dj_eventos (sesion_id, tipo, datos) VALUES (?1, 'feedback', ?2)",
        params![
            sesion,
            serde_json::json!({
                "accion": "replanificada",
                "sustituidas": sustituciones.len(),
                "sin_sustituta": sin,
            })
            .to_string()
        ],
    ))?;
    bd(tx.execute("DELETE FROM dj_replanificar WHERE sesion_id = ?1", [sesion]))?;
    super::sesiones::sincronizar_playlist_en(&tx, sesion)?;
    bd(tx.commit())?;
    // Las transiciones desde el primer hueco, de nuevo.
    if let Some(&p) = huecos.iter().min() {
        if s.is_some() {
            super::interprete::interpretar_sesion(db, sesion, p.saturating_sub(1))?;
        }
    }
    tracing::info!(
        sesion,
        sustituidas = sustituciones.len(),
        sin_sustituta = sin,
        "sesión del DJ reparada tras un borrado"
    );
    Ok(Reparada {
        sesion,
        sustituidas: sustituciones.len() as u32,
        sin_sustituta: sin,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::dj::embeddings::Determinista;
    use crate::dj::servicio::{Dj, Inicio};

    fn biblioteca() -> BaseDeDatos {
        let db = BaseDeDatos::en_memoria().unwrap();
        let conn = db.conexion().unwrap();
        for id in 1..=12i64 {
            conn.execute(
                "INSERT INTO artistas (id, nombre, clave) VALUES (?1, ?2, ?2)",
                params![id, format!("artista {id}")],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO pistas (id, artista_id, titulo, artista_nombre, genero, duracion_seg, ruta)
                 VALUES (?1, ?1, ?2, ?3, 'house', 240, ?4)",
                params![id, format!("t{id}"), format!("artista {id}"), format!("{id}.mp3")],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO rasgos (pista_id, version, bpm, tonalidad, modo, energia, bailabilidad, para_fiesta)
                 VALUES (?1, 'v', ?2, 'A', 'minor', 0.7, 0.8, 0.8)",
                params![id, 122.0 + (id % 4) as f64],
            )
            .unwrap();
        }
        drop(conn);
        db
    }

    #[test]
    fn borrar_una_pista_de_una_sesion_la_sustituye_y_pone_al_dia_su_playlist() {
        let db = biblioteca();
        let mut d = Dj::new(db.clone(), Box::new(|| Box::new(Determinista)));
        let Inicio::Lista { id: s } = d.iniciar("house para bailar", 20, Some(4), None).unwrap()
        else {
            panic!("sin sesión");
        };
        let playlist = d.guardar_como_playlist("").unwrap();
        let antes = super::super::sesiones::pistas(&db, s).unwrap();
        assert!(antes.len() >= 3, "{}", antes.len());
        let revision = super::super::sesiones::una(&db, s)
            .unwrap()
            .unwrap()
            .revision;
        let borrada = antes[1].clone();
        db.conexion()
            .unwrap()
            .execute("DELETE FROM pistas WHERE id = ?1", [borrada.pista_id])
            .unwrap();
        let r = atender(&db).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].sustituidas + r[0].sin_sustituta, 1);
        let despues = super::super::sesiones::pistas(&db, s).unwrap();
        assert!(despues.iter().all(|p| p.pista_id != borrada.pista_id));
        if r[0].sustituidas == 1 {
            let nueva = despues
                .iter()
                .find(|p| p.posicion == borrada.posicion)
                .unwrap();
            assert!(antes.iter().all(|p| p.pista_id != nueva.pista_id));
        }
        // La playlist sigue a la sesión, sin duplicarse, y la revisión sube.
        let ids: Vec<i64> = despues.iter().map(|p| p.pista_id).collect();
        assert_eq!(crate::playlists::ids(&db, playlist).unwrap(), ids);
        assert!(
            super::super::sesiones::una(&db, s)
                .unwrap()
                .unwrap()
                .revision
                > revision
        );
        // La cola queda vacía: no se repara dos veces.
        assert!(atender(&db).unwrap().is_empty());
    }
}
