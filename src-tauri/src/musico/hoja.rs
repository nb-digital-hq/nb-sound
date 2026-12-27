//! Lo que se enseña: lo calculado con las correcciones de la persona encima, en
//! el tono que se pida.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::acordes::{Acorde, AcordeEnTiempo, Tonalidad};
use super::analisis::Analisis;
use super::partitura::{
    self, cuantizar, figuras, valido, CompasNotado, Evento, Figura, Metrica, Rejilla, MAX_COMPASES,
    PULSO,
};
use super::{tablatura, Parte};
use crate::error::{NsError, NsResult};
use crate::radio::secciones::{de_estructura, TramoSeccion};

/// Correcciones de acordes que se guardan de una canción.
const MAX_ACORDES: usize = 2_000;
/// Cuerdas de un instrumento.
pub const MAX_CUERDAS: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CompasCorregido {
    parte: Parte,
    compas: u32,
    /// Con qué cuenta se escribió: con otra, ese compás es otro trozo.
    metrica: Metrica,
    eventos: Vec<Evento>,
}

/// Lo que la persona cambió de una canción.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Correcciones {
    metrica: Option<Metrica>,
    tonalidad: Option<Tonalidad>,
    acordes: Vec<AcordeEnTiempo>,
    compases: Vec<CompasCorregido>,
}

/// Una corrección. `semitonos` es el tono en el que se estaba viendo.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "que")]
pub enum CorreccionMusico {
    /// Sin valor, lo que se oye.
    Metrica {
        metrica: Option<Metrica>,
    },
    Tonalidad {
        tonalidad: Option<Tonalidad>,
        semitonos: i32,
    },
    /// Lo que suena entre dos instantes; `None` es que ahí no hay acorde.
    Acorde {
        inicio: f64,
        fin: f64,
        acorde: Option<Acorde>,
        semitonos: i32,
    },
    /// Vuelve a lo que se oye en ese trozo.
    AcordeOido {
        inicio: f64,
        fin: f64,
    },
    /// Un compás de una parte; sin ataques es un silencio. Cota:
    /// `partitura::MAX_EVENTOS`.
    Compas {
        parte: Parte,
        compas: u32,
        eventos: Vec<Evento>,
        semitonos: i32,
    },
    CompasOido {
        parte: Parte,
        compas: u32,
    },
    /// Quita todas las correcciones.
    Todo,
}

fn mover(tonos: &[u8], semitonos: i32) -> Vec<u8> {
    let mut t: Vec<u8> = tonos
        .iter()
        .map(|t| (i32::from(*t) + semitonos).clamp(12, 120) as u8)
        .collect();
    t.sort_unstable();
    t.dedup();
    t
}

fn tono_valido(s: i32) -> bool {
    (-12..=12).contains(&s)
}

impl Correcciones {
    #[must_use]
    pub fn hay(&self) -> bool {
        *self != Self::default()
    }

