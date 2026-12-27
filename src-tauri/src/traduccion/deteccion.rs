//! El idioma de cada verso, en local, con `lingua` (Apache-2.0).
//!
//! Se detecta **por línea**: hay canciones que cambian de idioma de un verso a
//! otro. Una línea corta o ambigua ("oh, oh", "yeah") no se decide sola: toma el
//! idioma dominante de la canción, que se calcula con las líneas que sí se
//! decidieron con confianza.
//!
//! Solo se cargan los modelos de los idiomas que se pueden traducir con los
//! motores de la aplicación más los más frecuentes en la música: cada idioma
//! añade unos megas al binario y la precisión baja cuantos más candidatos hay.

use std::sync::OnceLock;

use lingua::{Language, LanguageDetector, LanguageDetectorBuilder};

/// Los idiomas que se reconocen, por su código ISO 639-1.
pub const IDIOMAS: [(Language, &str); 12] = [
    (Language::Spanish, "es"),
    (Language::English, "en"),
    (Language::Portuguese, "pt"),
    (Language::French, "fr"),
    (Language::Italian, "it"),
    (Language::Catalan, "ca"),
    (Language::German, "de"),
    (Language::Dutch, "nl"),
    (Language::Russian, "ru"),
    (Language::Japanese, "ja"),
    (Language::Korean, "ko"),
    (Language::Chinese, "zh"),
];

/// Por debajo de esta confianza una línea no se decide por sí misma.
const CONFIANZA_MINIMA: f64 = 0.55;

fn detector() -> &'static LanguageDetector {
    static D: OnceLock<LanguageDetector> = OnceLock::new();
    D.get_or_init(|| {
        LanguageDetectorBuilder::from_languages(&IDIOMAS.map(|(l, _)| l))
            .with_preloaded_language_models()
            .build()
    })
}

fn codigo(l: Language) -> &'static str {
    IDIOMAS
        .iter()
        .find(|(x, _)| *x == l)
        .map_or("und", |(_, c)| c)
}

/// El idioma de una línea si se puede decidir con confianza.
#[must_use]
pub fn de_linea(texto: &str) -> Option<&'static str> {
    let letras = texto.chars().filter(|c| c.is_alphabetic()).count();
    if letras < 3 {
        return None;
    }
    let valores = detector().compute_language_confidence_values(texto);
    let (l, c) = valores.first()?;
    // Las escrituras propias (kana, hangul, han, cirílico) se deciden con poco texto.
    let minima = if letras < 12 && !texto.chars().any(|c| !c.is_ascii() && c.is_alphabetic()) {
        0.8
    } else {
        CONFIANZA_MINIMA
    };
    (*c >= minima).then(|| codigo(*l))
}

/// El idioma de cada línea: el suyo si es claro, si no el dominante de la
/// canción; `None` en las que no tienen texto que traducir.
#[must_use]
pub fn por_linea(lineas: &[String]) -> Vec<Option<&'static str>> {
    let propios: Vec<Option<&'static str>> = lineas.iter().map(|l| de_linea(l)).collect();
    let dominante = {
        let mut cuenta: Vec<(&str, usize)> = Vec::new();
        for c in propios.iter().flatten() {
            match cuenta.iter_mut().find(|(x, _)| x == c) {
                Some((_, n)) => *n += 1,
                None => cuenta.push((c, 1)),
            }
        }
        cuenta.into_iter().max_by_key(|(_, n)| *n).map(|(c, _)| c)
    };
    // Sin ninguna línea clara, el texto entero decide (canciones de versos muy cortos).
    let dominante = dominante.or_else(|| de_linea(&lineas.join(" ")));
    lineas
        .iter()
        .zip(propios)
        .map(|(l, p)| {
            if l.chars().any(char::is_alphabetic) {
                p.or(dominante)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_el_idioma_de_cada_verso_en_una_cancion_mezclada() {
        let lineas: Vec<String> = [
            "Te quiero más que a nada en este mundo",
            "I will always love you, no matter what they say",
            "Eu sempre vou te amar, não importa o que digam",
            "oh, oh",
            "",
        ]
        .map(String::from)
        .to_vec();
        let d = por_linea(&lineas);
        assert_eq!(d[0], Some("es"));
        assert_eq!(d[1], Some("en"));
        assert_eq!(d[2], Some("pt"));
        // La línea ambigua toma el dominante (empate: alguno de los tres), y la
        // vacía no tiene idioma.
        assert!(d[3].is_some());
        assert_eq!(d[4], None);
    }

    #[test]
    fn escrituras_propias_se_deciden_con_poco_texto() {
        assert_eq!(de_linea("君の名は"), Some("ja"));
        assert_eq!(de_linea("사랑해요 정말로"), Some("ko"));
    }
}
