//! El DJ conversacional (1.1): preguntas y órdenes en lenguaje natural sobre la
//! biblioteca local, con referencia a lo que suena.
//!
//! Lo determinista de siempre, sin modelos de lenguaje: se reconocen criterios
//! (género, año, década, artista, «lo mismo que esta», más o menos movido, lo
//! poco escuchado, las favoritas, una duración) y una forma (pregunta, cola o
//! arco de energía), y se responde con canciones de la biblioteca. Lo que no se
//! entiende se dice: la vista lo manda entonces al DJ de siempre.
//!
//! Ejemplos: «pon algo más movido pero del mismo año que esta», «arma un arco
//! que arranque lento y explote en 20 minutos», «¿qué canciones de salsa tengo
//! que casi nunca escucho?».

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::dj::ontologia;
use crate::error::{NsError, NsResult};

/// Cuántas canciones devuelve una pregunta, como mucho.
const MAX_CONSULTA: usize = 50;
/// Cuántas canciones tiene una cola sin duración pedida, como mucho.
const MAX_COLA: usize = 25;
/// La duración de un arco si no se dice.
const MINUTOS_ARCO_POR_DEFECTO: u32 = 30;
/// El tope de una duración pedida (una sesión larga del DJ).
const MAX_MINUTOS: u32 = 240;

/// La forma de lo pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum FormaPeticion {
    /// Una pregunta: se enseña la lista.
    Consulta,
    /// Una orden de poner música: se reproduce.
    Cola,
    /// Una subida o bajada de energía a lo largo de un tiempo.
    Arco,
    /// No se reconoció ningún criterio.
    Desconocida,
}

/// Hacia dónde va la energía.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Sentido {
    Sube,
    Baja,
}

/// Lo que se entendió, para enseñarlo (la vista lo pone en palabras).
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Entendido {
    /// El género tal como está en la biblioteca.
    pub genero: Option<String>,
    pub anio: Option<i32>,
    /// El primer año de una década pedida.
    pub decada: Option<i32>,
    /// Del mismo artista que lo que suena.
    pub mismo_artista: bool,
    /// Más (+1) o menos (-1) movido que lo que suena, o que la media.
    pub energia: Option<i8>,
    pub poco_escuchadas: bool,
    pub favoritas: bool,
    pub minutos: Option<u32>,
    pub sentido: Option<Sentido>,
    /// Se pidió algo «como esta» y no suena nada.
    pub falta_referencia: bool,
}

/// La respuesta al pedido.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct RespuestaConversacion {
    pub forma: FormaPeticion,
    pub entendido: Entendido,
    /// Cota: [`MAX_CONSULTA`] en una pregunta; en una cola o un arco, lo que
    /// cabe en la duración pedida (como mucho [`MAX_MINUTOS`]).
    #[ts(type = "number[]")]
    pub pistas: Vec<i64>,
}

/// Una canción de la biblioteca con lo que hace falta para elegir.
#[derive(Debug, Clone, PartialEq)]
struct Candidata {
    id: i64,
    anio: Option<i32>,
    genero: Option<String>,
    artista: Option<i64>,
    duracion: f64,
    reproducciones: i64,
    favorita: bool,
    energia: Option<f64>,
}

/// Lo que se sabe de lo que suena.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Referencia {
    id: i64,
    anio: Option<i32>,
    artista: Option<i64>,
    energia: Option<f64>,
}

fn alguna(texto: &str, frases: &[&str]) -> bool {
    frases.iter().any(|f| contiene(texto, f))
}

