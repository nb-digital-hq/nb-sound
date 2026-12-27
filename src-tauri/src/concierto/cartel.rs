//! El cartel: quién toca, qué canciones y en qué orden.
//!
//! Cada actuación tiene el arco de un concierto de verdad: abre fuerte, afloja
//! hacia la mitad con las más tranquilas, vuelve a subir y cierra con las que más
//! se escuchan, la última como bis.

use std::collections::HashSet;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::caracter::{self, Caracter, Indicios, Profundo};
use super::{bd, Escenario};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};

/// Artistas en un cartel. Cota.
pub const MAX_ACTOS: usize = 5;
/// Canciones en un cartel. Cota.
pub const MAX_CANCIONES: usize = 2_000;
/// Artistas que se ofrecen de una vez; a los demás se llega buscando.
pub const MAX_ARTISTAS: u32 = 1_000;
const MINUTOS: std::ops::RangeInclusive<u32> = 1..=30_000;
/// Las duraciones que se ofrecen, en minutos, si hay música para ellas.
const BLOQUES: [u32; 7] = [30, 60, 90, 120, 180, 240, 360];
/// Lo que tiene que sobrar para que un bloque sea distinto de tocarlo todo, en minutos.
const HOLGURA_MIN: u32 = 5;
/// Lo que se va entre canción y canción, y al cambiar de artista.
const ENTRE_SEG: f64 = 8.0;
const CAMBIO_SEG: f64 = 25.0;
/// Las que se miran de cada artista.
const CANDIDATAS: i64 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum PapelCancion {
    Apertura,
    Cuerpo,
    Balada,
    Cierre,
    Bis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CancionConcierto {
    #[ts(type = "number")]
    pub pista_id: i64,
    pub titulo: String,
    pub duracion_seg: f64,
    pub papel: PapelCancion,
    /// De 0 a 1.
    pub energia: f32,
    /// Cómo la recibe el público.
    #[serde(default)]
    pub caracter: Caracter,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Acto {
    #[ts(type = "number")]
    pub artista_id: i64,
    pub artista: String,
    /// Abre para el resto.
    pub telonero: bool,
    pub escenario: Escenario,
    /// Cuándo empieza, en minutos desde que se abre el concierto.
    pub minuto: u32,
    /// Cota: [`MAX_CANCIONES`] entre todos los actos.
    pub canciones: Vec<CancionConcierto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cartel {
    /// Cota: [`MAX_ACTOS`].
    pub actos: Vec<Acto>,
    pub duracion_seg: f64,
}

/// Un artista con música para un concierto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ArtistaConcierto {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub canciones: u32,
}

#[derive(Debug, Clone)]
struct Candidata {
    id: i64,
    titulo: String,
    duracion: f64,
    energia: f32,
    caracter: Caracter,
    /// Se sabe por el análisis profundo, no solo por lo fuerte que suena.
    conocida: bool,
    /// Cuánto la quiere la persona.
    aprecio: f64,
}

/// El título sin apellidos («en vivo», «remix»): una canción no se toca dos veces.
fn raiz(titulo: &str) -> String {
    let corte = titulo
        .find(['(', '['])
        .filter(|i| *i > 0)
        .unwrap_or(titulo.len());
    let corto = titulo[..corte].split(" - ").next().unwrap_or_default();
    corto
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn candidatas(db: &BaseDeDatos, artista: i64) -> NsResult<(String, Vec<Candidata>)> {
    let conn = db.conexion()?;
    let nombre: String = conn
        .query_row(
            "SELECT nombre FROM artistas WHERE id = ?1",
            [artista],
            |f| f.get(0),
        )
        .map_err(|_| NsError::FileNotFound)?;
    let mut s = bd(conn.prepare(
        "SELECT p.id, p.titulo, p.duracion_seg, coalesce(r.energia, 0.5), p.favorita, p.reproducciones,
                coalesce(p.genero, ''), r.energia, r.ataques_por_seg,
                a.relajada, a.fiesta, a.bailable, a.agresiva, a.etiquetas
         FROM pistas p
         LEFT JOIN rasgos r ON r.pista_id = p.id
         LEFT JOIN analisis_profundo a ON a.pista_id = p.id
         WHERE p.artista_id = ?1 AND p.estado = 'biblioteca'
           AND p.duracion_seg BETWEEN 60 AND 900
           AND NOT EXISTS (SELECT 1 FROM versiones v WHERE v.pista_id = p.id)
         ORDER BY p.favorita DESC, p.reproducciones DESC, p.id
         LIMIT ?2",
    ))?;
    let filas = bd(s.query_map(params![artista, CANDIDATAS], |f| {
        let favorita: bool = f.get(4)?;
        let veces: f64 = f.get::<_, i64>(5)? as f64;
        let titulo: String = f.get(1)?;
        let genero: String = f.get(6)?;
        let profundo = Profundo::de_fila(f, 9)?;
        Ok(Candidata {
            id: f.get(0)?,
            conocida: profundo.is_some(),
            caracter: caracter::de(&Indicios {
                titulo: &titulo,
                genero: &genero,
                profundo,
                energia: f.get(7)?,
                ataques_por_seg: f.get(8)?,
            }),
            titulo,
            duracion: f.get(2)?,
            energia: f.get::<_, f64>(3)? as f32,
            aprecio: veces.ln_1p() + if favorita { 1.5 } else { 0.0 },
        })
    }))?;
    let mut vistas = HashSet::new();
    let v = bd(filas.collect::<Result<Vec<_>, _>>())?
        .into_iter()
        .filter(|c| vistas.insert(raiz(&c.titulo)))
        .collect();
    Ok((nombre, v))
}

/// Elige las que caben en `segundos` y las pone en orden.
fn arco(mut v: Vec<Candidata>, segundos: f64) -> Vec<CancionConcierto> {
    v.sort_by(|a, b| b.aprecio.total_cmp(&a.aprecio).then(a.id.cmp(&b.id)));
    let mut lleva = 0.0;
    let mut elegidas = Vec::new();
    for c in v {
        let suya = c.duracion + ENTRE_SEG;
        // Una canción siempre cabe; pasarse un poco es mejor que quedarse corto.
        if !elegidas.is_empty() && lleva + suya * 0.5 > segundos {
            continue;
        }
        lleva += suya;
        elegidas.push(c);
    }
    let n = elegidas.len();
    // Las dos más queridas cierran: la primera de todas es el bis.
    let bis = (n >= 5).then(|| elegidas.remove(0));
    let cierre = (n >= 3).then(|| elegidas.remove(0));
    // De las más movidas a las más tranquilas, por fuerte que suene una guitarra sola.
    let empuja = |c: &Candidata| c.energia - if c.caracter.tranquila() { 1.0 } else { 0.0 };
    elegidas.sort_by(|a, b| empuja(b).total_cmp(&empuja(a)));
    let apertura = (n >= 2 && !elegidas.is_empty()).then(|| elegidas.remove(0));
    // Baladas, solo si de verdad son más tranquilas que el resto.
    let media = elegidas.iter().map(|c| c.energia).sum::<f32>() / elegidas.len().max(1) as f32;
    let cuantas = (n / 5).max(usize::from(n >= 4));
    let mut baladas = Vec::new();
    let lenta = |c: &Candidata| c.caracter.tranquila() || !c.conocida && c.energia < media - 0.04;
    while baladas.len() < cuantas && elegidas.last().is_some_and(lenta) {
        baladas.extend(elegidas.pop());
    }
    // El resto se reparte: antes de las baladas va bajando; después, subiendo.
    let (mut antes, mut despues) = (Vec::new(), Vec::new());
    for (i, c) in elegidas.into_iter().enumerate() {
        if i % 2 == 0 {
            despues.push(c);
        } else {
            antes.push(c);
        }
    }
    despues.reverse();
    let con = |papel| {
        move |c: Candidata| CancionConcierto {
            pista_id: c.id,
            titulo: c.titulo,
            duracion_seg: c.duracion,
            papel,
            energia: c.energia.clamp(0.0, 1.0),
            caracter: c.caracter,
        }
    };
    apertura
        .into_iter()
        .map(con(PapelCancion::Apertura))
        .chain(antes.into_iter().map(con(PapelCancion::Cuerpo)))
        .chain(baladas.into_iter().map(con(PapelCancion::Balada)))
        .chain(despues.into_iter().map(con(PapelCancion::Cuerpo)))
        .chain(cierre.into_iter().map(con(PapelCancion::Cierre)))
        .chain(bis.into_iter().map(con(PapelCancion::Bis)))
        .collect()
}

fn dura(canciones: &[CancionConcierto]) -> f64 {
    canciones.iter().map(|c| c.duracion_seg + ENTRE_SEG).sum()
}

/// Pone las horas y la duración: hace falta tras armarlo y tras cambiarlo.
fn cuadrar(c: &mut Cartel) {
    let mut t = 0.0;
    for a in &mut c.actos {
        a.minuto = (t / 60.0) as u32;
        t += dura(&a.canciones) + CAMBIO_SEG;
    }
    c.duracion_seg = t - if c.actos.is_empty() { 0.0 } else { CAMBIO_SEG };
}

/// Lo que duraría un cartel con todas las canciones de estos artistas, en segundos.
fn todo(gente: &[f64]) -> f64 {
    gente.iter().sum::<f64>() + CAMBIO_SEG * gente.len().saturating_sub(1) as f64
}

fn dura_candidatas(v: &[Candidata]) -> f64 {
    v.iter().map(|c| c.duracion + ENTRE_SEG).sum()
}

fn minutos_de(segundos: f64) -> u32 {
    (segundos / 60.0).ceil() as u32
}

fn bloques(total_min: u32) -> Vec<u32> {
    BLOQUES
        .into_iter()
        .filter(|b| b + HOLGURA_MIN <= total_min)
        .chain((total_min > 0).then_some(total_min))
        .collect()
}

/// Cuánto puede durar un concierto de estos artistas, en minutos y de menos a más. Lo
/// último es tocar todas sus canciones; vacío si no tienen ninguna que sirva.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con demasiados; [`NsError::FileNotFound`].
pub fn duraciones(db: &BaseDeDatos, artistas: &[i64]) -> NsResult<Vec<u32>> {
    if artistas.len() > MAX_ACTOS {
        return Err(NsError::InvalidInput);
    }
    let mut suyas = Vec::new();
    for id in artistas {
        let s = dura_candidatas(&candidatas(db, *id)?.1);
        if s > 0.0 {
            suyas.push(s);
        }
    }
    Ok(bloques(minutos_de(todo(&suyas))))
}

/// Reparte el tiempo de un festival: crece hacia el último, y lo que a alguien no le
/// da para llenar pasa a los demás.
fn repartir(tienen: &[f64], segundos: f64) -> Vec<f64> {
    let mut suyo = vec![0.0; tienen.len()];
    let mut libres: Vec<usize> = (0..tienen.len()).collect();
    let mut quedan = segundos;
    loop {
        let pesos: f64 = libres.iter().map(|i| *i as f64 + 2.0).sum();
        let parte = |i: usize| quedan * (i as f64 + 2.0) / pesos;
        let (llenos, resto): (Vec<usize>, Vec<usize>) =
            libres.iter().partition(|i| tienen[**i] <= parte(**i));
        if llenos.is_empty() {
            for i in resto {
                suyo[i] = parte(i);
            }
            return suyo;
        }
        for i in &llenos {
            suyo[*i] = f64::INFINITY;
            quedan -= tienen[*i];
        }
        if resto.is_empty() {
            return suyo;
        }
        libres = resto;
    }
}

/// Un escenario al azar distinto del de antes.
fn al_azar(semilla: &mut u64, antes: Option<Escenario>) -> Escenario {
    let hay: Vec<Escenario> = [Escenario::Club, Escenario::Teatro, Escenario::Estadio]
        .into_iter()
        .filter(|e| Some(*e) != antes)
        .collect();
    hay[(crate::radio::reloj::splitmix64(semilla) % hay.len() as u64) as usize]
}

/// Arma un cartel. Con varios artistas es un festival: toca antes quien menos se
/// escucha y el tiempo crece hacia el último. Con `escenario` vacío, cada actuación va
/// en uno al azar que sale de `semilla`.
///
/// # Errors
///
/// [`NsError::InvalidInput`] fuera de las cotas; [`NsError::FileNotFound`] si
/// ninguno tiene canciones.
pub fn armar(
    db: &BaseDeDatos,
    artistas: &[i64],
    minutos: u32,
    escenario: Option<Escenario>,
    semilla: u32,
) -> NsResult<Cartel> {
    let distintos: HashSet<_> = artistas.iter().collect();
    if artistas.is_empty()
        || artistas.len() > MAX_ACTOS
        || distintos.len() != artistas.len()
        || !MINUTOS.contains(&minutos)
    {
        return Err(NsError::InvalidInput);
    }
    let mut gente = Vec::new();
    for id in artistas {
        let (nombre, v) = candidatas(db, *id)?;
        if !v.is_empty() {
            let tiron: f64 = v.iter().map(|c| c.aprecio).sum();
            gente.push((*id, nombre, v, tiron));
        }
    }
    if gente.is_empty() {
        return Err(NsError::FileNotFound);
    }
    gente.sort_by(|a, b| a.3.total_cmp(&b.3));
    let n = gente.len();
    let tienen: Vec<f64> = gente.iter().map(|g| dura_candidatas(&g.2)).collect();
    let cambios = CAMBIO_SEG * (n - 1) as f64;
    let segundos = if minutos >= minutos_de(todo(&tienen)) {
        f64::INFINITY
    } else {
        (f64::from(minutos) * 60.0 - cambios).max(60.0)
    };
    let suyos = repartir(&tienen, segundos);
    let mut azar = u64::from(semilla);
    let mut antes = None;
    let mut quedan = MAX_CANCIONES;
    let mut c = Cartel {
        actos: Vec::new(),
        duracion_seg: 0.0,
    };
    for (i, (artista_id, artista, v, _)) in gente.into_iter().enumerate() {
        let donde = escenario.unwrap_or_else(|| al_azar(&mut azar, antes));
        antes = Some(donde);
        let mut canciones = arco(v, suyos[i]);
        canciones.truncate(quedan);
        quedan -= canciones.len();
        c.actos.push(Acto {
            artista_id,
            artista,
            telonero: n > 1 && i == 0,
            escenario: donde,
            minuto: 0,
            canciones,
        });
    }
    c.actos.retain(|a| !a.canciones.is_empty());
    cuadrar(&mut c);
    Ok(c)
}

/// Comprueba un cartel que la persona ha cambiado y vuelve a cuadrar sus horas.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si está vacío, se pasa de las cotas o trae canciones
/// que no están en la biblioteca.
pub fn revisar(db: &BaseDeDatos, mut c: Cartel) -> NsResult<Cartel> {
    c.actos.retain(|a| !a.canciones.is_empty());
    let n: usize = c.actos.iter().map(|a| a.canciones.len()).sum();
    if n == 0 || n > MAX_CANCIONES || c.actos.len() > MAX_ACTOS {
        return Err(NsError::InvalidInput);
    }
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare("SELECT coalesce(duracion_seg, 0) FROM pistas WHERE id = ?1"))?;
    for x in c.actos.iter_mut().flat_map(|a| &mut a.canciones) {
        x.duracion_seg = s
            .query_row([x.pista_id], |f| f.get(0))
            .map_err(|_| NsError::InvalidInput)?;
        x.energia = if x.energia.is_finite() {
            x.energia.clamp(0.0, 1.0)
        } else {
            0.5
        };
    }
    drop(s);
    cuadrar(&mut c);
    Ok(c)
}

/// Los artistas de la biblioteca, aunque solo tengan una canción, de los que más se
/// escuchan a los que menos. Cota: `limite`, como mucho [`MAX_ARTISTAS`].
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn artistas(db: &BaseDeDatos, busca: &str, limite: u32) -> NsResult<Vec<ArtistaConcierto>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT a.id, a.nombre, count(*) n
         FROM artistas a JOIN pistas p ON p.artista_id = a.id
         WHERE p.estado = 'biblioteca' AND p.duracion_seg BETWEEN 60 AND 900
           AND (?1 = '' OR instr(lower(a.nombre), lower(?1)) > 0)
         GROUP BY a.id
         ORDER BY sum(p.reproducciones + 3 * p.favorita) DESC, n DESC, a.nombre
         LIMIT ?2",
    ))?;
    let filas = bd(
        s.query_map(params![busca.trim(), limite.min(MAX_ARTISTAS)], |f| {
            Ok(ArtistaConcierto {
                id: f.get(0)?,
                nombre: f.get(1)?,
                canciones: f.get(2)?,
            })
        }),
    )?;
    bd(filas.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: i64, energia: f32, aprecio: f64) -> Candidata {
        Candidata {
            id,
            titulo: format!("Canción {id}"),
            duracion: 200.0,
            energia,
            caracter: Caracter::Animada,
            conocida: false,
            aprecio,
        }
    }

    #[test]
    fn el_arco_abre_fuerte_afloja_y_cierra_con_las_mas_queridas() {
        let v: Vec<_> = (0..12)
            .map(|i| c(i, (i as f32 * 0.37).fract(), f64::from(12 - i as i32)))
            .collect();
        let r = arco(v, 12.0 * 208.0);
        assert_eq!(r.len(), 12);
        assert_eq!(r[0].papel, PapelCancion::Apertura);
        assert_eq!((r[11].pista_id, r[11].papel), (0, PapelCancion::Bis));
        assert_eq!((r[10].pista_id, r[10].papel), (1, PapelCancion::Cierre));
        let baladas: Vec<_> = r
            .iter()
            .enumerate()
            .filter(|(_, x)| x.papel == PapelCancion::Balada)
            .collect();
        assert_eq!(baladas.len(), 2);
        assert!(baladas.iter().all(|(i, _)| (3..9).contains(i)), "{r:?}");
        let tope = r[1..10].iter().map(|x| x.energia).fold(0.0, f32::max);
        assert!(r[0].energia >= tope);
        let mut ids: Vec<_> = r.iter().map(|x| x.pista_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 12, "ninguna se repite");
    }

    #[test]
    fn son_baladas_las_tranquilas_y_no_las_que_suenan_flojo() {
        let mut v: Vec<_> = (0..12)
            .map(|i| c(i, 0.8, f64::from(12 - i as i32)))
            .collect();
        for x in &mut v {
            x.conocida = true;
        }
        // Una para bailar que suena flojo, y una de guitarra sola grabada muy fuerte.
        v[6].energia = 0.3;
        v[7].energia = 0.95;
        v[7].caracter = Caracter::Intima;
        let r = arco(v, 12.0 * 208.0);
        let baladas: Vec<_> = r
            .iter()
            .filter(|x| x.papel == PapelCancion::Balada)
            .map(|x| x.pista_id)
            .collect();
        assert_eq!(baladas, [7]);
        assert_ne!(r[0].pista_id, 7);
    }

    #[test]
    fn pocas_canciones_tambien_hacen_concierto() {
        for n in 1..6 {
            let r = arco((0..n).map(|i| c(i, 0.5, 1.0)).collect(), 9_999.0);
            assert_eq!(r.len(), n as usize);
        }
    }

    #[test]
    fn una_cancion_y_su_version_en_vivo_son_la_misma() {
        assert_eq!(raiz("Mi Canción (En vivo)"), raiz("mi canción"));
        assert_eq!(raiz("Uno - Remastered"), raiz("Uno"));
        assert_ne!(raiz("(Intro)"), "");
    }

    #[test]
    fn se_ofrece_lo_que_hay_y_lo_ultimo_es_todo() {
        assert_eq!(bloques(0), Vec::<u32>::new());
        assert_eq!(bloques(12), [12]);
        assert_eq!(bloques(62), [30, 62]);
        assert_eq!(bloques(65), [30, 60, 65]);
        assert_eq!(bloques(700), [30, 60, 90, 120, 180, 240, 360, 700]);
    }

    #[test]
    fn el_tiempo_que_a_alguien_le_sobra_pasa_a_los_demas() {
        let r = repartir(&[300.0, 9_000.0, 9_000.0], 3_900.0);
        assert!(r[0].is_infinite());
        assert!((r[1] + r[2] - 3_600.0).abs() < 1.0 && r[2] > r[1], "{r:?}");
        assert!(repartir(&[1.0, 2.0], f64::INFINITY)
            .iter()
            .all(|x| x.is_infinite()));
    }

    #[test]
    fn un_festival_reparte_tiempo_escenarios_y_horas() {
        let dir = std::env::temp_dir().join(format!("ns-cartel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = BaseDeDatos::abrir(&dir.join("a.sqlite")).unwrap();
        let conn = db.conexion().unwrap();
        for a in 1..=3 {
            conn.execute(
                "INSERT INTO artistas (id, nombre, clave) VALUES (?1, 'A' || ?1, 'a' || ?1)",
                [a],
            )
            .unwrap();
            for k in 0..20 {
                conn.execute(
                    "INSERT INTO pistas (titulo, artista_id, artista_nombre, ruta, duracion_seg, reproducciones)
                     VALUES ('T' || ?2, ?1, 'A', ?1 || '-' || ?2, 180, ?1 * 5)",
                    [a, k],
                )
                .unwrap();
            }
        }
        conn.execute_batch(
            "INSERT INTO artistas (id, nombre, clave) VALUES (4, 'Una sola', 'una sola');
             INSERT INTO pistas (titulo, artista_id, artista_nombre, ruta, duracion_seg)
                VALUES ('U', 4, 'Una sola', 'u', 180);",
        )
        .unwrap();
        drop(conn);
        let sola = artistas(&db, "sola", 10).unwrap();
        assert_eq!((sola.len(), sola[0].canciones), (1, 1));
        let k = armar(&db, &[4], duraciones(&db, &[4]).unwrap()[0], None, 1).unwrap();
        assert_eq!(k.actos[0].canciones.len(), 1);
        assert_eq!(duraciones(&db, &[1]).unwrap(), [30, 63]);
        assert_eq!(duraciones(&db, &[]).unwrap(), Vec::<u32>::new());
        assert_eq!(*duraciones(&db, &[1, 2, 3]).unwrap().last().unwrap(), 189);
        let k = armar(&db, &[1, 2, 3], 189, None, 1).unwrap();
        assert_eq!(k.actos.iter().map(|a| a.canciones.len()).sum::<usize>(), 60);
        let k = armar(&db, &[3, 1, 2], 90, None, 7).unwrap();
        assert_eq!(
            k.actos.iter().map(|a| a.artista_id).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert!(k.actos[0].telonero && !k.actos[2].telonero);
        assert!(k.actos.windows(2).all(|a| a[0].escenario != a[1].escenario));
        let solo = |s| armar(&db, &[1], 30, None, s).unwrap().actos[0].escenario;
        assert!((0..20).any(|s| solo(s) != solo(0)), "el azar cambia");
        assert_eq!(solo(5), solo(5));
        let puesto = armar(&db, &[1, 2], 60, Some(Escenario::Club), 3).unwrap();
        assert!(puesto.actos.iter().all(|a| a.escenario == Escenario::Club));
        assert!(k.actos[2].canciones.len() > k.actos[0].canciones.len());
        assert!(k.actos[1].minuto > 0 && k.actos[2].minuto > k.actos[1].minuto);
        assert!((k.duracion_seg / 60.0 - 90.0).abs() < 8.0);
        let mut otro = k.clone();
        otro.actos[0].canciones.clear();
        assert_eq!(revisar(&db, otro).unwrap().actos.len(), 2);
        let mut malo = k;
        malo.actos[0].canciones[0].pista_id = 9_999;
        assert_eq!(revisar(&db, malo), Err(NsError::InvalidInput));
        assert_eq!(armar(&db, &[1, 1], 60, None, 0), Err(NsError::InvalidInput));
        assert_eq!(artistas(&db, "", 10).unwrap()[0].id, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
