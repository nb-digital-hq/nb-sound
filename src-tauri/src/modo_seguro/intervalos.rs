//! De una letra con tiempos a los tramos que hay que tapar.
//!
//! Se usa siempre lo más barato que haya: los tiempos por palabra si existen; si
//! una palabra solo tiene el tiempo de su línea, la línea entera (si la persona
//! lo permite) o nada, diciendo que la cobertura es parcial. Aquí no se infiere
//! nada: si faltan tiempos, se piden a la consola de Letras.

use serde::Serialize;
use ts_rs::TS;

use super::reglas::{Coincidencia, Reglas};
#[cfg(test)]
use super::Categoria;
use crate::inteligencia_lirica::modelo::LineaTemporizada;
use crate::inteligencia_lirica::texto;

/// Margen antes del inicio de una palabra: el modelo sitúa el inicio con una
/// precisión de unos 20 ms, y la consonante inicial empieza antes.
pub const MARGEN_ANTES_MS: u32 = 80;
/// Margen después: las vocales se alargan al cantar.
pub const MARGEN_DESPUES_MS: u32 = 120;
/// Dos tramos más cerca que esto se unen: un hueco de 150 ms deja oír media
/// sílaba y suena peor que tapar seguido.
pub const UNIR_MS: u32 = 150;

/// Cuánto de la canción se puede filtrar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Cobertura {
    /// Todas las coincidencias tienen sus tiempos por palabra.
    Completa,
    /// Alguna se tapa con su línea entera.
    PorLinea,
    /// Alguna no se pudo situar: suena sin tapar.
    Parcial,
    /// La letra no tiene coincidencias.
    Limpia,
    /// No hay letra con tiempos: no se puede filtrar.
    SinPreparar,
    /// Es instrumental: no hay nada que tapar.
    Instrumental,
}

