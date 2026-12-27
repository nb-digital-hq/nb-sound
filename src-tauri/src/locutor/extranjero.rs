//! Palabras inglesas dichas por una voz en español o en portugués (ADR-022).
//!
//! Los nombres de artistas y de canciones mezclan idiomas: «Dove Cameron» leído con
//! las reglas del español no se reconoce. Quien presenta en una radio de aquí no
//! cambia de voz ni de acento: dice el nombre inglés con los sonidos de su idioma.
//! Eso hace este módulo, con una tabla de palabras (`ingles.txt`) y su pronunciación.
//!
//! La tabla es un extracto del diccionario de pronunciación de CMU (BSD-2-Clause) más
//! los nombres artísticos que allí no están. Cada línea es `palabra[*][+] FONEMAS`: con
//! `*`, la palabra también existe en español; con `+`, en portugués. Esas solo se leen
//! en inglés si tienen al lado otra que sí lo es.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::fonemas::Dialecto;

const TABLA: &str = include_str!("ingles.txt");

struct Entrada {
    fonos: &'static str,
    en_espanol: bool,
    en_portugues: bool,
}

fn tabla() -> &'static HashMap<&'static str, Entrada> {
    static LEIDA: OnceLock<HashMap<&'static str, Entrada>> = OnceLock::new();
    LEIDA.get_or_init(|| {
        TABLA
            .lines()
            .filter_map(|l| l.split_once(' '))
            .map(|(clave, fonos)| {
                let palabra = clave.trim_end_matches(['*', '+']);
                let marcas = &clave[palabra.len()..];
                let e = Entrada {
                    fonos,
                    en_espanol: marcas.contains('*'),
                    en_portugues: marcas.contains('+'),
                };
                (palabra, e)
            })
            .collect()
    })
}

/// Si la palabra (en minúsculas) está en la tabla.
#[must_use]
pub fn conocida(palabra: &str) -> bool {
    tabla().contains_key(palabra)
}

/// Sin tildes: «Beyoncé» y «Beyonce» son la misma.
fn plegada(palabra: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    palabra.nfd().filter(char::is_ascii).collect()
}

/// Ortografía que ni el español ni el portugués tienen: la palabra no está en la tabla,
/// pero tampoco se lee con las reglas de aquí.
fn escrita_en_ingles(p: &str) -> bool {
    const GRUPOS: [&str; 9] = ["sh", "ck", "th", "ght", "wh", "ee", "oo", "ow", "tch"];
    p.len() > 3 && p.is_ascii() && GRUPOS.iter().any(|g| p.contains(g))
}

/// Qué piezas de una frase se dicen a la inglesa. Una palabra que existe en los dos
/// idiomas toma el de su vecina: «come» en «Come Together», no en «come pan».
pub(super) fn cuales(piezas: &[String], idioma: &str) -> Vec<bool> {
    let clases: Vec<Option<bool>> = piezas
        .iter()
        .map(|p| match tabla().get(plegada(p).as_str()) {
            Some(e) if idioma == "pt" => Some(!e.en_portugues),
            Some(e) => Some(!e.en_espanol),
            None => escrita_en_ingles(p).then_some(true),
        })
        .collect();
    let segura = |k: Option<usize>| k.and_then(|k| clases.get(k)) == Some(&Some(true));
    (0..piezas.len())
        .map(|k| match clases[k] {
            Some(false) => segura(k.checked_sub(1)) || segura(Some(k + 1)),
            c => c.is_some(),
        })
        .collect()
}

/// La letra con que se escribe cada vocal de la palabra: la átona inglesa («ə») se dice
/// aquí como está escrita («Cameron» acaba en «on»; «Taylor», en «or»).
fn letras_de_vocales(palabra: &str, cuantas: usize) -> Vec<Option<char>> {
    let cs: Vec<char> = palabra.chars().collect();
    let vocal = |k: usize| {
        "aeiou".contains(cs[k])
            || (cs[k] == 'y' && k > 0 && !cs.get(k + 1).is_some_and(|c| "aeiou".contains(*c)))
    };
    let mut grupos: Vec<String> = Vec::new();
    for (k, c) in cs.iter().enumerate().filter(|(k, _)| vocal(*k)) {
        match grupos.last_mut() {
            Some(g) if k > 0 && vocal(k - 1) => g.push(*c),
            _ => grupos.push(c.to_string()),
        }
    }
    // La «e» muda del final («Drake») no suena.
    if grupos.len() == cuantas + 1 && palabra.ends_with('e') {
        grupos.pop();
    }
    if grupos.len() != cuantas {
        return vec![None; cuantas];
    }
    grupos
        .iter()
        .map(|g| (g != "ou").then(|| g.chars().last()).flatten())
        .collect()
}

