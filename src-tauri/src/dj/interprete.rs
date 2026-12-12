//! El intérprete: cómo y dónde pasa la sesión de una canción a la siguiente.
//!
//! **De planificador a intérprete.** El planificador elige qué suena y en qué
//! orden; el intérprete decide la actuación: dónde empieza a irse la que suena,
//! desde dónde entra la siguiente, con qué técnica, cuánto se solapan, si las
//! dos van sincronizadas y en qué compás se intercambian los graves. Lo escribe
//! en una [`Partitura`] que se guarda con la sesión: reproducirla otra vez (en
//! el equipo o en el render del teléfono) no vuelve a decidir nada.
//!
//! **Alternativas y utilidad.** Para cada transición se generan candidatos de
//! salida y de entrada a partir de la estructura de cada pista
//! ([`puntos::candidatos`]: fronteras y frases, con el prior de los cues reales,
//! F0003) y se combinan con cada técnica posible. Cada combinación se puntúa con
//! una [`Utilidad`] de términos con nombre y procedencia: frontera, riesgo de
//! cortar una frase cantada, choque de dos voces, cuánto se pierde de cada
//! canción, tempo, armonía, la fase de la sesión, el solape típico del
//! subgénero (F0012), la incertidumbre del pulso y la variedad respecto a las
//! transiciones recientes (no repetir el mismo gesto en cada cambio). Gana la
//! de más utilidad; si ninguna supera a la reserva por duración
//! ([`mezcla::preparar`]), se usa la reserva: no intervenir de más también es
//! una decisión.
//!
//! **Sin estructura no se inventa.** Una pista sin primer tiempo fiable no da
//! candidatos por compás; una con el tempo en duda no se sincroniza. Lo que
//! queda es la reserva, que no necesita rejilla.
//!
//! **Coste.** Unas decenas de salidas por unas pocas entradas por seis técnicas,
//! con aritmética: microsegundos por transición, sobre estructuras ya guardadas.

use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::mezcla::{self, Plan, Sincronia, Tecnica};
use super::narrativa;
use super::transiciones::Transicion;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::inteligencia_musical::estructura::{Estructura, VERSION as VERSION_ESTRUCTURA};
use crate::inteligencia_musical::priors::{self, Procedencia};
use crate::inteligencia_musical::puntos::{self, Motivo, Punto};
use crate::inteligencia_musical::utilidad::Utilidad;

/// Sube cuando cambia la forma de decidir: las partituras de otra versión se
/// vuelven a interpretar.
pub const VERSION: u32 = 1;
/// Lo más que la entrante puede acelerarse o frenarse para sincronizar: más
/// cambia el tono de forma audible.
const DESVIO_MAX: f64 = 0.04;

/// Lo que se sabe de una pista al interpretar.
#[derive(Debug, Clone, Copy)]
pub struct Lado<'a> {
    pub duracion_seg: f64,
    pub bpm: Option<f64>,
    pub genero: Option<&'a str>,
    pub estructura: Option<&'a Estructura>,
}

/// La transición a interpretar.
pub struct Contexto<'a> {
    pub a: Lado<'a>,
    pub b: Lado<'a>,
    pub transicion: &'a Transicion,
    /// La fase narrativa de la sesión al terminar la que sale.
    pub fase: &'a str,
    /// Las técnicas de las transiciones anteriores, de la más reciente a la más
    /// antigua.
    pub recientes: &'a [Tecnica],
}

/// Lo que se hace en la actuación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Accion {
    /// La que suena sigue sola, sin tocarla.
    Mantener,
    /// La entrante se prepara (se carga y, si toca, se sincroniza) sin oírse.
    Preparar,
    /// La entrante empieza a oírse.
    Entrar,
    /// La mezcla con su técnica.
    Mezclar,
    /// Los graves pasan de una a otra en un primer tiempo.
    IntercambiarGraves,
    /// La que sale termina de irse.
    Salir,
    /// La entrante vuelve despacio a su velocidad nominal.
    VolverATempo,
}

/// De qué pista es un evento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plato {
    Saliente,
    Entrante,
}

/// Un evento de la partitura, en segundos de su pista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evento {
    pub accion: Accion,
    pub plato: Plato,
    pub inicio_seg: f64,
    pub duracion_seg: f64,
    /// El compás de su pista, si cae en la rejilla.
    pub compas: Option<u32>,
    pub motivo: String,
}

