//! Lo que la práctica real de DJ y el análisis de corpus enseñan, como
//! referencias con su procedencia.
//!
//! **Qué son y qué no.** Son distribuciones observadas en corpus públicos
//! (Raveform S01 para EDM, Harmonix S08 para pop), no reglas: un solape de 46 s
//! es lo típico en techno, no lo obligatorio. Se usan para generar candidatos y
//! para dar un punto de partida a la utilidad; nunca para descartar algo que la
//! evidencia de la propia pista contradice. Cada valor cita el hallazgo de NB
//! Music Intelligence del que sale, para poder recalibrarlo.

/// De dónde sale un parámetro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Procedencia {
    /// Un hallazgo formal de la investigación (F0001–F0012).
    Hallazgo(&'static str),
    /// Una medición del propio NB Sound (pruebas de render o de rendimiento).
    Medicion(&'static str),
    /// Un valor conservador elegido sin evidencia propia; recalibrable.
    Convencion,
}

/// El solape observado en las transiciones de una familia de géneros
/// electrónicos, en pulsos (F0012, R06: 19.527 transiciones de S01 con
/// alineamiento de alta confianza). Los percentiles 10, 50 y 90 en segundos
/// dependen del tempo de cada mezcla; en pulsos se trasladan a otro tempo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solape {
    pub familia: Familia,
    /// Percentiles 10, 50 y 90, en segundos, y la mediana en pulsos.
    pub p10_seg: f64,
    pub mediana_seg: f64,
    pub p90_seg: f64,
    pub mediana_pulsos: f64,
    pub transiciones: u32,
}

/// Las familias de géneros con distribución de solape propia, y las que no
/// la tienen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Familia {
    Techno,
    Minimal,
    TechHouse,
    DrumAndBass,
    House,
    DeepHouse,
    Electro,
    Trance,
    ProgressiveHouse,
    /// Pop, rock, urbana y lo demás con estructura de canción (S08).
    Cancion,
    /// Salsa, cumbia, merengue y lo tropical: pulso humano y clave (F0008).
    Tropical,
    /// Clásica, jazz, ambient o sin pulso estable: no se mezcla por pulsos.
    SinPulso,
    Desconocida,
}

/// F0012 (R06), tabla `overlap_by_mix_genre`.
const SOLAPES: [Solape; 9] = [
    Solape {
        familia: Familia::Techno,
        p10_seg: 11.27,
        mediana_seg: 46.18,
        p90_seg: 96.56,
        mediana_pulsos: 98.0,
        transiciones: 2630,
    },
    Solape {
        familia: Familia::Minimal,
        p10_seg: 13.73,
        mediana_seg: 39.61,
        p90_seg: 87.5,
        mediana_pulsos: 85.5,
        transiciones: 206,
    },
    Solape {
        familia: Familia::TechHouse,
        p10_seg: 11.12,
        mediana_seg: 38.90,
        p90_seg: 91.51,
        mediana_pulsos: 82.0,
        transiciones: 1080,
    },
    Solape {
        familia: Familia::DrumAndBass,
        p10_seg: 8.63,
        mediana_seg: 38.09,
        p90_seg: 92.29,
        mediana_pulsos: 110.0,
        transiciones: 760,
    },
    Solape {
        familia: Familia::House,
        p10_seg: 7.62,
        mediana_seg: 31.49,
        p90_seg: 73.07,
        mediana_pulsos: 65.0,
        transiciones: 3186,
    },
    Solape {
        familia: Familia::DeepHouse,
        p10_seg: 8.97,
        mediana_seg: 30.27,
        p90_seg: 63.34,
        mediana_pulsos: 62.0,
        transiciones: 521,
    },
    Solape {
        familia: Familia::Electro,
        p10_seg: 5.69,
        mediana_seg: 27.99,
        p90_seg: 65.72,
        mediana_pulsos: 61.0,
        transiciones: 127,
    },
    Solape {
        familia: Familia::Trance,
        p10_seg: 3.75,
        mediana_seg: 22.63,
        p90_seg: 48.73,
        mediana_pulsos: 50.0,
        transiciones: 920,
    },
    Solape {
        familia: Familia::ProgressiveHouse,
        p10_seg: 3.28,
        mediana_seg: 16.41,
        p90_seg: 44.97,
        mediana_pulsos: 35.0,
        transiciones: 732,
    },
];