    /// Añade una corrección.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si no tiene sentido.
    pub fn poner(&mut self, c: CorreccionMusico, a: &Analisis) -> NsResult<()> {
        let metrica = self.metrica.unwrap_or(a.metrica);
        match c {
            CorreccionMusico::Metrica { metrica } => {
                if metrica.is_some_and(|m| !m.valida()) {
                    return Err(NsError::InvalidInput);
                }
                self.metrica = metrica.filter(|m| *m != a.metrica);
            }
            CorreccionMusico::Tonalidad {
                tonalidad,
                semitonos,
            } => {
                if !tono_valido(semitonos) || tonalidad.is_some_and(|t| t.tonica > 11) {
                    return Err(NsError::InvalidInput);
                }
                self.tonalidad = tonalidad.map(|t| t.subida(-semitonos));
            }
            CorreccionMusico::Acorde {
                inicio,
                fin,
                acorde,
                semitonos,
            } => {
                let bien = inicio.is_finite()
                    && fin.is_finite()
                    && inicio >= 0.0
                    && fin - inicio > 0.05
                    && fin <= a.estructura.duracion + 1.0
                    && tono_valido(semitonos)
                    && acorde.is_none_or(Acorde::valido);
                if !bien || self.acordes.len() >= MAX_ACORDES {
                    return Err(NsError::InvalidInput);
                }
                // Lo nuevo tapa lo que hubiera debajo.
                self.despejar(inicio, fin);
                self.acordes.push(AcordeEnTiempo {
                    inicio,
                    fin,
                    acorde: acorde.map(|x| x.subido(-semitonos)),
                    confianza: 1.0,
                    corregido: true,
                });
                self.acordes.sort_by(|x, y| x.inicio.total_cmp(&y.inicio));
            }
            CorreccionMusico::AcordeOido { inicio, fin } => {
                if !(inicio.is_finite() && fin.is_finite() && fin > inicio) {
                    return Err(NsError::InvalidInput);
                }
                self.despejar(inicio, fin);
            }
            CorreccionMusico::Compas {
                parte,
                compas,
                mut eventos,
                semitonos,
            } => {
                if parte != Parte::Bateria {
                    for e in &mut eventos {
                        e.tonos = mover(&e.tonos, -semitonos);
                    }
                }
                if !valido(&eventos, usize::from(metrica.por_compas))
                    || compas as usize >= MAX_COMPASES
                    || !tono_valido(semitonos)
                {
                    return Err(NsError::InvalidInput);
                }
                self.compases
                    .retain(|c| (c.parte, c.compas, c.metrica) != (parte, compas, metrica));
                self.compases.push(CompasCorregido {
                    parte,
                    compas,
                    metrica,
                    eventos,
                });
            }
            CorreccionMusico::CompasOido { parte, compas } => {
                self.compases
                    .retain(|c| (c.parte, c.compas, c.metrica) != (parte, compas, metrica));
            }
            CorreccionMusico::Todo => *self = Self::default(),
        }
        Ok(())
    }

    fn despejar(&mut self, inicio: f64, fin: f64) {
        self.acordes = recortar(&self.acordes, inicio, fin);
    }
}

/// Quita de una lista lo que caiga en `[inicio, fin)`.
fn recortar(v: &[AcordeEnTiempo], inicio: f64, fin: f64) -> Vec<AcordeEnTiempo> {
    v.iter()
        .flat_map(|a| {
            let trozo = |de: f64, hasta: f64| {
                (hasta - de > 0.05).then(|| AcordeEnTiempo {
                    inicio: de,
                    fin: hasta,
                    ..a.clone()
                })
            };
            if a.fin <= inicio || a.inicio >= fin {
                [Some(a.clone()), None]
            } else {
                [trozo(a.inicio, inicio), trozo(fin, a.fin)]
            }
        })
        .flatten()
        .collect()
}

/// La canción como la ve un músico.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Hoja {
    pub titulo: String,
    pub artista: String,
    pub duracion: f64,
    pub bpm: f64,
    /// El pulso se oye con claridad. Si no, los compases son una guía.
    pub pulso_claro: bool,
    pub metrica: Metrica,
    /// La que se oye, para poder volver a ella.
    pub metrica_oida: Metrica,
    pub tonalidad: Tonalidad,
    /// Cota: un acorde por pulso como mucho.
    pub acordes: Vec<AcordeEnTiempo>,
    /// Los pulsos en segundos; empiezan y acaban en compás. Cota:
    /// `partitura::MAX_COMPASES` compases.
    pub pulsos: Vec<f64>,
    /// Cota: pocas decenas.
    pub secciones: Vec<TramoSeccion>,
    /// Las que se pueden leer. Cota: cuatro.
    pub partes: Vec<Parte>,
    pub con_pistas: bool,
    pub con_modelo: bool,
    pub corregida: bool,
}

fn metrica_de(a: &Analisis, c: &Correcciones) -> Metrica {
    c.metrica.unwrap_or(a.metrica)
}