/// La interpretación de una transición.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Partitura {
    pub version: u32,
    pub plan: Plan,
    /// Lo que suena si el plan no se puede hacer al sonar (las capas sin
    /// instrumental, un perfil de equipo sin la técnica): la reserva por
    /// duración, que siempre se puede.
    pub alternativa: Plan,
    pub eventos: Vec<Evento>,
    /// Los términos que más pesaron, en orden.
    pub motivos: Vec<String>,
    pub utilidad: f64,
    /// De 0 a 1: la confianza en la rejilla de lo que se usó.
    pub confianza: f64,
}

impl Partitura {
    /// El plan que se puede hacer con lo que hay al sonar.
    #[must_use]
    pub fn plan_para(&self, habilitadas: &[Tecnica], instrumental_listo: bool) -> Plan {
        let t = self.plan.tecnica;
        let posible = habilitadas.contains(&t) || t == Tecnica::Larga;
        if posible && (t != Tecnica::Capas || instrumental_listo) {
            self.plan.clone()
        } else {
            self.alternativa.clone()
        }
    }
}

/// Un candidato de salida o entrada, con o sin estructura detrás.
#[derive(Debug, Clone, Copy)]
struct Candidato {
    seg: f64,
    punto: Option<Punto>,
}

fn salidas(l: &Lado<'_>, reserva: f64) -> Vec<Candidato> {
    let mut v = vec![Candidato {
        seg: reserva,
        punto: None,
    }];
    if let Some(e) = l.estructura {
        let desde = l.duracion_seg * 0.45;
        let hasta = (l.duracion_seg - 2.0).max(desde);
        v.extend(
            puntos::candidatos(e, desde, hasta, true)
                .into_iter()
                .map(|p| Candidato {
                    seg: p.seg,
                    punto: Some(p),
                }),
        );
    }
    v
}

fn entradas(l: &Lado<'_>, reserva: f64) -> Vec<Candidato> {
    let mut v = vec![Candidato {
        seg: reserva,
        punto: None,
    }];
    if let Some(e) = l.estructura {
        let hasta = (l.duracion_seg * 0.3).min(75.0);
        v.extend(
            puntos::candidatos(e, 0.0, hasta, false)
                .into_iter()
                .map(|p| Candidato {
                    seg: p.seg,
                    punto: Some(p),
                }),
        );
    }
    v
}

/// La actividad vocal media de una pista entre dos instantes, si se conoce.
fn voz_entre(e: Option<&Estructura>, desde: f64, hasta: f64) -> Option<f64> {
    let e = e?;
    let voz = e.voz.as_ref()?;
    let (a, b) = (
        e.compas_en(desde)?,
        e.compas_en(hasta.min(e.duracion - 0.01))?,
    );
    let tramo = voz.get(a..=b.max(a))?;
    Some(tramo.iter().map(|v| f64::from(*v)).sum::<f64>() / tramo.len().max(1) as f64)
}

/// La razón de velocidad que lleva el tempo de `b` al de `a`, si las dos
/// rejillas son fiables y la diferencia cabe en lo que corrige un plato.
fn razon(a: &Lado<'_>, b: &Lado<'_>) -> Option<(f64, f64, f64)> {
    let (ea, eb) = (a.estructura?, b.estructura?);
    if !ea.compas_fiable() || !eb.compas_fiable() {
        return None;
    }
    let (ta, tb) = (ea.bpm?, eb.bpm?);
    let r = ta / tb;
    ((r - 1.0).abs() <= DESVIO_MAX).then_some((r, 60.0 / ta, 60.0 / tb))
}

/// Lo que gana una técnica en una fase de la sesión. Valores de partida sin
/// prueba de escucha propia: recalibrables.
fn por_fase(t: Tecnica, fase: &str, tempos_iguales: bool, electronica: bool) -> f64 {
    match (fase, t) {
        ("release" | "cooldown", Tecnica::Fundido) => 0.3,
        ("release" | "cooldown", Tecnica::Corte) => -0.2,
        ("peak", Tecnica::Corte) if tempos_iguales => 0.25,
        ("peak" | "groove" | "build", Tecnica::Larga) if electronica => 0.35,
        ("warmup" | "intro", Tecnica::Fundido | Tecnica::Barrido) => 0.1,
        _ => 0.0,
    }
}

