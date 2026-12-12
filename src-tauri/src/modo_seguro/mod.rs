//! El Modo seguro (ADR-020): tapar palabras y expresiones de una canción mientras
//! suena, sin separar la voz, sin el karaoke y sin inferencia durante la
//! reproducción.
//!
//! * [`reglas`] busca expresiones en una letra con tiempos por palabra: un
//!   sistema de reglas local, determinista y barato, con diccionarios por
//!   categoría en español, inglés y portugués, expresiones propias y
//!   excepciones. No entiende el contexto ni lo implícito: lo dice Ajustes.
//! * [`intervalos`] convierte lo encontrado en tramos de tiempo con márgenes, y
//!   dice cuánto de la canción queda cubierto.
//! * El motor (`audio::filtro`) los aplica con una envolvente de ganancia.
//!
//! **No es una garantía.** Una letra transcrita o alineada automáticamente
//! puede tener errores, y una canción preparada no es una canción verificada.
//! La interfaz lo dice así y nunca presenta como protegida una canción sin
//! filtrar.

pub mod ajustes;
pub mod diccionarios;
pub mod intervalos;
pub mod lexico;
pub mod reglas;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use self::ajustes::AjustesModoSeguro;
pub use self::lexico::Region;

/// Las líneas de una letra, como mucho, que se revisan para ocultar palabras en
/// la vista de letras; y las palabras de cada línea.
pub const MAX_LINEAS_TAPADAS: usize = 2_000;
pub const MAX_PALABRAS_POR_LINEA: usize = 200;

/// Qué palabras de cada línea tapa el Modo seguro con estos ajustes: sus
/// índices entre las palabras separadas por espacios, tal como se escribieron.
#[must_use]
pub fn tapadas_en_lineas(a: &AjustesModoSeguro, lineas: &[String]) -> Vec<Vec<u16>> {
    let reglas = reglas::Reglas::con_lexico(
        &a.categorias,
        &a.propias,
        &a.excepciones,
        a.suaves,
        &a.regiones,
    );
    lineas
        .iter()
        .take(MAX_LINEAS_TAPADAS)
        .map(|l| {
            let palabras: Vec<String> = crate::inteligencia_lirica::texto::palabras(l)
                .take(MAX_PALABRAS_POR_LINEA)
                .map(crate::inteligencia_lirica::texto::normalizar)
                .collect();
            let mut v: Vec<u16> = reglas
                .buscar(&palabras)
                .into_iter()
                .flat_map(|c| c.desde..c.hasta)
                .map(|i| i as u16)
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_vista_de_letras_sabe_que_palabras_ocultar() {
        let a = AjustesModoSeguro::default();
        let t = tapadas_en_lineas(
            &a,
            &["Eres un hijo de puta, mi hermano".into(), "sin nada".into()],
        );
        assert_eq!(t, vec![vec![2, 3, 4], vec![]]);
    }
}

/// Las categorías que se pueden filtrar, cada una por separado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
// En TypeScript lleva otro nombre: `Categoria` ya es la de las playlists.
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "CategoriaSegura"
)]
#[serde(rename_all = "camelCase")]
pub enum Categoria {
    Groserias,
    Insultos,
    Sexual,
    Drogas,
    Violencia,
    Religion,
    /// Las expresiones que añadió la persona.
    Personalizada,
}

impl Categoria {
    pub const TODAS: [Self; 7] = [
        Self::Groserias,
        Self::Insultos,
        Self::Sexual,
        Self::Drogas,
        Self::Violencia,
        Self::Religion,
        Self::Personalizada,
    ];

    /// El bit de la categoría en la máscara que viaja al móvil.
    #[must_use]
    pub fn bit(self) -> u8 {
        1 << (self as u8)
    }
}