/// La frase como palabras enteras.
fn contiene(texto: &str, frase: &str) -> bool {
    let mut desde = 0;
    while let Some(i) = texto[desde..].find(frase) {
        let ini = desde + i;
        let fin = ini + frase.len();
        let antes = texto[..ini]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let despues = texto[fin..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if antes && despues {
            return true;
        }
        desde = ini + frase.len().max(1);
        if desde >= texto.len() {
            break;
        }
    }
    false
}

const PREGUNTAS: [&str; 14] = [
    "que",
    "cuales",
    "cuantas",
    "tengo",
    "what",
    "which",
    "do i have",
    "how many",
    "quais",
    "quantas",
    "tenho",
    "muestrame",
    "show me",
    "mostre",
];
const MISMO_ANIO: [&str; 6] = [
    "mismo ano",
    "mismo anio",
    "same year",
    "mesmo ano",
    "de ese ano",
    "from that year",
];
const MISMO_ARTISTA: [&str; 6] = [
    "mismo artista",
    "same artist",
    "mesmo artista",
    "mismo grupo",
    "same band",
    "mesma banda",
];
const MISMO_GENERO: [&str; 4] = ["mismo genero", "same genre", "mesmo genero", "mismo estilo"];
const MAS_MOVIDO: [&str; 12] = [
    "mas movido",
    "mas movida",
    "mas energia",
    "mas animado",
    "mas animada",
    "mas rapido",
    "more upbeat",
    "more energy",
    "faster",
    "mais animado",
    "mais agitado",
    "mais energia",
];
const MAS_TRANQUILO: [&str; 10] = [
    "mas tranquilo",
    "mas tranquila",
    "mas calmado",
    "mas suave",
    "calmer",
    "more chill",
    "softer",
    "mais calmo",
    "mais tranquilo",
    "mais suave",
];
const POCO_ESCUCHADAS: [&str; 18] = [
    "casi nunca",
    "nunca escucho",
    "poco escucho",
    "escucho poco",
    "olvidadas",
    "olvidados",
    "rarely",
    "never listen",
    "barely listen",
    "forgotten",
    "quase nunca",
    "nunca escuto",
    "escuto pouco",
    "esquecidas",
    "esquecidos",
    "menos escuchadas",
    "least played",
    "menos ouvidas",
];
const FAVORITAS: [&str; 6] = [
    "favorita",
    "favoritas",
    "favorite",
    "favorites",
    "favourite",
    "favoritos",
];
const ARRANQUE_LENTO: [&str; 9] = [
    "arranque lento",
    "empiece lento",
    "empiece suave",
    "start slow",
    "starts slow",
    "comece lento",
    "comece devagar",
    "de menos a mas",
    "build up",
];
const SUBIDA: [&str; 10] = [
    "explote",
    "explota",
    "suba",
    "sube",
    "build",
    "peak",
    "exploda",
    "suba",
    "climax",
    "crescendo",
];
const BAJADA: [&str; 8] = [
    "termine tranquilo",
    "termine suave",
    "baje",
    "wind down",
    "cool down",
    "end calm",
    "termine calmo",
    "de mas a menos",
];

/// Un número en el texto seguido de «min…»: «en 20 minutos», «45 min».
fn minutos(texto: &str) -> Option<u32> {
    let palabras: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    palabras.windows(2).find_map(|w| {
        let n: u32 = w[0].parse().ok()?;
        w[1].starts_with("min").then_some(n.clamp(1, MAX_MINUTOS))
    })
}

/// Un año suelto (1950–2099) o una década («80s», «los 80», «anos 90»,
/// «1990s»).
fn anio_o_decada(texto: &str) -> (Option<i32>, Option<i32>) {
    let palabras: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    for (i, p) in palabras.iter().enumerate() {
        if let Some(d) = p.strip_suffix('s').and_then(|d| d.parse::<i32>().ok()) {
            if d >= 1900 && d % 10 == 0 {
                return (None, Some(d));
            }
            if (0..100).contains(&d) && d % 10 == 0 {
                return (None, Some(if d >= 30 { 1900 + d } else { 2000 + d }));
            }
        }
        let Ok(n) = p.parse::<i32>() else { continue };
        let previa = i.checked_sub(1).map(|k| palabras[k]);
        if (1950..2100).contains(&n) {
            return (Some(n), None);
        }
        if p.len() == 2
            && n % 10 == 0
            && matches!(
                previa,
                Some("los" | "anos" | "the" | "decada" | "dos" | "de")
            )
            && !palabras.get(i + 1).is_some_and(|s| s.starts_with("min"))
        {
            return (None, Some(if n >= 30 { 1900 + n } else { 2000 + n }));
        }
    }
    (None, None)
}

/// Un género de la biblioteca nombrado en el texto (el más largo gana:
/// «salsa romántica» antes que «salsa»).
fn genero_nombrado(texto: &str, generos: &[String]) -> Option<String> {
    generos
        .iter()
        .filter(|g| {
            let n = ontologia::normalizar(g);
            n.chars().count() >= 3 && contiene(texto, &n)
        })
        .max_by_key(|g| g.chars().count())
        .cloned()
}

/// Lo que se entiende del texto, sin mirar la biblioteca más que para sus
/// géneros. Público para las pruebas.
#[must_use]
pub fn entender(
    prompt: &str,
    generos: &[String],
    hay_referencia: bool,
) -> (FormaPeticion, Entendido, bool, bool) {
    let texto = ontologia::normalizar(prompt);
    let mut e = Entendido::default();
    let mismo_anio = alguna(&texto, &MISMO_ANIO);
    let mismo_genero = alguna(&texto, &MISMO_GENERO);
    e.mismo_artista = alguna(&texto, &MISMO_ARTISTA);
    if alguna(&texto, &MAS_MOVIDO) {
        e.energia = Some(1);
    } else if alguna(&texto, &MAS_TRANQUILO) {
        e.energia = Some(-1);
    }
    e.poco_escuchadas = alguna(&texto, &POCO_ESCUCHADAS);
    e.favoritas = alguna(&texto, &FAVORITAS);
    e.minutos = minutos(&texto);
    let (anio, decada) = anio_o_decada(&texto);
    e.anio = anio;
    e.decada = decada;
    e.genero = genero_nombrado(&texto, generos);
    if alguna(&texto, &ARRANQUE_LENTO) || (alguna(&texto, &SUBIDA) && e.minutos.is_some()) {
        e.sentido = Some(Sentido::Sube);
    } else if alguna(&texto, &BAJADA) {
        e.sentido = Some(Sentido::Baja);
    }
    let pide_referencia = mismo_anio || mismo_genero || e.mismo_artista;
    e.falta_referencia = pide_referencia && !hay_referencia;
    let algo = e.genero.is_some()
        || e.anio.is_some()
        || e.decada.is_some()
        || pide_referencia
        || e.energia.is_some()
        || e.poco_escuchadas
        || e.favoritas
        || e.sentido.is_some();
    let pregunta = prompt.trim_end().ends_with('?')
        || prompt.trim_start().starts_with('¿')
        || PREGUNTAS
            .iter()
            .any(|p| texto.starts_with(&format!("{p} ")));
    let forma = if !algo {
        FormaPeticion::Desconocida
    } else if e.sentido.is_some() {
        FormaPeticion::Arco
    } else if pregunta {
        FormaPeticion::Consulta
    } else {
        FormaPeticion::Cola
    };
    (forma, e, mismo_anio, mismo_genero)
}

fn candidatas(conn: &rusqlite::Connection) -> NsResult<Vec<Candidata>> {
    let almacen = |_| NsError::StorageFailure;
    let mut st = conn
        .prepare(
            "SELECT p.id, p.anio, p.genero, p.artista_id, COALESCE(p.duracion_seg, 0),
                p.reproducciones, p.favorita, r.energia
           FROM pistas p LEFT JOIN rasgos r ON r.pista_id = p.id
          WHERE p.estado = 'biblioteca'
          ORDER BY p.id",
        )
        .map_err(almacen)?;
    let filas = st
        .query_map([], |f| {
            Ok(Candidata {
                id: f.get(0)?,
                anio: f.get(1)?,
                genero: f.get(2)?,
                artista: f.get(3)?,
                duracion: f.get(4)?,
                reproducciones: f.get(5)?,
                favorita: f.get::<_, i64>(6)? == 1,
                energia: f.get(7)?,
            })
        })
        .map_err(almacen)?;
    // Cota: la biblioteca entera, una fila corta por canción; se recorre una vez.
    filas.collect::<Result<Vec<_>, _>>().map_err(almacen)
}

fn referencia(
    conn: &rusqlite::Connection,
    pista: i64,
) -> NsResult<Option<(Referencia, Option<String>)>> {
    conn.query_row(
        "SELECT p.id, p.anio, p.artista_id, r.energia, p.genero
               FROM pistas p LEFT JOIN rasgos r ON r.pista_id = p.id WHERE p.id = ?1",
        params![pista],
        |f| {
            Ok((
                Referencia {
                    id: f.get(0)?,
                    anio: f.get(1)?,
                    artista: f.get(2)?,
                    energia: f.get(3)?,
                },
                f.get::<_, Option<String>>(4)?,
            ))
        },
    )
    .optional()
    .map_err(|_| NsError::StorageFailure)
}

fn generos(conn: &rusqlite::Connection) -> NsResult<Vec<String>> {
    let mut st = conn
        .prepare(
            "SELECT DISTINCT genero FROM pistas
          WHERE estado = 'biblioteca' AND genero IS NOT NULL AND genero <> '' LIMIT 2000",
        )
        .map_err(|_| NsError::StorageFailure)?;
    // Cota: 2000 géneros distintos (el LIMIT).
    let v = st
        .query_map([], |f| f.get::<_, String>(0))
        .map_err(|_| NsError::StorageFailure)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v)
}

