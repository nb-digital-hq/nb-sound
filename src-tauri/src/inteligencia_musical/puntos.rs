//! Dónde se puede entrar en una pista, dónde puede empezar a irse y dónde no
//! conviene cortarla.
//!
//! **Candidatos, no decisiones.** Un DJ no sale de una canción a los 32 pulsos
//! del final porque sí: sale donde termina algo. Los cues reales caen cerca de
//! las fronteras estructurales unas 2,7 veces más que al azar (F0003), así que
//! las fronteras dan los candidatos y su prior; pero los expertos discrepan en
//! el compás exacto (F0004), y una frontera no garantiza una buena mezcla. Quien
//! decide es la utilidad del DJ, que pesa además la voz, la armonía y la
//! energía de cada lado.
//!
//! **Sin estructura fiable no se inventa.** Si la pista no tiene un primer
//! tiempo seguro no hay candidatos por compás: el DJ vuelve a sus puntos por
//! duración y a técnicas que no necesitan rejilla.

use super::estructura::{Estructura, TipoSeccion};
use super::priors::CUE_EN_FRONTERA;

/// Por qué un instante es candidato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// Empieza una sección (o acaba la anterior).
    Seccion,
    /// Empieza una frase dentro de una sección.
    Frase,
    /// El arranque de la canción o de su introducción.
    Inicio,
    /// Empieza el final de la canción.
    Final,
}

/// Un punto candidato.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Punto {
    pub seg: f64,
    pub compas: usize,
    pub motivo: Motivo,
    /// Logaritmo de la razón de verosimilitud del prior: lo que el punto gana
    /// por caer donde suelen caer los cues reales.
    pub prior: f64,
    /// Riesgo de cortar una frase cantada en ese compás (0 a 1); `None` si no
    /// se conoce la voz.
    pub corte_voz: Option<f64>,
    /// La energía de la sección que empieza (0 a 1, relativa a la pista).
    pub energia: f32,
    pub tipo: TipoSeccion,
}

/// Riesgo de cortar una frase cantada en la frontera del compás `b`: canto en
/// el último cuarto del compás anterior y en el primero del siguiente.
#[must_use]
pub fn corte_voz(e: &Estructura, b: usize) -> Option<f64> {
    let q = e.voz_cuartos.as_ref()?;
    let antes = b
        .checked_mul(4)
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| q.get(i));
    let despues = q.get(b * 4);
    Some(match (antes, despues) {
        (Some(a), Some(d)) => f64::from(a.min(*d)),
        (Some(a), None) => f64::from(*a),
        (None, Some(d)) => f64::from(*d) * 0.5,
        (None, None) => 0.0,
    })
}

fn seccion_en(e: &Estructura, compas: usize) -> Option<&super::estructura::Seccion> {
    e.secciones
        .iter()
        .find(|s| s.desde <= compas && compas < s.hasta)
}

