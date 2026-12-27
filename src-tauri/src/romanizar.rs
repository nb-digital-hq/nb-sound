//! Romanización local de letras para el modo bilingüe (ADR-020): cirílico, griego, kana
//! japonés y hangul coreano al alfabeto latino.
//!
//! Es el mismo algoritmo y las mismas tablas que `src/lib/core/romanizar.ts` de la interfaz
//! (las pruebas de los dos lados usan los mismos casos): el escritorio la calcula para
//! enviarla al teléfono con la letra (`romanized_lines`), y NB Sound Mobile la muestra sin
//! reimplementarla. El kanji y el chino no se romanizan: su lectura depende del contexto y
//! no se inventa. Lo que no se sabe pasar se deja como está.

fn cirilico(c: char) -> Option<&'static str> {
    Some(match c {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'е' => "e",
        'ё' => "yo",
        'ж' => "zh",
        'з' => "z",
        'и' => "i",
        'й' => "y",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'у' => "u",
        'ф' => "f",
        'х' => "kh",
        'ц' => "ts",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "shch",
        'ъ' => "",
        'ы' => "y",
        'ь' => "",
        'э' => "e",
        'ю' => "yu",
        'я' => "ya",
        'і' => "i",
        'ї' => "yi",
        'є' => "ye",
        'ґ' => "g",
        'ў' => "u",
        _ => return None,
    })
}
fn griego(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => "a",
        'ά' => "a",
        'β' => "v",
        'γ' => "g",
        'δ' => "d",
        'ε' => "e",
        'έ' => "e",
        'ζ' => "z",
        'η' => "i",
        'ή' => "i",
        'θ' => "th",
        'ι' => "i",
        'ί' => "i",
        'ϊ' => "i",
        'ΐ' => "i",
        'κ' => "k",
        'λ' => "l",
        'μ' => "m",
        'ν' => "n",
        'ξ' => "x",
        'ο' => "o",
        'ό' => "o",
        'π' => "p",
        'ρ' => "r",
        'σ' => "s",
        'ς' => "s",
        'τ' => "t",
        'υ' => "y",
        'ύ' => "y",
        'ϋ' => "y",
        'ΰ' => "y",
        'φ' => "f",
        'χ' => "ch",
        'ψ' => "ps",
        'ω' => "o",
        'ώ' => "o",
        _ => return None,
    })
}
fn kana(c: char) -> Option<&'static str> {
    Some(match c {
        'あ' => "a",
        'い' => "i",
        'う' => "u",
        'え' => "e",
        'お' => "o",
        'か' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' => "ji",
        'ず' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'ぢ' => "ji",
        'づ' => "zu",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' => "ya",
        'ゆ' => "yu",
        'よ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' => "wa",
        'を' => "o",
        'ん' => "n",
        'ゔ' => "vu",
        'ぁ' => "a",
        'ぃ' => "i",
        'ぅ' => "u",
        'ぇ' => "e",
        'ぉ' => "o",
        _ => return None,
    })
}
fn pequena(c: char) -> Option<&'static str> {
    Some(match c {
        'ゃ' => "ya",
        'ゅ' => "yu",
        'ょ' => "yo",
        _ => return None,
    })
}
const HANGUL_INICIAL: [&str; 19] = [
    "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p",
    "h",
];
const HANGUL_VOCAL: [&str; 21] = [
    "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we",
    "wi", "yu", "eu", "ui", "i",
];
const HANGUL_FINAL: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p",
    "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];

fn hangul(c: u32) -> String {
    let s = c - 0xac00;
    let (i, v, f) = (
        (s / 588) as usize,
        ((s % 588) / 28) as usize,
        (s % 28) as usize,
    );
    format!(
        "{}{}{}",
        HANGUL_INICIAL.get(i).unwrap_or(&""),
        HANGUL_VOCAL.get(v).unwrap_or(&""),
        HANGUL_FINAL.get(f).unwrap_or(&"")
    )
}

/// Si un texto tiene letras no latinas que se sepan pasar.
#[must_use]
pub fn necesita(texto: &str) -> bool {
    texto.chars().any(|c| {
        matches!(u32::from(c), 0x0370..=0x03ff | 0x0400..=0x04ff | 0x3040..=0x30ff | 0xac00..=0xd7a3)
    })
}

fn mayuscula(original: char, latino: &str) -> String {
    let es_mayuscula = original.to_lowercase().next() != Some(original);
    let mut cs = latino.chars();
    match (es_mayuscula, cs.next()) {
        (true, Some(p)) => p.to_uppercase().chain(cs).collect(),
        _ => latino.to_owned(),
    }
}

/// Katakana a hiragana: el mismo bloque desplazado 0x60.
fn a_hiragana(c: char) -> char {
    let n = u32::from(c);
    if (0x30a1..=0x30f6).contains(&n) {
        char::from_u32(n - 0x60).unwrap_or(c)
    } else {
        c
    }
}

fn letra_suelta(original: char) -> String {
    let minuscula = original.to_lowercase().next().unwrap_or(original);
    if let Some(l) = cirilico(minuscula).or_else(|| griego(minuscula)) {
        return mayuscula(original, l);
    }
    let c = u32::from(original);
    if (0xac00..=0xd7a3).contains(&c) {
        return hangul(c);
    }
    original.to_string()
}

fn silaba_kana(k: char, siguiente: Option<char>) -> (String, bool) {
    let silaba = kana(k).unwrap_or("");
    let y = siguiente.map(a_hiragana).and_then(pequena);
    match y {
        Some(y) if silaba.ends_with('i') => {
            let base = &silaba[..silaba.len() - 1];
            let s = if base.ends_with("sh") || base.ends_with("ch") || base.ends_with('j') {
                format!("{base}{}", &y[1..])
            } else {
                format!("{base}{y}")
            };
            (s, true)
        }
        _ => (silaba.to_owned(), false),
    }
}

fn doblar(silaba: &str) -> String {
    let primera = if silaba.starts_with("ch") {
        't'
    } else {
        silaba.chars().next().unwrap_or('t')
    };
    format!("{primera}{silaba}")
}

/// El texto con lo que se sabe pasar en alfabeto latino.
#[must_use]
pub fn romanizar(texto: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let letras: Vec<char> = texto.nfc().collect();
    let mut salida = String::new();
    let mut duplicar = false;
    let mut k = 0;
    while k < letras.len() {
        let original = letras[k];
        let h = a_hiragana(original);
        if h == 'っ' {
            duplicar = true;
        } else if original == 'ー' {
            if let Some(u) = salida.chars().last() {
                salida.push(u);
            }
        } else if kana(h).is_some() {
            let (silaba, junta) = silaba_kana(h, letras.get(k + 1).copied());
            if junta {
                k += 1;
            }
            salida.push_str(&if duplicar { doblar(&silaba) } else { silaba });
            duplicar = false;
        } else {
            salida.push_str(&letra_suelta(original));
        }
        k += 1;
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;

    // Los mismos casos que `src/lib/core/romanizar.test.ts`.
    #[test]
    fn romaniza_igual_que_la_interfaz() {
        assert_eq!(romanizar("Привет, мир"), "Privet, mir");
        assert_eq!(romanizar("καλημέρα"), "kalimera");
        assert_eq!(romanizar("きょう"), "kyou");
        assert_eq!(romanizar("ちょっと"), "chotto");
        assert_eq!(romanizar("カラオケ"), "karaoke");
        assert_eq!(romanizar("한국"), "hanguk");
        assert_eq!(romanizar("Hola 漢字"), "Hola 漢字");
        assert!(necesita("한국") && !necesita("Hola 漢字"));
    }
}