/// Responde a un pedido. `sonando` es la canción de referencia («esta»).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn responder(
    db: &BaseDeDatos,
    prompt: &str,
    sonando: Option<i64>,
) -> NsResult<RespuestaConversacion> {
    let conn = db.conexion()?;
    let lista_generos = generos(&conn)?;
    let refe = match sonando {
        Some(id) => referencia(&conn, id)?,
        None => None,
    };
    let (forma, mut e, mismo_anio, mismo_genero) = entender(prompt, &lista_generos, refe.is_some());
    if forma == FormaPeticion::Desconocida {
        return Ok(RespuestaConversacion {
            forma,
            entendido: e,
            pistas: Vec::new(),
        });
    }
    if let Some((r, genero)) = &refe {
        if mismo_anio {
            e.anio = e.anio.or(r.anio);
        }
        if mismo_genero && e.genero.is_none() {
            e.genero.clone_from(genero);
        }
    }
    let todas = candidatas(&conn)?;
    drop(conn);
    let pistas = elegir(forma, &e, refe.map(|(r, _)| r), todas);
    Ok(RespuestaConversacion {
        forma,
        entendido: e,
        pistas,
    })
}

fn energia_media(v: &[Candidata]) -> f64 {
    let con: Vec<f64> = v.iter().filter_map(|c| c.energia).collect();
    if con.is_empty() {
        0.5
    } else {
        con.iter().sum::<f64>() / con.len() as f64
    }
}

