//! Los títulos automáticos de los mashups y de las sesiones del DJ.
//!
//! **Qué se busca.** Un título que diga algo del contenido ("Noche de house
//! intensa") y no un número ("Mashup 7") ni el pedido copiado entero. Se arma
//! con lo que el sistema sabe (estilo, energía, género dominante, actividad),
//! en el idioma de la interfaz en el momento de crearlo, y es determinista: la
//! misma semilla elige las mismas palabras. Si otro ya se llama igual, se
//! distingue con un ordinal romano, que no depende del idioma.
//!
//! No hay un modelo de lenguaje: un título corto y fiable vale más que uno
//! ingenioso que a veces no tiene sentido.

use crate::idioma::{self, Idioma};

/// Los rasgos que dan nombre a algo que suena.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rasgos<'a> {
    /// De 0 a 1, la energía media.
    pub energia: Option<f64>,
    /// El género que más suena, tal como lo escriben las etiquetas.
    pub genero: Option<&'a str>,
    /// La actividad o el ambiente pedido (`focus_score`, `workout_score`…),
    /// el eje dominante de una intención del DJ.
    pub eje: Option<&'a str>,
    /// La forma de la energía (`progressive`, `descending`, `wave`, `peak`).
    pub curva: Option<&'a str>,
    pub canciones: Option<u32>,
    pub semilla: i64,
}

fn elegir<'a>(opciones: &[&'a str], semilla: i64) -> &'a str {
    opciones[(semilla.unsigned_abs() % opciones.len() as u64) as usize]
}

/// El sustantivo según la actividad o, sin ella, la energía.
fn nucleo(r: &Rasgos<'_>, i: Idioma) -> &'static str {
    let s = r.semilla;
    let por_eje = |es: &'static [&'static str],
                   en: &'static [&'static str],
                   pt: &'static [&'static str]| match i {
        Idioma::Es => elegir(es, s),
        Idioma::En => elegir(en, s),
        Idioma::Pt => elegir(pt, s),
    };
    match r.eje {
        Some("focus_score") => por_eje(
            &["Enfoque", "Concentración"],
            &["Focus", "Deep Focus"],
            &["Foco", "Concentração"],
        ),
        Some("workout_score") => por_eje(
            &["Entreno", "Impulso"],
            &["Workout", "Drive"],
            &["Treino", "Impulso"],
        ),
        Some("calmness" | "melancholy") => por_eje(
            &["Calma", "Pausa"],
            &["Calm", "Stillness"],
            &["Calma", "Pausa"],
        ),
        Some("club_energy" | "danceability") => por_eje(
            &["Pista", "Noche de baile"],
            &["Dancefloor", "Club Night"],
            &["Pista", "Noite de dança"],
        ),
        Some("darkness") => por_eje(
            &["Noche", "Penumbra"],
            &["Nightfall", "Shadows"],
            &["Noite", "Penumbra"],
        ),
        Some("euphoria" | "brightness") => por_eje(
            &["Luz", "Euforia"],
            &["Glow", "Euphoria"],
            &["Luz", "Euforia"],
        ),
        _ => match r.energia {
            Some(e) if e >= 0.7 => por_eje(
                &["Pulso", "Fuego", "Noche"],
                &["Pulse", "Fire", "Night Drive"],
                &["Pulso", "Fogo", "Noite"],
            ),
            Some(e) if e <= 0.35 => por_eje(
                &["Calma", "Brisa", "Penumbra"],
                &["Calm", "Breeze", "Dusk"],
                &["Calma", "Brisa", "Penumbra"],
            ),
            _ => por_eje(
                &["Ruta", "Viaje", "Mezcla"],
                &["Journey", "Ride", "Blend"],
                &["Rota", "Viagem", "Mistura"],
            ),
        },
    }
}

