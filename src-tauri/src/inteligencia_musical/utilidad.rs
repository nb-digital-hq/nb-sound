//! La utilidad con la que se comparan alternativas: una suma de términos con
//! nombre, peso y procedencia.
//!
//! **Por qué una suma explicada.** Un número sin desglose no se puede
//! recalibrar ni explicar: si una transición se eligió porque su frontera
//! estructural pesó más que el choque armónico, eso tiene que poder leerse. Los
//! pesos por defecto son conservadores y dicen de dónde salen
//! ([`Procedencia`]); ninguno se presenta como resultado científico si no lo es.
//! La investigación mostró que la calidad técnica explica poco de la preferencia
//! humana (R² de 0,055 en S19, F0006): la utilidad evita defectos y ordena
//! opciones razonables, no mide arte.

use super::priors::Procedencia;

/// Un término de la utilidad.
#[derive(Debug, Clone, PartialEq)]
pub struct Termino {
    pub clave: &'static str,
    /// El valor del rasgo, normalmente de -1 a 1.
    pub valor: f64,
    pub peso: f64,
    pub procedencia: Procedencia,
}

/// La utilidad de una alternativa, con sus términos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Utilidad {
    pub terminos: Vec<Termino>,
}

impl Utilidad {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade un término.
    pub fn sumar(&mut self, clave: &'static str, valor: f64, peso: f64, procedencia: Procedencia) {
        if valor.is_finite() {
            self.terminos.push(Termino {
                clave,
                valor,
                peso,
                procedencia,
            });
        }
    }

    #[must_use]
    pub fn total(&self) -> f64 {
        self.terminos.iter().map(|t| t.valor * t.peso).sum()
    }

    /// Las claves de los términos que más aportan, en un sentido o en otro:
    /// lo que se guarda como motivo de la decisión.
    #[must_use]
    pub fn motivos(&self, cuantos: usize) -> Vec<&'static str> {
        let mut v: Vec<&Termino> = self.terminos.iter().filter(|t| t.valor != 0.0).collect();
        v.sort_by(|a, b| {
            (b.valor * b.peso)
                .abs()
                .total_cmp(&(a.valor * a.peso).abs())
        });
        v.into_iter().take(cuantos).map(|t| t.clave).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_utilidad_suma_y_explica_por_lo_que_mas_pesa() {
        let mut u = Utilidad::new();
        u.sumar("frontera", 1.0, 0.4, Procedencia::Hallazgo("F0003"));
        u.sumar("choque", -0.5, 1.0, Procedencia::Convencion);
        u.sumar("nada", 0.0, 9.0, Procedencia::Convencion);
        u.sumar("roto", f64::NAN, 1.0, Procedencia::Convencion);
        assert!((u.total() - (-0.1)).abs() < 1e-12);
        assert_eq!(u.motivos(2), vec!["choque", "frontera"]);
    }
}