impl Cobertura {
    /// Si la canción puede sonar como filtrada.
    #[must_use]
    pub fn apta(self) -> bool {
        matches!(
            self,
            Self::Completa | Self::PorLinea | Self::Limpia | Self::Instrumental
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Filtro {
    /// `[inicio, fin)` en milisegundos, ordenados y sin solaparse.
    pub intervalos: Vec<(u32, u32)>,
    pub cobertura: Cobertura,
    pub coincidencias: usize,
}

/// Las palabras de la letra, en orden, con su línea.
fn aplanar(lineas: &[LineaTemporizada]) -> (Vec<String>, Vec<(usize, usize)>) {
    let mut normales = Vec::new();
    let mut donde = Vec::new();
    for (i, l) in lineas.iter().enumerate() {
        for (j, p) in l.palabras.iter().enumerate() {
            normales.push(texto::normalizar(&p.texto));
            donde.push((i, j));
        }
    }
    (normales, donde)
}

/// La máscara de categorías de cada palabra, en el orden de la letra. Es lo que
/// viaja al móvil: allí se tapa con las categorías que se elijan en el teléfono
/// sin volver a buscar.
#[must_use]
pub fn mascaras(lineas: &[LineaTemporizada], reglas: &Reglas) -> Vec<Vec<u8>> {
    let (normales, donde) = aplanar(lineas);
    let mut m: Vec<Vec<u8>> = lineas.iter().map(|l| vec![0; l.palabras.len()]).collect();
    for c in reglas.buscar(&normales) {
        for &(i, j) in &donde[c.desde..c.hasta] {
            m[i][j] |= c.categoria.bit();
        }
    }
    m
}

/// Los tramos a tapar de una letra preparada.
#[must_use]
pub fn calcular(lineas: &[LineaTemporizada], reglas: &Reglas, linea_completa: bool) -> Filtro {
    let (normales, donde) = aplanar(lineas);
    let coincidencias: Vec<Coincidencia> = reglas.buscar(&normales);
    let mut tramos: Vec<(u32, u32)> = Vec::with_capacity(coincidencias.len());
    let mut por_linea = false;
    let mut sin_situar = false;
    for c in &coincidencias {
        let palabras: Vec<_> = (c.desde..c.hasta)
            .map(|k| {
                let (i, j) = donde[k];
                &lineas[i].palabras[j]
            })
            .collect();
        let inicio = palabras.first().and_then(|p| p.inicio_ms);
        let fin = palabras.last().and_then(|p| p.fin_ms.or(p.inicio_ms));
        if let (Some(a), Some(b)) = (inicio, fin) {
            if palabras.iter().all(|p| p.inicio_ms.is_some()) {
                tramos.push((
                    a.saturating_sub(MARGEN_ANTES_MS),
                    b.saturating_add(MARGEN_DESPUES_MS),
                ));
                continue;
            }
        }
        // Sin tiempos por palabra: la línea, si se permite y la tiene.
        let linea = &lineas[donde[c.desde].0];
        let ultima = &lineas[donde[c.hasta - 1].0];
        match (linea_completa, linea.inicio_ms, ultima.fin_ms) {
            (true, Some(a), Some(b)) if b > a => {
                tramos.push((
                    a.saturating_sub(MARGEN_ANTES_MS),
                    b.saturating_add(MARGEN_DESPUES_MS),
                ));
                por_linea = true;
            }
            _ => sin_situar = true,
        }
    }
    tramos.sort_unstable();
    let mut unidos: Vec<(u32, u32)> = Vec::with_capacity(tramos.len());
    for (a, b) in tramos {
        match unidos.last_mut() {
            Some(u) if a <= u.1.saturating_add(UNIR_MS) => u.1 = u.1.max(b),
            _ => unidos.push((a, b)),
        }
    }
    let cobertura = if coincidencias.is_empty() {
        Cobertura::Limpia
    } else if sin_situar {
        Cobertura::Parcial
    } else if por_linea {
        Cobertura::PorLinea
    } else {
        Cobertura::Completa
    };
    Filtro {
        intervalos: unidos,
        cobertura,
        coincidencias: coincidencias.len(),
    }
}

/// Las categorías de fábrica que se usan en las pruebas de otros módulos.
#[cfg(test)]
pub(crate) fn reglas_de_prueba() -> Reglas {
    Reglas::nuevas(&[Categoria::Groserias], &[], &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inteligencia_lirica::modelo::PalabraTemporizada;

    fn linea(ps: &[(&str, Option<u32>)], ini: Option<u32>, fin: Option<u32>) -> LineaTemporizada {
        LineaTemporizada {
            inicio_ms: ini,
            fin_ms: fin,
            palabras: ps
                .iter()
                .map(|(t, ms)| PalabraTemporizada {
                    texto: (*t).into(),
                    inicio_ms: *ms,
                    fin_ms: ms.map(|m| m + 300),
                    confianza: Some(0.9),
                })
                .collect(),
        }
    }

    #[test]
    fn por_palabra_tapa_solo_la_palabra_con_sus_margenes() {
        let l = [linea(
            &[
                ("que", Some(1000)),
                ("mierda", Some(1400)),
                ("de", Some(1800)),
            ],
            Some(1000),
            Some(2100),
        )];
        let f = calcular(&l, &reglas_de_prueba(), true);
        assert_eq!(f.cobertura, Cobertura::Completa);
        assert_eq!(
            f.intervalos,
            vec![(1400 - MARGEN_ANTES_MS, 1700 + MARGEN_DESPUES_MS)]
        );
    }

    #[test]
    fn los_tramos_cercanos_o_superpuestos_se_unen() {
        let l = [linea(
            &[
                ("shit", Some(1000)),
                ("shit", Some(1350)),
                ("hola", Some(3000)),
                ("damn", Some(5000)),
            ],
            Some(1000),
            Some(5300),
        )];
        let f = calcular(&l, &reglas_de_prueba(), true);
        assert_eq!(f.intervalos.len(), 2, "{:?}", f.intervalos);
        assert_eq!(f.coincidencias, 3);
    }

    #[test]
    fn sin_tiempo_por_palabra_tapa_la_linea_o_lo_dice() {
        let l = [linea(
            &[("que", None), ("mierda", None)],
            Some(10_000),
            Some(12_000),
        )];
        let f = calcular(&l, &reglas_de_prueba(), true);
        assert_eq!(f.cobertura, Cobertura::PorLinea);
        assert_eq!(
            f.intervalos,
            vec![(10_000 - MARGEN_ANTES_MS, 12_000 + MARGEN_DESPUES_MS)]
        );
        let f = calcular(&l, &reglas_de_prueba(), false);
        assert_eq!(f.cobertura, Cobertura::Parcial, "no se inventan tiempos");
        assert!(f.intervalos.is_empty());
        assert!(!f.cobertura.apta());
    }

    #[test]
    fn una_letra_limpia_es_apta_y_no_tapa_nada() {
        let l = [linea(&[("hola", Some(0))], Some(0), Some(300))];
        let f = calcular(&l, &reglas_de_prueba(), true);
        assert_eq!(f.cobertura, Cobertura::Limpia);
        assert!(f.cobertura.apta() && f.intervalos.is_empty());
    }

    #[test]
    fn las_mascaras_marcan_cada_palabra_con_sus_categorias() {
        let l = [linea(
            &[("hola", Some(0)), ("mierda", Some(500))],
            None,
            None,
        )];
        let r = Reglas::nuevas(
            &[Categoria::Groserias, Categoria::Personalizada],
            &["hola".into()],
            &[],
        );
        assert_eq!(
            mascaras(&l, &r),
            vec![vec![
                Categoria::Personalizada.bit(),
                Categoria::Groserias.bit()
            ]]
        );
    }
}
