//! La búsqueda de expresiones en una letra.

use std::collections::HashMap;

use super::lexico::{self, Region};
use super::{diccionarios, Categoria};
use crate::inteligencia_lirica::texto;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Pieza {
    Exacta(String),
    Prefijo(String),
}

impl Pieza {
    fn casa(&self, palabra: &str) -> bool {
        match self {
            Self::Exacta(p) => p == palabra,
            Self::Prefijo(p) => palabra.starts_with(p.as_str()),
        }
    }
}

#[derive(Debug, Clone)]
struct Patron {
    piezas: Vec<Pieza>,
    categoria: Categoria,
}

/// Una expresión de texto libre a patrón: cada palabra normalizada; un `*` al
/// final de la última la deja abierta.
fn patron(expresion: &str, categoria: Categoria) -> Option<Patron> {
    let crudas: Vec<&str> = expresion.split_whitespace().collect();
    let mut piezas = Vec::with_capacity(crudas.len());
    for (i, w) in crudas.iter().enumerate() {
        let abierta = w.ends_with('*') && i + 1 == crudas.len();
        let n = texto::normalizar(w);
        if n.is_empty() {
            continue;
        }
        piezas.push(if abierta && n.chars().count() >= 3 {
            Pieza::Prefijo(n)
        } else {
            Pieza::Exacta(n)
        });
    }
    (!piezas.is_empty()).then_some(Patron { piezas, categoria })
}

