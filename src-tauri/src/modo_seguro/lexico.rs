//! Lo que amplía los diccionarios de fábrica sin cambiarlos: las palabras
//! suaves, los paquetes regionales y las formas de una misma palabra.
//!
//! * **Suaves.** Insultos y groserías leves ("desgraciado", "maldito") que para
//!   mucha gente no hace falta tapar. Van aparte y se activan con un interruptor;
//!   cada una pertenece a su categoría y solo cuenta si la categoría está elegida.
//! * **Regiones.** La jerga que es ofensiva en un país y corriente en otro
//!   ("concha", "pico", "bicho", "coger"). En la lista general taparía de más;
//!   en un paquete regional la activa quien la necesita.
//! * **Formas.** Singular y plural de cada palabra suelta, para que "teta" y
//!   "tetas" se tapen igual sin escribir las dos.
//!
//! Las listas se redactaron para NB Sound, no se copiaron de listas de terceros:
//! así no arrastran licencias ni términos que no se han revisado uno a uno.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Categoria;

/// Un paquete de jerga regional.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Region {
    Mexico,
    Centroamerica,
    Caribe,
    Colombia,
    Venezuela,
    Peru,
    Chile,
    Rioplatense,
    Espana,
    Brasil,
    Portugal,
    Anglosajona,
}

impl Region {
    pub const TODAS: [Self; 12] = [
        Self::Mexico,
        Self::Centroamerica,
        Self::Caribe,
        Self::Colombia,
        Self::Venezuela,
        Self::Peru,
        Self::Chile,
        Self::Rioplatense,
        Self::Espana,
        Self::Brasil,
        Self::Portugal,
        Self::Anglosajona,
    ];
}

use Categoria::{Drogas as D, Groserias as G, Insultos as I, Sexual as S, Violencia as V};

/// Las suaves, con su categoría.
pub const SUAVES: &[(Categoria, &str)] = &[
    // es
    (I, "desgraciado"),
    (I, "desgraciada"),
    (I, "maldito"),
    (I, "maldita"),
    (I, "maldecido"),
    (I, "maldecida"),
    (I, "condenado"),
    (I, "condenada"),
    (I, "miserable"),
    (I, "tonto"),
    (I, "tonta"),
    (I, "bobo"),
    (I, "boba"),
    (I, "menso"),
    (I, "mensa"),
    (I, "baboso"),
    (I, "babosa"),
    (I, "cretino"),
    (I, "cretina"),
    (I, "sinvergüenza"),
    (I, "canalla"),
    (I, "bastardo"),
    (I, "bastarda"),
    (I, "puñetero"),
    (I, "puñetera"),
    (I, "mamarracho"),
    (I, "tarugo"),
    (I, "zopenco"),
    (I, "patán"),
    (G, "maldición"),
    (G, "maldita sea"),
    (G, "maldito sea"),
    (G, "caramba"),
    (G, "caray"),
    (G, "diablos"),
    (G, "cagar"),
    (G, "cagada"),
    (G, "cagado"),
    (G, "cagarla"),
    (G, "mear"),
    (G, "meado"),
    (S, "tetas"),
    (S, "pechugona"),
    (S, "bubis"),
    (D, "borracho"),
    (D, "borracha"),
    (D, "ebrio"),
    (D, "fumado"),
    (D, "fumada"),
    (V, "puñetazo"),
    (V, "navaja"),
    // en
    (I, "dumb"),
    (I, "dumbass"),
    (I, "jerk"),
    (I, "douche"),
    (I, "douchebag"),
    (I, "scumbag"),
    (I, "dork"),
    (I, "dummy"),
    (I, "damned"),
    (G, "sucks"),
    (G, "screw you"),
    (G, "screwed"),
    (G, "freaking"),
    (G, "frickin"),
    (G, "friggin"),
    (G, "heck"),
    (G, "darn"),
    (G, "dang"),
    (S, "boobs"),
    (D, "drunk"),
    (D, "wasted"),
    // pt
    (I, "desgraçado"),
    (I, "desgraçada"),
    (I, "maldito"),
    (I, "miserável"),
    (I, "canalha"),
    (I, "nojento"),
    (I, "nojenta"),
    (I, "cretino"),
    (I, "trouxa"),
    (G, "porcaria"),
    (G, "droga de"),
    (D, "bêbado"),
    (D, "bêbada"),
];

