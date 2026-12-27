//! La sala del Modo fiesta (ADR-012, ampliado en 1.1): lo que los invitados
//! hacen además de pedir canciones.
//!
//! - **Turno de karaoke** con un color por participante; en dúo, dos colores y
//!   las líneas repartidas (la **Batalla de coros** cuenta las reacciones de cada
//!   lado mientras canta).
//! - **Reacciones** y **aplausómetro** de cada turno.
//! - **Dedicatorias** que el locutor lee al empezar la canción pedida.
//! - **A ciegas** para todos: cada invitado adivina desde su teléfono.
//! - La **letra** sincronizada en el teléfono, coloreada por quien canta.
//!
//! Todo vive en memoria y muere al apagar la fiesta. Nada de esto escribe en la
//! base ni sirve audio: las rutas nuevas siguen el modelo de confianza de las
//! cinco primeras (token, cookie de invitado, cuotas por IP).

use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{ConnectInfo, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::{verificar_cuota_y_token, ContextoFiesta};
use crate::a_ciegas::{indicios, Juego};

/// Colores de los participantes: índices de la paleta que pintan la web y la
/// aplicación con sus propios tokens.
pub const COLORES: u8 = 12;
/// Turnos en la lista. Cota.
pub const MAX_TURNOS: usize = 40;
/// Reacciones recordadas. Cota.
const MAX_REACCIONES: usize = 600;
/// Dedicatorias esperando su canción. Cota.
const MAX_DEDICATORIAS: usize = 20;
/// Jugadores en el marcador. Cota.
const MAX_JUGADORES: usize = 100;
/// Entre dos reacciones del mismo invitado.
const ENFRIAMIENTO_REACCION: Duration = Duration::from_millis(1500);
/// Entre dos intentos de A ciegas del mismo invitado.
const ENFRIAMIENTO_INTENTO: Duration = Duration::from_secs(2);

/// La clave del anfitrión en el marcador (los invitados tienen claves hex).
const ANFITRION: &str = "anfitrion";

/// Cómo se llama al anfitrión sin nombre propio, en el idioma de la aplicación.
#[must_use]
pub fn nombre_anfitrion() -> &'static str {
    match crate::idioma::actual().codigo() {
        "en" => "Host",
        "pt" => "Anfitrião",
        _ => "Anfitrión",
    }
}

fn invitado_sin_nombre() -> &'static str {
    match crate::idioma::actual().codigo() {
        "en" => "Guest",
        "pt" => "Convidado",
        _ => "Invitado",
    }
}

/// Las reacciones posibles.
pub const REACCIONES: [&str; 4] = ["aplauso", "fuego", "corazon", "risa"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum EstadoTurno {
    Espera,
    Cantando,
    Hecho,
}

/// Quien canta en un turno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cantante {
    #[serde(skip)]
    #[ts(skip)]
    pub invitado: String,
    pub alias: String,
    pub color: u8,
}

/// Un turno de karaoke.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Turno {
    #[ts(type = "number")]
    pub id: u64,
    #[ts(type = "number")]
    pub pista_id: i64,
    pub titulo: String,
    pub artista: String,
    pub cantantes: Vec<Cantante>,
    pub estado: EstadoTurno,
    /// Reacciones recibidas mientras cantaba cada lado (Batalla de coros).
    pub aplausos: Vec<u32>,
}

/// Una dedicatoria que espera a que suene su canción.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dedicatoria {
    pub pista_id: i64,
    pub de: String,
    pub mensaje: String,
}

/// Una línea del marcador de A ciegas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Jugador {
    pub alias: String,
    pub color: u8,
    pub puntos: u32,
}

/// Lo que el anfitrión ve de la sala.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VistaSala {
    pub turnos: Vec<Turno>,
    /// Reacciones a lo que suena, por tipo (en el orden de [`REACCIONES`]).
    pub reacciones: Vec<u32>,
    pub marcador: Vec<Jugador>,
    pub dedicatorias_pendientes: u32,
}

#[derive(Default)]
pub struct Sala {
    siguiente_turno: u64,
    /// Cota: [`MAX_TURNOS`].
    pub turnos: Vec<Turno>,
    /// Cota: un color por invitado de la fiesta (se reparten en rueda).
    colores: HashMap<String, u8>,
    /// Cota: [`MAX_REACCIONES`].
    reacciones: VecDeque<(Instant, i64, u8)>,
    ultima_reaccion: HashMap<String, Instant>,
    /// Cota: [`MAX_DEDICATORIAS`].
    pub dedicatorias: VecDeque<Dedicatoria>,
    /// Cota: [`MAX_JUGADORES`].
    marcador: HashMap<String, Jugador>,
    ultimo_intento: HashMap<String, Instant>,
    /// El reto de A ciegas que ya acertó alguien (índice de la ronda).
    reto_resuelto: Option<u32>,
    /// Lo que suena y por dónde va, para la letra en los teléfonos.
    pub pista: Option<i64>,
    pub posicion: Option<(f64, Instant, bool)>,
    /// El reparto de líneas del dúo que suena (0, 1 o 2 = los dos).
    pub reparto: Vec<u8>,
}