fn tonalidad_de(a: &Analisis, c: &Correcciones, semitonos: i32) -> Tonalidad {
    c.tonalidad.unwrap_or(a.tonalidad).subida(semitonos)
}

/// Los acordes con las correcciones encima, en su tono.
#[must_use]
pub fn acordes(a: &Analisis, c: &Correcciones, semitonos: i32) -> Vec<AcordeEnTiempo> {
    let mut v = a.acordes.clone();
    for x in &c.acordes {
        v = recortar(&v, x.inicio, x.fin);
        v.push(x.clone());
    }
    v.sort_by(|x, y| x.inicio.total_cmp(&y.inicio));
    for x in &mut v {
        x.acorde = x.acorde.map(|y| y.subido(semitonos));
    }
    v
}

/// # Errors
///
/// [`NsError::InvalidInput`] si el tono pedido se sale de una octava.
pub fn armar(
    titulo: String,
    artista: String,
    a: &Analisis,
    c: &Correcciones,
    semitonos: i32,
) -> NsResult<Hoja> {
    if !tono_valido(semitonos) {
        return Err(NsError::InvalidInput);
    }
    let metrica = metrica_de(a, c);
    let r = Rejilla::nueva(&a.estructura, metrica);
    Ok(Hoja {
        titulo,
        artista,
        duracion: a.estructura.duracion,
        bpm: bpm(&r),
        pulso_claro: a.estructura.confianza_pulso >= 0.35,
        metrica,
        metrica_oida: a.metrica,
        tonalidad: tonalidad_de(a, c, semitonos),
        acordes: acordes(a, c, semitonos),
        pulsos: r.pulsos,
        secciones: de_estructura(&a.estructura),
        partes: a.partes(),
        con_pistas: a.con_pistas,
        con_modelo: a.con_modelo,
        corregida: c.hay(),
    })
}

fn bpm(r: &Rejilla) -> f64 {
    let mut d: Vec<f64> = r.pulsos.windows(2).map(|w| w[1] - w[0]).collect();
    d.sort_by(f64::total_cmp);
    d.get(d.len() / 2).map_or(120.0, |m| 60.0 / m)
}

/// Cómo se quiere leer una parte.
#[derive(Debug, Clone, Default)]
pub struct Lectura<'a> {
    pub semitonos: i32,
    /// Las cuerdas del instrumento, de la más aguda a la más grave, para que
    /// cada nota lleve su cuerda y su traste.
    pub cuerdas: Option<&'a [u8]>,
    /// Lo que se canta y cuándo, en segundos.
    pub palabras: &'a [(f64, String)],
}