fn elegir(
    forma: FormaPeticion,
    e: &Entendido,
    r: Option<Referencia>,
    todas: Vec<Candidata>,
) -> Vec<i64> {
    let genero = e.genero.as_deref().map(ontologia::normalizar);
    let mut v: Vec<Candidata> = todas
        .into_iter()
        .filter(|c| r.is_none_or(|r| r.id != c.id) || forma == FormaPeticion::Consulta)
        .filter(|c| {
            genero.as_ref().is_none_or(|g| {
                c.genero
                    .as_deref()
                    .is_some_and(|x| ontologia::normalizar(x).contains(g.as_str()))
            })
        })
        .filter(|c| e.anio.is_none_or(|a| c.anio == Some(a)))
        .filter(|c| {
            e.decada
                .is_none_or(|d| c.anio.is_some_and(|a| a >= d && a < d + 10))
        })
        .filter(|c| {
            !e.mismo_artista || r.is_some_and(|r| r.artista.is_some() && c.artista == r.artista)
        })
        .filter(|c| !e.favoritas || c.favorita)
        .collect();
    let base = r
        .and_then(|r| r.energia)
        .unwrap_or_else(|| energia_media(&v));
    if let Some(s) = e.energia {
        v.retain(|c| {
            c.energia
                .is_some_and(|x| if s > 0 { x > base } else { x < base })
        });
    }
    if e.poco_escuchadas {
        // Lo menos escuchado primero; a igualdad, el orden de la biblioteca.
        v.sort_by_key(|c| (c.reproducciones, c.id));
        let corte = v.first().map_or(0, |c| c.reproducciones).max(2);
        v.retain(|c| c.reproducciones <= corte);
    }
    match forma {
        FormaPeticion::Consulta => v.into_iter().take(MAX_CONSULTA).map(|c| c.id).collect(),
        FormaPeticion::Cola => {
            if let Some(s) = e.energia {
                // Primero lo que más se parece a lo pedido: un paso, no un salto.
                v.sort_by(|a, b| {
                    let da = (a.energia.unwrap_or(base) - base).abs();
                    let db = (b.energia.unwrap_or(base) - base).abs();
                    da.total_cmp(&db).then(a.id.cmp(&b.id))
                });
                let _ = s;
            }
            hasta_minutos(v, e.minutos, MAX_COLA)
        }
        FormaPeticion::Arco => {
            let minutos = e.minutos.unwrap_or(MINUTOS_ARCO_POR_DEFECTO);
            arco(v, minutos, e.sentido.unwrap_or(Sentido::Sube))
        }
        FormaPeticion::Desconocida => Vec::new(),
    }
}

