//! Quién canta cada parte de una canción (ADR-028).
//!
//! Tres fuentes, de más a menos segura: lo que marca la persona, lo que dice la
//! propia letra («[Coro: Ana]») y lo que se distingue en la voz separada
//! ([`analisis`]). Los nombres salen de los créditos, y de quién es cada voz, de otras
//! canciones suyas ([`referencias`]).

pub mod analisis;
pub mod referencias;
mod resta;
pub mod servicio;

use std::path::Path;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agregados::{self, IdAgregado};
use crate::catalogo::creditos;
use crate::catalogo::texto::para_comparacion;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::estudio::versiones::Versiones;
use crate::inteligencia_lirica::{almacen, modelo::LineaTemporizada};
use crate::karaoke;
use crate::paths::Rutas;

const ARCHIVO: &str = "campplus.onnx";
/// Si cambia, lo que se reconoció por la voz se rehace.
const VERSION: i64 = 2;
/// Personas y partes de una canción. Cotas.
pub const MAX_PERSONAS: usize = 12;
pub const MAX_PARTES: usize = 2_000;
const MAX_NOMBRE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum OrigenVoces {
    /// Solo canta una persona: lo dicen los créditos y no hay nada que escuchar.
    Creditos,
    Letra,
    Voz,
    Usuario,
}

/// Un trozo de la canción y quiénes lo cantan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ParteCantada {
    pub desde_ms: u32,
    pub hasta_ms: u32,
    /// Posiciones en `personas`. Cota: [`MAX_PERSONAS`].
    pub quienes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct QuienCanta {
    /// Cota: [`MAX_PERSONAS`]. Un nombre vacío es una voz sin identificar.
    pub personas: Vec<String>,
    /// En orden. Cota: [`MAX_PARTES`].
    pub partes: Vec<ParteCantada>,
    pub origen: OrigenVoces,
    /// De 0 a 1.
    pub confianza: f32,
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|_| NsError::StorageFailure)
}

type FilaParte = (u32, u32, Vec<u8>);

/// Lo que se sabe de una canción.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn leer(db: &BaseDeDatos, pista: i64) -> NsResult<Option<QuienCanta>> {
    let fila: Option<(String, String, String, f64)> = bd(db
        .conexion()?
        .query_row(
            "SELECT personas, partes, origen, confianza FROM quien_canta WHERE pista_id = ?1",
            [pista],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .optional())?;
    let Some((personas, partes, origen, confianza)) = fila else {
        return Ok(None);
    };
    let origen = match origen.as_str() {
        "usuario" => OrigenVoces::Usuario,
        "letra" => OrigenVoces::Letra,
        _ => OrigenVoces::Voz,
    };
    let (Ok(personas), Ok(partes)) = (
        serde_json::from_str(&personas),
        serde_json::from_str::<Vec<FilaParte>>(&partes),
    ) else {
        return Ok(None);
    };
    Ok(Some(QuienCanta {
        personas,
        partes: partes
            .into_iter()
            .map(|(desde_ms, hasta_ms, quienes)| ParteCantada {
                desde_ms,
                hasta_ms,
                quienes,
            })
            .collect(),
        origen,
        confianza: confianza as f32,
    }))
}

/// Las que se reconocieron por la voz con un método anterior. Siguen valiendo hasta que
/// se rehagan.
fn anticuadas(db: &BaseDeDatos) -> NsResult<Vec<i64>> {
    let conn = db.conexion()?;
    let mut c = bd(conn.prepare(
        "SELECT pista_id FROM quien_canta WHERE origen = 'voz' AND version <> ?1 ORDER BY pista_id",
    ))?;
    let ids = bd(c.query_map([VERSION], |f| f.get(0)))?;
    bd(ids.collect())
}

/// Si los créditos de la pista `p` dicen que canta una sola persona, en SQL: el mismo
/// criterio que [`creditos::cantantes`].
const UNA_VOZ: &str = "(SELECT max(count(*) FILTER (WHERE c.papel = 'voz'),
        count(*) FILTER (WHERE c.papel = 'interprete'))
   FROM creditos c WHERE c.pista_id = p.id) = 1
  AND NOT EXISTS (SELECT 1 FROM letras_preparacion l
                   WHERE l.pista_id = p.id AND l.estado = 'instrumental')";