impl Sala {
    pub fn color_de(&mut self, invitado: &str) -> u8 {
        // Por orden de llegada, saltando 5 tonos de la rueda de 12 (5 y 12 son
        // primos entre sí: recorre los 12 antes de repetir). Los colores seguidos
        // quedan lejos: un dúo no sale rojo y naranja.
        let n = self.colores.len() as u8;
        *self
            .colores
            .entry(invitado.to_owned())
            .or_insert((n * 5) % COLORES)
    }

    pub fn vista(&self) -> VistaSala {
        VistaSala {
            turnos: self.turnos.clone(),
            reacciones: self.reacciones_de(self.pista),
            marcador: self.marcador_ordenado(),
            dedicatorias_pendientes: self.dedicatorias.len() as u32,
        }
    }

    fn reacciones_de(&self, pista: Option<i64>) -> Vec<u32> {
        let mut v = vec![0u32; REACCIONES.len()];
        if let Some(p) = pista {
            for (_, pid, t) in &self.reacciones {
                if *pid == p {
                    v[usize::from(*t)] += 1;
                }
            }
        }
        v
    }

    fn marcador_ordenado(&self) -> Vec<Jugador> {
        let mut v: Vec<Jugador> = self.marcador.values().cloned().collect();
        v.sort_by(|a, b| b.puntos.cmp(&a.puntos).then(a.alias.cmp(&b.alias)));
        v.truncate(10);
        v
    }