fn hasta_minutos(v: Vec<Candidata>, minutos: Option<u32>, maximo: usize) -> Vec<i64> {
    let Some(m) = minutos else {
        return v.into_iter().take(maximo).map(|c| c.id).collect();
    };
    let objetivo = f64::from(m) * 60.0;
    let mut total = 0.0;
    let mut out = Vec::new();
    for c in v {
        if total >= objetivo {
            break;
        }
        total += c.duracion.max(1.0);
        out.push(c.id);
    }
    out
}

/// Un arco: canciones repartidas por energía de punta a punta, de la más
/// tranquila a la más movida (o al revés), hasta llenar el tiempo.
fn arco(mut v: Vec<Candidata>, minutos: u32, sentido: Sentido) -> Vec<i64> {
    v.retain(|c| c.energia.is_some() && c.duracion > 0.0);
    if v.is_empty() {
        return Vec::new();
    }
    v.sort_by(|a, b| {
        a.energia
            .unwrap_or(0.0)
            .total_cmp(&b.energia.unwrap_or(0.0))
            .then(a.id.cmp(&b.id))
    });
    let media = v.iter().map(|c| c.duracion).sum::<f64>() / v.len() as f64;
    let objetivo = f64::from(minutos) * 60.0;
    let n = ((objetivo / media.max(1.0)).ceil() as usize).clamp(1, v.len());
    // Muestras equiespaciadas en la escala de energía: de lo más bajo a lo más
    // alto, sin repetir.
    let mut elegidas: Vec<i64> = (0..n)
        .map(|k| {
            let i = if n == 1 {
                v.len() - 1
            } else {
                k * (v.len() - 1) / (n - 1)
            };
            v[i].id
        })
        .collect();
    elegidas.dedup();
    if sentido == Sentido::Baja {
        elegidas.reverse();
    }
    elegidas
}