/// Si se sabe quién canta la pista `p`, en SQL: porque se averiguó o porque solo canta
/// una persona.
#[must_use]
pub fn se_sabe() -> String {
    format!("(EXISTS (SELECT 1 FROM quien_canta q WHERE q.pista_id = p.id) OR ({UNA_VOZ}))")
}

/// De cuántas canciones se sabe y cuántas, con el karaoke ya hecho, siguen sin
/// averiguar ni pedir.
fn cuentas(db: &BaseDeDatos) -> NsResult<(u32, u32)> {
    let sabe = se_sabe();
    bd(db.conexion()?.query_row(
        &format!(
            "SELECT count(*) FILTER (WHERE {sabe}),
                    count(*) FILTER (WHERE NOT {sabe}
                      AND EXISTS (SELECT 1 FROM stems k
                                   WHERE k.pista_id = p.id AND k.estado = 'lista')
                      AND (SELECT max(count(*) FILTER (WHERE c.papel = 'voz'),
                                      count(*) FILTER (WHERE c.papel = 'interprete'))
                             FROM creditos c WHERE c.pista_id = p.id) > 1
                      AND NOT EXISTS (SELECT 1 FROM cola_de_letra c
                                       WHERE c.pista_id = p.id AND c.tarea = 'voces'))
               FROM pistas p WHERE p.estado = 'biblioteca'"
        ),
        [],
        |f| Ok((f.get(0)?, f.get(1)?)),
    ))
}

/// Lo que se sabe de una canción, también cuando no hubo que averiguar nada: si solo
/// canta una persona, toda la canción es suya.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn saber(db: &BaseDeDatos, pista: i64) -> NsResult<Option<QuienCanta>> {
    if let Some(q) = leer(db, pista)? {
        return Ok(Some(q));
    }
    let dura: Option<f64> = bd(db
        .conexion()?
        .query_row(
            &format!(
                "SELECT coalesce(p.duracion_seg, 0) FROM pistas p WHERE p.id = ?1 AND {UNA_VOZ}"
            ),
            [pista],
            |f| f.get(0),
        )
        .optional())?;
    let Some(dura) = dura else {
        return Ok(None);
    };
    Ok(Some(QuienCanta {
        personas: creditos::cantantes(db, pista)?,
        partes: vec![ParteCantada {
            desde_ms: 0,
            hasta_ms: ((dura * 1_000.0) as u32).max(1),
            quienes: vec![0],
        }],
        origen: OrigenVoces::Creditos,
        confianza: 1.0,
    }))
}

fn guardar(db: &BaseDeDatos, pista: i64, q: &QuienCanta) -> NsResult<()> {
    let filas: Vec<FilaParte> = q
        .partes
        .iter()
        .map(|p| (p.desde_ms, p.hasta_ms, p.quienes.clone()))
        .collect();
    let json = |r: serde_json::Result<String>| r.map_err(|_| NsError::Internal);
    let personas = json(serde_json::to_string(&q.personas))?;
    let partes = json(serde_json::to_string(&filas))?;
    let origen = match q.origen {
        OrigenVoces::Creditos | OrigenVoces::Letra => "letra",
        OrigenVoces::Voz => "voz",
        OrigenVoces::Usuario => "usuario",
    };
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    // Lo automático nunca pisa lo que marcó la persona.
    bd(tx.execute(
        "INSERT INTO quien_canta (pista_id, personas, partes, origen, confianza, version)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (pista_id) DO UPDATE SET personas = excluded.personas,
            partes = excluded.partes, origen = excluded.origen,
            confianza = excluded.confianza, version = excluded.version
          WHERE quien_canta.origen <> 'usuario' OR excluded.origen = 'usuario'",
        params![
            pista,
            personas,
            partes,
            origen,
            f64::from(q.confianza.clamp(0.0, 1.0)),
            VERSION
        ],
    ))?;
    bd(tx.commit())
}