/// Una parte escrita.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si el tono o las cuerdas no tienen sentido.
pub fn parte(a: &Analisis, c: &Correcciones, p: Parte, l: &Lectura) -> NsResult<Vec<CompasNotado>> {
    let cuerdas = l.cuerdas.filter(|_| p != Parte::Bateria);
    if !tono_valido(l.semitonos)
        || cuerdas.is_some_and(|c| {
            c.is_empty() || c.len() > MAX_CUERDAS || c.iter().any(|t| !(20..=90).contains(t))
        })
    {
        return Err(NsError::InvalidInput);
    }
    let metrica = metrica_de(a, c);
    let r = Rejilla::nueva(&a.estructura, metrica);
    let tono = tonalidad_de(a, c, l.semitonos);
    let pulso = a.estructura.confianza_pulso as f32;
    let mut oidos = cuantizar(&a.notas(p), &r, p, pulso);
    let mut corregidos = vec![false; oidos.len()];
    for x in c
        .compases
        .iter()
        .filter(|x| x.parte == p && x.metrica == metrica)
    {
        if let Some(o) = oidos.get_mut(x.compas as usize) {
            o.eventos.clone_from(&x.eventos);
            o.confianza = 1.0;
            corregidos[x.compas as usize] = true;
        }
    }
    if p != Parte::Bateria && l.semitonos != 0 {
        for e in oidos.iter_mut().flat_map(|o| &mut o.eventos) {
            e.tonos = mover(&e.tonos, l.semitonos);
        }
    }
    let todos: Vec<&Evento> = oidos.iter().flat_map(|o| &o.eventos).collect();
    let sitios = cuerdas.map(|c| tablatura::digitar(&todos, c));
    let mut k = 0;
    let mut salida: Vec<CompasNotado> = Vec::with_capacity(oidos.len());
    for (o, corregido) in oidos.iter().zip(corregidos) {
        let n = r.por_compas;
        let pentagramas = match (&sitios, p) {
            (Some(s), _) => {
                // Se escribe lo que se toca: la digitación puede cambiar una
                // octava o soltar una nota que no cabe en la mano.
                let suyos = &s[k..k + o.eventos.len()];
                let tocados: Vec<Evento> = o
                    .eventos
                    .iter()
                    .zip(suyos)
                    .map(|(e, s)| {
                        let mut tonos: Vec<u8> = s.iter().map(|s| s.midi).collect();
                        tonos.sort_unstable();
                        Evento { tonos, ..e.clone() }
                    })
                    .collect();
                let mut f = figuras(&tocados, n, tono, &|e| e.tonos.clone());
                for x in &mut f {
                    let i = tocados
                        .iter()
                        .position(|e| (e.paso..e.paso + e.dura).contains(&x.paso));
                    let Some(i) = i.filter(|_| !x.tonos.is_empty()) else {
                        continue;
                    };
                    for t in &mut x.tonos {
                        if let Some(s) = suyos[i].iter().find(|s| s.midi == t.midi) {
                            t.cuerda = Some(s.cuerda);
                            t.traste = Some(s.traste);
                        }
                    }
                }
                vec![f]
            }
            (None, Parte::Armonia) => {
                let mano = |derecha: bool, tope: usize| {
                    move |e: &Evento| -> Vec<u8> {
                        let mut v: Vec<u8> = e
                            .tonos
                            .iter()
                            .copied()
                            .filter(|t| (*t >= 60) == derecha)
                            .collect();
                        // La derecha guarda la melodía y la izquierda, el bajo.
                        if derecha && v.len() > tope {
                            v.drain(..v.len() - tope);
                        }
                        v.truncate(tope);
                        v
                    }
                };
                vec![
                    figuras(&o.eventos, n, tono, &mano(true, 4)),
                    figuras(&o.eventos, n, tono, &mano(false, 3)),
                ]
            }
            _ => vec![figuras(&o.eventos, n, tono, &|e| e.tonos.clone())],
        };
        k += o.eventos.len();
        salida.push(CompasNotado {
            pentagramas,
            eventos: o.eventos.clone(),
            confianza: o.confianza,
            corregido,
        });
    }
    if octava_arriba(p, cuerdas.is_some()) {
        for t in salida
            .iter_mut()
            .flat_map(|c| &mut c.pentagramas)
            .flatten()
            .flat_map(|f| &mut f.tonos)
        {
            t.octava += 1;
        }
    }
    if p == Parte::Voz {
        cantar(&mut salida, &r, l.palabras);
    }
    Ok(salida)
}

/// Si se escribe una octava por encima de lo que suena, como mandan la guitarra
/// y el bajo.
#[must_use]
pub fn octava_arriba(p: Parte, con_cuerdas: bool) -> bool {
    p == Parte::Bajo || (con_cuerdas && p != Parte::Bateria)
}