/// El título de una sesión del DJ para el locutor: la playlist en la que se
/// guardó o, si no, lo que se pidió (corto).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn titulo_de_sesion(db: &BaseDeDatos, sesion: i64) -> NsResult<Option<String>> {
    let conn = db.conexion()?;
    let fila: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT s.peticion, p.nombre FROM dj_sesiones s
               LEFT JOIN playlists p ON p.id = s.playlist_id WHERE s.id = ?1",
            params![sesion],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(fila.map(|(peticion, nombre)| {
        nombre.unwrap_or_else(|| peticion.chars().take(60).collect::<String>())
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn generos() -> Vec<String> {
        vec!["Salsa".into(), "Rock".into(), "Salsa romántica".into()]
    }

    #[test]
    fn entiende_una_pregunta_sobre_lo_poco_escuchado() {
        let (f, e, _, _) = entender(
            "¿Qué canciones de salsa tengo que casi nunca escucho?",
            &generos(),
            false,
        );
        assert_eq!(f, FormaPeticion::Consulta);
        assert_eq!(e.genero.as_deref(), Some("Salsa"));
        assert!(e.poco_escuchadas);
    }

    #[test]
    fn entiende_un_arco_con_su_duracion() {
        let (f, e, _, _) = entender(
            "arma un arco que arranque lento y explote en 20 minutos",
            &generos(),
            false,
        );
        assert_eq!(f, FormaPeticion::Arco);
        assert_eq!(e.minutos, Some(20));
        assert_eq!(e.sentido, Some(Sentido::Sube));
        assert_eq!(e.decada, None);
    }

    #[test]
    fn entiende_la_referencia_a_lo_que_suena() {
        let (f, e, anio, _) = entender(
            "pon algo más movido pero del mismo año que esta",
            &generos(),
            true,
        );
        assert_eq!(f, FormaPeticion::Cola);
        assert_eq!(e.energia, Some(1));
        assert!(anio);
        assert!(!e.falta_referencia);
        let (_, e, _, _) = entender("something from the same artist", &generos(), false);
        assert!(e.falta_referencia);
    }

    #[test]
    fn entiende_decadas_y_anios_en_tres_idiomas() {
        assert_eq!(anio_o_decada("rock de los 80"), (None, Some(1980)));
        assert_eq!(anio_o_decada("musica dos anos 90"), (None, Some(1990)));
        assert_eq!(anio_o_decada("hits from the 2000s"), (None, Some(2000)));
        assert_eq!(anio_o_decada("canciones de 1999"), (Some(1999), None));
    }

    #[test]
    fn el_genero_mas_largo_gana() {
        let (_, e, _, _) = entender("pon salsa romantica", &generos(), false);
        assert_eq!(e.genero.as_deref(), Some("Salsa romántica"));
    }

    #[test]
    fn lo_que_no_se_entiende_se_dice() {
        let (f, _, _, _) = entender("hola", &generos(), false);
        assert_eq!(f, FormaPeticion::Desconocida);
    }

    fn c(id: i64, energia: f64, dur: f64) -> Candidata {
        Candidata {
            id,
            anio: Some(2000),
            genero: None,
            artista: None,
            duracion: dur,
            reproducciones: 0,
            favorita: false,
            energia: Some(energia),
        }
    }

    #[test]
    fn el_arco_sube_de_lo_tranquilo_a_lo_movido_y_llena_el_tiempo() {
        let v = (1..=20)
            .map(|i| c(i, f64::from(i as i32) / 20.0, 240.0))
            .collect();
        let a = arco(v, 20, Sentido::Sube);
        assert_eq!(a.len(), 5);
        assert_eq!(a.first(), Some(&1));
        assert_eq!(a.last(), Some(&20));
        assert!(a.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn mas_movido_es_mas_que_lo_que_suena() {
        let v = vec![c(1, 0.2, 200.0), c(2, 0.6, 200.0), c(3, 0.9, 200.0)];
        let e = Entendido {
            energia: Some(1),
            ..Entendido::default()
        };
        let r = Referencia {
            id: 9,
            anio: Some(2000),
            artista: None,
            energia: Some(0.5),
        };
        assert_eq!(elegir(FormaPeticion::Cola, &e, Some(r), v), vec![2, 3]);
    }
}