/// Los paquetes regionales: región, categoría y expresión.
pub const REGIONALES: &[(Region, Categoria, &str)] = &[
    // México
    (Region::Mexico, G, "chingadera"),
    (Region::Mexico, G, "chingados"),
    (Region::Mexico, G, "chingao"),
    (Region::Mexico, G, "chingue su madre"),
    (Region::Mexico, G, "no mames"),
    (Region::Mexico, G, "pendejada"),
    (Region::Mexico, G, "ojete"),
    (Region::Mexico, G, "valer madre"),
    (Region::Mexico, G, "vale madre"),
    (Region::Mexico, G, "me vale madre"),
    (Region::Mexico, G, "a la verga"),
    (Region::Mexico, G, "vergazo"),
    (Region::Mexico, I, "joto"),
    (Region::Mexico, I, "naco"),
    (Region::Mexico, I, "naca"),
    (Region::Mexico, S, "chichis"),
    (Region::Mexico, S, "coger"),
    (Region::Mexico, S, "cogiendo"),
    (Region::Mexico, S, "cogerte"),
    (Region::Mexico, S, "panocha"),
    (Region::Mexico, S, "pito"),
    (Region::Mexico, D, "mota"),
    (Region::Mexico, D, "grifo"),
    (Region::Mexico, D, "tachas"),
    (Region::Mexico, V, "cuerno de chivo"),
    (Region::Mexico, V, "cuernos de chivo"),
    (Region::Mexico, V, "levantón"),
    (Region::Mexico, V, "plomazo"),
    (Region::Mexico, V, "madrazo"),
    (Region::Mexico, V, "matón"),
    // Centroamérica
    (Region::Centroamerica, I, "cerote"),
    (Region::Centroamerica, I, "playo"),
    (Region::Centroamerica, G, "culero"),
    (Region::Centroamerica, S, "pija"),
    // Caribe: Puerto Rico, República Dominicana y Cuba
    (Region::Caribe, G, "puñeta"),
    (Region::Caribe, G, "jodienda"),
    (Region::Caribe, I, "mamabicho"),
    (Region::Caribe, I, "mamao"),
    (Region::Caribe, I, "singao"),
    (Region::Caribe, I, "singada"),
    (Region::Caribe, I, "chapiadora"),
    (Region::Caribe, S, "bicho"),
    (Region::Caribe, S, "toto"),
    (Region::Caribe, S, "chocha"),
    (Region::Caribe, S, "pinga"),
    (Region::Caribe, S, "singar"),
    (Region::Caribe, S, "bellaco"),
    (Region::Caribe, S, "bellaca"),
    (Region::Caribe, S, "bellaqueo"),
    (Region::Caribe, S, "bellaquear"),
    (Region::Caribe, D, "phillie"),
    // Colombia
    (Region::Colombia, I, "careverga"),
    (Region::Colombia, I, "caremonda"),
    (Region::Colombia, I, "pirobo"),
    (Region::Colombia, I, "piroba"),
    (Region::Colombia, I, "güevón"),
    (Region::Colombia, I, "culicagado"),
    (Region::Colombia, I, "ñero"),
    (Region::Colombia, G, "hp"),
    (Region::Colombia, S, "monda"),
    (Region::Colombia, S, "chimba"),
    (Region::Colombia, S, "cuca"),
    (Region::Colombia, S, "culiar"),
    (Region::Colombia, S, "culear"),
    (Region::Colombia, S, "culiando"),
    (Region::Colombia, S, "culeando"),
    (Region::Colombia, D, "marimba"),
    (Region::Colombia, D, "tusi"),
    (Region::Colombia, D, "tussi"),
    (Region::Colombia, D, "pepas"),
    (Region::Colombia, D, "bazuco"),
    (Region::Colombia, V, "chumbimba"),
    // Venezuela
    (Region::Venezuela, I, "mamagüevo"),
    (Region::Venezuela, I, "marico"),
    (Region::Venezuela, I, "pajúo"),
    (Region::Venezuela, I, "jalabolas"),
    (Region::Venezuela, G, "coño e madre"),
    (Region::Venezuela, G, "coño de tu madre"),
    (Region::Venezuela, S, "cuca"),
    (Region::Venezuela, V, "malandro"),
    // Perú
    (Region::Peru, G, "conchasumadre"),
    (Region::Peru, G, "huevada"),
    (Region::Peru, G, "chucha"),
    (Region::Peru, I, "cojudo"),
    (Region::Peru, I, "cojuda"),
    (Region::Peru, I, "cabro"),
    (Region::Peru, S, "pichula"),
    (Region::Peru, S, "huevas"),
    (Region::Peru, D, "fumón"),
    // Chile
    (Region::Chile, G, "weá"),
    (Region::Chile, G, "chucha"),
    (Region::Chile, I, "weona"),
    (Region::Chile, I, "culiao"),
    (Region::Chile, I, "culiado"),
    (Region::Chile, I, "culiá"),
    (Region::Chile, I, "aweonao"),
    (Region::Chile, I, "aweonado"),
    (Region::Chile, I, "maraco"),
    (Region::Chile, I, "flaite"),
    (Region::Chile, S, "pico"),
    (Region::Chile, S, "raja"),
    (Region::Chile, S, "poto"),
    (Region::Chile, S, "pichula"),
    (Region::Chile, D, "pito"),
    (Region::Chile, D, "falopa"),
    // Río de la Plata: Argentina y Uruguay
    (Region::Rioplatense, G, "la concha de tu madre"),
    (Region::Rioplatense, G, "la concha de la lora"),
    (Region::Rioplatense, G, "concha"),
    (Region::Rioplatense, G, "choto"),
    (Region::Rioplatense, G, "sorete"),
    (Region::Rioplatense, I, "forro"),
    (Region::Rioplatense, I, "forra"),
    (Region::Rioplatense, I, "conchudo"),
    (Region::Rioplatense, I, "conchuda"),
    (Region::Rioplatense, I, "garca"),
    (Region::Rioplatense, I, "mogólico"),
    (Region::Rioplatense, I, "pajero"),
    (Region::Rioplatense, I, "pajera"),
    (Region::Rioplatense, I, "trolo"),
    (Region::Rioplatense, I, "trola"),
    (Region::Rioplatense, I, "ortiva"),
    (Region::Rioplatense, I, "culiado"),
    (Region::Rioplatense, S, "coger"),
    (Region::Rioplatense, S, "cogiendo"),
    (Region::Rioplatense, S, "garchar"),
    (Region::Rioplatense, S, "garchando"),
    (Region::Rioplatense, S, "pija"),
    (Region::Rioplatense, S, "poronga"),
    (Region::Rioplatense, S, "orto"),
    (Region::Rioplatense, D, "faso"),
    (Region::Rioplatense, D, "merca"),
    (Region::Rioplatense, D, "falopa"),
    (Region::Rioplatense, D, "paco"),
    // España
    (Region::Espana, G, "gilipollez"),
    (Region::Espana, G, "ostia"),
    (Region::Espana, G, "hostiazo"),
    (Region::Espana, I, "capullo"),
    (Region::Espana, I, "capulla"),
    (Region::Espana, I, "joputa"),
    (Region::Espana, I, "hijoputa"),
    (Region::Espana, I, "mamonazo"),
    (Region::Espana, I, "pringado"),
    (Region::Espana, I, "pringada"),
    (Region::Espana, I, "tonto del culo"),
    (Region::Espana, I, "bollera"),
    (Region::Espana, S, "chocho"),
    (Region::Espana, S, "cipote"),
    (Region::Espana, S, "pollas"),
    (Region::Espana, D, "farlopa"),
    (Region::Espana, D, "tripi"),
    (Region::Espana, V, "navajazo"),
    // Brasil
    (Region::Brasil, G, "puta que pariu"),
    (Region::Brasil, G, "pqp"),
    (Region::Brasil, G, "vsf"),
    (Region::Brasil, G, "vai se foder"),
    (Region::Brasil, G, "vai tomar no cu"),
    (Region::Brasil, G, "tnc"),
    (Region::Brasil, I, "filho da puta"),
    (Region::Brasil, I, "otário"),
    (Region::Brasil, I, "bicha"),
    (Region::Brasil, I, "sapatão"),
    (Region::Brasil, I, "rapariga"),
    (Region::Brasil, S, "xoxota"),
    (Region::Brasil, S, "xereca"),
    (Region::Brasil, S, "rola"),
    (Region::Brasil, S, "pica"),
    (Region::Brasil, S, "boquete"),
    (Region::Brasil, S, "putaria"),
    (Region::Brasil, S, "safadeza"),
    (Region::Brasil, S, "tesão"),
    (Region::Brasil, S, "punheta"),
    (Region::Brasil, S, "siririca"),
    (Region::Brasil, D, "beck"),
    (Region::Brasil, D, "lança perfume"),
    (Region::Brasil, V, "oitão"),
    (Region::Brasil, V, "tiroteio"),
    // Portugal
    (Region::Portugal, G, "foda-se"),
    (Region::Portugal, I, "cabrão"),
    (Region::Portugal, I, "paneleiro"),
    (Region::Portugal, I, "badalhoca"),
    (Region::Portugal, I, "badalhoco"),
    (Region::Portugal, I, "filho da puta"),
    (Region::Portugal, S, "cona"),
    (Region::Portugal, S, "mamas"),
    (Region::Portugal, S, "piça"),
    (Region::Portugal, S, "broche"),
    // Inglés de Reino Unido y Estados Unidos
    (Region::Anglosajona, G, "bloody"),
    (Region::Anglosajona, G, "bollocks"),
    (Region::Anglosajona, G, "bugger"),
    (Region::Anglosajona, G, "sod off"),
    (Region::Anglosajona, G, "arse"),
    (Region::Anglosajona, I, "arsehole"),
    (Region::Anglosajona, I, "wanker"),
    (Region::Anglosajona, I, "tosser"),
    (Region::Anglosajona, I, "twat"),
    (Region::Anglosajona, I, "prick"),
    (Region::Anglosajona, I, "bellend"),
    (Region::Anglosajona, I, "knob"),
    (Region::Anglosajona, I, "git"),
    (Region::Anglosajona, I, "slag"),
    (Region::Anglosajona, I, "skank"),
    (Region::Anglosajona, I, "hoochie"),
    (Region::Anglosajona, S, "shag"),
    (Region::Anglosajona, S, "shagging"),
    (Region::Anglosajona, S, "tits"),
    (Region::Anglosajona, S, "titties"),
    (Region::Anglosajona, S, "jizz"),
    (Region::Anglosajona, S, "dildo"),
    (Region::Anglosajona, D, "lean"),
    (Region::Anglosajona, D, "perc"),
    (Region::Anglosajona, D, "percs"),
    (Region::Anglosajona, D, "xans"),
    (Region::Anglosajona, D, "zaza"),
    (Region::Anglosajona, V, "draco"),
    (Region::Anglosajona, V, "glizzy"),
];