fn vocal(base: &str, tonica: bool, letra: Option<char>, pt: bool) -> &'static str {
    match base {
        "AA" | "AH" if tonica && letra == Some('o') => abierta('o', pt),
        "AH" | "ER" if !tonica => match letra {
            Some('a') => "a",
            Some('i' | 'y') => "i",
            Some('o') => "o",
            Some('u') if base == "AH" => "u",
            _ => "e",
        },
        "AA" | "AH" => "a",
        "AE" if pt => "ɛ",
        "AE" => "a",
        "AO" => abierta('o', pt),
        "EH" => abierta('e', pt),
        "ER" => "e",
        "AW" => "aʊ",
        "AY" => "aɪ",
        "EY" => "eɪ",
        "OY" => "oɪ",
        "IH" | "IY" => "i",
        "OW" => "o",
        _ => "u",
    }
}

fn abierta(c: char, pt: bool) -> &'static str {
    match (c, pt) {
        ('o', true) => "ɔ",
        ('o', false) => "o",
        (_, true) => "ɛ",
        _ => "e",
    }
}

/// Lo que rodea a una consonante.
struct Sitio {
    primera: bool,
    ultima: bool,
    tras_vocal: bool,
    ante_vocal: bool,
    ante_i: bool,
}

fn consonante(base: &str, s: &Sitio, d: Dialecto) -> &'static str {
    if d.idioma() == "pt" {
        return consonante_pt(base, s, d == Dialecto::PtBrasil);
    }
    let entre = s.tras_vocal && s.ante_vocal;
    match base {
        "B" if entre => "β",
        "B" => "b",
        "V" if s.ultima => "f",
        "V" if entre => "β",
        "V" => "b",
        "D" | "DH" if entre => "ð",
        "D" | "DH" => "d",
        "G" if entre => "ɣ",
        "TH" if d == Dialecto::EsEspana => "θ",
        "TH" => "t",
        "HH" => "x",
        "JH" | "ZH" if s.ultima => "tʃ",
        "JH" | "ZH" => "ʝ",
        "Y" if s.primera => "ʝ",
        "R" if s.primera => "r",
        "R" => "ɾ",
        "Z" => "s",
        _ => comun(base),
    }
}

fn consonante_pt(base: &str, s: &Sitio, brasil: bool) -> &'static str {
    match base {
        "T" if brasil && s.ante_i => "tʃ",
        "D" if brasil && s.ante_i => "dʒ",
        "TH" => "t",
        "DH" => "d",
        "V" => "v",
        "B" => "b",
        "D" => "d",
        "JH" => "dʒ",
        "ZH" => "ʒ",
        "Z" => "z",
        "L" if brasil && !s.ante_vocal => "ʊ",
        "HH" => {
            if brasil {
                "x"
            } else {
                "ʁ"
            }
        }
        "R" if s.primera => consonante_pt("HH", s, brasil),
        "R" if s.ante_vocal => "ɾ",
        "R" if brasil => "r",
        "R" => "ɹ",
        _ => comun(base),
    }
}

fn comun(base: &str) -> &'static str {
    match base {
        "CH" => "tʃ",
        "F" => "f",
        "G" => "ɡ",
        "K" => "k",
        "L" => "l",
        "M" => "m",
        "N" => "n",
        "NG" => "ŋ",
        "P" => "p",
        "S" => "s",
        "SH" => "ʃ",
        "T" => "t",
        "W" => "w",
        "Y" => "j",
        _ => "",
    }
}

fn es_vocal(fono: &str) -> bool {
    fono.ends_with(|c: char| c.is_ascii_digit())
}

/// Los fonemas de una palabra inglesa con los sonidos del español o el portugués.
/// `None`: no está en la tabla.
pub(super) fn decir(palabra: &str, dialecto: Dialecto) -> Option<String> {
    let palabra = plegada(palabra);
    let entrada = tabla().get(palabra.as_str())?;
    let fonos: Vec<&str> = entrada.fonos.split(' ').collect();
    Some(adaptar(&palabra, &fonos, dialecto))
}

fn adaptar(palabra: &str, fonos: &[&str], dialecto: Dialecto) -> String {
    let pt = dialecto.idioma() == "pt";
    let vocales = fonos.iter().filter(|x| es_vocal(x)).count();
    let letras = letras_de_vocales(palabra, vocales);
    let mut out = String::new();
    let mut cual = 0;
    for (k, x) in fonos.iter().enumerate() {
        let sig = fonos.get(k + 1);
        if es_vocal(x) {
            let (base, acento) = x.split_at(x.len() - 1);
            if acento == "1" {
                out.push('ˈ');
            }
            out.push_str(vocal(base, acento != "0", letras[cual], pt));
            cual += 1;
            // La «r» que el inglés lleva dentro de la vocal, aquí suena.
            if base == "ER" {
                let s = Sitio {
                    primera: false,
                    ultima: sig.is_none(),
                    tras_vocal: true,
                    ante_vocal: sig.is_some_and(|x| es_vocal(x)),
                    ante_i: false,
                };
                out.push_str(consonante("R", &s, dialecto));
            } else if base == "OW" && sig.is_none() && acento == "1" {
                out.push('ʊ');
            }
            continue;
        }
        let s = Sitio {
            primera: k == 0,
            ultima: sig.is_none(),
            tras_vocal: k > 0 && es_vocal(fonos[k - 1]),
            ante_vocal: sig.is_some_and(|x| es_vocal(x)),
            ante_i: sig.filter(|x| es_vocal(x)).is_some_and(|x| {
                let (base, acento) = x.split_at(x.len() - 1);
                vocal(base, acento != "0", letras[cual], pt) == "i"
            }),
        };
        out.push_str(consonante(x, &s, dialecto));
    }
    out
}