/// El solape de una técnica, en segundos, con el pulso de la que sale.
fn solape(t: Tecnica, c: &Contexto<'_>, periodo: Option<f64>, referencia_pulsos: f64) -> f64 {
    let base = c.transicion.solapamiento_seg;
    match (t, periodo) {
        (Tecnica::Corte, _) => 0.4,
        (Tecnica::Larga, Some(p)) => (referencia_pulsos.clamp(16.0, 128.0) / 4.0).round() * 4.0 * p,
        (Tecnica::SinGraves | Tecnica::Barrido | Tecnica::Capas, Some(p)) => {
            // Una frase de cuatro u ocho compases.
            let frase = if base >= 8.0 { 32.0 } else { 16.0 };
            mezcla::solapamiento(t, frase * p)
        }
        _ => mezcla::solapamiento(t, base),
    }
}

/// Interpreta una transición.
#[must_use]
pub fn interpretar(c: &Contexto<'_>) -> Partitura {
    let alternativa = mezcla::preparar(
        c.transicion,
        super::equipo::Perfil::Alto,
        c.fase,
        mezcla::Lado {
            duracion_seg: c.a.duracion_seg,
            bpm: c.a.bpm,
        },
        mezcla::Lado {
            duracion_seg: c.b.duracion_seg,
            bpm: c.b.bpm,
        },
        true,
    );
    let (fa, fb) = (priors::familia(c.a.genero), priors::familia(c.b.genero));
    let electronica = priors::solape(fa).is_some() || priors::solape(fb).is_some();
    let (referencia, proc_solape) = priors::solape_referencia(fa, fb);
    let sincronia = razon(&c.a, &c.b);
    let tempos_iguales = match (c.a.bpm, c.b.bpm) {
        (Some(x), Some(y)) => (x - y).abs() <= 2.0,
        _ => false,
    };
    let periodo_a = c.a.estructura.and_then(|e| e.bpm).map(|b| 60.0 / b);
    let confianza = c.a.estructura.zip(c.b.estructura).map_or(0.0, |(x, y)| {
        x.incertidumbre
            .confianza_tempo
            .min(y.incertidumbre.confianza_tempo)
            .min(x.confianza_pulso)
            .min(y.confianza_pulso)
    });
    let sin_estructura = c.a.estructura.is_none() && c.b.estructura.is_none();
    let tecnicas = [
        Tecnica::Corte,
        Tecnica::Fundido,
        Tecnica::SinGraves,
        Tecnica::Barrido,
        Tecnica::Capas,
        Tecnica::Larga,
    ];
    let mut mejor: Option<(f64, Plan, Utilidad)> = None;
    for &t in &tecnicas {
        if t == Tecnica::Larga && sincronia.is_none() {
            continue;
        }
        let l = solape(t, c, periodo_a, referencia);
        for s in salidas(&c.a, alternativa.salida_a_seg) {
            if s.seg + l > c.a.duracion_seg - 0.5 || s.seg < 0.0 {
                continue;
            }
            for e in entradas(&c.b, alternativa.entrada_b_seg) {
                // Una larga entra con la frase que termina cuando termina la
                // mezcla: la entrante llega a su sección justo al quedarse sola.
                let entrada = if t == Tecnica::Larga {
                    match e.punto {
                        Some(p) if p.seg >= l => p.seg - l,
                        _ => continue,
                    }
                } else {
                    e.seg
                };
                if entrada + l > c.b.duracion_seg * 0.6 {
                    continue;
                }
                // Sin rejilla fiable en la saliente, una técnica sin solape real
                // solo se permite desde la reserva.
                let u = utilidad(
                    c,
                    t,
                    &s,
                    &e,
                    entrada,
                    l,
                    tempos_iguales,
                    electronica,
                    referencia,
                    proc_solape,
                    confianza,
                );
                let total = u.total();
                if mejor.as_ref().is_none_or(|m| total > m.0 + 1e-9) {
                    let mut plan = Plan {
                        tecnica: t,
                        solapamiento_seg: super::redondear(l, 2),
                        salida_a_seg: super::redondear(s.seg, 2),
                        entrada_b_seg: super::redondear(entrada.max(0.0), 2),
                        instrumental_b: t == Tecnica::Capas,
                        usa_bandas: matches!(
                            t,
                            Tecnica::SinGraves | Tecnica::Barrido | Tecnica::Larga
                        ),
                        razones: u.motivos(4).into_iter().map(str::to_owned).collect(),
                        sincronia: None,
                        graves_en: 0.5,
                    };
                    if let (Some((r, pa, pb)), true) =
                        (sincronia, t != Tecnica::Corte && t != Tecnica::Fundido)
                    {
                        plan.sincronia = Some(Sincronia {
                            periodo_a: pa,
                            ancla_a: s.seg,
                            periodo_b: pb,
                            ancla_b: plan.entrada_b_seg,
                            razon: r,
                        });
                        // El intercambio de graves en la frontera de frase más
                        // cercana a la mitad.
                        let compases = l / (4.0 * pa);
                        plan.graves_en = if compases >= 8.0 {
                            ((compases / 8.0).round() * 4.0 / compases).clamp(0.3, 0.7)
                        } else {
                            0.5
                        };
                    }
                    mejor = Some((total, plan, u));
                }
            }
        }
    }
    let (utilidad, plan, u) = match mejor {
        Some(m) if !sin_estructura => m,
        _ => (0.0, alternativa.clone(), Utilidad::new()),
    };
    let eventos = eventos(&plan, c);
    Partitura {
        version: VERSION,
        motivos: u.motivos(6).into_iter().map(str::to_owned).collect(),
        plan,
        alternativa,
        eventos,
        utilidad,
        confianza,
    }
}