/// Pone cada palabra bajo la nota en la que se canta.
fn cantar(compases: &mut [CompasNotado], r: &Rejilla, palabras: &[(f64, String)]) {
    let largo = r.por_compas as u32 * u32::from(PULSO);
    let mut viene = false;
    let mut sitios: Vec<(f64, &mut Figura)> = Vec::new();
    for (i, c) in compases.iter_mut().enumerate() {
        let Some(f) = c.pentagramas.first_mut() else {
            continue;
        };
        for f in f {
            let nueva = !f.tonos.is_empty() && !viene;
            viene = f.ligada;
            if nueva {
                let t = r.instante(i as u32 * largo + u32::from(f.paso));
                sitios.push((t, f));
            }
        }
    }
    let mut desde = 0;
    for (t, p) in palabras {
        let cerca = sitios[desde.min(sitios.len())..]
            .iter()
            .enumerate()
            .take_while(|(_, (s, _))| *s < t + 0.35)
            .min_by(|a, b| (a.1 .0 - t).abs().total_cmp(&(b.1 .0 - t).abs()));
        let Some((i, (s, _))) = cerca else { continue };
        if (s - t).abs() > 0.35 {
            continue;
        }
        let k = desde + i;
        let f = &mut sitios[k].1;
        // Dos palabras en la misma nota se leen juntas.
        f.palabra = Some(match f.palabra.take() {
            Some(antes) => format!("{antes} {p}"),
            None => p.clone(),
        });
        desde = k;
    }
}

/// Los acordes en su compás y su parte de pulso, para los archivos.
#[must_use]
pub fn acordes_en_compas(h: &Hoja) -> Vec<(usize, u16, Acorde)> {
    let n = usize::from(h.metrica.por_compas);
    let mut antes = None;
    h.acordes
        .iter()
        .filter_map(|a| {
            let x = a.acorde?;
            let nuevo = antes != Some(x);
            antes = Some(x);
            let i = h
                .pulsos
                .partition_point(|p| *p < a.inicio - 0.02)
                .min(h.pulsos.len().saturating_sub(2));
            nuevo.then(|| (i / n, (i % n) as u16 * PULSO, x))
        })
        .collect()
}

