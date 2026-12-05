//! Normalización de palabras para comparar letras con lo que se oye y para buscar
//! expresiones del Modo seguro.
//!
//! Comparar "Canción" con "cancion", "don't" con "dont" o "¡Ay!" con "ay" no es
//! cosa del modelo: es normalizar antes. La forma normal es minúsculas, sin
//! diacríticos (NFKD y fuera las marcas combinantes), sin puntuación y con los
//! apóstrofos de las contracciones pegados. La ñ y la ç se conservan como letra
//! propia: "año" y "ano" no son la misma palabra, y el Modo seguro lo necesita.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// La forma normal de una palabra. Vacía si no tenía letras ni números.
#[must_use]
pub fn normalizar(palabra: &str) -> String {
    let mut s = String::with_capacity(palabra.len());
    for c in palabra.chars().flat_map(char::to_lowercase) {
        match c {
            'ñ' => s.push('ñ'),
            'ç' => s.push('ç'),
            _ => {
                for d in c.nfkd() {
                    if is_combining_mark(d) {
                        continue;
                    }
                    if d.is_alphanumeric() {
                        s.push(d);
                    }
                }
            }
        }
    }
    s
}

/// Las palabras de un texto, tal como se escribieron (con su puntuación pegada).
pub fn palabras(texto: &str) -> impl Iterator<Item = &str> {
    texto.split_whitespace()
}

/// Una clave fonética aproximada para español, portugués e inglés: lo que suena
/// igual cuenta igual aunque se escriba distinto ("vamos"/"bamos",
/// "kiero"/"quiero", "yo"/"llo"). No pretende ser una transcripción fonética:
/// solo acerca grafías que un modelo de voz confunde.
#[must_use]
pub fn clave_fonetica(normal: &str) -> String {
    let s = normal
        .replace("qu", "k")
        .replace("ll", "y")
        .replace("ch", "x")
        .replace("sh", "x")
        .replace("ph", "f")
        .replace("ce", "se")
        .replace("ci", "si")
        .replace("ge", "je")
        .replace("gi", "ji")
        .replace("ss", "s");
    let mut out = String::with_capacity(s.len());
    let mut previo = None;
    for (i, c) in s.chars().enumerate() {
        let c = match c {
            'v' => 'b',
            'z' | 'ç' => 's',
            'c' | 'q' => 'k',
            'i' => 'y',
            'h' if i > 0 || s.len() > 1 => continue,
            otro => otro,
        };
        if previo != Some(c) {
            out.push(c);
        }
        previo = Some(c);
    }
    out
}

/// Distancia de edición (Levenshtein) por caracteres.
#[must_use]
pub fn distancia(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diag = fila[0];
        fila[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let arriba = fila[j + 1];
            fila[j + 1] = (diag + usize::from(ca != cb))
                .min(arriba + 1)
                .min(fila[j] + 1);
            diag = arriba;
        }
    }
    fila[b.len()]
}

/// Parecido entre dos palabras ya normalizadas, de 0 a 1: el mejor de la
/// escritura y de la clave fonética.
#[must_use]
pub fn parecido(a: &str, b: &str) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    let r = |x: &str, y: &str| {
        let largo = x.chars().count().max(y.chars().count()).max(1);
        1.0 - distancia(x, y) as f32 / largo as f32
    };
    let escrito = r(a, b);
    let fonetico = r(&clave_fonetica(a), &clave_fonetica(b)) * 0.95;
    escrito.max(fonetico)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_normalizacion_quita_tildes_y_puntuacion_pero_no_la_enie() {
        assert_eq!(normalizar("¡Canción!"), "cancion");
        assert_eq!(normalizar("Don't"), "dont");
        assert_eq!(normalizar("AÑO"), "año");
        assert_eq!(normalizar("coração"), "coraçao");
        assert_eq!(normalizar("—"), "");
    }

    #[test]
    fn lo_que_suena_igual_se_parece_mas_que_lo_que_se_escribe_igual() {
        assert!(parecido("bamos", "vamos") > 0.9);
        assert!(parecido("kiero", "quiero") > 0.9);
        assert!(parecido("yorar", "llorar") > 0.9);
        assert!(parecido("casa", "perro") < 0.3);
        assert_eq!(parecido("", "a"), 0.0);
    }

    #[test]
    fn la_distancia_de_edicion_es_la_clasica() {
        assert_eq!(distancia("kitten", "sitting"), 3);
        assert_eq!(distancia("", "abc"), 3);
        assert_eq!(distancia("año", "ano"), 1);
    }
}