    /// Pide un turno. Un invitado solo tiene uno en espera.
    #[allow(clippy::too_many_arguments)]
    pub fn pedir_turno(
        &mut self,
        invitado: &str,
        alias: &str,
        pareja: Option<&str>,
        pista_id: i64,
        titulo: String,
        artista: String,
    ) -> Result<u64, StatusCode> {
        if self.turnos.iter().any(|t| {
            t.estado == EstadoTurno::Espera && t.cantantes.iter().any(|c| c.invitado == invitado)
        }) {
            return Err(StatusCode::CONFLICT);
        }
        self.turnos
            .retain(|t| t.estado != EstadoTurno::Hecho || t.id + 10 > self.siguiente_turno);
        if self.turnos.len() >= MAX_TURNOS {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let color = self.color_de(invitado);
        let mut cantantes = vec![Cantante {
            invitado: invitado.to_owned(),
            alias: alias.to_owned(),
            color,
        }];
        if let Some(p) = pareja {
            let clave = format!("{invitado}+{p}");
            let c2 = self.color_de(&clave);
            cantantes.push(Cantante {
                invitado: clave,
                alias: p.to_owned(),
                color: if c2 == color { (c2 + 6) % COLORES } else { c2 },
            });
        }
        self.siguiente_turno += 1;
        let id = self.siguiente_turno;
        let lados = cantantes.len();
        self.turnos.push(Turno {
            id,
            pista_id,
            titulo,
            artista,
            cantantes,
            estado: EstadoTurno::Espera,
            aplausos: vec![0; lados],
        });
        Ok(id)
    }

    pub fn salir_del_turno(&mut self, invitado: &str) {
        self.turnos.retain(|t| {
            !(t.estado == EstadoTurno::Espera
                && t.cantantes.first().is_some_and(|c| c.invitado == invitado))
        });
    }

    /// El anfitrión da paso al siguiente turno: el que cantaba queda hecho.
    pub fn siguiente_turno(&mut self) -> Option<Turno> {
        for t in &mut self.turnos {
            if t.estado == EstadoTurno::Cantando {
                t.estado = EstadoTurno::Hecho;
            }
        }
        let t = self
            .turnos
            .iter_mut()
            .find(|t| t.estado == EstadoTurno::Espera)?;
        t.estado = EstadoTurno::Cantando;
        Some(t.clone())
    }

    /// Cambió lo que suena: el turno que cantaba la canción que acaba de dejar
    /// de sonar queda hecho (su karaoke terminó), y el reparto se olvida.
    pub fn al_cambiar_pista(&mut self, anterior: Option<i64>) {
        self.reparto.clear();
        let Some(anterior) = anterior else {
            return;
        };
        for t in &mut self.turnos {
            if t.estado == EstadoTurno::Cantando && t.pista_id == anterior {
                t.estado = EstadoTurno::Hecho;
            }
        }
    }

    /// Acabó la partida de A ciegas: el marcador vuelve a empezar.
    pub fn terminar_ciegas(&mut self) {
        self.marcador.clear();
        self.ultimo_intento.clear();
        self.reto_resuelto = None;
    }

    pub fn quitar_turno(&mut self, id: u64) {
        self.turnos.retain(|t| t.id != id);
    }

    fn turno_cantando(&mut self) -> Option<&mut Turno> {
        let pista = self.pista?;
        self.turnos
            .iter_mut()
            .find(|t| t.estado == EstadoTurno::Cantando && t.pista_id == pista)
    }

    /// Una reacción a lo que suena. En un dúo, cuenta para el lado que canta.
    pub fn reaccionar(
        &mut self,
        invitado: &str,
        tipo: u8,
        linea_actual: Option<usize>,
    ) -> Result<(), StatusCode> {
        let ahora = Instant::now();
        if self
            .ultima_reaccion
            .get(invitado)
            .is_some_and(|t| ahora.duration_since(*t) < ENFRIAMIENTO_REACCION)
        {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let pista = self.pista.ok_or(StatusCode::CONFLICT)?;
        self.ultima_reaccion.insert(invitado.to_owned(), ahora);
        if self.ultima_reaccion.len() > 500 {
            self.ultima_reaccion.clear();
        }
        self.reacciones.push_back((ahora, pista, tipo));
        while self.reacciones.len() > MAX_REACCIONES {
            self.reacciones.pop_front();
        }
        let lado = linea_actual.and_then(|i| self.reparto.get(i).copied());
        if let Some(t) = self.turno_cantando() {
            match lado {
                Some(l) if usize::from(l) < t.aplausos.len() => t.aplausos[usize::from(l)] += 1,
                _ => {
                    for a in &mut t.aplausos {
                        *a += 1;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn dedicar(&mut self, d: Dedicatoria) {
        self.dedicatorias.retain(|x| x.pista_id != d.pista_id);
        self.dedicatorias.push_back(d);
        while self.dedicatorias.len() > MAX_DEDICATORIAS {
            self.dedicatorias.pop_front();
        }
    }

    /// Al empezar una canción: su dedicatoria, si la hay.
    pub fn tomar_dedicatoria(&mut self, pista: i64) -> Option<Dedicatoria> {
        let i = self.dedicatorias.iter().position(|d| d.pista_id == pista)?;
        self.dedicatorias.remove(i)
    }

    /// Un intento de A ciegas. El primero que acierta cada reto se lleva los
    /// puntos (más cuantas menos pistas se hayan dado).
    pub fn intentar(
        &mut self,
        invitado: &str,
        alias: &str,
        juego: &Juego,
        titulo: &str,
        texto: &str,
    ) -> Result<indicios::Intento, StatusCode> {
        let ahora = Instant::now();
        if self
            .ultimo_intento
            .get(invitado)
            .is_some_and(|t| ahora.duration_since(*t) < ENFRIAMIENTO_INTENTO)
        {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        self.ultimo_intento.insert(invitado.to_owned(), ahora);
        if self.ultimo_intento.len() > 500 {
            self.ultimo_intento.clear();
        }
        let ronda = juego.ronda();
        let reto = ronda.reto.ok_or(StatusCode::CONFLICT)?;
        let r = indicios::comprobar(titulo, texto);
        if r.acierto {
            let alias = if alias.is_empty() {
                // Sin nombre: «Invitado N», con el número de su color.
                format!("{} {}", invitado_sin_nombre(), self.color_de(invitado) + 1)
            } else {
                alias.to_owned()
            };
            self.puntuar(invitado, &alias, ronda.indice, reto.indicios.len());
        }
        Ok(r)
    }

    /// El anfitrión acertó desde la aplicación: suma en el mismo marcador,
    /// con su nombre (o «Anfitrión»).
    pub fn acierto_anfitrion(&mut self, alias: &str, indice: u32, indicios: usize) {
        self.puntuar(ANFITRION, alias, indice, indicios);
    }

    /// El primero que acierta un reto se lleva los puntos (menos cuantos más
    /// indicios se desvelaron).
    fn puntuar(&mut self, quien: &str, alias: &str, indice: u32, indicios: usize) {
        if self.reto_resuelto == Some(indice) {
            return;
        }
        self.reto_resuelto = Some(indice);
        let puntos = 5u32.saturating_sub(indicios as u32).max(1);
        let color = self.color_de(quien);
        if self.marcador.len() < MAX_JUGADORES || self.marcador.contains_key(quien) {
            let j = self.marcador.entry(quien.to_owned()).or_insert(Jugador {
                alias: alias.to_owned(),
                color,
                puntos: 0,
            });
            j.alias = alias.to_owned();
            j.puntos += puntos;
        }
    }

    /// La posición estimada ahora mismo de lo que suena.
    pub fn posicion_ahora(&self) -> Option<f64> {
        let (s, t, sonando) = self.posicion?;
        Some(if sonando {
            s + t.elapsed().as_secs_f64()
        } else {
            s
        })
    }
}

/// Reparte las líneas de un dúo: los coros los cantan los dos (2); los versos
/// se alternan por sección. Toda línea queda asignada con criterio: una sin
/// tiempo sigue a la anterior, y una fuera de toda sección (o sin estructura)
/// se reparte por estrofas (un silencio de más de 3,5 s abre estrofa). Antes
/// esas líneas quedaban "de los dos" y, con un solo color, se pintaban en blanco.
#[must_use]
pub fn repartir(
    inicios_ms: &[Option<u32>],
    secciones: &[crate::radio::secciones::TramoSeccion],
) -> Vec<u8> {
    // Por estrofas: el criterio de respaldo para lo que no cae en una sección.
    let mut lado = 0u8;
    let mut previo: Option<u32> = None;
    let estrofas: Vec<u8> = inicios_ms
        .iter()
        .map(|i| {
            if let (Some(a), Some(b)) = (previo, *i) {
                if b.saturating_sub(a) > 3_500 {
                    lado = 1 - lado;
                }
            }
            if i.is_some() {
                previo = *i;
            }
            lado
        })
        .collect();
    if secciones.is_empty() {
        return estrofas;
    }
    let mut lado_de_seccion: HashMap<usize, u8> = HashMap::new();
    let mut siguiente = 0u8;
    let mut anterior: Option<u8> = None;
    let reparto: Vec<u8> = inicios_ms
        .iter()
        .enumerate()
        .map(|(k, i)| {
            let lado = match i {
                // Sin tiempo: con la línea de antes (o la primera voz).
                None => anterior.unwrap_or(estrofas[k]),
                Some(ms) => {
                    let t = f64::from(*ms) / 1000.0;
                    match secciones
                        .iter()
                        .enumerate()
                        .find(|(_, s)| t >= s.desde_seg && t < s.hasta_seg)
                    {
                        Some((_, s)) if s.tipo == "coro" => 2,
                        Some((n, _)) => *lado_de_seccion.entry(n).or_insert_with(|| {
                            let l = siguiente;
                            siguiente = 1 - siguiente;
                            l
                        }),
                        None => estrofas[k],
                    }
                }
            };
            anterior = Some(lado);
            lado
        })
        .collect();
    // Si la estructura lo marca casi todo como estribillo (pasa con canciones muy
    // repetitivas o un análisis pobre), «los dos» dejaría el dúo sin reparto: se
    // alterna por estrofas y solo el estribillo que vuelve al final queda a dúo.
    let a_duo = reparto.iter().filter(|x| **x == 2).count();
    if a_duo * 10 > reparto.len() * 6 {
        let ultima = estrofas.last().copied();
        let desde = estrofas
            .iter()
            .rposition(|x| Some(*x) != ultima)
            .map_or(0, |p| p + 1);
        return estrofas
            .iter()
            .enumerate()
            .map(|(k, x)| {
                if k >= desde && desde > 0 && reparto[k] == 2 {
                    2
                } else {
                    *x
                }
            })
            .collect();
    }
    reparto
}

/// El reparto según quién canta cada línea en la grabación: a cada participante, una
/// voz. `None` si no hay tantas voces como participantes; se reparte entonces por
/// secciones. Una línea de nadie va con la de antes.
#[must_use]
pub fn repartir_por_voces(
    lineas: &[crate::inteligencia_lirica::modelo::LineaTemporizada],
    q: &crate::quien_canta::QuienCanta,
    participantes: usize,
) -> Option<Vec<u8>> {
    let mut voces: Vec<u8> = Vec::new();
    for v in q.partes.iter().flat_map(|p| &p.quienes) {
        if !voces.contains(v) {
            voces.push(*v);
        }
    }
    if participantes != 2 || voces.len() != participantes {
        return None;
    }
    let mut antes = 0;
    let r: Vec<u8> = lineas
        .iter()
        .map(|l| {
            if let (Some(a), Some(b)) = (l.inicio_ms, l.fin_ms) {
                let juntos = |p: &&crate::quien_canta::ParteCantada| {
                    p.hasta_ms.min(b).saturating_sub(p.desde_ms.max(a))
                };
                match q.partes.iter().filter(|p| juntos(p) > 0).max_by_key(juntos) {
                    Some(p) if p.quienes.len() > 1 => antes = 2,
                    Some(p) if p.quienes.first() == voces.first() => antes = 0,
                    Some(p) if !p.quienes.is_empty() => antes = 1,
                    _ => {}
                }
            }
            antes
        })
        .collect();
    // A nadie le puede tocar mirar.
    let canta = |n: u8| r.iter().any(|x| *x == n || *x == 2);
    (canta(0) && canta(1)).then_some(r)
}

/// El reparto de la letra de una pista para `cantantes` voces (vacío con una sola): por
/// quien la canta si ya se sabe, y si no, por secciones. No averigua nada.
///
/// # Errors
///
/// Los de la base de datos.
pub fn reparto_de(
    db: &crate::db::BaseDeDatos,
    pista: i64,
    cantantes: usize,
) -> crate::error::NsResult<(
    Option<crate::inteligencia_lirica::modelo::LetraPreparada>,
    Vec<u8>,
)> {
    let letra = crate::inteligencia_lirica::almacen::seguible(db, pista)?;
    let Some(l) = letra.as_ref() else {
        return Ok((None, Vec::new()));
    };
    if cantantes < 2 {
        return Ok((letra, Vec::new()));
    }
    let sabido = crate::quien_canta::leer(db, pista).unwrap_or_default();
    if let Some(r) = sabido.and_then(|q| repartir_por_voces(&l.lineas, &q, cantantes)) {
        return Ok((letra, r));
    }
    let secciones = crate::radio::secciones::de_pista(db, pista).unwrap_or_default();
    let inicios: Vec<Option<u32>> = l.lineas.iter().map(|x| x.inicio_ms).collect();
    let r = repartir(&inicios, &secciones);
    Ok((letra, r))
}

/// Cuánto se tarda como mucho en pintar un verso sin tiempos por palabra: el fin de la
/// línea es el inicio de la siguiente y puede haber un solo instrumental en medio.
const PINTAR_VERSO_MS: u32 = 7_000;

/// Cuándo se pinta cada palabra de una línea: su tiempo si lo tiene; si la línea no tiene
/// ninguno, el verso avanza a lo largo de lo que dura, como en Letras y en el concierto.
fn inicios_para_pintar(
    l: &crate::inteligencia_lirica::modelo::LineaTemporizada,
) -> Vec<Option<u32>> {
    let propios: Vec<Option<u32>> = l.palabras.iter().map(|p| p.inicio_ms).collect();
    let (Some(inicio), Some(fin)) = (l.inicio_ms, l.fin_ms) else {
        return propios;
    };
    if propios.iter().any(Option::is_some) {
        return propios;
    }
    let dura = u64::from(fin.saturating_sub(inicio).min(PINTAR_VERSO_MS));
    let n = propios.len().max(1) as u64;
    (0..propios.len() as u64)
        .map(|k| Some(inicio.saturating_add(u32::try_from(dura * k / n).unwrap_or(0))))
        .collect()
}

fn json_ok(v: &serde_json::Value) -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        )],
        serde_json::to_vec(v).unwrap_or_default(),
    )
        .into_response()
}

fn limpiar(t: &str, n: usize) -> String {
    t.chars()
        .filter(|c| !c.is_control())
        .take(n)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// `GET /api/sala`: los turnos, tu color, las reacciones y por dónde va.
pub(crate) async fn http_sala(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let invitado = match verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        Ok(i) => i,
        Err(code) => return code.into_response(),
    };
    let radio = ctx
        .radio
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    let luces = ctx
        .luces
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|(l, desde)| l.ahora(*desde));
    let mut sala = ctx.sala.lock().unwrap_or_else(PoisonError::into_inner);
    let mi_color = sala.color_de(&invitado);
    let mi_turno = sala
        .turnos
        .iter()
        .filter(|t| t.estado == EstadoTurno::Espera)
        .position(|t| t.cantantes.iter().any(|c| c.invitado == invitado))
        .map(|p| p + 1);
    let mi_canto = sala.turnos.iter().find(|t| {
        t.estado == EstadoTurno::Cantando
            && Some(t.pista_id) == sala.pista
            && t.cantantes.iter().any(|c| c.invitado == invitado)
    });
    let yo_canto = mi_canto.is_some();
    let yo_canto_id = mi_canto.map(|t| t.id);
    let v = sala.vista();
    json_ok(&json!({
        "turnos": v.turnos,
        "miColor": mi_color,
        "miTurno": mi_turno,
        "yoCanto": yo_canto,
        "yoCantoId": yo_canto_id,
        "reacciones": v.reacciones,
        "marcador": v.marcador,
        "pistaId": sala.pista,
        "posicionSeg": sala.posicion_ahora(),
        "sonando": sala.posicion.is_some_and(|(_, _, s)| s),
        "radio": radio,
        "luces": luces,
    }))
}

/// `GET /api/letra`: la letra con tiempos de lo que suena y el reparto del dúo.
pub(crate) async fn http_letra(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if let Err(code) = verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        return code.into_response();
    }
    let (pista, colores) = {
        let mut sala = ctx.sala.lock().unwrap_or_else(PoisonError::into_inner);
        let colores: Vec<u8> = sala
            .turno_cantando()
            .map(|t| t.cantantes.iter().map(|c| c.color).collect())
            .unwrap_or_default();
        (sala.pista, colores)
    };
    let Some(pista) = pista else {
        return json_ok(&json!({ "lineas": [], "reparto": [], "colores": [] }));
    };
    let db = ctx.db.clone();
    let n = colores.len();
    let res = tokio::task::spawn_blocking(move || reparto_de(&db, pista, n)).await;
    let Ok(Ok((letra, reparto))) = res else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(letra) = letra else {
        return json_ok(&json!({ "lineas": [], "reparto": [], "colores": colores }));
    };
    ctx.sala
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .reparto
        .clone_from(&reparto);
    let lineas: Vec<serde_json::Value> = letra
        .lineas
        .iter()
        .map(|l| {
            json!({
                "inicioMs": l.inicio_ms,
                "finMs": l.fin_ms,
                "palabras": l.palabras.iter().zip(inicios_para_pintar(l)).map(|(p, inicio)| json!({
                    "texto": p.texto,
                    "inicioMs": inicio,
                    "finMs": p.fin_ms,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json_ok(&json!({
        "pistaId": pista,
        "lineas": lineas,
        "reparto": reparto,
        "colores": colores,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CuerpoTurno {
    pista_id: i64,
    alias: String,
    pareja: Option<String>,
}

/// `POST /api/turno`: apuntarse a cantar (solo o en dúo).
pub(crate) async fn http_turno(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let invitado = match verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        Ok(i) => i,
        Err(code) => return code.into_response(),
    };
    if body.len() > 512 {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    let Ok(p) = serde_json::from_slice::<CuerpoTurno>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let alias = limpiar(&p.alias, 24);
    if alias.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let pareja = p.pareja.map(|x| limpiar(&x, 24)).filter(|x| !x.is_empty());
    let db = ctx.db.clone();
    let pista_id = p.pista_id;
    let res = tokio::task::spawn_blocking(move || {
        let pista = crate::biblioteca::resumenes(&db, &[pista_id]).map(|mut v| v.pop())?;
        let cantable = crate::biblioteca::con_instrumental(&db, &[pista_id])?.contains(&pista_id);
        Ok::<_, crate::error::NsError>((pista, cantable))
    })
    .await;
    let Ok(Ok((Some(pista), cantable))) = res else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Sin el instrumental listo no hay karaoke: no se puede pedir turno.
    if !cantable {
        return StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    let r = ctx
        .sala
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pedir_turno(
            &invitado,
            &alias,
            pareja.as_deref(),
            pista.id,
            pista.titulo,
            pista.artista,
        );
    match r {
        Ok(id) => {
            (ctx.avisar)();
            json_ok(&json!({ "ok": true, "id": id }))
        }
        Err(c) => c.into_response(),
    }
}

/// `POST /api/turno/salir`: dejar el turno en espera.
pub(crate) async fn http_turno_salir(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let invitado = match verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        Ok(i) => i,
        Err(code) => return code.into_response(),
    };
    ctx.sala
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .salir_del_turno(&invitado);
    (ctx.avisar)();
    json_ok(&json!({ "ok": true }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CuerpoReaccion {
    tipo: String,
    linea: Option<usize>,
}

/// `POST /api/reaccion`: aplauso, fuego, corazón o risa.
pub(crate) async fn http_reaccion(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let invitado = match verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        Ok(i) => i,
        Err(code) => return code.into_response(),
    };
    if body.len() > 128 {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    let Ok(p) = serde_json::from_slice::<CuerpoReaccion>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(tipo) = REACCIONES.iter().position(|r| *r == p.tipo) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let r = ctx
        .sala
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .reaccionar(&invitado, tipo as u8, p.linea);
    match r {
        Ok(()) => {
            if let Some(f) = ctx.al_reaccionar.get() {
                f(tipo as u8);
            }
            (ctx.avisar)();
            json_ok(&json!({ "ok": true }))
        }
        Err(c) => c.into_response(),
    }
}

/// `GET /api/ciegas`: el reto en curso de A ciegas, sin desvelar más de lo que
/// el anfitrión desveló, y el marcador.
pub(crate) async fn http_ciegas(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if let Err(code) = verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        return code.into_response();
    }
    let Some(juego) = ctx.juego.get() else {
        return json_ok(&json!({ "activa": false }));
    };
    let ronda = juego.lock().unwrap_or_else(PoisonError::into_inner).ronda();
    let marcador = ctx
        .sala
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .marcador_ordenado();
    let reto = ronda.reto.map(|r| {
        json!({
            "estado": r.estado,
            "artista": r.artista,
            "album": r.album,
            "titulo": r.titulo,
            "indicios": r.indicios,
            "sePuedeEscribir": r.se_puede_escribir,
        })
    });
    json_ok(&json!({
        "activa": reto.is_some(),
        "indice": ronda.indice,
        "total": ronda.total,
        "reto": reto,
        "marcador": marcador,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CuerpoIntento {
    intento: String,
    alias: String,
}

/// `POST /api/ciegas`: un intento de un invitado.
pub(crate) async fn http_ciegas_intento(
    State(ctx): State<Arc<ContextoFiesta>>,
    ConnectInfo(remoto): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let invitado = match verificar_cuota_y_token(&ctx, remoto.ip(), &headers) {
        Ok(i) => i,
        Err(code) => return code.into_response(),
    };
    if body.len() > 256 {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    let Ok(p) = serde_json::from_slice::<CuerpoIntento>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(juego) = ctx.juego.get() else {
        return StatusCode::CONFLICT.into_response();
    };
    let pista = juego
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pista_en_curso();
    let Some((pista_id, _)) = pista else {
        return StatusCode::CONFLICT.into_response();
    };
    let db = ctx.db.clone();
    let titulo = tokio::task::spawn_blocking(move || {
        crate::biblioteca::resumenes(&db, &[pista_id]).map(|mut v| v.pop())
    })
    .await;
    let Ok(Ok(Some(resumen))) = titulo else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let alias = limpiar(&p.alias, 24);
    let intento = limpiar(&p.intento, 120);
    let r = {
        let j = juego.lock().unwrap_or_else(PoisonError::into_inner);
        ctx.sala
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .intentar(&invitado, &alias, &j, &resumen.titulo, &intento)
    };
    match r {
        Ok(i) => {
            (ctx.avisar)();
            json_ok(&json!({ "acierto": i.acierto, "cerca": i.cerca }))
        }
        Err(c) => c.into_response(),
    }
}

/// Lo que se cuenta de la radio a los invitados.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RadioSala {
    pub emisora: Option<String>,
    pub titulo_vivo: Option<String>,
    /// De qué emisora es `emisora`: el nombre solo se vuelve a leer si cambia.
    #[serde(skip)]
    pub emisora_id: Option<i64>,
}

/// La sala compartida (para el contexto de la fiesta).
pub type SalaCompartida = Mutex<Sala>;

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_invitado_tiene_su_color_y_un_solo_turno_en_espera() {
        let mut s = Sala::default();
        let a = s.color_de("a");
        let b = s.color_de("b");
        assert_ne!(a, b);
        // Dos seguidos quedan lejos en la rueda (al menos 4 tonos).
        let d = (i16::from(a) - i16::from(b)).rem_euclid(12);
        assert!(d.min(12 - d) >= 4, "{a} {b}");
        assert_eq!(s.color_de("a"), a);
        assert!(s
            .pedir_turno("a", "Uno", None, 1, "T".into(), "A".into())
            .is_ok());
        assert_eq!(
            s.pedir_turno("a", "Uno", None, 2, "T".into(), "A".into()),
            Err(StatusCode::CONFLICT)
        );
        let t = s.siguiente_turno().unwrap();
        assert_eq!(t.estado, EstadoTurno::Cantando);
        assert!(s
            .pedir_turno("a", "Uno", None, 2, "T".into(), "A".into())
            .is_ok());
    }

    #[test]
    fn el_duo_sigue_a_las_voces_si_son_tantas_como_participantes() {
        use crate::quien_canta::{OrigenVoces, ParteCantada, QuienCanta};
        let linea = |a: u32| crate::letras::LineaLetra {
            ms: a,
            texto: "uno dos".into(),
        };
        let lineas = crate::inteligencia_lirica::modelo::desde_lrc(
            &[linea(0), linea(2_000), linea(4_000), linea(6_000)],
            8_000,
        );
        let q = |partes: &[(u32, u32, &[u8])]| QuienCanta {
            personas: vec!["Ana".into(), "Beto".into(), "Eva".into()],
            partes: partes
                .iter()
                .map(|(a, b, q)| ParteCantada {
                    desde_ms: *a,
                    hasta_ms: *b,
                    quienes: q.to_vec(),
                })
                .collect(),
            origen: OrigenVoces::Voz,
            confianza: 0.8,
        };
        let dos = q(&[
            (0, 2_000, &[1]),
            (2_000, 6_000, &[0]),
            (6_000, 8_000, &[0, 1]),
        ]);
        // La primera voz que entra es de quien pidió el turno.
        assert_eq!(repartir_por_voces(&lineas, &dos, 2), Some(vec![0, 1, 1, 2]));
        assert_eq!(repartir_por_voces(&lineas, &dos, 3), None);
        let tres = q(&[(0, 2_000, &[0]), (2_000, 4_000, &[1]), (4_000, 8_000, &[2])]);
        assert_eq!(repartir_por_voces(&lineas, &tres, 2), None);
        let una = q(&[(0, 8_000, &[0])]);
        assert_eq!(repartir_por_voces(&lineas, &una, 2), None);
    }

    #[test]
    fn un_verso_sin_tiempos_por_palabra_se_va_pintando() {
        let linea = |ms: u32, texto: &str| crate::letras::LineaLetra {
            ms,
            texto: texto.into(),
        };
        let mut l = crate::inteligencia_lirica::modelo::desde_lrc(
            &[linea(1_000, "uno dos"), linea(3_000, "a b c d e f g")],
            60_000,
        );
        assert_eq!(inicios_para_pintar(&l[0]), vec![Some(1_000), Some(2_000)]);
        // Con un solo largo detrás, no se arrastra hasta el final.
        assert_eq!(inicios_para_pintar(&l[1])[6], Some(9_000));
        // Los tiempos medidos no se tocan ni se completan.
        l[0].palabras[1].inicio_ms = Some(2_600);
        assert_eq!(inicios_para_pintar(&l[0]), vec![None, Some(2_600)]);
    }

    #[test]
    fn en_un_duo_los_colores_son_distintos() {
        let mut s = Sala::default();
        s.pedir_turno("a", "Uno", Some("Dos"), 1, "T".into(), "A".into())
            .unwrap();
        let t = &s.turnos[0];
        assert_eq!(t.cantantes.len(), 2);
        assert_ne!(t.cantantes[0].color, t.cantantes[1].color);
        assert_eq!(t.aplausos.len(), 2);
    }

    #[test]
    fn la_batalla_cuenta_para_el_lado_que_canta() {
        let mut s = Sala::default();
        s.pedir_turno("a", "Uno", Some("Dos"), 7, "T".into(), "A".into())
            .unwrap();
        s.siguiente_turno();
        s.pista = Some(7);
        s.reparto = vec![0, 1, 2];
        s.reaccionar("x", 0, Some(1)).unwrap();
        s.reaccionar("y", 0, Some(2)).unwrap();
        assert_eq!(s.turnos[0].aplausos, vec![1, 2]);
        assert_eq!(
            s.reaccionar("x", 0, Some(1)),
            Err(StatusCode::TOO_MANY_REQUESTS)
        );
    }

    #[test]
    fn el_reparto_alterna_versos_y_junta_coros() {
        use crate::radio::secciones::TramoSeccion;
        let sec = vec![
            TramoSeccion {
                tipo: "verso".into(),
                grupo: 0,
                desde_seg: 0.0,
                hasta_seg: 10.0,
                energia: 0.5,
            },
            TramoSeccion {
                tipo: "coro".into(),
                grupo: 1,
                desde_seg: 10.0,
                hasta_seg: 20.0,
                energia: 0.5,
            },
            TramoSeccion {
                tipo: "verso".into(),
                grupo: 0,
                desde_seg: 20.0,
                hasta_seg: 30.0,
                energia: 0.5,
            },
        ];
        let r = repartir(&[Some(1_000), Some(12_000), Some(22_000)], &sec);
        assert_eq!(r, vec![0, 2, 1]);
        // Una línea sin tiempo va con la anterior; una fuera de toda sección,
        // por estrofas: ninguna queda sin dueño.
        let r = repartir(&[Some(1_000), None, Some(35_000)], &sec);
        assert_eq!(r, vec![0, 0, 1]);
        let sin = repartir(&[Some(0), Some(2_000), Some(9_000), Some(10_000)], &[]);
        assert_eq!(sin, vec![0, 0, 1, 1]);
        // Todo estribillo: se alterna por estrofas y solo la última queda a dúo.
        let todo_coro = vec![crate::radio::secciones::TramoSeccion {
            tipo: "coro".into(),
            grupo: 0,
            desde_seg: 0.0,
            hasta_seg: 300.0,
            energia: 0.5,
        }];
        let r = repartir(
            &[
                Some(1_000),
                Some(3_000),
                Some(20_000),
                Some(22_000),
                Some(40_000),
                Some(42_000),
            ],
            &todo_coro,
        );
        assert_eq!(r, vec![0, 0, 1, 1, 2, 2]);
    }

    #[test]
    fn la_dedicatoria_se_toma_una_vez() {
        let mut s = Sala::default();
        s.dedicar(Dedicatoria {
            pista_id: 3,
            de: "A".into(),
            mensaje: "Hola".into(),
        });
        assert!(s.tomar_dedicatoria(3).is_some());
        assert!(s.tomar_dedicatoria(3).is_none());
    }

    #[test]
    fn el_anfitrion_puntua_con_su_nombre_y_una_vez_por_reto() {
        let mut s = Sala::default();
        s.acierto_anfitrion("Anfitrión", 0, 1);
        s.acierto_anfitrion("Anfitrión", 0, 0);
        let m = s.vista().marcador;
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].alias, "Anfitrión");
        assert_eq!(m[0].puntos, 4);
        s.acierto_anfitrion("Ana", 1, 4);
        let m = s.vista().marcador;
        assert_eq!((m[0].alias.as_str(), m[0].puntos), ("Ana", 5));
    }

    #[test]
    fn acabar_a_ciegas_deja_el_marcador_a_cero() {
        let mut s = Sala::default();
        s.acierto_anfitrion("Ana", 0, 2);
        let puntos = s.vista().marcador[0].puntos;
        assert!(puntos > 0);
        s.terminar_ciegas();
        assert!(s.vista().marcador.is_empty());
        // La siguiente partida empieza por el reto 0 y se puede volver a acertar.
        s.acierto_anfitrion("Ana", 0, 2);
        assert_eq!(
            s.vista().marcador[0].puntos,
            puntos,
            "sin arrastrar la anterior"
        );
    }

    #[test]
    fn cuando_deja_de_sonar_la_cancion_el_turno_acaba() {
        let mut s = Sala::default();
        assert!(s
            .pedir_turno("a", "Uno", None, 7, "T".into(), "A".into())
            .is_ok());
        s.siguiente_turno().unwrap();
        s.pista = Some(7);
        s.al_cambiar_pista(Some(7));
        assert!(s.turnos.iter().all(|t| t.estado == EstadoTurno::Hecho));
        // Sin turno cantando, nadie suma aplausos ni sigue «cantando».
        assert!(s.turno_cantando().is_none());
    }
}