/// Las entradas que no se declinan: su singular o su plural es una palabra
/// corriente ("peito" es pecho; "dios" sin la s es "dio").
const SIN_FORMAS: &[&str] = &["peitos", "pepas", "huevas", "mamas", "pollas"];

fn es_vocal(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// Las otras formas de una palabra suelta ya normalizada: su plural si está en
/// singular y su singular si está en plural. Conservador: solo quita una "s"
/// tras a, e u o (nunca de "ass" ni de "deus"), y solo en palabras de cinco
/// letras o más, para no crear palabras corrientes ("dios" no da "dio").
#[must_use]
pub fn formas(palabra: &str) -> Vec<String> {
    if SIN_FORMAS.contains(&palabra) {
        return Vec::new();
    }
    let letras: Vec<char> = palabra.chars().collect();
    let n = letras.len();
    let Some(&ultima) = letras.last() else {
        return Vec::new();
    };
    let mut salida = Vec::new();
    let penultima = n.checked_sub(2).map(|i| letras[i]);
    if ultima == 's' && n >= 5 && matches!(penultima, Some('a' | 'e' | 'o')) {
        let singular: String = letras[..n - 1].iter().collect();
        // "cabrones" -> "cabron": "es" tras consonante.
        if penultima == Some('e') && n >= 6 && !es_vocal(letras[n - 3]) {
            salida.push(letras[..n - 2].iter().collect());
        }
        salida.push(singular);
    } else if ultima != 's' && n >= 2 {
        if es_vocal(ultima) {
            salida.push(format!("{palabra}s"));
        } else {
            // El plural en español y portugués ("cabrones") y en inglés ("dicks").
            salida.push(format!("{palabra}es"));
            salida.push(format!("{palabra}s"));
        }
        // Portugués: "cuzão" -> "cuzões".
        if let Some(raiz) = palabra.strip_suffix("ao") {
            salida.push(format!("{raiz}oes"));
            salida.push(format!("{raiz}aes"));
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inteligencia_lirica::texto::normalizar;

    #[test]
    fn el_singular_y_el_plural_se_cubren_en_los_dos_sentidos() {
        assert_eq!(formas("tetas"), vec!["teta"]);
        assert!(formas("teta").contains(&"tetas".to_owned()));
        assert!(formas("cabron").contains(&"cabrones".to_owned()));
        assert!(formas("cabrones").contains(&"cabron".to_owned()));
        assert!(formas("dick").contains(&"dicks".to_owned()));
        assert!(formas("cuzao").contains(&"cuzoes".to_owned()));
    }

    #[test]
    fn no_se_crean_palabras_corrientes_al_quitar_la_s() {
        for p in ["ass", "dios", "deus", "hoes", "peitos", "jesus"] {
            for f in formas(p) {
                assert!(
                    !["as", "dio", "deu", "hoe", "peito", "jesu"].contains(&f.as_str()),
                    "{p} -> {f}"
                );
            }
        }
    }

    #[test]
    fn las_listas_estan_normalizadas_sin_repetirse_dentro_de_cada_region() {
        let mut vistas = std::collections::HashSet::new();
        for (r, _, e) in REGIONALES {
            assert!(!e.trim().is_empty());
            assert!(vistas.insert((*r, normalizar(e))), "{r:?} {e}");
        }
        for (_, e) in SUAVES {
            assert!(!e.trim().is_empty());
        }
    }
}
