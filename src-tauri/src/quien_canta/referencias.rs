//! De quién es cada voz: se compara con otras canciones de la biblioteca en las que
//! ya se sabe quién canta (ADR-028).
//!
//! Sirven las canciones de una sola voz con letra a tiempo, que dice cuándo se canta, y
//! los trozos que la persona ya corrigió en otras. Se escucha la canción tal cual, sin
//! separarla: medido el 2026-12-27 con 30 canciones y 16 voces, la propia se parece más
//! que otra cualquiera en el 98,9 % de los casos.
//!
//! Lo que se saca vive en memoria mientras se usa. No se escribe ni sale del equipo.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use rusqlite::params;

use super::{analisis, bd, Modelo, OrigenVoces, MAX_PERSONAS, UNA_VOZ};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::estudio::versiones::Versiones;
use crate::karaoke;
use crate::letras;

/// Canciones que se escuchan de cada persona: con más, apenas mejora.
const CANCIONES: usize = 3;
/// Candidatas que se miran para dar con ellas.
const CANDIDATAS: i64 = 12;
/// Segundos que se escuchan de cada canción.
const SEGUNDOS: usize = 16;
/// Con menos, no se reconoce a nadie.
const MIN_SEGUNDOS: usize = 6;
/// Personas de las que se recuerda cómo suenan. Cota.
const MAX_RECORDADAS: usize = 64;
/// A partir de aquí es esa persona, aunque ya tenga otra voz: la misma a media voz y a
/// pleno pulmón sale a veces como dos. Entre personas distintas llegan 8 de 450.
const ES: f32 = 0.65;
/// Dos voces de una canción que se parecen tanto son la misma persona, si una de ellas ya
/// se reconoció. Dos personas distintas en un dúo no pasaron de 0,65.
const GEMELAS: f32 = 0.68;
/// Por debajo de esto no es ella: es lo que se parecen dos personas cualesquiera.
const NO_ES: f32 = 0.35;

/// Cómo suena cada persona; `None` si no hay de dónde aprenderlo.
static RECORDADAS: Mutex<Option<HashMap<String, Option<Vec<f32>>>>> = Mutex::new(None);