#[allow(clippy::too_many_arguments)]
fn utilidad(
    c: &Contexto<'_>,
    t: Tecnica,
    s: &Candidato,
    e: &Candidato,
    entrada: f64,
    l: f64,
    tempos_iguales: bool,
    electronica: bool,
    referencia: f64,
    proc_solape: Procedencia,
    confianza: f64,
) -> Utilidad {
    use Procedencia::{Convencion, Hallazgo};
    let mut u = Utilidad::new();
    // La frontera: el prior de los cues reales (F0003).
    if let Some(p) = s.punto {
        u.sumar("frontera_salida", p.prior, 0.3, Hallazgo("F0003"));
        if p.motivo == Motivo::Final {
            // Salir donde la canción ya se despide es respetarla.
            u.sumar("final_natural", 1.0, 0.15, Convencion);
        }
    }
    if let Some(p) = e.punto {
        let prior = if t == Tecnica::Larga {
            p.prior
        } else {
            p.prior * 0.8
        };
        u.sumar("frontera_entrada", prior, 0.25, Hallazgo("F0003"));
    }
    // Cortar una frase cantada: un corte lo hace oír entero; un fundido largo
    // lo disimula.
    let peso_voz = if t == Tecnica::Corte { 1.2 } else { 0.5 };
    if let Some(r) = s.punto.and_then(|p| p.corte_voz) {
        u.sumar("frase_cortada", -r, peso_voz, Convencion);
    }
    if let Some(r) = e.punto.and_then(|p| p.corte_voz) {
        u.sumar("entrada_cantada", -r, 0.3, Convencion);
    }
    // Dos voces a la vez: el defecto que más penaliza la escucha (F0006).
    if l > 4.0 {
        let va = voz_entre(c.a.estructura, s.seg, s.seg + l);
        let vb = voz_entre(c.b.estructura, entrada, entrada + l);
        if let (Some(va), Some(vb)) = (va, vb) {
            u.sumar(
                "dos_voces",
                -(va.min(vb) * 2.0).min(1.0),
                0.6,
                Hallazgo("F0006"),
            );
        }
    }
    // Lo que se pierde de cada canción.
    let perdida_a = ((c.a.duracion_seg - s.seg - l) / c.a.duracion_seg.max(1.0) - 0.25).max(0.0);
    let perdida_b = (entrada / c.b.duracion_seg.max(1.0) - 0.2).max(0.0);
    u.sumar("recorte_saliente", -perdida_a, 1.5, Convencion);
    u.sumar("recorte_entrante", -perdida_b, 1.5, Convencion);
    // Tempo y armonía pesan más cuanto más se solapan.
    let largo = (l / 16.0).clamp(0.0, 1.0);
    if l > 1.0 {
        u.sumar(
            "tempo",
            c.transicion.factor_bpm - 0.6,
            0.4 * largo,
            Convencion,
        );
        u.sumar(
            "armonia",
            c.transicion.factor_tonalidad - 0.6,
            0.4 * largo,
            Convencion,
        );
    }
    u.sumar(
        "fase",
        por_fase(t, c.fase, tempos_iguales, electronica),
        1.0,
        Convencion,
    );
    match t {
        Tecnica::Larga => {
            let pulsos = l / c.a.estructura.and_then(|x| x.bpm).map_or(0.5, |b| 60.0 / b);
            u.sumar(
                "solape_tipico",
                -(pulsos / referencia).ln().abs(),
                0.2,
                proc_solape,
            );
            if !electronica {
                // Sin corpus de solapes para canciones con estructura de canción,
                // una mezcla larga tapa voces: se deja para cuando la estructura
                // lo justifique.
                u.sumar("larga_en_cancion", -1.0, 0.3, Convencion);
            }
            u.sumar("pulso_dudoso", -(1.0 - confianza), 0.6, Convencion);
        }
        Tecnica::SinGraves | Tecnica::Barrido if l > 10.0 && c.a.estructura.is_none() => {
            u.sumar("deriva_sin_pulsos", -1.0, 0.5, Convencion);
        }
        Tecnica::Corte => {
            let a_tiempo = c.a.estructura.is_some_and(Estructura::compas_fiable);
            if !a_tiempo {
                u.sumar("corte_sin_compas", -1.0, 0.4, Convencion);
            }
        }
        Tecnica::Capas => {
            // Depende del instrumental al sonar: si no está, la reserva.
            u.sumar("capas_dependientes", -0.5, 0.2, Convencion);
        }
        _ => {}
    }
    // Variedad: el mismo gesto en cada cambio satura la sesión.
    let repetida = c.recientes.iter().take(2).filter(|x| **x == t).count();
    u.sumar("repeticion", -(repetida as f64), 0.15, Convencion);
    u
}

