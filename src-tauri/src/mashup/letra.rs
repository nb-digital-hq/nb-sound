//! La letra de un mashup, compuesta a partir de su plan.
//!
//! **De dónde sale.** El compositor sabe qué tramo de cada canción suena, dónde
//! cae en el mashup y cómo se estira; el render usa ese mismo mapa
//! ([`render::mapa_de_tiempo`]). Cada línea sincronizada de una canción fuente
//! se lleva por ese mapa al tiempo del mashup, si su marca cae dentro del tramo
//! que de verdad suena con voz. Con tempo variable el mapa es variable, y la
//! línea lo sigue.
//!
//! **Es preferible no mostrar nada a mostrar algo falso.** Solo cuentan las
//! letras sincronizadas: una letra plana no dice qué verso suena en cada
//! momento. Una canción sin letra deja su tramo sin texto; nunca se rellena con
//! otra. Una línea cuya marca cae fuera del tramo usado no se atribuye por
//! cercanía. Una línea que se queda sin voz (el fragmento termina o la voz
//! calla) se retira poco después con una marca vacía: el reproductor no deja
//! una línea vieja en pantalla durante un instrumental.
//!
//! **Varias voces.** El compositor no superpone dos voces salvo en los relevos;
//! si dos líneas coinciden, se queda la de la capa que se oye más (la que no está
//! fundiéndose), y cada una conserva su procedencia.

use std::collections::HashMap;

use serde::Serialize;

use super::compositor::{Capa, Material, Plan};
use super::estructura::Estructura;
use super::render;
use crate::letras::LineaLetra;

/// Lo que una línea puede quedarse en pantalla después de que su voz se
/// apaga: lo que tarda en leerse, sin quedarse encima del instrumental.
const PERMANENCIA_SEG: f64 = 1.5;
/// Una línea de menos de esto no se puede leer: se descarta.
const MINIMA_SEG: f64 = 0.35;

/// Una línea del mashup con su procedencia.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Linea {
    pub inicio: f64,
    pub fin: f64,
    pub texto: String,
    pub pista_id: i64,
}

/// La letra compuesta y de qué fuentes salió.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compuesta {
    pub lineas: Vec<Linea>,
    /// Las pistas con voz en el plan y si tenían letra sincronizada.
    pub fuentes: Vec<(i64, bool)>,
}

impl Compuesta {
    /// En LRC, con una marca vacía donde la voz se calla. `None` si no hay
    /// ninguna línea.
    #[must_use]
    pub fn lrc(&self) -> Option<String> {
        if self.lineas.is_empty() {
            return None;
        }
        let marca = |s: f64| {
            let cs = (s.max(0.0) * 100.0).round() as u64;
            format!("[{:02}:{:02}.{:02}]", cs / 6000, (cs / 100) % 60, cs % 100)
        };
        let mut texto = String::new();
        for (i, l) in self.lineas.iter().enumerate() {
            texto.push_str(&marca(l.inicio));
            texto.push_str(&l.texto);
            texto.push('\n');
            let siguiente = self.lineas.get(i + 1).map(|n| n.inicio);
            if siguiente.is_none_or(|n| n > l.fin + 0.05) {
                texto.push_str(&marca(l.fin));
                texto.push('\n');
            }
        }
        Some(texto)
    }
}

/// Interpola el mapa en `s` (segundos de la fuente).
fn llevar(mapa: &[(f64, f64)], s: f64) -> Option<f64> {
    let k = mapa.windows(2).position(|w| s >= w[0].0 && s <= w[1].0)?;
    let (a, b) = (mapa[k], mapa[k + 1]);
    if b.0 - a.0 <= 1e-9 {
        return Some(a.1);
    }
    Some(a.1 + (s - a.0) * (b.1 - a.1) / (b.0 - a.0))
}

/// Cuánto se oye una capa en el compás `c` del mashup (0 a 1): sus fundidos.
fn peso(capa: &Capa, c: f64) -> f64 {
    let (d0, d1) = (
        f64::from(capa.destino),
        f64::from(capa.destino + capa.compases),
    );
    if c < d0 || c > d1 + f64::from(capa.salida) {
        return 0.0;
    }
    let entrada = f64::from(capa.entrada).max(1e-3);
    let mut w = ((c - d0) / entrada).clamp(0.0, 1.0);
    if c > d1 {
        w *= 1.0 - (c - d1) / f64::from(capa.salida).max(1e-3);
    }
    w * 10f64.powf(f64::from(capa.ganancia_db) / 20.0)
}

/// Si la voz canta en el instante `s` de la fuente, según su actividad por
/// cuarto de compás. Sin actividad medida no se sabe: se acepta.
fn canta(e: &Estructura, s: f64) -> bool {
    let Some(q) = e.voz_cuartos.as_ref() else {
        return true;
    };
    let Some(k) = e.compas_en(s) else {
        return false;
    };
    let (a, b) = (e.compases[k], e.compases[k + 1]);
    let cuarto = (((s - a) / (b - a).max(1e-6)) * 4.0)
        .floor()
        .clamp(0.0, 3.0) as usize;
    // La marca de una línea suele ir un poco antes de la primera sílaba: vale
    // el cuarto de la marca o el siguiente.
    let i = 4 * k + cuarto;
    q.get(i).is_some_and(|v| *v > 0.3) || q.get(i + 1).is_some_and(|v| *v > 0.3)
}