/// En S01, el 42,9 % de las transiciones no tienen solape positivo: cortar o
/// encadenar es una técnica tan habitual como fundir (F0012).
pub const SIN_SOLAPE: (f64, Procedencia) = (0.429, Procedencia::Hallazgo("F0012"));

/// Los cues reales caen a un compás de una frontera estructural unas 2,7 veces
/// más que un primer tiempo al azar (entrada 2,72×, salida 2,62×; F0003, S01
/// retenido, n = 797). Como razón de verosimilitud, su logaritmo es lo que un
/// candidato en frontera gana sobre uno que no lo está.
pub const CUE_EN_FRONTERA: (f64, f64, Procedencia) = (2.72, 2.62, Procedencia::Hallazgo("F0003"));

/// Los expertos no coinciden en el punto exacto (F1 de entrada 0,62 y de salida
/// 0,44 entre anotadores, F0004): se puntúan ventanas, no un segundo exacto.
pub const VENTANA_CUE_COMPASES: (usize, Procedencia) = (1, Procedencia::Hallazgo("F0004"));

/// La desviación rítmica humana mediana respecto a la rejilla (20 ms; p90 de
/// 48 ms; 27 ms en ritmos afrocubanos; F0008). Por debajo de esto no se
/// cuantiza ni se "corrige" la fase.
pub const MICROTIEMPO_SEG: (f64, f64, Procedencia) = (0.020, 0.048, Procedencia::Hallazgo("F0008"));

/// La familia de un género escrito como lo escriben las etiquetas.
#[must_use]
pub fn familia(genero: Option<&str>) -> Familia {
    let Some(g) = genero else {
        return Familia::Desconocida;
    };
    let g = crate::catalogo::texto::eliminar_acentos(g).to_lowercase();
    let tiene = |claves: &[&str]| claves.iter().any(|c| g.contains(c));
    if tiene(&["progressive house", "progressive"]) {
        Familia::ProgressiveHouse
    } else if tiene(&["tech house", "tech-house"]) {
        Familia::TechHouse
    } else if tiene(&["deep house", "deep-house"]) {
        Familia::DeepHouse
    } else if tiene(&["minimal"]) {
        Familia::Minimal
    } else if tiene(&["techno"]) {
        Familia::Techno
    } else if tiene(&[
        "drum and bass",
        "drum & bass",
        "drum'n'bass",
        "dnb",
        "jungle",
    ]) {
        Familia::DrumAndBass
    } else if tiene(&["trance"]) {
        Familia::Trance
    } else if tiene(&["electro"]) && !tiene(&["electronic", "electronica", "electropop"]) {
        Familia::Electro
    } else if tiene(&["house", "garage", "disco"]) {
        Familia::House
    } else if tiene(&[
        "salsa",
        "cumbia",
        "merengue",
        "bachata",
        "son",
        "timba",
        "tropical",
        "mambo",
        "vallenato",
        "guaracha",
    ]) {
        Familia::Tropical
    } else if tiene(&[
        "classical",
        "clasica",
        "jazz",
        "ambient",
        "soundtrack",
        "banda sonora",
        "opera",
        "new age",
        "piano",
    ]) {
        Familia::SinPulso
    } else if tiene(&[
        "pop",
        "rock",
        "hip",
        "rap",
        "r&b",
        "reggaeton",
        "urban",
        "urbano",
        "latin",
        "indie",
        "metal",
        "punk",
        "country",
        "folk",
        "soul",
        "funk",
        "electronic",
        "electronica",
        "dance",
        "edm",
        "trap",
    ]) {
        Familia::Cancion
    } else {
        Familia::Desconocida
    }
}

/// La distribución de solape de una familia electrónica, si la hay.
#[must_use]
pub fn solape(f: Familia) -> Option<&'static Solape> {
    SOLAPES.iter().find(|s| s.familia == f)
}

/// El solape de referencia para un par de pistas, en pulsos, con su
/// procedencia: el de la familia de las dos si coincide; la menor de las dos
/// si no (lo prudente entre estilos); y 16 pulsos (cuatro compases, una frase
/// corta) para la música con estructura de canción, donde no hay corpus de
/// solapes y una mezcla larga tapa voces.
#[must_use]
pub fn solape_referencia(a: Familia, b: Familia) -> (f64, Procedencia) {
    match (solape(a), solape(b)) {
        (Some(x), Some(y)) => (
            x.mediana_pulsos.min(y.mediana_pulsos),
            Procedencia::Hallazgo("F0012"),
        ),
        (Some(x), None) | (None, Some(x)) => (
            (x.mediana_pulsos * 0.5).min(32.0),
            Procedencia::Hallazgo("F0012"),
        ),
        (None, None) => (16.0, Procedencia::Convencion),
    }
}