/// Los compases que se exportan, sin escribir.
#[must_use]
pub fn eventos(c: &[CompasNotado]) -> Vec<&[partitura::Evento]> {
    c.iter().map(|c| c.eventos.as_slice()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::musico::acordes::TipoAcorde;
    use crate::musico::analisis::pruebas::ejemplo;

    const SOL: Acorde = Acorde {
        raiz: 7,
        tipo: TipoAcorde::Septima,
        bajo: None,
    };

    #[test]
    fn un_acorde_corregido_manda_solo_en_su_trozo_y_en_cualquier_tono() {
        let a = ejemplo();
        let mut c = Correcciones::default();
        // Se estaba viendo dos semitonos arriba: el sol que se ve es un fa.
        c.poner(
            CorreccionMusico::Acorde {
                inicio: 1.0,
                fin: 3.0,
                acorde: Some(SOL),
                semitonos: 2,
            },
            &a,
        )
        .unwrap();
        let v = acordes(&a, &c, 0);
        assert_eq!(v.len(), 9);
        assert_eq!((v[0].inicio, v[0].fin), (0.0, 1.0));
        assert_eq!(v[1].acorde.unwrap().raiz, 5);
        assert!(v[1].corregido);
        assert_eq!((v[2].inicio, v[2].fin), (3.0, 4.0));
        assert_eq!(acordes(&a, &c, 2)[1].acorde, Some(SOL));
        c.poner(
            CorreccionMusico::AcordeOido {
                inicio: 0.0,
                fin: 16.0,
            },
            &a,
        )
        .unwrap();
        assert_eq!(acordes(&a, &c, 0), a.acordes);
        assert!(!c.hay());
    }

    #[test]
    fn un_compas_corregido_vuelve_con_su_cuenta_y_se_puede_quitar() {
        let a = ejemplo();
        let mut c = Correcciones::default();
        let mio = vec![Evento {
            paso: 0,
            dura: 48,
            tonos: vec![74],
            ligado: false,
        }];
        let poner = |c: &mut Correcciones, eventos: Vec<Evento>| {
            c.poner(
                CorreccionMusico::Compas {
                    parte: Parte::Voz,
                    compas: 2,
                    eventos,
                    semitonos: 2,
                },
                &a,
            )
        };
        poner(&mut c, mio.clone()).unwrap();
        let leer = |c: &Correcciones, s| {
            parte(
                &a,
                c,
                Parte::Voz,
                &Lectura {
                    semitonos: s,
                    ..Lectura::default()
                },
            )
            .unwrap()
        };
        assert!(leer(&c, 0)[2].corregido);
        assert_eq!(leer(&c, 0)[2].eventos[0].tonos, [72]);
        assert_eq!(leer(&c, 2)[2].eventos, mio);
        // Contada de otra manera, ese compás ya no es el mismo trozo.
        c.poner(
            CorreccionMusico::Metrica {
                metrica: Some(Metrica {
                    por_compas: 3,
                    ..Metrica::default()
                }),
            },
            &a,
        )
        .unwrap();
        assert!(leer(&c, 0).iter().all(|c| !c.corregido));
        c.poner(CorreccionMusico::Metrica { metrica: None }, &a)
            .unwrap();
        assert!(leer(&c, 0)[2].corregido);
        let largo = Evento {
            dura: 60,
            ..mio[0].clone()
        };
        assert!(poner(&mut c, vec![largo]).is_err());
        c.poner(CorreccionMusico::Todo, &a).unwrap();
        assert!(!c.hay());
    }

    #[test]
    fn cada_parte_se_escribe_a_su_manera() {
        let a = ejemplo();
        let c = Correcciones::default();
        let guitarra = [64, 59, 55, 50, 45, 40];
        let armonia = parte(&a, &c, Parte::Armonia, &Lectura::default()).unwrap();
        assert_eq!(armonia[0].pentagramas.len(), 2);
        assert_eq!(armonia[0].pentagramas[0][0].tonos.len(), 3);
        assert_eq!(armonia[0].pentagramas[1][0].tonos.len(), 1);
        let tab = parte(
            &a,
            &c,
            Parte::Armonia,
            &Lectura {
                cuerdas: Some(&guitarra),
                ..Lectura::default()
            },
        )
        .unwrap();
        assert_eq!(tab[0].pentagramas.len(), 1);
        for t in tab
            .iter()
            .flat_map(|c| &c.pentagramas[0])
            .flat_map(|f| &f.tonos)
        {
            let cuerda = guitarra[usize::from(t.cuerda.unwrap()) - 1];
            assert_eq!(cuerda + t.traste.unwrap(), t.midi);
        }
        let palabras: Vec<(f64, String)> = vec![
            (0.02, "Hola".into()),
            (0.5, "a".into()),
            (0.55, "todo".into()),
            (3.0, "el".into()),
        ];
        let voz = parte(
            &a,
            &c,
            Parte::Voz,
            &Lectura {
                palabras: &palabras,
                ..Lectura::default()
            },
        )
        .unwrap();
        let dice: Vec<(usize, u16, &str)> = voz
            .iter()
            .enumerate()
            .flat_map(|(i, c)| {
                c.pentagramas[0]
                    .iter()
                    .filter_map(move |f| f.palabra.as_deref().map(|p| (i, f.paso, p)))
            })
            .collect();
        assert_eq!(dice, [(0, 0, "Hola"), (0, 12, "a todo"), (1, 24, "el")]);
        assert!(parte(
            &a,
            &c,
            Parte::Voz,
            &Lectura {
                semitonos: 13,
                ..Lectura::default()
            }
        )
        .is_err());
    }

    #[test]
    fn la_hoja_cuadra_sus_acordes_con_los_compases() {
        let a = ejemplo();
        let h = armar("T".into(), "A".into(), &a, &Correcciones::default(), 0).unwrap();
        assert!((h.bpm - 120.0).abs() < 0.1);
        assert_eq!(h.partes.len(), 4);
        let e = acordes_en_compas(&h);
        assert_eq!(
            e.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(),
            (0..8).map(|i| (i, 0)).collect::<Vec<_>>()
        );
    }
}