/// Compone la letra de `plan` con las letras sincronizadas de sus fuentes.
#[must_use]
pub fn componer(
    plan: &Plan,
    estructuras: &HashMap<i64, Estructura>,
    letras: &HashMap<i64, Vec<LineaLetra>>,
) -> Compuesta {
    let compas = plan.compas_seg();
    let vocales: Vec<&Capa> = plan
        .capas
        .iter()
        .filter(|c| matches!(c.material, Material::Voz | Material::Mezcla))
        .collect();
    let mut fuentes: Vec<(i64, bool)> = Vec::new();
    let mut lineas: Vec<(Linea, f64)> = Vec::new();
    for capa in &vocales {
        let tiene = letras.get(&capa.pista_id).is_some_and(|l| !l.is_empty());
        if !fuentes.iter().any(|(p, _)| *p == capa.pista_id) {
            fuentes.push((capa.pista_id, tiene));
        }
        let (Some(e), Some(lineas_fuente)) =
            (estructuras.get(&capa.pista_id), letras.get(&capa.pista_id))
        else {
            continue;
        };
        let Some(mapa) = render::mapa_de_tiempo(capa, e, plan) else {
            continue;
        };
        let (s0, s_fin) = (mapa[0].0, mapa[mapa.len() - 1].0);
        let fin_capa = mapa[mapa.len() - 1].1;
        for (j, l) in lineas_fuente.iter().enumerate() {
            let s = f64::from(l.ms) / 1000.0;
            if s < s0 || s >= s_fin || !canta(e, s) {
                continue;
            }
            let Some(inicio) = llevar(&mapa, s) else {
                continue;
            };
            // Termina donde empieza la siguiente de su canción o donde se
            // apaga la capa, lo primero.
            let siguiente = lineas_fuente
                .get(j + 1)
                .map(|n| f64::from(n.ms) / 1000.0)
                .and_then(|n| llevar(&mapa, n.min(s_fin)))
                .unwrap_or(fin_capa);
            let fin = siguiente.min(fin_capa).min(inicio + 12.0);
            let w = peso(capa, inicio / compas);
            if fin - inicio >= MINIMA_SEG && w > 0.05 {
                lineas.push((
                    Linea {
                        inicio,
                        fin,
                        texto: l.texto.clone(),
                        pista_id: capa.pista_id,
                    },
                    w,
                ));
            }
        }
    }
    lineas.sort_by(|a, b| a.0.inicio.total_cmp(&b.0.inicio));
    // Dos líneas a la vez: gana la que se oye más; la otra se descarta, no se
    // funde en una sola.
    let mut elegidas: Vec<(Linea, f64)> = Vec::new();
    for (l, w) in lineas {
        match elegidas.last_mut() {
            Some((p, pw)) if l.inicio < p.fin - 0.05 && l.pista_id != p.pista_id => {
                if w > *pw * 1.2 {
                    p.fin = p.fin.min(l.inicio);
                    if p.fin - p.inicio < MINIMA_SEG {
                        elegidas.pop();
                    }
                    elegidas.push((l, w));
                }
            }
            Some((p, _)) if (l.inicio - p.inicio).abs() < 0.05 && l.texto == p.texto => {}
            _ => elegidas.push((l, w)),
        }
    }
    let mut lineas: Vec<Linea> = elegidas.into_iter().map(|(l, _)| l).collect();
    for i in 0..lineas.len() {
        let tope = lineas.get(i + 1).map_or(f64::MAX, |n| n.inicio);
        let l = &mut lineas[i];
        // Lo que dura su voz más un momento para leerla, sin pisar la siguiente.
        l.fin = (l.fin + PERMANENCIA_SEG.min((l.fin - l.inicio) * 0.5)).min(tope);
    }
    Compuesta { lineas, fuentes }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mashup::compositor::pruebas::fuente;
    use crate::mashup::compositor::Transicion;

    fn plan_con(capas: Vec<Capa>, bpm: f64) -> Plan {
        Plan {
            version: 3,
            bpm,
            tonica: 0,
            menor: false,
            compases: 32,
            capas,
            degradaciones: Vec::new(),
            calidad: 0.8,
            roles: Vec::new(),
            evaluacion: None,
        }
    }

    fn capa(pista: i64, material: Material, origen: u32, destino: u32, compases: u32) -> Capa {
        Capa {
            pista_id: pista,
            material,
            origen,
            compases,
            destino,
            tempo: 1.0,
            semitonos: 0,
            ganancia_db: 0.0,
            entrada: 0.5,
            salida: 0.5,
            transicion: Transicion::Cruce,
            graves_fuera: false,
            rol: None,
        }
    }

    fn linea(seg: f64, texto: &str) -> LineaLetra {
        LineaLetra {
            ms: (seg * 1000.0) as u32,
            texto: texto.to_owned(),
        }
    }

    #[test]
    fn las_lineas_del_tramo_usado_caen_en_su_sitio_del_mashup() {
        // A 120 BPM un compás son 2 s. La fuente suena desde su compás 16
        // (32 s) en el compás 4 del mashup (8 s).
        let f = fuente(1, 120.0, 0, false, true);
        let plan = plan_con(vec![capa(1, Material::Voz, 16, 4, 8)], 120.0);
        let estructuras = HashMap::from([(1, f.estructura)]);
        let letras = HashMap::from([(
            1,
            vec![
                linea(20.0, "fuera antes"),
                linea(33.0, "uno"),
                linea(40.0, "dos"),
                linea(60.0, "fuera despues"),
            ],
        )]);
        let c = componer(&plan, &estructuras, &letras);
        let textos: Vec<&str> = c.lineas.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["uno", "dos"]);
        assert!((c.lineas[0].inicio - 9.0).abs() < 0.01, "{:?}", c.lineas[0]);
        assert!((c.lineas[1].inicio - 16.0).abs() < 0.01);
        assert_eq!(c.fuentes, vec![(1, true)]);
        let lrc = c.lrc().unwrap();
        assert!(lrc.starts_with("[00:09.00]uno\n"), "{lrc}");
        // Tras la última línea, una marca vacía: no se queda en pantalla.
        assert!(lrc.trim_end().ends_with(']'), "{lrc}");
    }

    #[test]
    fn el_estiramiento_lleva_las_lineas_con_el_mismo_tempo_que_el_render() {
        // La fuente a 112 BPM en un mashup a 120: el fragmento se acelera.
        let f = fuente(1, 112.0, 0, false, true);
        let plan = plan_con(vec![capa(1, Material::Voz, 16, 0, 8)], 120.0);
        let s0 = f.estructura.compases[16];
        let estructuras = HashMap::from([(1, f.estructura)]);
        let letras = HashMap::from([(1, vec![linea(s0 + 2.0 * 240.0 / 112.0, "x")])]);
        let c = componer(&plan, &estructuras, &letras);
        // Dos compases de la fuente a 112 BPM son 4 s a 120.
        assert!((c.lineas[0].inicio - 4.0).abs() < 0.02, "{:?}", c.lineas);
    }

    #[test]
    fn sin_letra_sincronizada_no_se_inventa_nada_y_un_instrumental_no_canta() {
        let f = fuente(1, 120.0, 0, false, true);
        let g = fuente(2, 120.0, 0, false, true);
        let plan = plan_con(
            vec![
                capa(1, Material::Instrumental, 0, 0, 8),
                capa(2, Material::Voz, 16, 0, 8),
            ],
            120.0,
        );
        let estructuras = HashMap::from([(1, f.estructura), (2, g.estructura)]);
        let letras = HashMap::from([(1, vec![linea(1.0, "base")])]);
        let c = componer(&plan, &estructuras, &letras);
        assert!(c.lineas.is_empty());
        assert_eq!(c.lrc(), None);
        assert_eq!(c.fuentes, vec![(2, false)]);
    }

    #[test]
    fn dos_voces_a_la_vez_no_se_presentan_como_una_y_gana_la_que_se_oye() {
        let f = fuente(1, 120.0, 0, false, true);
        let g = fuente(2, 120.0, 0, false, true);
        let mut alta = capa(2, Material::Voz, 16, 0, 8);
        alta.ganancia_db = 3.0;
        let mut baja = capa(1, Material::Voz, 16, 0, 8);
        baja.ganancia_db = -6.0;
        let plan = plan_con(vec![baja, alta], 120.0);
        let s0 = f.estructura.compases[16];
        let estructuras = HashMap::from([(1, f.estructura), (2, g.estructura)]);
        let letras = HashMap::from([
            (1, vec![linea(s0 + 2.0, "debajo")]),
            (2, vec![linea(s0 + 2.0, "encima")]),
        ]);
        let c = componer(&plan, &estructuras, &letras);
        let textos: Vec<&str> = c.lineas.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["encima"]);
    }

    #[test]
    fn donde_la_voz_calla_no_se_atribuye_una_linea() {
        let mut f = fuente(1, 120.0, 0, false, true);
        let nb = f.estructura.n_compases();
        // Calla en todo el fragmento salvo el compás 18.
        let mut q = vec![0.0f32; nb * 4];
        for v in q.iter_mut().skip(18 * 4).take(4) {
            *v = 1.0;
        }
        f.estructura.voz_cuartos = Some(q);
        let plan = plan_con(vec![capa(1, Material::Voz, 16, 0, 8)], 120.0);
        let c0 = f.estructura.compases[16];
        let estructuras = HashMap::from([(1, f.estructura)]);
        let letras = HashMap::from([(1, vec![linea(c0 + 0.5, "calla"), linea(c0 + 4.2, "canta")])]);
        let c = componer(&plan, &estructuras, &letras);
        let textos: Vec<&str> = c.lineas.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["canta"]);
    }
}