/// Los eventos de la partitura a partir del plan.
fn eventos(plan: &Plan, c: &Contexto<'_>) -> Vec<Evento> {
    let compas_de = |e: Option<&Estructura>, s: f64| -> Option<u32> {
        e.and_then(|e| e.compas_en(s)).map(|k| k as u32)
    };
    let mut v = vec![Evento {
        accion: Accion::Mantener,
        plato: Plato::Saliente,
        inicio_seg: 0.0,
        duracion_seg: plan.salida_a_seg,
        compas: None,
        motivo: "sin_intervencion".to_owned(),
    }];
    let preparar = if plan.sincronia.is_some() { 4.0 } else { 0.0 };
    v.push(Evento {
        accion: Accion::Preparar,
        plato: Plato::Entrante,
        inicio_seg: plan.entrada_b_seg,
        duracion_seg: preparar,
        compas: compas_de(c.b.estructura, plan.entrada_b_seg),
        motivo: if plan.sincronia.is_some() {
            "sincronizar_fase".to_owned()
        } else {
            "cargar".to_owned()
        },
    });
    v.push(Evento {
        accion: Accion::Mezclar,
        plato: Plato::Saliente,
        inicio_seg: plan.salida_a_seg,
        duracion_seg: plan.solapamiento_seg,
        compas: compas_de(c.a.estructura, plan.salida_a_seg),
        motivo: plan.razones.first().cloned().unwrap_or_default(),
    });
    if matches!(plan.tecnica, Tecnica::Larga | Tecnica::SinGraves) {
        let t = plan.salida_a_seg + plan.solapamiento_seg * plan.graves_en;
        v.push(Evento {
            accion: Accion::IntercambiarGraves,
            plato: Plato::Saliente,
            inicio_seg: t,
            duracion_seg: 0.0,
            compas: compas_de(c.a.estructura, t),
            motivo: "un_solo_bajo".to_owned(),
        });
    }
    v.push(Evento {
        accion: Accion::Salir,
        plato: Plato::Saliente,
        inicio_seg: plan.salida_a_seg + plan.solapamiento_seg,
        duracion_seg: 0.0,
        compas: compas_de(c.a.estructura, plan.salida_a_seg + plan.solapamiento_seg),
        motivo: "fin_de_mezcla".to_owned(),
    });
    if plan.sincronia.is_some_and(|s| (s.razon - 1.0).abs() > 1e-4) {
        v.push(Evento {
            accion: Accion::VolverATempo,
            plato: Plato::Entrante,
            inicio_seg: plan.entrada_b_seg + plan.solapamiento_seg,
            duracion_seg: 20.0,
            compas: None,
            motivo: "velocidad_nominal".to_owned(),
        });
    }
    v
}