/// Olvida cómo suena todo el mundo: al acabar, o si cambió de dónde se aprende.
pub fn olvidar() {
    *RECORDADAS.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

fn clave(nombre: &str) -> String {
    nombre.to_lowercase()
}

/// `n` segundos repartidos por toda la lista.
fn repartidos(mut s: Vec<usize>, n: usize) -> Vec<usize> {
    s.sort_unstable();
    s.dedup();
    if s.len() <= n {
        return s;
    }
    (0..n).map(|i| s[(2 * i + 1) * s.len() / (2 * n)]).collect()
}

/// Los segundos en que se canta, por la letra: el siguiente al comienzo de cada línea.
fn cantados(db: &BaseDeDatos, pista: i64) -> NsResult<Vec<usize>> {
    Ok(letras::de_pista(db, pista)?
        .sincronizada
        .iter()
        .filter(|l| l.texto.chars().any(char::is_alphabetic))
        .map(|l| l.ms as usize / 1_000 + 1)
        .collect())
}

/// Lo que canta a solas en una canción ya averiguada.
fn a_solas(db: &BaseDeDatos, pista: i64, nombre: &str) -> NsResult<Vec<usize>> {
    let Some(q) = super::leer(db, pista)?.filter(|q| q.origen != OrigenVoces::Voz) else {
        return Ok(Vec::new());
    };
    let Some(i) = q.personas.iter().position(|p| clave(p) == clave(nombre)) else {
        return Ok(Vec::new());
    };
    Ok(q.partes
        .iter()
        .filter(|p| p.quienes[..] == [i as u8])
        // Los bordes de cada parte pueden ser de otra persona.
        .flat_map(|p| p.desde_ms as usize / 1_000 + 1..p.hasta_ms as usize / 1_000)
        .collect())
}

/// Dónde escuchar a una persona fuera de `pista`: canciones y segundos.
fn donde(db: &BaseDeDatos, pista: i64, nombre: &str) -> NsResult<Vec<(i64, Vec<usize>)>> {
    let ids: Vec<(i64, bool)> = {
        let conn = db.conexion()?;
        // Lo corregido por la persona va antes. Las demás, salteadas, para no quedarse
        // con un solo disco. Las versiones de Estudio cambian el tono: no valen.
        let mut c = bd(conn.prepare(&format!(
            "SELECT p.id, q.pista_id IS NOT NULL FROM pistas p
               LEFT JOIN quien_canta q ON q.pista_id = p.id AND q.origen <> 'voz'
              WHERE p.id <> ?1 AND p.estado = 'biblioteca'
                AND EXISTS (SELECT 1 FROM creditos c WHERE c.pista_id = p.id
                             AND c.papel IN ('interprete', 'voz') AND c.nombre = ?2 COLLATE NOCASE)
                AND NOT EXISTS (SELECT 1 FROM versiones v WHERE v.pista_id = p.id)
                AND (q.pista_id IS NOT NULL OR ({UNA_VOZ}
                     AND EXISTS (SELECT 1 FROM letras l
                                  WHERE l.pista_id = p.id AND l.sincronizadas <> '')))
              ORDER BY q.pista_id IS NULL, (p.id * 7919) % 1009, p.id
              LIMIT ?3"
        )))?;
        let filas = bd(c.query_map(params![pista, nombre, CANDIDATAS], |f| {
            Ok((f.get(0)?, f.get(1)?))
        }))?;
        bd(filas.collect())?
    };
    let mut r = Vec::new();
    for (id, sabida) in ids {
        let s = if sabida {
            a_solas(db, id, nombre)?
        } else {
            cantados(db, id)?
        };
        let s = repartidos(s, SEGUNDOS);
        if s.len() >= MIN_SEGUNDOS {
            r.push((id, s));
        }
        if r.len() == CANCIONES {
            break;
        }
    }
    Ok(r)
}

/// Cómo suena una persona, si hay de dónde aprenderlo.
fn aprender(
    db: &BaseDeDatos,
    versiones: &Versiones,
    modelo: &mut Modelo,
    pista: i64,
    nombre: &str,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Option<Vec<f32>>> {
    let mut huellas = Vec::new();
    for (id, segundos) in donde(db, pista, nombre)? {
        if !seguir(1.0) {
            return Err(NsError::Cancelled);
        }
        // Una canción que no se puede leer no estropea a las demás.
        let Ok((izq, der)) = versiones.mezcla_de(id) else {
            continue;
        };
        let m: Vec<f32> = izq.iter().zip(&der).map(|(a, b)| (a + b) * 0.5).collect();
        let m = karaoke::remuestrear_a(&m, &m, karaoke::TASA, analisis::TASA)?.0;
        huellas.extend(analisis::huella_en(&m, &segundos, |t| {
            if seguir(1.0) {
                modelo.huella(t)
            } else {
                Err(NsError::Cancelled)
            }
        })?);
    }
    Ok(analisis::media(&huellas))
}

/// Cómo suena cada uno de `nombres`, en su orden.
pub(super) fn de(
    db: &BaseDeDatos,
    versiones: &Versiones,
    modelo: &mut Modelo,
    pista: i64,
    nombres: &[String],
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Vec<Option<Vec<f32>>>> {
    let mut r = Vec::new();
    for n in nombres.iter().take(MAX_PERSONAS) {
        let k = clave(n);
        let sabida = RECORDADAS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .and_then(|m| m.get(&k).cloned());
        if let Some(h) = sabida {
            r.push(h);
            continue;
        }
        let h = aprender(db, versiones, modelo, pista, n, seguir)?;
        let mut guarda = RECORDADAS.lock().unwrap_or_else(PoisonError::into_inner);
        let m = guarda.get_or_insert_default();
        if m.len() >= MAX_RECORDADAS {
            m.clear();
        }
        m.insert(k, h.clone());
        drop(guarda);
        r.push(h);
    }
    Ok(r)
}

/// De quién es cada voz: la posición de su nombre en `suenan`. Las voces van de más a
/// menos presentes.
///
/// Primero, las que se reconocen sin duda y las que suenan igual que ellas; luego, las que más se parecen a alguien que
/// aún no tiene voz; y lo que quede, por el orden de los créditos, empezando por
/// quienes no se sabe cómo suenan.
pub(super) fn asignar(voces: &[Vec<f32>], suenan: &[Option<Vec<f32>>]) -> Vec<Option<usize>> {
    let mut de: Vec<Option<usize>> = vec![None; voces.len()];
    let mut pares: Vec<(f32, usize, usize)> = Vec::new();
    for (v, h) in voces.iter().enumerate() {
        for (n, s) in suenan.iter().enumerate() {
            if let Some(s) = s {
                pares.push((analisis::por(h, s), v, n));
            }
        }
    }
    pares.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (p, v, n) in &pares {
        if *p >= ES && de[*v].is_none() {
            de[*v] = Some(*n);
        }
    }
    let firmes = de.clone();
    for (p, v, n) in &pares {
        let gemela =
            |w: usize| firmes[w] == Some(*n) && analisis::por(&voces[*v], &voces[w]) >= GEMELAS;
        if *p >= NO_ES && de[*v].is_none() && (0..voces.len()).any(gemela) {
            de[*v] = Some(*n);
        }
    }
    for (p, v, n) in &pares {
        if *p >= NO_ES && de[*v].is_none() && !de.contains(&Some(*n)) {
            de[*v] = Some(*n);
        }
    }
    let mut quedan: Vec<usize> = (0..suenan.len())
        .filter(|n| !de.contains(&Some(*n)))
        .collect();
    quedan.sort_by_key(|n| suenan[*n].is_some());
    let mut quedan = quedan.into_iter();
    for d in de.iter_mut().filter(|d| d.is_none()) {
        *d = quedan.next();
    }
    de
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_nombre_va_a_la_voz_que_se_parece_aunque_cante_menos() {
        let (ana, beto) = (vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0]);
        let otra = vec![0.0, 0.0, 1.0];
        let voces = [beto.clone(), ana.clone()];
        let sabe = [Some(ana.clone()), Some(beto.clone())];
        assert_eq!(asignar(&voces, &sabe), [Some(1), Some(0)]);
        // Con una de las dos basta: la otra voz es de quien queda.
        assert_eq!(
            asignar(&voces, &[Some(ana.clone()), None]),
            [Some(1), Some(0)]
        );
        // Sin saber de nadie, por el orden de los créditos.
        assert_eq!(asignar(&voces, &[None, None]), [Some(0), Some(1)]);
        // Una persona que sale como dos voces es una sola.
        let casi = vec![0.9, 0.0, 0.435_889_9];
        assert_eq!(
            asignar(&[casi, ana.clone()], &[None, Some(ana.clone())]),
            [Some(1), Some(1)]
        );
        // También si a una de las dos no se la reconoce, pero suenan igual.
        let (lejos, cerca) = (vec![0.6, 0.8, 0.0], vec![0.8, 0.6, 0.0]);
        assert_eq!(
            asignar(&[lejos, cerca], &[None, Some(ana.clone())]),
            [Some(1), Some(1)]
        );
        // Quien no se parece a nadie se queda con quien no se conoce.
        assert_eq!(
            asignar(&[otra, beto], &[Some(ana), None]),
            [Some(1), Some(0)]
        );
    }

    #[test]
    fn se_aprende_de_canciones_de_una_voz_y_de_lo_corregido() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let lrc: String = (0..30)
            .map(|i| format!("[00:{:02}.00]palabra\n", i * 2))
            .collect();
        db.conexion()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO pistas (id, titulo, ruta, duracion_seg) VALUES
                    (1, 'la que se mira', '1.mp3', 90), (2, 'sola', '2.mp3', 90),
                    (3, 'sola sin letra', '3.mp3', 90), (4, 'a dos sin corregir', '4.mp3', 90),
                    (5, 'a dos corregida', '5.mp3', 90), (6, 'sola acelerada', '6.mp3', 90);
                 INSERT INTO creditos (pista_id, orden, papel, nombre, origen) VALUES
                    (1, 0, 'interprete', 'Ana', 'etiqueta'), (1, 1, 'interprete', 'Beto', 'etiqueta'),
                    (2, 0, 'interprete', 'ana', 'etiqueta'), (3, 0, 'interprete', 'Ana', 'etiqueta'),
                    (4, 0, 'interprete', 'Ana', 'etiqueta'), (4, 1, 'interprete', 'Beto', 'etiqueta'),
                    (5, 0, 'interprete', 'Ana', 'etiqueta'), (5, 1, 'interprete', 'Beto', 'etiqueta'),
                    (6, 0, 'interprete', 'Ana', 'etiqueta');
                 INSERT INTO versiones (pista_id, origen_id, nombre, receta) VALUES (6, 2, 'v', '{{}}');
                 INSERT INTO letras (pista_id, sincronizadas)
                    SELECT id, '{lrc}' FROM pistas WHERE id <> 3;"
            ))
            .unwrap();
        let parte = |desde_ms, hasta_ms, quienes: &[u8]| super::super::ParteCantada {
            desde_ms,
            hasta_ms,
            quienes: quienes.to_vec(),
        };
        super::super::corregir(
            &db,
            5,
            vec!["Beto".into(), "Ana".into()],
            vec![
                parte(0, 10_000, &[0]),
                parte(10_000, 20_000, &[0, 1]),
                parte(20_000, 40_000, &[1]),
            ],
        )
        .unwrap();
        let ana = donde(&db, 1, "Ana").unwrap();
        assert_eq!(ana.iter().map(|x| x.0).collect::<Vec<_>>(), [5, 2]);
        assert!(ana[0].1.iter().all(|s| (21..40).contains(s)));
        assert_eq!(ana[1].1.len(), SEGUNDOS);
        let beto = donde(&db, 1, "Beto").unwrap();
        assert_eq!(beto, [(5, (1..10).collect())]);
        assert!(donde(&db, 5, "Beto").unwrap().is_empty());
    }
}