/// Una palabra con ortografía inglesa que no está en la tabla: se arregla su escritura
/// para que las reglas de aquí la lean parecida.
pub(super) fn a_la_nuestra(palabra: &str, idioma: &str) -> String {
    let mut p = plegada(palabra);
    let sh = if idioma == "pt" { "ch" } else { "sh" };
    for (de, a) in [
        ("ght", "t"),
        ("tch", "ch"),
        ("sh", sh),
        ("ck", "k"),
        ("th", "t"),
        ("wh", "w"),
        ("ee", "i"),
        ("oo", "u"),
        ("ow", "ou"),
    ] {
        p = p.replace(de, a);
    }
    p
}

#[cfg(test)]
mod pruebas {
    use super::super::fonemas::fonemas;
    use super::*;

    fn es(t: &str) -> String {
        fonemas(t, Dialecto::EsAmerica, None)
    }

    #[test]
    fn los_nombres_ingleses_suenan_a_ingles_con_sonidos_del_espanol() {
        assert_eq!(es("Dove Cameron"), "dˈof kˈameɾon");
        assert_eq!(es("Taylor Swift"), "tˈeɪloɾ swˈift");
        assert_eq!(es("Michael Jackson"), "mˈaɪkel ʝˈakson");
        assert_eq!(es("Drake"), "dɾˈeɪk");
        assert_eq!(es("Beyoncé"), es("Beyonce"));
        assert_eq!(es("en bi Sound"), "en bˈi sˈaʊnd");
    }

    /// La primera tabla se dejó las más comunes: sin ellas, medio repertorio se leía mal.
    #[test]
    fn las_palabras_de_los_titulos_mas_corrientes_estan() {
        for p in [
            "love", "girls", "fire", "summer", "blue", "sun", "sky", "heart", "night", "baby",
            "dance",
        ] {
            assert!(conocida(p), "{p}");
        }
        assert_eq!(es("Bad Bunny"), "bˈad bˈani");
        assert_eq!(es("Billie Jean"), "bˈili ʝˈin");
        assert_eq!(es("Imagine"), "imˈaʝin");
    }

    #[test]
    fn lo_que_es_de_aqui_se_lee_como_siempre() {
        for t in [
            "Shakira",
            "Camila Cabello",
            "Juanes",
            "Carlos Vives",
            "Selena",
        ] {
            for p in t.to_lowercase().split(' ') {
                assert!(!conocida(p), "{p}");
            }
        }
        let frase: Vec<String> = "la gente come pan y no se va sin red a las once"
            .split(' ')
            .map(str::to_owned)
            .collect();
        assert!(cuales(&frase, "es").iter().all(|x| !x));
    }

    #[test]
    fn la_palabra_de_dos_idiomas_toma_el_de_su_vecina() {
        let v = |t: &str| {
            let p: Vec<String> = t.split(' ').map(str::to_owned).collect();
            cuales(&p, "es")
        };
        assert_eq!(v("come together"), [true, true]);
        assert_eq!(v("come pan"), [false, false]);
    }

    #[test]
    fn en_portugues_se_adapta_a_sus_sonidos() {
        let p = |t| fonemas(t, Dialecto::PtBrasil, None);
        assert_eq!(p("Taylor Swift"), "tˈeɪlor swˈift");
        assert_eq!(p("Justin"), "dʒˈastʃin");
        assert_eq!(p("Harry"), "xˈɛɾi");
    }

    #[test]
    fn la_tabla_se_lee_entera_y_sin_fonemas_desconocidos() {
        for (p, e) in tabla() {
            let fonos: Vec<&str> = e.fonos.split(' ').collect();
            for d in [Dialecto::EsEspana, Dialecto::PtBrasil, Dialecto::PtPortugal] {
                assert!(!adaptar(p, &fonos, d).is_empty(), "{p}");
            }
            for f in fonos.iter().filter(|f| !es_vocal(f)) {
                let s = Sitio {
                    primera: false,
                    ultima: false,
                    tras_vocal: false,
                    ante_vocal: true,
                    ante_i: false,
                };
                assert!(
                    !consonante(f, &s, Dialecto::EsAmerica).is_empty(),
                    "{p}: {f}"
                );
            }
        }
        assert!(tabla().len() > 8000);
    }
}