/// Las otras formas de un patrón de una sola palabra exacta.
fn otras_formas(p: &Patron) -> Vec<Patron> {
    match p.piezas.as_slice() {
        [Pieza::Exacta(w)] => lexico::formas(w)
            .into_iter()
            .map(|f| Patron {
                piezas: vec![Pieza::Exacta(f)],
                categoria: p.categoria,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Las reglas compiladas para unos ajustes.
#[derive(Debug, Default)]
pub struct Reglas {
    /// Por la primera palabra exacta.
    por_inicio: HashMap<String, Vec<Patron>>,
    /// Las que empiezan por un prefijo.
    abiertas: Vec<Patron>,
    excepciones: Vec<Patron>,
}

/// Una coincidencia: las palabras `desde..hasta` de la letra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coincidencia {
    pub desde: usize,
    pub hasta: usize,
    pub categoria: Categoria,
}

impl Reglas {
    /// Compila las categorías elegidas, las expresiones propias y las
    /// excepciones.
    #[must_use]
    pub fn nuevas(categorias: &[Categoria], propias: &[String], excepciones: &[String]) -> Self {
        Self::con_lexico(categorias, propias, excepciones, false, &[])
    }

    /// Como [`Reglas::nuevas`], con las palabras suaves y los paquetes
    /// regionales elegidos ([`lexico`]). Cada palabra suelta se busca también en
    /// sus otras formas (singular y plural), y las excepciones igual.
    #[must_use]
    pub fn con_lexico(
        categorias: &[Categoria],
        propias: &[String],
        excepciones: &[String],
        suaves: bool,
        regiones: &[Region],
    ) -> Self {
        let mut r = Self::default();
        let mut meter = |p: Patron| {
            // Las de varias palabras también se buscan pegadas ("hijodeputa"),
            // que es como queda un "hijo-de-puta" al normalizar.
            if p.piezas.len() > 1 && p.piezas.iter().all(|x| matches!(x, Pieza::Exacta(_))) {
                let pegada: String = p
                    .piezas
                    .iter()
                    .map(|x| match x {
                        Pieza::Exacta(s) | Pieza::Prefijo(s) => s.as_str(),
                    })
                    .collect();
                r.insertar(Patron {
                    piezas: vec![Pieza::Exacta(pegada)],
                    categoria: p.categoria,
                });
            }
            for f in otras_formas(&p) {
                r.insertar(f);
            }
            r.insertar(p);
        };
        for c in categorias {
            for e in diccionarios::de(*c) {
                if let Some(p) = patron(e, *c) {
                    meter(p);
                }
            }
        }
        if suaves {
            for (c, e) in lexico::SUAVES {
                if categorias.contains(c) {
                    if let Some(p) = patron(e, *c) {
                        meter(p);
                    }
                }
            }
        }
        for (reg, c, e) in lexico::REGIONALES {
            if regiones.contains(reg) && categorias.contains(c) {
                if let Some(p) = patron(e, *c) {
                    meter(p);
                }
            }
        }
        for e in propias {
            if let Some(p) = patron(e, Categoria::Personalizada) {
                meter(p);
            }
        }
        r.excepciones = excepciones
            .iter()
            .filter_map(|e| patron(e, Categoria::Personalizada))
            .flat_map(|p| {
                let mut v = otras_formas(&p);
                v.push(p);
                v
            })
            .collect();
        r
    }

    fn insertar(&mut self, p: Patron) {
        match &p.piezas[0] {
            Pieza::Exacta(s) => self.por_inicio.entry(s.clone()).or_default().push(p),
            Pieza::Prefijo(_) => self.abiertas.push(p),
        }
    }

    #[must_use]
    pub fn vacias(&self) -> bool {
        self.por_inicio.is_empty() && self.abiertas.is_empty()
    }

    fn casa_en(p: &Patron, palabras: &[String], i: usize) -> bool {
        p.piezas.len() <= palabras.len() - i
            && p.piezas.iter().zip(&palabras[i..]).all(|(x, w)| x.casa(w))
    }

    /// Busca en una secuencia de palabras ya normalizadas. Una palabra vacía (la
    /// puntuación suelta) no casa con nada. Lo que cae entero dentro de una
    /// excepción no cuenta.
    #[must_use]
    pub fn buscar(&self, palabras: &[String]) -> Vec<Coincidencia> {
        let mut excluidas = vec![false; palabras.len()];
        for i in 0..palabras.len() {
            for e in &self.excepciones {
                if Self::casa_en(e, palabras, i) {
                    for x in &mut excluidas[i..i + e.piezas.len()] {
                        *x = true;
                    }
                }
            }
        }
        let mut salida = Vec::new();
        for i in 0..palabras.len() {
            if palabras[i].is_empty() {
                continue;
            }
            let candidatos = self
                .por_inicio
                .get(&palabras[i])
                .into_iter()
                .flatten()
                .chain(&self.abiertas);
            // La más larga que case: "hijo de puta" antes que "puta".
            let mejor = candidatos
                .filter(|p| Self::casa_en(p, palabras, i))
                .max_by_key(|p| p.piezas.len());
            if let Some(p) = mejor {
                let hasta = i + p.piezas.len();
                if excluidas[i..hasta].iter().all(|x| *x) {
                    continue;
                }
                salida.push(Coincidencia {
                    desde: i,
                    hasta,
                    categoria: p.categoria,
                });
            }
        }
        salida
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Vec<String> {
        s.split_whitespace().map(texto::normalizar).collect()
    }

    fn todas() -> Reglas {
        Reglas::nuevas(&Categoria::TODAS, &[], &[])
    }

    #[test]
    fn coincidencias_exactas_y_con_mayusculas_tildes_y_signos() {
        let r = todas();
        let c = r.buscar(&n("Qué MIERDA, cabrón!"));
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].categoria, Categoria::Groserias);
        assert_eq!((c[1].desde, c[1].hasta), (2, 3));
    }

    #[test]
    fn no_hay_coincidencias_parciales_dentro_de_palabras_inocuas() {
        let r = todas();
        for inocua in [
            "computadora",
            "class",
            "assassin",
            "passport",
            "cucumber",
            "disputa",
            "Scunthorpe",
        ] {
            assert!(r.buscar(&n(inocua)).is_empty(), "{inocua}");
        }
    }

    #[test]
    fn un_prefijo_explicito_tapa_sus_derivadas() {
        let r = todas();
        assert_eq!(
            r.buscar(&n("fucking hell")).first().unwrap().categoria,
            Categoria::Groserias
        );
        assert_eq!(r.buscar(&n("motherfuckers")).len(), 1);
    }

    #[test]
    fn las_expresiones_compuestas_ganan_a_sus_palabras_y_se_reconocen_pegadas() {
        let r = todas();
        let c = r.buscar(&n("eres un hijo de puta"));
        assert!(c.iter().any(|c| (c.desde, c.hasta) == (2, 5)), "{c:?}");
        assert_eq!(r.buscar(&n("hijo-de-puta")).len(), 1);
        assert_eq!(
            r.buscar(&n("filho da puta"))
                .first()
                .map(|c| c.hasta - c.desde),
            Some(3)
        );
    }

    #[test]
    fn solo_las_categorias_elegidas() {
        let r = Reglas::nuevas(&[Categoria::Groserias], &[], &[]);
        assert!(r.buscar(&n("kill the lights")).is_empty());
        assert_eq!(r.buscar(&n("shit")).len(), 1);
        let r = Reglas::nuevas(&[Categoria::Violencia], &[], &[]);
        assert_eq!(r.buscar(&n("kill the lights")).len(), 1);
    }

    #[test]
    fn expresiones_propias_y_excepciones() {
        let r = Reglas::nuevas(
            &[Categoria::Groserias],
            &["mi ex".into(), "tóxico".into()],
            &["damn".into(), "me cago en".into()],
        );
        let c = r.buscar(&n("Mi ex es TOXICO damn"));
        assert_eq!(
            c.iter().map(|c| c.categoria).collect::<Vec<_>>(),
            [Categoria::Personalizada; 2]
        );
        assert!(
            r.buscar(&n("me cago en todo")).is_empty(),
            "excepción de varias palabras"
        );
    }

    #[test]
    fn la_normalizacion_multilingue_reconoce_espanol_ingles_y_portugues() {
        let r = todas();
        assert!(!r.buscar(&n("CARALHO")).is_empty());
        assert!(!r.buscar(&n("Bitch")).is_empty());
        assert!(!r.buscar(&n("Pendéjo")).is_empty());
        assert!(
            r.buscar(&n("ano nuevo")).is_empty(),
            "la ñ no se pierde: año no es ano"
        );
    }

    #[test]
    fn el_plural_y_el_singular_se_tapan_aunque_solo_este_uno() {
        let r = Reglas::nuevas(&[Categoria::Sexual], &[], &[]);
        assert_eq!(r.buscar(&n("una teta")).len(), 1, "teta, por tetas");
        let r = Reglas::nuevas(&[Categoria::Insultos], &[], &[]);
        assert_eq!(r.buscar(&n("unos idiotas")).len(), 1);
        let r = Reglas::nuevas(&[Categoria::Groserias], &[], &[]);
        assert_eq!(r.buscar(&n("son unos cabrones")).len(), 1);
        assert!(r.buscar(&n("clase de piano hermano")).is_empty());
    }

    #[test]
    fn las_suaves_solo_si_se_piden_y_en_su_categoria() {
        let sin = Reglas::con_lexico(&[Categoria::Insultos], &[], &[], false, &[]);
        assert!(sin.buscar(&n("ese desgraciado maldecido")).is_empty());
        let con = Reglas::con_lexico(&[Categoria::Insultos], &[], &[], true, &[]);
        assert_eq!(con.buscar(&n("ese desgraciado maldecido")).len(), 2);
        let otra = Reglas::con_lexico(&[Categoria::Religion], &[], &[], true, &[]);
        assert!(otra.buscar(&n("ese desgraciado")).is_empty());
    }

    #[test]
    fn la_jerga_regional_solo_con_su_paquete() {
        let general = Reglas::con_lexico(&[Categoria::Sexual], &[], &[], false, &[]);
        assert!(general.buscar(&n("un bicho en el pico")).is_empty());
        let caribe = Reglas::con_lexico(&[Categoria::Sexual], &[], &[], false, &[Region::Caribe]);
        assert_eq!(caribe.buscar(&n("un bicho en el pico")).len(), 1);
        let ambas = Reglas::con_lexico(
            &[Categoria::Sexual],
            &[],
            &[],
            false,
            &[Region::Caribe, Region::Chile],
        );
        assert_eq!(ambas.buscar(&n("un bicho en el pico")).len(), 2);
    }

    #[test]
    fn una_excepcion_cubre_tambien_sus_otras_formas() {
        let r = Reglas::nuevas(&[Categoria::Sexual], &[], &["tetas".to_owned()]);
        assert!(r.buscar(&n("una teta y dos tetas")).is_empty());
    }
}