/// Una sección con nombre de las gramáticas observadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Funcion {
    Intro,
    Verso,
    Precoro,
    Coro,
    Puente,
    Subida,
    Caida,
    Descanso,
    Bajada,
    Final,
}

/// La probabilidad de transición de una función a otra en la gramática de su
/// familia (F0012, R09): pop sobre 8.763 transiciones de S08 y EDM sobre 13.597
/// de S01. `None` si la gramática no tiene ese estado: no se impone una
/// gramática única a todos los estilos.
#[must_use]
pub fn transicion(f: Familia, de: Funcion, a: Funcion) -> Option<f64> {
    use Funcion as F;
    let electronica = solape(f).is_some();
    let p = if electronica {
        match (de, a) {
            (F::Intro, F::Subida) => 0.681,
            (F::Intro, F::Caida) => 0.150,
            (F::Intro, F::Descanso) => 0.163,
            (F::Subida, F::Caida) => 0.379,
            (F::Subida, F::Descanso) => 0.442,
            (F::Caida, F::Descanso) => 0.415,
            (F::Caida, F::Caida) => 0.253,
            (F::Caida, F::Bajada) => 0.208,
            (F::Caida, F::Final) => 0.095,
            (F::Descanso, F::Caida) => 0.859,
            (F::Bajada, F::Final) => 0.635,
            (F::Bajada, F::Descanso) => 0.270,
            _ => return None,
        }
    } else if matches!(f, Familia::Cancion | Familia::Desconocida) {
        match (de, a) {
            (F::Intro, F::Verso) => 0.671,
            (F::Intro, F::Coro) => 0.197,
            (F::Verso, F::Coro) => 0.540,
            (F::Verso, F::Precoro) => 0.280,
            (F::Verso, F::Verso) => 0.107,
            (F::Precoro, F::Coro) => 0.888,
            (F::Coro, F::Verso) => 0.277,
            (F::Coro, F::Coro) => 0.188,
            (F::Coro, F::Puente) => 0.158,
            (F::Coro, F::Final) => 0.102,
            (F::Puente, F::Coro) => 0.569,
            _ => return None,
        }
    } else {
        return None;
    };
    Some(p)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_generos_caen_en_su_familia() {
        assert_eq!(familia(Some("Tech House")), Familia::TechHouse);
        assert_eq!(
            familia(Some("Progressive House")),
            Familia::ProgressiveHouse
        );
        assert_eq!(familia(Some("Electrónica")), Familia::Cancion);
        assert_eq!(familia(Some("Salsa")), Familia::Tropical);
        assert_eq!(familia(Some("Techno")), Familia::Techno);
        assert_eq!(familia(Some("Clásica")), Familia::SinPulso);
        assert_eq!(familia(None), Familia::Desconocida);
    }

    #[test]
    fn el_solape_de_referencia_es_prudente_entre_estilos() {
        let (t, _) = solape_referencia(Familia::Techno, Familia::Techno);
        assert_eq!(t, 98.0);
        let (mixto, _) = solape_referencia(Familia::Techno, Familia::ProgressiveHouse);
        assert_eq!(mixto, 35.0);
        let (cancion, p) = solape_referencia(Familia::Cancion, Familia::Cancion);
        assert_eq!((cancion, p), (16.0, Procedencia::Convencion));
        // Las medianas en segundos del hallazgo están en la tabla.
        assert!((solape(Familia::Trance).unwrap().mediana_seg - 22.63).abs() < 1e-9);
    }

    #[test]
    fn cada_gramatica_tiene_sus_estados() {
        assert_eq!(
            transicion(Familia::Cancion, Funcion::Precoro, Funcion::Coro),
            Some(0.888)
        );
        assert_eq!(
            transicion(Familia::House, Funcion::Descanso, Funcion::Caida),
            Some(0.859)
        );
        assert_eq!(
            transicion(Familia::House, Funcion::Precoro, Funcion::Coro),
            None
        );
        assert_eq!(
            transicion(Familia::SinPulso, Funcion::Intro, Funcion::Verso),
            None
        );
    }
}