/// Lo que marca la persona. Sin personas, se olvida y se podrá volver a calcular.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si algo se sale de sus cotas; [`NsError::StorageFailure`].
pub fn corregir(
    db: &BaseDeDatos,
    pista: i64,
    personas: Vec<String>,
    mut partes: Vec<ParteCantada>,
) -> NsResult<()> {
    if personas.is_empty() {
        let mut conn = db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        bd(tx.execute("DELETE FROM quien_canta WHERE pista_id = ?1", [pista]))?;
        return bd(tx.commit());
    }
    let mal = |p: &ParteCantada| {
        p.hasta_ms <= p.desde_ms
            || p.quienes.len() > MAX_PERSONAS
            || p.quienes.iter().any(|q| usize::from(*q) >= personas.len())
    };
    if personas.len() > MAX_PERSONAS
        || personas.iter().any(|n| n.chars().count() > MAX_NOMBRE)
        || partes.len() > MAX_PARTES
        || partes.iter().any(mal)
    {
        return Err(NsError::InvalidInput);
    }
    partes.sort_by_key(|p| p.desde_ms);
    // Lo corregido enseña cómo suena cada quien.
    referencias::olvidar();
    guardar(
        db,
        pista,
        &QuienCanta {
            personas,
            partes,
            origen: OrigenVoces::Usuario,
            confianza: 1.0,
        },
    )
}

/// Une las líneas seguidas de las mismas personas.
fn unir(lineas: impl IntoIterator<Item = ParteCantada>) -> Vec<ParteCantada> {
    let mut partes: Vec<ParteCantada> = Vec::new();
    for l in lineas {
        match partes.last_mut() {
            Some(p) if p.quienes == l.quienes && l.desde_ms <= p.hasta_ms + 1_500 => {
                p.hasta_ms = p.hasta_ms.max(l.hasta_ms);
            }
            _ => partes.push(l),
        }
    }
    partes
}

/// Quiénes canta lo que sigue a una cabecera: `[Coro: Ana & Beto]`.
fn de_cabecera(linea: &str, personas: &[String]) -> Option<Vec<u8>> {
    let dentro = linea.trim().strip_prefix('[')?.strip_suffix(']')?;
    let (_, nombres) = dentro.split_once(':')?;
    let nombres = para_comparacion(nombres);
    let quienes: Vec<u8> = personas
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let p = para_comparacion(p);
            !p.is_empty() && nombres.contains(&p)
        })
        .map(|(i, _)| i as u8)
        .collect();
    (!quienes.is_empty()).then_some(quienes)
}

/// Lo que dice la propia letra, si trae cabeceras con nombres: cada línea cantada
/// se busca en la letra con tiempos, en orden.
#[must_use]
pub fn de_letra(
    plana: &str,
    lineas: &[LineaTemporizada],
    personas: &[String],
) -> Vec<ParteCantada> {
    let clave = |l: &LineaTemporizada| {
        let t: Vec<&str> = l.palabras.iter().map(|p| p.texto.as_str()).collect();
        para_comparacion(&t.join(" "))
    };
    let claves: Vec<String> = lineas.iter().map(clave).collect();
    let mut ahora: Option<Vec<u8>> = None;
    let mut desde = 0;
    let mut partes = Vec::new();
    for l in plana.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if l.starts_with('[') && l.ends_with(']') {
            ahora = de_cabecera(l, personas);
            continue;
        }
        let k = para_comparacion(l);
        let Some(i) = (desde..claves.len()).find(|i| claves[*i] == k) else {
            continue;
        };
        desde = i + 1;
        if let (Some(q), Some(a), Some(b)) = (&ahora, lineas[i].inicio_ms, lineas[i].fin_ms) {
            partes.push(ParteCantada {
                desde_ms: a,
                hasta_ms: b.max(a + 1),
                quienes: q.clone(),
            });
        }
    }
    unir(partes)
}