/// Todos los candidatos de la pista entre `desde_seg` y `hasta_seg`. El de
/// sección lleva el prior de F0003 (escalado por la fuerza de su frontera); el
/// de frase, la mitad (no hay corpus de cues por frase: es una convención).
#[must_use]
pub fn candidatos(e: &Estructura, desde_seg: f64, hasta_seg: f64, salida: bool) -> Vec<Punto> {
    if !e.compas_fiable() {
        return Vec::new();
    }
    let ln_cue = if salida {
        CUE_EN_FRONTERA.1.ln()
    } else {
        CUE_EN_FRONTERA.0.ln()
    };
    let nb = e.n_compases();
    let mut v: Vec<Punto> = Vec::new();
    let mut poner = |compas: usize, motivo: Motivo, prior: f64| {
        let Some(&seg) = e.compases.get(compas) else {
            return;
        };
        if seg < desde_seg || seg > hasta_seg || compas > nb {
            return;
        }
        if v.iter().any(|p| p.compas == compas) {
            return;
        }
        let s = seccion_en(e, compas.min(nb.saturating_sub(1)));
        v.push(Punto {
            seg,
            compas,
            motivo,
            prior,
            corte_voz: corte_voz(e, compas),
            energia: s.map_or(0.5, |s| s.energia),
            tipo: s.map_or(TipoSeccion::Verso, |s| s.tipo),
        });
    };
    for s in &e.secciones {
        let fuerza = e
            .fronteras
            .iter()
            .find(|f| f.compas == s.desde)
            .map_or(0.5, |f| f64::from(f.fuerza));
        let motivo = match s.tipo {
            TipoSeccion::Intro if s.desde == 0 => Motivo::Inicio,
            TipoSeccion::Final => Motivo::Final,
            _ => Motivo::Seccion,
        };
        poner(s.desde, motivo, ln_cue * (0.5 + 0.5 * fuerza));
    }
    for s in &e.secciones {
        for &f in s.frases.iter().skip(1) {
            poner(f, Motivo::Frase, ln_cue * 0.5);
        }
    }
    v.sort_by(|a, b| a.seg.total_cmp(&b.seg));
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::inteligencia_musical::estructura::{self, pruebas::sintetica};

    const DO: &[f32] = &[261.6, 329.6, 392.0];
    const FA_S: &[f32] = &[370.0, 466.2, 554.4];

    #[test]
    fn las_fronteras_dan_candidatos_con_mas_prior_que_las_frases() {
        let y = sintetica(
            120.0,
            &[(8, DO, 0.3), (16, DO, 1.0), (16, FA_S, 2.0), (8, DO, 0.4)],
            0.0,
        );
        let e = estructura::de_senal(&y).unwrap();
        let c = candidatos(&e, 0.0, f64::MAX, true);
        assert!(!c.is_empty());
        let seccion = c
            .iter()
            .filter(|p| p.motivo != Motivo::Frase)
            .map(|p| p.prior);
        let frase = c
            .iter()
            .filter(|p| p.motivo == Motivo::Frase)
            .map(|p| p.prior);
        let max_frase = frase.fold(0.0f64, f64::max);
        assert!(seccion.fold(0.0f64, f64::max) >= max_frase);
        // Ordenados en el tiempo y dentro del intervalo pedido.
        assert!(c.windows(2).all(|w| w[0].seg <= w[1].seg));
        let tramo = candidatos(&e, 30.0, 60.0, true);
        assert!(tramo.iter().all(|p| (30.0..=60.0).contains(&p.seg)));
        // La voz no se conoce sin stems.
        assert!(c.iter().all(|p| p.corte_voz.is_none()));
    }

    #[test]
    fn sin_compas_fiable_no_hay_candidatos() {
        let mut x = 7u64;
        let y: Vec<f32> = (0..(22_050 * 20))
            .map(|i| {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let r = ((x >> 40) as f32 / (1u32 << 24) as f32 - 0.5) * 0.02;
                (std::f32::consts::TAU * 220.0 * i as f32 / 22_050.0).sin() * 0.2 + r
            })
            .collect();
        let e = estructura::de_senal(&y).unwrap();
        assert!(candidatos(&e, 0.0, f64::MAX, false).is_empty());
    }

    #[test]
    fn el_riesgo_de_corte_lee_los_cuartos_de_la_voz() {
        let y = sintetica(120.0, &[(8, DO, 1.0)], 0.0);
        let mut e = estructura::de_senal(&y).unwrap();
        let nb = e.n_compases();
        let mut q = vec![0.0f32; nb * 4];
        q[4 * 3 - 1] = 1.0;
        q[4 * 3] = 0.8;
        e.voz_cuartos = Some(q);
        assert!((corte_voz(&e, 3).unwrap() - 0.8).abs() < 1e-6);
        assert_eq!(corte_voz(&e, 5), Some(0.0));
    }
}