/// Una pista de la sesión con lo que hace falta para interpretarla.
struct Fila {
    posicion: u32,
    duracion: f64,
    bpm: Option<f64>,
    genero: Option<String>,
    transicion: Transicion,
    estructura: Option<Estructura>,
    previa: Option<Partitura>,
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la interpretación de una sesión");
        NsError::StorageFailure
    })
}

fn lado(f: &Fila) -> Lado<'_> {
    Lado {
        duracion_seg: f.duracion,
        bpm: f.bpm,
        genero: f.genero.as_deref(),
        estructura: f.estructura.as_ref(),
    }
}

/// Interpreta las transiciones de la sesión desde la pista en `desde` (la
/// posición), con las estructuras guardadas, y deja cada partitura en su fila.
/// Devuelve cuántas interpretó.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la base falla.
pub fn interpretar_sesion(db: &BaseDeDatos, sesion: i64, desde: u32) -> NsResult<usize> {
    let s = super::sesiones::una(db, sesion)?.ok_or(NsError::InvalidInput)?;
    let intencion: super::intencion::Intencion =
        serde_json::from_str(&s.intencion).unwrap_or_default();
    let perfil = narrativa::perfil(&intencion);
    let objetivo = f64::from(s.objetivo_minutos.max(1)) * 60.0;
    let filas: Vec<Fila> = {
        let conn = db.conexion()?;
        let mut q = bd(conn.prepare(
            "SELECT s.posicion, COALESCE(p.duracion_seg, 0), r.bpm, p.genero, s.transicion,
                    e.datos, s.interpretacion
             FROM dj_sesion_pistas s JOIN pistas p ON p.id = s.pista_id
             LEFT JOIN rasgos r ON r.pista_id = s.pista_id
             LEFT JOIN estructura_pistas e ON e.pista_id = s.pista_id AND e.version = ?2
                  AND (p.sha256 IS NULL OR e.sha256 = p.sha256)
             WHERE s.sesion_id = ?1 ORDER BY s.posicion",
        ))?;
        let v = bd(q.query_map(params![sesion, VERSION_ESTRUCTURA], |f| {
            let t: String = f.get(4)?;
            let e: Option<String> = f.get(5)?;
            let i: String = f.get(6)?;
            Ok(Fila {
                posicion: f.get(0)?,
                duracion: f.get(1)?,
                bpm: f.get(2)?,
                genero: f.get(3)?,
                transicion: Transicion::desde_json(&serde_json::from_str(&t).unwrap_or_default()),
                estructura: e.and_then(|d| serde_json::from_str(&d).ok()),
                previa: serde_json::from_str(&i).ok(),
            })
        }))?;
        bd(v.collect::<rusqlite::Result<Vec<_>>>())?
    };
    let mut recientes: Vec<Tecnica> = Vec::new();
    let mut nuevas: Vec<(u32, Partitura)> = Vec::new();
    let mut hecho = 0.0;
    for k in 0..filas.len() {
        hecho += filas[k].duracion;
        if k == 0 {
            continue;
        }
        let (a, b) = (&filas[k - 1], &filas[k]);
        if b.posicion < desde {
            if let Some(p) = &b.previa {
                recientes.insert(0, p.plan.tecnica);
            }
            continue;
        }
        let t = ((hecho - b.duracion) / objetivo).clamp(0.0, 1.0);
        let fase = if perfil.is_empty() {
            "groove"
        } else {
            perfil[narrativa::fase_en(&perfil, t)].nombre
        };
        let p = interpretar(&Contexto {
            a: lado(a),
            b: lado(b),
            transicion: &b.transicion,
            fase,
            recientes: &recientes,
        });
        recientes.insert(0, p.plan.tecnica);
        nuevas.push((b.posicion, p));
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (posicion, p) in &nuevas {
        let json = serde_json::to_string(p).map_err(|_| NsError::Internal)?;
        bd(tx.execute(
            "UPDATE dj_sesion_pistas SET interpretacion = ?3 WHERE sesion_id = ?1 AND posicion = ?2",
            params![sesion, posicion, json],
        ))?;
    }
    bd(tx.commit())?;
    Ok(nuevas.len())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::inteligencia_musical::estructura::{Frontera, Incertidumbre, Seccion, TipoSeccion};

    fn transicion(fb: f64, fk: f64) -> Transicion {
        Transicion {
            puntuacion: 0.8,
            factor_bpm: fb,
            factor_tonalidad: fk,
            factor_energia: 0.8,
            delta_bpm: Some(0.0),
            delta_camelot: Some(0),
            delta_energia: Some(0.0),
            razones: Vec::new(),
            tecnica: "crossfade",
            solapamiento_seg: 8.0,
            estilo: "smooth".to_owned(),
        }
    }

    /// Una pista de baile con su estructura ya medida: intro, cuerpo, descanso,
    /// cuerpo y final, de 16, 32, 16, 32 y 16 compases. Se construye sin audio:
    /// lo que se prueba aquí es la decisión, no el análisis.
    fn pista(bpm: f64) -> Estructura {
        let tramos = [
            (16usize, TipoSeccion::Intro, 0.4f32),
            (32, TipoSeccion::Coro, 1.0),
            (16, TipoSeccion::Puente, 0.6),
            (32, TipoSeccion::Coro, 1.0),
            (16, TipoSeccion::Final, 0.4),
        ];
        let nb: usize = tramos.iter().map(|t| t.0).sum();
        let compas = 240.0 / bpm;
        let mut secciones = Vec::new();
        let mut energia = Vec::new();
        let mut d = 0;
        for (i, (n, tipo, e)) in tramos.iter().enumerate() {
            secciones.push(Seccion {
                desde: d,
                hasta: d + n,
                tipo: *tipo,
                grupo: i as u32,
                confianza: 0.9,
                energia: *e,
                frases: (d..d + n).step_by(8).collect(),
            });
            energia.extend(std::iter::repeat_n(*e, *n));
            d += n;
        }
        let mut fronteras: Vec<Frontera> = secciones
            .iter()
            .map(|s| Frontera {
                compas: s.desde,
                fuerza: 0.9,
            })
            .collect();
        fronteras.push(Frontera {
            compas: nb,
            fuerza: 1.0,
        });
        Estructura {
            version: VERSION_ESTRUCTURA,
            duracion: nb as f64 * compas,
            bpm: Some(bpm),
            confianza_pulso: 0.9,
            pulsos: (0..nb * 4).map(|k| k as f64 * compas / 4.0).collect(),
            compases: (0..=nb).map(|k| k as f64 * compas).collect(),
            confianza_compas: 0.8,
            energia,
            croma: vec![[0.0; 12]; nb],
            voz: None,
            voz_cuartos: None,
            patron: Vec::new(),
            secciones,
            fronteras,
            incertidumbre: Incertidumbre {
                confianza_tempo: 0.9,
                confianza_metrica: 0.8,
                ..Incertidumbre::default()
            },
        }
    }

    #[test]
    fn dos_pistas_de_house_compatibles_se_mezclan_largo_y_sincronizadas_en_una_frontera() {
        let (ea, eb) = (pista(124.0), pista(125.0));
        let a = Lado {
            duracion_seg: ea.duracion,
            bpm: ea.bpm,
            genero: Some("House"),
            estructura: Some(&ea),
        };
        let b = Lado {
            duracion_seg: eb.duracion,
            bpm: eb.bpm,
            genero: Some("House"),
            estructura: Some(&eb),
        };
        let t = transicion(1.0, 1.0);
        let p = interpretar(&Contexto {
            a,
            b,
            transicion: &t,
            fase: "groove",
            recientes: &[],
        });
        assert_eq!(p.plan.tecnica, Tecnica::Larga, "{:?}", p.motivos);
        let s = p.plan.sincronia.unwrap();
        assert!((s.razon - 124.0 / 125.0).abs() < 0.01, "{s:?}");
        // Mucho más que los 3–10 s de antes, y entra y sale por compás.
        assert!(
            p.plan.solapamiento_seg >= 20.0,
            "{}",
            p.plan.solapamiento_seg
        );
        assert!(ea.compas_en(p.plan.salida_a_seg).is_some());
        let compas = ea.compases[ea.compas_en(p.plan.salida_a_seg + 0.01).unwrap()];
        assert!((compas - p.plan.salida_a_seg).abs() < 0.05);
        // La reserva siempre se puede hacer, y la partitura lo cuenta.
        assert!(p
            .eventos
            .iter()
            .any(|e| e.accion == Accion::IntercambiarGraves));
        assert!(p.plan_para(&[Tecnica::Fundido], false).tecnica == Tecnica::Larga);
    }

    #[test]
    fn sin_estructura_o_con_el_pulso_en_duda_no_se_sincroniza() {
        let t = transicion(1.0, 1.0);
        let a = Lado {
            duracion_seg: 240.0,
            bpm: Some(124.0),
            genero: Some("House"),
            estructura: None,
        };
        let p = interpretar(&Contexto {
            a,
            b: a,
            transicion: &t,
            fase: "groove",
            recientes: &[],
        });
        assert!(p.plan.sincronia.is_none());
        assert_eq!(p.plan, p.alternativa);
        let mut dudosa = pista(124.0);
        dudosa.incertidumbre.abstenerse = true;
        let eb = pista(124.0);
        let p = interpretar(&Contexto {
            a: Lado {
                estructura: Some(&dudosa),
                duracion_seg: dudosa.duracion,
                ..a
            },
            b: Lado {
                estructura: Some(&eb),
                duracion_seg: eb.duracion,
                ..a
            },
            transicion: &t,
            fase: "groove",
            recientes: &[],
        });
        assert_ne!(p.plan.tecnica, Tecnica::Larga);
    }

    #[test]
    fn tempos_lejanos_no_se_sincronizan_y_la_repeticion_cuesta() {
        let (ea, eb) = (pista(100.0), pista(128.0));
        fn lado(e: &Estructura) -> Lado<'_> {
            Lado {
                duracion_seg: e.duracion,
                bpm: e.bpm,
                genero: Some("Techno"),
                estructura: Some(e),
            }
        }
        let t = transicion(0.2, 0.8);
        let p = interpretar(&Contexto {
            a: lado(&ea),
            b: lado(&eb),
            transicion: &t,
            fase: "groove",
            recientes: &[],
        });
        assert!(p.plan.sincronia.is_none());
        assert_ne!(p.plan.tecnica, Tecnica::Larga);
        let otra = interpretar(&Contexto {
            a: lado(&ea),
            b: lado(&eb),
            transicion: &t,
            fase: "groove",
            recientes: &[p.plan.tecnica, p.plan.tecnica],
        });
        assert!(otra.utilidad <= p.utilidad + 1e-9);
    }

    #[test]
    fn la_partitura_se_guarda_y_se_lee_igual() {
        let (ea, eb) = (pista(124.0), pista(124.0));
        fn l(e: &Estructura) -> Lado<'_> {
            Lado {
                duracion_seg: e.duracion,
                bpm: e.bpm,
                genero: Some("Tech House"),
                estructura: Some(e),
            }
        }
        let t = transicion(1.0, 0.9);
        let p = interpretar(&Contexto {
            a: l(&ea),
            b: l(&eb),
            transicion: &t,
            fase: "peak",
            recientes: &[],
        });
        let json = serde_json::to_string(&p).unwrap();
        let leida: Partitura = serde_json::from_str(&json).unwrap();
        assert_eq!(leida, p);
    }

    /// El coste de interpretar: una sesión de dos horas son unas 40
    /// transiciones. Se mide en compilación optimizada.
    #[test]
    #[ignore = "medición; en --release"]
    fn interpretar_una_sesion_cuesta_milisegundos() {
        let (ea, eb) = (pista(124.0), pista(125.0));
        let t = transicion(1.0, 1.0);
        fn lado(e: &Estructura) -> Lado<'_> {
            Lado {
                duracion_seg: e.duracion,
                bpm: e.bpm,
                genero: Some("House"),
                estructura: Some(e),
            }
        }
        let inicio = std::time::Instant::now();
        for _ in 0..400 {
            let _ = interpretar(&Contexto {
                a: lado(&ea),
                b: lado(&eb),
                transicion: &t,
                fase: "groove",
                recientes: &[],
            });
        }
        let ms = inicio.elapsed().as_secs_f64() * 1000.0 / 400.0;
        eprintln!("interpretar: {ms:.3} ms por transición");
        assert!(ms < 50.0);
    }
}