/// De la voz de cada segundo a partes: por líneas si hay letra con tiempos, y si no,
/// por los propios segundos.
fn partes_de(r: &analisis::Reparto, lineas: &[LineaTemporizada]) -> Vec<ParteCantada> {
    let con_tiempo: Vec<ParteCantada> = lineas
        .iter()
        .filter_map(|l| {
            let (a, b) = (l.inicio_ms?, l.fin_ms?);
            // El silencio tras la última palabra no es de la línea.
            let b = l.palabras.iter().rev().find_map(|p| p.fin_ms).unwrap_or(b);
            let b = b.max(a + 1);
            let q = analisis::de_linea(r, f64::from(a) / 1e3, f64::from(b) / 1e3);
            (!q.is_empty()).then(|| ParteCantada {
                desde_ms: a,
                hasta_ms: b,
                quienes: q.into_iter().map(|v| v as u8).collect(),
            })
        })
        .collect();
    if !con_tiempo.is_empty() {
        return unir(con_tiempo);
    }
    unir(r.segundos.iter().enumerate().filter_map(|(s, v)| {
        Some(ParteCantada {
            desde_ms: s as u32 * 1_000,
            hasta_ms: (s as u32 + 1) * 1_000,
            quienes: vec![(*v)? as u8],
        })
    }))
}

/// Las personas, con quienes más cantan delante, y a cuál corresponde cada voz.
/// `de` dice el nombre de cada voz ([`referencias::asignar`]).
fn repartir_nombres(nombres: &[String], de: &[Option<usize>]) -> (Vec<String>, Vec<u8>) {
    let mut orden: Vec<Option<usize>> = Vec::new();
    let voces = de
        .iter()
        .map(|d| {
            let ya = orden.iter().position(|o| d.is_some() && o == d);
            ya.unwrap_or_else(|| {
                orden.push(*d);
                orden.len() - 1
            }) as u8
        })
        .collect();
    let sin_voz: Vec<Option<usize>> = (0..nombres.len())
        .map(Some)
        .filter(|n| !orden.contains(n))
        .collect();
    orden.extend(sin_voz);
    let personas = orden
        .into_iter()
        .take(MAX_PERSONAS)
        .map(|n| n.and_then(|n| nombres.get(n).cloned()).unwrap_or_default())
        .collect();
    (personas, voces)
}

/// Las partes por persona, cuando dos voces resultan ser de la misma.
fn por_persona(partes: Vec<ParteCantada>, voces: &[u8]) -> Vec<ParteCantada> {
    unir(partes.into_iter().map(|mut p| {
        let mut quienes: Vec<u8> = Vec::new();
        for v in &p.quienes {
            let q = voces.get(usize::from(*v)).copied().unwrap_or(*v);
            if !quienes.contains(&q) {
                quienes.push(q);
            }
        }
        p.quienes = quienes;
        p
    }))
}

struct Modelo(ort::session::Session);

impl Modelo {
    fn abrir(dir: &Path) -> NsResult<Self> {
        let sesion = ort::session::Session::builder(crate::onnx::entorno()?)
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_threads(2)
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_op_spinning(false)
            .map_err(|_| NsError::ComponentUnavailable)?
            .commit_from_file(dir.join(ARCHIVO))
            .map_err(|_| NsError::ComponentUnavailable)?;
        Ok(Self(sesion))
    }

    fn huella(&mut self, tramas: &[f32]) -> NsResult<Vec<f32>> {
        let n = tramas.len() / analisis::BANDAS;
        let t = ort::value::Tensor::from_array(([1, n, analisis::BANDAS], tramas.to_vec()))
            .map_err(|_| NsError::Internal)?;
        let salidas = self.0.run(ort::inputs![t]).map_err(|_| NsError::Internal)?;
        let (_, v) = salidas[0]
            .try_extract_tensor::<f32>()
            .map_err(|_| NsError::Internal)?;
        Ok(v.to_vec())
    }
}

/// La mezcla menos su karaoke, si está hecho.
fn voz_del_karaoke(
    db: &BaseDeDatos,
    rutas: &Rutas,
    pista: i64,
    mezcla: &karaoke::Estereo,
) -> Option<Vec<f32>> {
    let relativa: String = db
        .conexion()
        .ok()?
        .query_row(
            "SELECT instrumental FROM stems
              WHERE pista_id = ?1 AND estado = 'lista' AND instrumental IS NOT NULL",
            [pista],
            |f| f.get(0),
        )
        .optional()
        .ok()??;
    let ruta = crate::security::resolve_within(&rutas.stems(), Path::new(&relativa)).ok()?;
    resta::voz(mezcla, &karaoke::cargar(&ruta).ok()?)
}