/// El calificativo de la energía y de su forma.
fn calificativo(r: &Rasgos<'_>, i: Idioma) -> Option<&'static str> {
    let t = |es, en, pt| Some(idioma_de(i, es, en, pt));
    match r.curva {
        Some("progressive") => return t("en ascenso", "Rising", "em ascensão"),
        Some("descending") => return t("en descenso", "Winding Down", "em descida"),
        Some("peak") => return t("al máximo", "Peak Time", "no auge"),
        Some("wave") => return t("en oleaje", "in Waves", "em ondas"),
        _ => {}
    }
    match r.energia {
        // Locuciones invariables: un adjetivo tendría que concordar con un
        // sustantivo que cambia con la semilla.
        Some(e) if e >= 0.75 => t("sin freno", "Heat", "sem freio"),
        Some(e) if e <= 0.3 => t("en calma", "Hush", "em calma"),
        _ => None,
    }
}

fn idioma_de(i: Idioma, es: &'static str, en: &'static str, pt: &'static str) -> &'static str {
    match i {
        Idioma::Es => es,
        Idioma::En => en,
        Idioma::Pt => pt,
    }
}

/// El género con mayúscula inicial y sin lo que lo haría largo.
fn genero(g: &str) -> Option<String> {
    let g = g.split([';', '/', ',']).next()?.trim();
    if g.is_empty() || g.chars().count() > 18 {
        return None;
    }
    let mut c = g.chars();
    let primera = c.next()?;
    Some(primera.to_uppercase().chain(c).collect())
}

/// Un título a partir de los rasgos, en el idioma `i`.
#[must_use]
pub fn titulo_en(r: &Rasgos<'_>, i: Idioma) -> String {
    let nucleo = nucleo(r, i);
    let genero = r.genero.and_then(genero);
    let calificativo = calificativo(r, i);
    let mut t = match (i, genero) {
        (Idioma::En, Some(g)) => format!("{g} {nucleo}"),
        (Idioma::Es, Some(g)) => format!("{nucleo} de {g}"),
        (Idioma::Pt, Some(g)) => format!("{nucleo} de {g}"),
        (_, None) => nucleo.to_owned(),
    };
    if let Some(c) = calificativo {
        t = match i {
            Idioma::En => format!("{t}: {c}"),
            Idioma::Es | Idioma::Pt => format!("{t} {c}"),
        };
    }
    t
}

/// Un título en el idioma actual.
#[must_use]
pub fn titulo(r: &Rasgos<'_>) -> String {
    titulo_en(r, idioma::actual())
}

/// `base` si nadie más se llama así; si no, con el primer ordinal libre (II,
/// III…). `existe` dice si un título ya está usado.
#[must_use]
pub fn distinguir(base: &str, mut existe: impl FnMut(&str) -> bool) -> String {
    if !existe(base) {
        return base.to_owned();
    }
    const ROMANOS: [&str; 19] = [
        "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
        "XVI", "XVII", "XVIII", "XIX", "XX",
    ];
    for r in ROMANOS {
        let t = format!("{base} {r}");
        if !existe(&t) {
            return t;
        }
    }
    format!("{base} {}", ROMANOS.len() + 2)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_titulo_dice_el_genero_y_la_energia_en_cada_idioma() {
        let r = Rasgos {
            energia: Some(0.8),
            genero: Some("house"),
            semilla: 0,
            ..Rasgos::default()
        };
        assert_eq!(titulo_en(&r, Idioma::Es), "Pulso de House sin freno");
        assert_eq!(titulo_en(&r, Idioma::En), "House Pulse: Heat");
        assert_eq!(titulo_en(&r, Idioma::Pt), "Pulso de House sem freio");
    }

    #[test]
    fn la_misma_semilla_da_el_mismo_titulo_y_es_corto() {
        for s in 0..50 {
            let r = Rasgos {
                energia: Some(0.5),
                genero: Some("Música urbana latina muy larga de verdad"),
                eje: Some("workout_score"),
                curva: Some("progressive"),
                canciones: Some(12),
                semilla: s,
            };
            let a = titulo_en(&r, Idioma::Es);
            assert_eq!(a, titulo_en(&r, Idioma::Es));
            assert!(a.chars().count() <= 40, "{a}");
        }
    }

    #[test]
    fn un_titulo_repetido_se_distingue_con_un_ordinal() {
        let usados = ["Calma", "Calma II"];
        assert_eq!(distinguir("Calma", |t| usados.contains(&t)), "Calma III");
        assert_eq!(distinguir("Luz", |t| usados.contains(&t)), "Luz");
    }
}