/// La voz sola, a la tasa del modelo: de lo ya separado, del karaoke ya hecho o, con
/// `separar`, separándola ahora.
fn voz_de(
    db: &BaseDeDatos,
    rutas: &Rutas,
    versiones: &Versiones,
    pista: i64,
    separar: bool,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Option<Vec<f32>>> {
    let mezcla = versiones.mezcla_de(pista)?;
    let mono = |s: &crate::karaoke::Estereo| -> Vec<f32> {
        s.0.iter().zip(&s.1).map(|(a, b)| (a + b) * 0.5).collect()
    };
    let m = if let Some(s) = versiones.pistas_guardadas(pista, &mezcla) {
        mono(&s[3])
    } else if let Some(v) = voz_del_karaoke(db, rutas, pista, &mezcla) {
        v
    } else if separar {
        // La cola del karaoke puede estar separando esta misma: al acabar su turno
        // sirve la suya, y no se separa dos veces.
        drop(karaoke::turno());
        match voz_del_karaoke(db, rutas, pista, &mezcla) {
            Some(v) => v,
            None => mono(&versiones.pistas_de(pista, seguir)?.1[3]),
        }
    } else {
        return Ok(None);
    };
    karaoke::remuestrear_a(&m, &m, karaoke::TASA, analisis::TASA).map(|v| Some(v.0))
}

/// Averigua quién canta cada parte y lo guarda. Vuelve con lo que haya si ya se
/// sabía. `separar` permite separar la canción si aún no lo está.
///
/// Con una sola persona en los créditos no hace falta escuchar nada.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] sin el agregado; [`NsError::Cancelled`]; los de
/// la lectura y la separación.
pub fn averiguar(
    db: &BaseDeDatos,
    rutas: &Rutas,
    versiones: &Versiones,
    pista: i64,
    separar: bool,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Option<QuienCanta>> {
    if let Some(q) = leer(db, pista)? {
        if q.origen != OrigenVoces::Voz || !anticuadas(db)?.contains(&pista) {
            return Ok(Some(q));
        }
    }
    let nombres = creditos::cantantes(db, pista)?;
    let lineas = almacen::de_pista(db, pista)?.map_or_else(Vec::new, |l| l.lineas);
    if nombres.len() < 2 {
        return Ok(None);
    }
    let plana: Option<String> = bd(db
        .conexion()?
        .query_row(
            "SELECT planas FROM letras WHERE pista_id = ?1",
            [pista],
            |f| f.get(0),
        )
        .optional())?
    .flatten();
    let escritas = plana.map_or_else(Vec::new, |p| de_letra(&p, &lineas, &nombres));
    let q = if escritas.is_empty() {
        let dir = agregados::carpeta(rutas, IdAgregado::Voces);
        if agregados::instalado(rutas, IdAgregado::Voces).is_none() || !dir.join(ARCHIVO).is_file()
        {
            return Err(NsError::ComponentUnavailable);
        }
        let Some(voz) = voz_de(db, rutas, versiones, pista, separar, seguir)? else {
            return Ok(None);
        };
        let mut modelo = Modelo::abrir(&dir)?;
        let r = analisis::repartir(&voz, nombres.len(), |t| {
            if seguir(1.0) {
                modelo.huella(t)
            } else {
                Err(NsError::Cancelled)
            }
        })?;
        let suenan = referencias::de(db, versiones, &mut modelo, pista, &nombres, seguir)?;
        let de = referencias::asignar(&r.huellas, &suenan);
        let (personas, voces) = repartir_nombres(&nombres, &de);
        QuienCanta {
            personas,
            partes: por_persona(partes_de(&r, &lineas), &voces),
            origen: OrigenVoces::Voz,
            confianza: r.confianza,
        }
    } else {
        QuienCanta {
            personas: nombres,
            partes: escritas,
            origen: OrigenVoces::Letra,
            confianza: 1.0,
        }
    };
    guardar(db, pista, &q)?;
    leer(db, pista)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inteligencia_lirica::modelo::desde_lrc;
    use crate::letras::LineaLetra;

    fn letra() -> Vec<LineaTemporizada> {
        let l = |ms, t: &str| LineaLetra {
            ms,
            texto: t.into(),
        };
        desde_lrc(
            &[
                l(1_000, "uno dos"),
                l(3_000, "tres"),
                l(5_000, "uno dos"),
                l(8_000, "fin"),
            ],
            10_000,
        )
    }

    #[test]
    fn la_letra_con_nombres_dice_quien_canta() {
        let gente = ["Ana".to_owned(), "Beto".to_owned()];
        let p = de_letra(
            "[Verso: Ana]\nUno, dos\ntres\n[Coro: Ana & Beto]\nUno dos\n[Puente]\nfin",
            &letra(),
            &gente,
        );
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].desde_ms, p[0].hasta_ms), (1_000, 5_000));
        assert_eq!(
            (&p[0].quienes[..], &p[1].quienes[..]),
            (&[0][..], &[0, 1][..])
        );
        assert!(de_letra("uno dos\ntres", &letra(), &gente).is_empty());
    }

    #[test]
    fn el_reparto_por_voz_se_pega_a_las_lineas() {
        let r = analisis::Reparto {
            segundos: vec![
                None,
                Some(0),
                Some(0),
                Some(0),
                None,
                Some(1),
                Some(1),
                None,
                Some(1),
            ],
            voces: 2,
            confianza: 0.6,
            huellas: Vec::new(),
        };
        let p = partes_de(&r, &letra());
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].quienes[0], p[1].quienes[0]), (0, 1));
        assert_eq!((p[1].desde_ms, p[1].hasta_ms), (5_000, 10_000));
        assert_eq!(partes_de(&r, &[]).len(), 2);
    }

    #[test]
    fn dos_voces_de_la_misma_persona_se_juntan() {
        let gente = ["Ana", "Beto", "Eva"].map(str::to_owned);
        let (personas, voces) = repartir_nombres(&gente, &[Some(1), Some(0), Some(1)]);
        assert_eq!(personas, ["Beto", "Ana", "Eva"]);
        assert_eq!(voces, [0, 1, 0]);
        let parte = |a, quienes: &[u8]| ParteCantada {
            desde_ms: a,
            hasta_ms: a + 1_000,
            quienes: quienes.to_vec(),
        };
        let p = por_persona(
            vec![parte(0, &[0]), parte(1_000, &[2, 0]), parte(2_000, &[1])],
            &voces,
        );
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].hasta_ms, &p[0].quienes[..]), (2_000, &[0][..]));
        assert_eq!(p[1].quienes, [1]);
    }

    #[test]
    fn con_una_sola_voz_en_los_creditos_ya_se_sabe() {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, titulo, ruta, duracion_seg) VALUES
                    (1, 'sola', '1.mp3', 90), (2, 'a dos', '2.mp3', 90),
                    (3, 'sin datos', '3.mp3', 90), (4, 'sin voz', '4.mp3', 90);
                 INSERT INTO creditos (pista_id, orden, papel, nombre, origen) VALUES
                    (1, 0, 'interprete', 'Ana', 'etiqueta'), (1, 1, 'produccion', 'Eva', 'etiqueta'),
                    (2, 0, 'interprete', 'Ana', 'etiqueta'), (2, 1, 'interprete', 'Beto', 'etiqueta'),
                    (4, 0, 'interprete', 'Ana', 'etiqueta');
                 INSERT INTO letras_preparacion (pista_id, estado) VALUES (4, 'instrumental');",
            )
            .unwrap();
        let q = saber(&db, 1).unwrap().unwrap();
        assert_eq!(q.personas, ["Ana"]);
        assert_eq!(q.origen, OrigenVoces::Creditos);
        assert_eq!((q.partes[0].desde_ms, q.partes[0].hasta_ms), (0, 90_000));
        for id in 2..=4 {
            assert_eq!(saber(&db, id).unwrap(), None, "{id}");
        }
        assert_eq!(cuentas(&db), Ok((1, 0)));
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO stems (pista_id, estado, instrumental) VALUES
                    (1, 'lista', 'a'), (2, 'lista', 'b'), (3, 'lista', 'c')",
            )
            .unwrap();
        assert_eq!(cuentas(&db), Ok((1, 1)), "solo la que cantan dos");
        crate::cola_de_letra::pedir(&db, crate::cola_de_letra::Tarea::Voces, &[2], "", false)
            .unwrap();
        assert_eq!(cuentas(&db), Ok((1, 0)), "ya está pedida");
    }

    /// Cuánto se parece lo que se averigua restando el karaoke a lo que sale de la voz
    /// separada. `NB_RESTA`: líneas `mezcla|karaoke|voz|cantantes`; `NB_RESTA_MODELO`:
    /// la carpeta del modelo; `NB_RESTA_ORT`: ONNX Runtime.
    #[test]
    #[ignore = "necesita canciones reales y el modelo"]
    fn medir_la_resta_contra_la_voz_separada() {
        let v = |c: &str| std::env::var(c).unwrap();
        crate::onnx::fijar_ruta(Path::new(&v("NB_RESTA_ORT")));
        let mut modelo = Modelo::abrir(Path::new(&v("NB_RESTA_MODELO"))).unwrap();
        for l in v("NB_RESTA").lines() {
            let c: Vec<&str> = l.split('|').collect();
            let [mezcla, ins, real] =
                [c[0], c[1], c[2]].map(|r| karaoke::cargar(Path::new(r)).unwrap());
            let t = std::time::Instant::now();
            let Some(x) = resta::voz(&mezcla, &ins) else {
                println!("{}: no se pudo restar", c[1]);
                continue;
            };
            let resta_s = t.elapsed().as_secs_f32();
            let real: Vec<f32> = real
                .0
                .iter()
                .zip(&real.1)
                .map(|(a, b)| (a + b) * 0.5)
                .collect();
            let (mut senal, mut error) = (0f64, 0f64);
            for (a, b) in real.iter().zip(&x) {
                senal += f64::from(a * a);
                error += f64::from((a - b) * (a - b));
            }
            let mut de = |x: &[f32]| {
                let y = karaoke::remuestrear_a(x, x, karaoke::TASA, analisis::TASA)
                    .unwrap()
                    .0;
                analisis::repartir(&y, c[3].parse().unwrap(), |t| modelo.huella(t)).unwrap()
            };
            let (a, t) = (de(&real), std::time::Instant::now());
            let b = de(&x);
            let modelo_s = t.elapsed().as_secs_f32();
            let ambos: Vec<_> = a
                .segundos
                .iter()
                .zip(&b.segundos)
                .filter(|(p, q)| p.is_some() && q.is_some())
                .collect();
            // El número de cada voz puede salir cambiado: vale el mejor emparejamiento.
            let iguales: usize = (0..a.voces)
                .map(|k| {
                    (0..b.voces)
                        .map(|j| {
                            ambos
                                .iter()
                                .filter(|(p, q)| **p == Some(k) && **q == Some(j))
                                .count()
                        })
                        .max()
                        .unwrap_or(0)
                })
                .sum();
            println!(
                "{}: señal/ruido {:.1} dB, voces {}/{}, coinciden {}/{}, restar {resta_s:.1} s, modelo {modelo_s:.1} s",
                c[1].rsplit('/').next().unwrap(), 10.0 * (senal / error.max(1e-12)).log10(), a.voces, b.voces, iguales, ambos.len()
            );
        }
    }

    #[test]
    fn lo_que_marca_la_persona_manda() {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO pistas (id, titulo, ruta) VALUES (1, 'a', 'a.mp3')",
                [],
            )
            .unwrap();
        let parte = |q: Vec<u8>| ParteCantada {
            desde_ms: 0,
            hasta_ms: 10,
            quienes: q,
        };
        corregir(&db, 1, vec!["Ana".into()], vec![parte(vec![0])]).unwrap();
        let auto = QuienCanta {
            personas: vec!["X".into()],
            partes: vec![],
            origen: OrigenVoces::Voz,
            confianza: 0.5,
        };
        guardar(&db, 1, &auto).unwrap();
        let q = leer(&db, 1).unwrap().unwrap();
        assert_eq!(
            (q.personas[0].as_str(), q.origen),
            ("Ana", OrigenVoces::Usuario)
        );
        assert_eq!(
            corregir(&db, 1, vec!["Ana".into()], vec![parte(vec![1])]),
            Err(NsError::InvalidInput)
        );
        corregir(&db, 1, vec![], vec![]).unwrap();
        assert_eq!(leer(&db, 1).unwrap(), None);
    }
}
