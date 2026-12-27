//! Cómo se reparte la biblioteca en emisoras automáticas (ADR-021).
//!
//! Antes había una emisora por género, por década y por energía, y con una
//! biblioteca real salían pocas y muy desiguales (de 40 a 1.466 canciones). Ahora
//! se parte la biblioteca como un árbol: se toma siempre el grupo más grande y se
//! divide por la dimensión que lo reparte de forma más equilibrada (estilo,
//! idioma de la letra, época o ánimo), hasta llegar a un número de emisoras
//! proporcional a la biblioteca. Cada emisora es un **perfil** (las dimensiones
//! que la definen); de él salen su clave estable, su nombre en el idioma de la
//! interfaz y su configuración de partida (personalidad, color, locutor).
//!
//! Todo lo que decide es puro y determinista: la misma biblioteca da las mismas
//! emisoras, con las mismas claves, en cualquier equipo.

use std::collections::HashMap;

use super::emisoras::{ColorAcustico, FrecuenciaLocutor, Personalidad, MIN_PISTAS};
use crate::idioma::Idioma;

/// Emisoras por canción: una cada ~110 canciones.
const CANCIONES_POR_EMISORA: usize = 110;
/// Las emisoras de perfil, como poco y como mucho. Con más de veintidós el dial
/// deja de recorrerse de un vistazo.
pub const MIN_PERFILES: usize = 4;
pub const MAX_PERFILES: usize = 22;
/// Una división que deja un grupo con más del 88 % no merece la pena.
const EQUILIBRIO_MINIMO: f64 = 0.12;

/// La familia de estilos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Familia {
    Electronica,
    Urbano,
    Latina,
    Pop,
    Rock,
    Metal,
    JazzSoul,
    Folk,
    Ambiental,
    Clasica,
}

impl Familia {
    pub(crate) const TODAS: [Self; 10] = [
        Self::Electronica,
        Self::Urbano,
        Self::Latina,
        Self::Pop,
        Self::Rock,
        Self::Metal,
        Self::JazzSoul,
        Self::Folk,
        Self::Ambiental,
        Self::Clasica,
    ];

    pub(crate) fn clave(self) -> &'static str {
        match self {
            Self::Electronica => "electronica",
            Self::Urbano => "urbano",
            Self::Latina => "latina",
            Self::Pop => "pop",
            Self::Rock => "rock",
            Self::Metal => "metal",
            Self::JazzSoul => "jazz",
            Self::Folk => "folk",
            Self::Ambiental => "ambiental",
            Self::Clasica => "clasica",
        }
    }

    fn nombre(self, i: Idioma) -> &'static str {
        let (es, en, pt) = match self {
            Self::Electronica => ("Electrónica", "Electronic", "Eletrônica"),
            Self::Urbano => ("Urbano", "Urban", "Urbano"),
            Self::Latina => ("Latina", "Latin", "Latina"),
            Self::Pop => ("Pop", "Pop", "Pop"),
            Self::Rock => ("Rock", "Rock", "Rock"),
            Self::Metal => ("Metal", "Metal", "Metal"),
            Self::JazzSoul => ("Jazz y soul", "Jazz & soul", "Jazz e soul"),
            Self::Folk => ("Folk y acústica", "Folk & acoustic", "Folk e acústico"),
            Self::Ambiental => ("Ambiental", "Ambient", "Ambiente"),
            Self::Clasica => ("Clásica", "Classical", "Clássica"),
        };
        elegir(i, es, en, pt)
    }

    /// La familia de un género escrito (etiqueta del archivo o del análisis).
    #[must_use]
    pub fn de_texto(g: &str) -> Option<Self> {
        let g = g.trim().to_lowercase();
        let tiene = |xs: &[&str]| xs.iter().any(|x| g.contains(x));
        // El orden importa: «latin pop» es latina y «synthpop» electrónica.
        if tiene(&[
            "reggaet",
            "salsa",
            "bachata",
            "cumbia",
            "merengue",
            "latin",
            "vallenato",
            "banda",
            "corrido",
            "ranchera",
            "mariachi",
            "bolero",
            "tango",
            "samba",
            "bossa",
            "forró",
            "sertanejo",
            "pagode",
            "axé",
            "dembow",
            "flamenco",
            "regional mexicano",
            "mpb",
        ]) {
            Some(Self::Latina)
        } else if tiene(&[
            "hip-hop", "hip hop", "hiphop", "rap", "trap", "rnb", "r&b", "drill", "grime",
        ]) {
            Some(Self::Urbano)
        } else if tiene(&["metal", "hardcore", "grindcore"]) {
            Some(Self::Metal)
        } else if tiene(&[
            "electr",
            "house",
            "techno",
            "trance",
            "dance",
            "edm",
            "dubstep",
            "drum and bass",
            "drum & bass",
            "synth",
            "disco",
            "garage",
            "breakbeat",
            "idm",
        ]) {
            Some(Self::Electronica)
        } else if tiene(&["jazz", "soul", "blues", "funk", "gospel", "swing"]) {
            Some(Self::JazzSoul)
        } else if tiene(&[
            "folk",
            "acoustic",
            "acústic",
            "country",
            "singer-songwriter",
            "cantautor",
            "bluegrass",
        ]) {
            Some(Self::Folk)
        } else if tiene(&[
            "ambient",
            "chill",
            "instrumental",
            "experimental",
            "new age",
            "lo-fi",
            "lofi",
            "downtempo",
            "soundtrack",
            "banda sonora",
        ]) {
            Some(Self::Ambiental)
        } else if tiene(&[
            "classical",
            "clásica",
            "clássica",
            "orchestr",
            "baroque",
            "opera",
            "piano",
        ]) {
            Some(Self::Clasica)
        } else if tiene(&[
            "rock",
            "punk",
            "indie",
            "alternative",
            "alternativ",
            "grunge",
            "shoegaze",
        ]) {
            Some(Self::Rock)
        } else if tiene(&["pop", "k-pop", "j-pop", "balada", "ballad"]) {
            Some(Self::Pop)
        } else {
            None
        }
    }

    /// La familia de las etiquetas del análisis profundo, que vienen ordenadas
    /// de más a menos probable: la primera que es un estilo (y no «voces
    /// femeninas» o «años 80»).
    #[must_use]
    pub fn de_etiquetas(etiquetas: &[String]) -> Option<Self> {
        etiquetas.iter().find_map(|e| {
            let l = e.to_lowercase();
            if l.contains("vocal") || l.ends_with("0s") || l == "sexy" || l == "beautiful" {
                None
            } else {
                Self::de_texto(&l)
            }
        })
    }
}

/// El idioma de la letra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lengua {
    Es,
    En,
    Pt,
    Otra,
}

impl Lengua {
    fn clave(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::Pt => "pt",
            Self::Otra => "otra",
        }
    }

    fn sufijo(self, i: Idioma) -> &'static str {
        let (es, en, pt) = match self {
            Self::Es => ("en español", "in Spanish", "em espanhol"),
            Self::En => ("en inglés", "in English", "em inglês"),
            Self::Pt => ("en portugués", "in Portuguese", "em português"),
            Self::Otra => (
                "en otros idiomas",
                "in other languages",
                "em outros idiomas",
            ),
        };
        elegir(i, es, en, pt)
    }

    /// El idioma de una letra por sus palabras más frecuentes. `None` si es muy
    /// corta o no se reconoce (instrumental, letra a medias).
    #[must_use]
    pub fn de_letra(texto: &str) -> Option<Self> {
        const ES: &[&str] = &[
            "el", "los", "las", "yo", "pero", "y", "qué", "porque", "quiero", "eres", "estoy",
            "soy", "cuando", "donde", "muy", "hoy", "noche", "corazón", "contigo", "ahora",
            "siempre", "mismo", "una", "del", "al", "ella", "también", "puedo", "con", "nunca",
            "nadie", "tengo", "bebé", "mami",
        ];
        const PT: &[&str] = &[
            "não",
            "você",
            "eu",
            "é",
            "pra",
            "minha",
            "meu",
            "tá",
            "isso",
            "um",
            "uma",
            "também",
            "quando",
            "onde",
            "muito",
            "hoje",
            "noite",
            "coração",
            "agora",
            "sempre",
            "mesmo",
            "dela",
            "posso",
            "ele",
            "com",
            "nunca",
            "ninguém",
            "tenho",
            "vou",
            "estou",
            "sou",
        ];
        const EN: &[&str] = &[
            "the", "you", "i", "and", "to", "me", "my", "it", "in", "of", "that", "is", "your",
            "on", "be", "all", "love", "what", "this", "just", "don't", "know", "like", "oh",
            "baby", "i'm", "it's", "with", "can", "we", "yeah", "got", "never", "wanna",
        ];
        const OTRAS: &[&[&str]] = &[
            // Francés, italiano y alemán.
            &[
                "je", "le", "et", "les", "des", "est", "pas", "moi", "mon", "pour", "qui", "dans",
                "c'est", "j'ai", "toi", "avec",
            ],
            &[
                "io", "il", "che", "non", "sei", "della", "sono", "per", "amore", "ancora",
                "perché", "cosa", "questo",
            ],
            &[
                "ich", "du", "und", "der", "die", "das", "nicht", "ist", "mich", "mir", "ein",
                "eine", "wir", "auf", "mit", "dich",
            ],
        ];
        let mut latinas = 0usize;
        let mut otras = 0usize;
        for c in texto.chars().filter(|c| c.is_alphabetic()) {
            if c.is_ascii() || ('\u{00C0}'..='\u{024F}').contains(&c) {
                latinas += 1;
            } else {
                otras += 1;
            }
        }
        if otras > 40 && otras * 2 > latinas {
            return Some(Self::Otra);
        }
        let palabras: Vec<String> = texto
            .split(|c: char| !(c.is_alphabetic() || c == '\''))
            .filter(|p| !p.is_empty())
            .map(str::to_lowercase)
            .collect();
        if palabras.len() < 15 {
            return None;
        }
        let cuenta = |lista: &[&str]| {
            palabras
                .iter()
                .filter(|p| lista.contains(&p.as_str()))
                .count()
        };
        let mut mejor = (Self::Es, cuenta(ES));
        for (l, n) in [(Self::Pt, cuenta(PT)), (Self::En, cuenta(EN))] {
            if n > mejor.1 {
                mejor = (l, n);
            }
        }
        for o in OTRAS {
            let n = cuenta(o);
            if n > mejor.1 {
                mejor = (Self::Otra, n);
            }
        }
        // Al menos una de cada veinte palabras debe ser de la lista.
        (mejor.1 * 20 >= palabras.len()).then_some(mejor.0)
    }
}

/// El ánimo, relativo a la propia biblioteca (por percentiles), para que las
/// emisoras por ánimo salgan equilibradas sea cual sea la música.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Animo {
    Energia,
    Calma,
    Melancolia,
    Alegria,
    Medio,
}

impl Animo {
    fn clave(self) -> &'static str {
        match self {
            Self::Energia => "energia",
            Self::Calma => "calma",
            Self::Melancolia => "melancolia",
            Self::Alegria => "alegria",
            Self::Medio => "medio",
        }
    }

    fn nombre(self, i: Idioma) -> &'static str {
        let (es, en, pt) = match self {
            Self::Energia => ("Energía", "Energy", "Energia"),
            Self::Calma => ("Calma", "Chill", "Calma"),
            Self::Melancolia => ("Melancolía", "Melancholy", "Melancolia"),
            Self::Alegria => ("Buen rollo", "Feel-good", "Alto astral"),
            Self::Medio => ("Medio tiempo", "Mid-tempo", "Meio-tempo"),
        };
        elegir(i, es, en, pt)
    }
}

/// Los rasgos de una canción que sirven para medir su ánimo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medidas {
    pub energia: f64,
    pub valencia: f64,
    pub calma: f64,
    pub melancolia: f64,
}

/// El ánimo de cada canción, por su percentil dentro de la biblioteca.
#[must_use]
pub fn animos(medidas: &[Option<Medidas>]) -> Vec<Option<Animo>> {
    let percentiles = |f: fn(&Medidas) -> f64| -> Vec<f64> {
        let mut v: Vec<f64> = medidas.iter().flatten().map(f).collect();
        v.sort_by(f64::total_cmp);
        let n = v.len().max(1) as f64;
        medidas
            .iter()
            .map(|m| {
                m.as_ref().map_or(0.5, |m| {
                    let x = f(m);
                    v.partition_point(|y| *y < x) as f64 / n
                })
            })
            .collect()
    };
    let e = percentiles(|m| m.energia);
    let v = percentiles(|m| m.valencia);
    let c = percentiles(|m| m.calma);
    let t = percentiles(|m| m.melancolia);
    medidas
        .iter()
        .enumerate()
        .map(|(i, m)| {
            m.map(|_| {
                if c[i] >= 0.82 || e[i] <= 0.12 {
                    Animo::Calma
                } else if e[i] >= 0.70 {
                    Animo::Energia
                } else if t[i] >= 0.82 {
                    Animo::Melancolia
                } else if v[i] >= 0.75 {
                    Animo::Alegria
                } else {
                    Animo::Medio
                }
            })
        })
        .collect()
}

/// Una canción tal como la ve el reparto.
#[derive(Debug, Clone, PartialEq)]
pub struct Pista {
    pub id: i64,
    pub artista: Option<i64>,
    pub anio: Option<i32>,
    pub familia: Option<Familia>,
    pub lengua: Option<Lengua>,
    pub animo: Option<Animo>,
}

/// Completa el idioma y el estilo que faltan con lo que domina en las demás
/// canciones del mismo artista (una canción sin letra descargada de un artista
/// que canta en español casi siempre está en español).
pub fn completar_por_artista(pistas: &mut [Pista]) {
    let mut lenguas: HashMap<i64, HashMap<Lengua, usize>> = HashMap::new();
    let mut familias: HashMap<i64, HashMap<Familia, usize>> = HashMap::new();
    for p in pistas.iter() {
        if let Some(a) = p.artista {
            if let Some(l) = p.lengua {
                *lenguas.entry(a).or_default().entry(l).or_default() += 1;
            }
            if let Some(f) = p.familia {
                *familias.entry(a).or_default().entry(f).or_default() += 1;
            }
        }
    }
    fn mayor<K: Copy + Ord>(m: Option<&HashMap<K, usize>>) -> Option<K> {
        m?.iter()
            .max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k)))
            .map(|(k, _)| *k)
    }
    for p in pistas.iter_mut() {
        if let Some(a) = p.artista {
            if p.lengua.is_none() {
                p.lengua = mayor(lenguas.get(&a));
            }
            if p.familia.is_none() {
                p.familia = mayor(familias.get(&a));
            }
        }
    }
}

/// Lo que define una emisora de perfil. Una lista con varias familias o
/// lenguas es un grupo «de varios» (las pequeñas que no llegaban solas).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Perfil {
    pub familias: Vec<Familia>,
    pub lenguas: Vec<Lengua>,
    pub epoca: Option<(i32, i32)>,
    /// 1 si la época se partió por décadas; 2 si ya por lustros.
    pub nivel_epoca: u8,
    pub animo: Option<Animo>,
}

impl Perfil {
    /// La clave estable de la emisora: la misma división da la misma clave.
    #[must_use]
    pub fn clave(&self) -> String {
        let mut partes = Vec::new();
        if !self.familias.is_empty() {
            let mut f: Vec<&str> = self.familias.iter().map(|f| f.clave()).collect();
            f.sort_unstable();
            partes.push(format!("g={}", f.join("+")));
        }
        if !self.lenguas.is_empty() {
            let mut l: Vec<&str> = self.lenguas.iter().map(|l| l.clave()).collect();
            l.sort_unstable();
            partes.push(format!("l={}", l.join("+")));
        }
        if let Some((a, b)) = self.epoca {
            if a == i32::MIN {
                partes.push(format!("e=antes-{b}"));
            } else {
                partes.push(format!("e={a}-{b}"));
            }
        }
        if let Some(m) = self.animo {
            partes.push(format!("m={}", m.clave()));
        }
        if partes.is_empty() {
            "perfil:todo".into()
        } else {
            format!("perfil:{}", partes.join(";"))
        }
    }

    /// Lee una clave de [`Perfil::clave`]. `None` si no es de perfil.
    #[must_use]
    pub fn de_clave(clave: &str) -> Option<Self> {
        let resto = clave.strip_prefix("perfil:")?;
        let mut p = Self::default();
        if resto == "todo" {
            return Some(p);
        }
        for parte in resto.split(';') {
            let (k, v) = parte.split_once('=')?;
            match k {
                "g" => {
                    p.familias = v
                        .split('+')
                        .filter_map(|x| Familia::TODAS.into_iter().find(|f| f.clave() == x))
                        .collect();
                }
                "l" => {
                    p.lenguas = v
                        .split('+')
                        .filter_map(|x| {
                            [Lengua::Es, Lengua::En, Lengua::Pt, Lengua::Otra]
                                .into_iter()
                                .find(|l| l.clave() == x)
                        })
                        .collect();
                }
                "e" => {
                    let (a, b) = v.split_once('-')?;
                    let a = if a == "antes" {
                        i32::MIN
                    } else {
                        a.parse().ok()?
                    };
                    p.epoca = Some((a, b.parse().ok()?));
                }
                "m" => {
                    p.animo = [
                        Animo::Energia,
                        Animo::Calma,
                        Animo::Melancolia,
                        Animo::Alegria,
                        Animo::Medio,
                    ]
                    .into_iter()
                    .find(|m| m.clave() == v);
                }
                _ => {}
            }
        }
        Some(p)
    }

    /// El nombre de la emisora en un idioma: «Urbano en español · Años 2010 ·
    /// Energía».
    #[must_use]
    pub fn nombre(&self, i: Idioma) -> String {
        let cabeza = match self.familias.as_slice() {
            [] => None,
            [f] => Some(f.nombre(i).to_owned()),
            [a, b, ..] => Some(format!("{} / {}", a.nombre(i), b.nombre(i))),
        };
        let lengua = match self.lenguas.as_slice() {
            [] => None,
            [l] => Some(l.sufijo(i)),
            _ => Some(elegir(
                i,
                "en varios idiomas",
                "in several languages",
                "em vários idiomas",
            )),
        };
        let mut partes = Vec::new();
        match (cabeza, lengua) {
            (Some(c), Some(l)) => partes.push(format!("{c} {l}")),
            (Some(c), None) => partes.push(c),
            (None, Some(l)) => {
                partes.push(format!("{} {l}", elegir(i, "Música", "Music", "Música")))
            }
            (None, None) => {}
        }
        if let Some(e) = self.epoca {
            partes.push(nombre_epoca(e, i));
        }
        if let Some(m) = self.animo {
            partes.push(m.nombre(i).to_owned());
        }
        if partes.is_empty() {
            return elegir(i, "Toda tu música", "All your music", "Toda a sua música").to_owned();
        }
        partes.join(" · ")
    }

    /// La configuración de partida que pide el perfil. El usuario puede cambiarla
    /// después; al reagrupar no se toca.
    #[must_use]
    pub fn configuracion(&self, canciones: usize) -> Configuracion {
        let antigua = self.epoca.is_some_and(|(_, b)| b < 1990);
        let familia = match self.familias.as_slice() {
            [f] => Some(*f),
            _ => None,
        };
        let mut c = Configuracion {
            personalidad: Personalidad::Cercana,
            color: ColorAcustico::Ninguno,
            frecuencia: FrecuenciaLocutor::Normal,
            locutores: 1,
            hablar_encima: true,
            por_horario: false,
        };
        match familia {
            Some(Familia::Electronica) => {
                c.personalidad = Personalidad::Energica;
                c.color = ColorAcustico::Broadcast;
                c.frecuencia = FrecuenciaLocutor::Poca;
                c.hablar_encima = false;
            }
            Some(Familia::Urbano | Familia::Latina) => {
                c.personalidad = Personalidad::Divertida;
                c.color = ColorAcustico::Broadcast;
                c.locutores = 2;
            }
            Some(Familia::Pop) => {
                c.personalidad = Personalidad::Divertida;
                c.locutores = 2;
            }
            Some(Familia::Rock | Familia::Metal) => {
                c.personalidad = Personalidad::Energica;
                c.color = ColorAcustico::Broadcast;
            }
            Some(Familia::JazzSoul | Familia::Clasica) => {
                c.personalidad = Personalidad::Elegante;
                c.color = ColorAcustico::Calida;
                c.frecuencia = FrecuenciaLocutor::Poca;
                c.hablar_encima = false;
            }
            Some(Familia::Folk) => {
                c.personalidad = Personalidad::Cercana;
                c.color = ColorAcustico::Calida;
            }
            Some(Familia::Ambiental) => {
                c.personalidad = Personalidad::Nocturna;
                c.color = ColorAcustico::Calida;
                c.frecuencia = FrecuenciaLocutor::Poca;
                c.hablar_encima = false;
            }
            None => {}
        }
        match self.animo {
            Some(Animo::Energia) => {
                c.personalidad = Personalidad::Energica;
                c.color = ColorAcustico::Broadcast;
            }
            Some(Animo::Calma) => {
                c.personalidad = Personalidad::Nocturna;
                c.color = ColorAcustico::Calida;
                c.frecuencia = FrecuenciaLocutor::Poca;
                c.locutores = 1;
                c.hablar_encima = false;
            }
            Some(Animo::Melancolia) => {
                c.personalidad = Personalidad::Nocturna;
                c.frecuencia = FrecuenciaLocutor::Poca;
                c.locutores = 1;
                c.hablar_encima = false;
            }
            Some(Animo::Alegria) => c.personalidad = Personalidad::Divertida,
            Some(Animo::Medio) | None => {}
        }
        if antigua {
            c.personalidad = Personalidad::Elegante;
            c.color = ColorAcustico::Vinilo;
        }
        // Sin un ánimo propio y con repertorio de sobra, la emisora cambia de
        // carácter con la hora del día (por dentro; no se ajusta a mano).
        c.por_horario = self.animo.is_none() && canciones >= 4 * MIN_PISTAS;
        c
    }
}

/// La configuración de partida de una emisora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuracion {
    pub personalidad: Personalidad,
    pub color: ColorAcustico,
    pub frecuencia: FrecuenciaLocutor,
    pub locutores: u8,
    pub hablar_encima: bool,
    pub por_horario: bool,
}

fn elegir(i: Idioma, es: &'static str, en: &'static str, pt: &'static str) -> &'static str {
    match i {
        Idioma::Es => es,
        Idioma::En => en,
        Idioma::Pt => pt,
    }
}

fn nombre_epoca((a, b): (i32, i32), i: Idioma) -> String {
    if a % 10 == 0 && b == a + 9 {
        match i {
            Idioma::En => format!("{a}s"),
            Idioma::Pt => format!("Anos {a}"),
            Idioma::Es => format!("Años {a}"),
        }
    } else if a == i32::MIN {
        match i {
            Idioma::En => format!("Before {}", b + 1),
            Idioma::Pt => format!("Antes de {}", b + 1),
            Idioma::Es => format!("Antes de {}", b + 1),
        }
    } else {
        format!("{a}–{b}")
    }
}

/// Una emisora que sale del reparto.
#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub perfil: Perfil,
    pub pistas: Vec<i64>,
}

/// Una división: cada parte con su perfil y sus canciones (índices).
type Partes = Vec<(Perfil, Vec<usize>)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dimension {
    Familia,
    Lengua,
    Epoca,
    Animo,
}

/// Cuántas emisoras de perfil tocan para una biblioteca.
#[must_use]
pub fn objetivo(canciones: usize) -> usize {
    (canciones / CANCIONES_POR_EMISORA).clamp(MIN_PERFILES, MAX_PERFILES)
}

/// Reparte la biblioteca en emisoras de perfil, disjuntas y equilibradas.
#[must_use]
pub fn repartir(pistas: &[Pista]) -> Vec<Grupo> {
    if pistas.len() < MIN_PISTAS {
        return Vec::new();
    }
    let total = pistas.len();
    let k = objetivo(total);
    // El tamaño mínimo de una emisora crece con la biblioteca: con 2.400
    // canciones, ninguna baja de 48.
    let minimo = MIN_PISTAS.max(total / 50);
    let mut grupos: Vec<(Perfil, Vec<usize>, bool)> =
        vec![(Perfil::default(), (0..total).collect(), true)];
    while grupos.len() < k {
        // El mayor que aún se puede dividir.
        let Some(i) = grupos
            .iter()
            .enumerate()
            .filter(|(_, g)| g.2 && g.1.len() >= 2 * minimo)
            .max_by_key(|(i, g)| (g.1.len(), std::cmp::Reverse(*i)))
            .map(|(i, _)| i)
        else {
            break;
        };
        let hueco = k - grupos.len() + 1;
        match mejor_division(pistas, &grupos[i].0, &grupos[i].1, minimo, hueco) {
            Some(partes) => {
                grupos.remove(i);
                for (perfil, miembros) in partes {
                    grupos.push((perfil, miembros, true));
                }
            }
            None => grupos[i].2 = false,
        }
    }
    let mut v: Vec<Grupo> = grupos
        .into_iter()
        .map(|(perfil, miembros, _)| Grupo {
            perfil,
            pistas: miembros.into_iter().map(|j| pistas[j].id).collect(),
        })
        .collect();
    v.sort_by_key(|g| g.perfil.clave());
    v
}

fn mejor_division(
    pistas: &[Pista],
    perfil: &Perfil,
    miembros: &[usize],
    minimo: usize,
    hueco: usize,
) -> Option<Partes> {
    // El estilo y el idioma pesan algo más: dan emisoras más reconocibles.
    let candidatas = [
        (Dimension::Familia, 1.0),
        (Dimension::Lengua, 1.0),
        (Dimension::Epoca, 0.85),
        (Dimension::Animo, 0.8),
    ];
    let mut mejor: Option<(f64, Partes)> = None;
    for (d, peso) in candidatas {
        let Some(partes) = dividir(pistas, perfil, miembros, d, minimo) else {
            continue;
        };
        if partes.len() > hueco {
            continue;
        }
        let mayor = partes.iter().map(|p| p.1.len()).max().unwrap_or(0);
        let equilibrio = 1.0 - mayor as f64 / miembros.len() as f64;
        if equilibrio < EQUILIBRIO_MINIMO {
            continue;
        }
        let nota = equilibrio * peso;
        if mejor.as_ref().is_none_or(|(n, _)| nota > *n + 1e-9) {
            mejor = Some((nota, partes));
        }
    }
    mejor.map(|m| m.1)
}

fn dividir(
    pistas: &[Pista],
    perfil: &Perfil,
    miembros: &[usize],
    d: Dimension,
    minimo: usize,
) -> Option<Partes> {
    match d {
        Dimension::Familia if perfil.familias.is_empty() => categorica(
            miembros,
            minimo,
            |j| pistas[j].familia,
            |p: &mut Perfil, v| {
                p.familias = v;
            },
            perfil,
        ),
        Dimension::Lengua if perfil.lenguas.is_empty() => categorica(
            miembros,
            minimo,
            |j| pistas[j].lengua,
            |p: &mut Perfil, v| {
                p.lenguas = v;
            },
            perfil,
        ),
        Dimension::Animo if perfil.animo.is_none() => {
            categorica(
                miembros,
                minimo,
                |j| pistas[j].animo,
                |p: &mut Perfil, v| {
                    // Un grupo «de varios ánimos» no es un ánimo: se queda sin él.
                    p.animo = if v.len() == 1 { Some(v[0]) } else { None };
                },
                perfil,
            )
            .filter(|partes| partes.iter().filter(|p| p.0.animo.is_none()).count() <= 1)
        }
        Dimension::Epoca if perfil.nivel_epoca < 2 => epocas(pistas, perfil, miembros, minimo),
        _ => None,
    }
}

/// Divide por una dimensión con categorías: las que no llegan al mínimo se
/// juntan en un grupo «de varios» y, si tampoco llega, van al mayor; las
/// canciones sin dato también van al mayor.
fn categorica<C: Copy + Ord + std::hash::Hash>(
    miembros: &[usize],
    minimo: usize,
    de: impl Fn(usize) -> Option<C>,
    fijar: impl Fn(&mut Perfil, Vec<C>),
    base: &Perfil,
) -> Option<Partes> {
    let mut por: HashMap<C, Vec<usize>> = HashMap::new();
    let mut sin = Vec::new();
    for &j in miembros {
        match de(j) {
            Some(c) => por.entry(c).or_default().push(j),
            None => sin.push(j),
        }
    }
    let mut cats: Vec<(C, Vec<usize>)> = por.into_iter().collect();
    // De mayor a menor; a igualdad, por la categoría (determinista).
    cats.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    let mut partes: Vec<(Vec<C>, Vec<usize>)> = Vec::new();
    let mut varios: (Vec<C>, Vec<usize>) = (Vec::new(), Vec::new());
    for (c, v) in cats {
        if v.len() >= minimo {
            partes.push((vec![c], v));
        } else {
            varios.0.push(c);
            varios.1.extend(v);
        }
    }
    if partes.is_empty() {
        return None;
    }
    if varios.1.len() >= minimo && varios.0.len() > 1 {
        partes.push(varios);
    } else {
        partes[0].1.extend(varios.1);
    }
    partes[0].1.extend(sin);
    if partes.len() < 2 {
        return None;
    }
    Some(
        partes
            .into_iter()
            .map(|(cats, mut v)| {
                v.sort_unstable();
                let mut p = base.clone();
                fijar(&mut p, cats);
                (p, v)
            })
            .collect(),
    )
}

/// Divide por época: primero por décadas y, en un grupo ya de una década, por
/// lustros. Los tramos pequeños se juntan con el vecino (nunca saltando años).
fn epocas(pistas: &[Pista], perfil: &Perfil, miembros: &[usize], minimo: usize) -> Option<Partes> {
    let paso = if perfil.nivel_epoca == 0 { 10 } else { 5 };
    let mut por: std::collections::BTreeMap<i32, Vec<usize>> = std::collections::BTreeMap::new();
    let mut sin = Vec::new();
    for &j in miembros {
        match pistas[j].anio {
            Some(a) => por.entry(a.div_euclid(paso) * paso).or_default().push(j),
            None => sin.push(j),
        }
    }
    // Tramos contiguos que llegan al mínimo.
    let mut tramos: Vec<((i32, i32), Vec<usize>)> = Vec::new();
    let mut actual: Option<((i32, i32), Vec<usize>)> = None;
    for (inicio, v) in por {
        let t = actual.get_or_insert(((inicio, inicio + paso - 1), Vec::new()));
        t.0 .1 = inicio + paso - 1;
        t.1.extend(v);
        if t.1.len() >= minimo {
            tramos.extend(actual.take());
        }
    }
    if let Some(resto) = actual {
        match tramos.last_mut() {
            Some(ultimo) => {
                ultimo.0 .1 = resto.0 .1;
                ultimo.1.extend(resto.1);
            }
            None => tramos.push(resto),
        }
    }
    if tramos.len() < 2 {
        return None;
    }
    // El primer tramo abarca todo lo anterior; el último, todo lo posterior: así
    // la clave no cambia por una canción de un año nuevo en un extremo.
    let n = tramos.len();
    if paso == 10 && perfil.epoca.is_none() {
        // «Antes de 1990» se lee mejor que «1970–1989».
        tramos[0].0 .0 = i32::MIN;
    } else if let Some((a, _)) = perfil.epoca {
        tramos[0].0 .0 = a;
    }
    if let Some((_, b)) = perfil.epoca {
        tramos[n - 1].0 .1 = b;
    }
    let mayor = (0..n).max_by_key(|&i| (tramos[i].1.len(), std::cmp::Reverse(i)))?;
    tramos[mayor].1.extend(sin);
    Some(
        tramos
            .into_iter()
            .map(|(rango, mut v)| {
                v.sort_unstable();
                let mut p = perfil.clone();
                p.epoca = Some(rango);
                p.nivel_epoca = if paso == 10 { 1 } else { 2 };
                (p, v)
            })
            .collect(),
    )
}

/// Los nombres de un reparto, sin repetidos: si dos coinciden se les añade lo
/// que domina en cada uno (la época) y, como último recurso, un número.
#[must_use]
pub fn nombres(grupos: &[Grupo], i: Idioma) -> Vec<String> {
    let mut v: Vec<String> = grupos
        .iter()
        .map(|g| {
            let n = g.perfil.nombre(i);
            // Lo que sobró al partir por ánimo junta varios: sin esto se llamaría
            // igual que su grupo de origen («Pop · 2000–2019») y parecería que le
            // falta algo. Solo cambia el nombre; la clave sigue siendo la misma.
            if mezcla_animos(g, grupos) {
                format!("{n} · {}", elegir(i, "Variado", "Mixed", "Variado"))
            } else {
                n
            }
        })
        .collect();
    let mut vistos: HashMap<String, usize> = HashMap::new();
    for n in &mut v {
        let c = vistos.entry(n.clone()).or_insert(0);
        *c += 1;
        if *c > 1 {
            *n = format!("{n} {c}");
        }
    }
    v
}

/// Un grupo sin ánimo cuyos hermanos (mismo perfil) sí lo tienen: es el resto
/// «de varios ánimos» de esa división.
fn mezcla_animos(g: &Grupo, grupos: &[Grupo]) -> bool {
    g.perfil.animo.is_none()
        && grupos.iter().any(|h| {
            h.perfil.animo.is_some()
                && Perfil {
                    animo: None,
                    ..h.perfil.clone()
                } == g.perfil
        })
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn el_resto_de_varios_animos_se_llama_variado() {
        let base = Perfil {
            familias: vec![Familia::Pop],
            epoca: Some((2000, 2019)),
            ..Perfil::default()
        };
        let grupo = |animo| Grupo {
            perfil: Perfil {
                animo,
                ..base.clone()
            },
            pistas: vec![],
        };
        let grupos = [
            grupo(Some(Animo::Calma)),
            grupo(None),
            Grupo {
                perfil: Perfil {
                    familias: vec![Familia::Rock],
                    ..Perfil::default()
                },
                pistas: vec![],
            },
        ];
        let n = nombres(&grupos, Idioma::Es);
        assert!(n[0].ends_with("Calma"), "{n:?}");
        assert!(n[1].ends_with("· Variado"), "{n:?}");
        // Un grupo sin hermanos por ánimo conserva su nombre.
        assert!(!n[2].contains("Variado"), "{n:?}");
        let unicos: std::collections::HashSet<_> = n.iter().collect();
        assert_eq!(unicos.len(), n.len());
    }

    use super::*;

    #[test]
    fn las_familias_salen_del_texto() {
        assert_eq!(Familia::de_texto("Reggaeton"), Some(Familia::Latina));
        assert_eq!(Familia::de_texto("Hip-Hop"), Some(Familia::Urbano));
        assert_eq!(Familia::de_texto("Indie Rock"), Some(Familia::Rock));
        assert_eq!(Familia::de_texto("House"), Some(Familia::Electronica));
        assert_eq!(Familia::de_texto("female vocalists"), None);
        let et = [
            "female vocalists".to_owned(),
            "80s".to_owned(),
            "soul".to_owned(),
        ];
        assert_eq!(Familia::de_etiquetas(&et), Some(Familia::JazzSoul));
    }

    #[test]
    fn el_idioma_sale_de_la_letra() {
        let es = "Yo no sé qué hacer contigo, porque cuando te veo el corazón se me va y \
                  ya no quiero nada más que estar contigo esta noche, mi amor, siempre";
        let en = "I know that you love me baby, and I just can't stop thinking of you \
                  all the time, oh yeah, it's what we got, never let me go";
        let pt = "Eu não sei o que fazer com você, meu coração tá sempre pensando em \
                  você, minha vida, hoje e agora, isso é muito amor pra mim";
        assert_eq!(Lengua::de_letra(es), Some(Lengua::Es));
        assert_eq!(Lengua::de_letra(en), Some(Lengua::En));
        assert_eq!(Lengua::de_letra(pt), Some(Lengua::Pt));
        assert_eq!(Lengua::de_letra("la la la"), None);
        assert_eq!(
            Lengua::de_letra(&"사랑해 너를 정말 많이 보고 싶어 오늘 밤 ".repeat(5)),
            Some(Lengua::Otra)
        );
    }

    #[test]
    fn la_clave_va_y_vuelve() {
        let p = Perfil {
            familias: vec![Familia::Urbano],
            lenguas: vec![Lengua::Es],
            epoca: Some((2020, 2029)),
            nivel_epoca: 1,
            animo: Some(Animo::Energia),
        };
        let c = p.clave();
        assert_eq!(c, "perfil:g=urbano;l=es;e=2020-2029;m=energia");
        let q = Perfil::de_clave(&c).unwrap();
        assert_eq!(q.clave(), c);
        assert_eq!(
            p.nombre(Idioma::Es),
            "Urbano en español · Años 2020 · Energía"
        );
        assert_eq!(p.nombre(Idioma::En), "Urban in Spanish · 2020s · Energy");
        assert_eq!(
            p.nombre(Idioma::Pt),
            "Urbano em espanhol · Anos 2020 · Energia"
        );
        let antes = Perfil {
            epoca: Some((i32::MIN, 1999)),
            ..Perfil::default()
        };
        assert_eq!(Perfil::de_clave(&antes.clave()).unwrap(), antes);
        assert_eq!(antes.nombre(Idioma::Es), "Antes de 2000");
    }

    /// Una biblioteca como la de la instalación real (2.410 canciones): casi
    /// todo de 2015 en adelante, mitad en español y mitad en inglés, la
    /// electrónica y el urbano por delante y una cola larga de estilos.
    pub(crate) fn biblioteca_realista() -> Vec<Pista> {
        let mut estado = 0x5EED_u64;
        let mut azar = move || {
            estado = estado
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((estado >> 33) as f64) / f64::from(u32::MAX >> 1)
        };
        let familias = [
            (Familia::Electronica, 0.38),
            (Familia::Pop, 0.24),
            (Familia::Urbano, 0.19),
            (Familia::Latina, 0.05),
            (Familia::Rock, 0.07),
            (Familia::JazzSoul, 0.035),
            (Familia::Folk, 0.015),
            (Familia::Ambiental, 0.01),
        ];
        let anios: Vec<(i32, f64)> = vec![
            (1975, 0.012),
            (1985, 0.024),
            (1995, 0.032),
            (2003, 0.045),
            (2009, 0.032),
            (2012, 0.07),
            (2015, 0.07),
            (2017, 0.12),
            (2019, 0.13),
            (2021, 0.16),
            (2023, 0.135),
            (2025, 0.1),
        ];
        let mut v = Vec::new();
        for id in 0..2410i64 {
            let artista = id / 6;
            let mut a = azar();
            let familia = familias
                .iter()
                .find(|(_, p)| {
                    a -= p;
                    a < 0.0
                })
                .map_or(Familia::Pop, |f| f.0);
            let mut a = azar();
            let anio = anios
                .iter()
                .find(|(_, p)| {
                    a -= p;
                    a < 0.0
                })
                .map(|(y, _)| y + (azar() * 4.0) as i32);
            let x = azar();
            let lengua = if x < 0.5 {
                Some(Lengua::En)
            } else if x < 0.93 {
                Some(Lengua::Es)
            } else if x < 0.94 {
                Some(Lengua::Pt)
            } else if x < 0.945 {
                Some(Lengua::Otra)
            } else {
                None
            };
            v.push((
                id,
                artista,
                anio,
                familia,
                lengua,
                Medidas {
                    energia: azar(),
                    valencia: azar(),
                    calma: azar(),
                    melancolia: azar(),
                },
            ));
        }
        let ms: Vec<Option<Medidas>> = v.iter().map(|x| Some(x.5)).collect();
        let an = animos(&ms);
        v.into_iter()
            .zip(an)
            .map(|((id, artista, anio, familia, lengua, _), animo)| Pista {
                id,
                artista: Some(artista),
                anio,
                familia: Some(familia),
                lengua,
                animo,
            })
            .collect()
    }

    #[test]
    fn una_biblioteca_realista_da_emisoras_variadas_y_equilibradas() {
        let mut pistas = biblioteca_realista();
        completar_por_artista(&mut pistas);
        let grupos = repartir(&pistas);
        let tamanos: Vec<usize> = grupos.iter().map(|g| g.pistas.len()).collect();
        // Entre 15 y 22 emisoras, ninguna enorme ni diminuta.
        assert!((15..=MAX_PERFILES).contains(&grupos.len()), "{tamanos:?}");
        assert!(tamanos.iter().all(|&n| n >= 48), "{tamanos:?}");
        assert!(tamanos.iter().all(|&n| n <= 260), "{tamanos:?}");
        // Disjuntas y sin perder canciones.
        let mut todas: Vec<i64> = grupos.iter().flat_map(|g| g.pistas.clone()).collect();
        todas.sort_unstable();
        todas.dedup();
        assert_eq!(todas.len(), pistas.len());
        // Claves y nombres únicos.
        let mut claves: Vec<String> = grupos.iter().map(|g| g.perfil.clave()).collect();
        claves.sort();
        claves.dedup();
        assert_eq!(claves.len(), grupos.len());
        for i in [Idioma::Es, Idioma::En, Idioma::Pt] {
            let mut n = nombres(&grupos, i);
            n.sort();
            n.dedup();
            assert_eq!(n.len(), grupos.len());
        }
        // Variedad: al menos tres estilos y los dos idiomas principales.
        let estilos: std::collections::HashSet<_> = grupos
            .iter()
            .flat_map(|g| g.perfil.familias.clone())
            .collect();
        assert!(estilos.len() >= 3, "{estilos:?}");
        // Determinista.
        assert_eq!(repartir(&pistas), grupos);
        for (g, n) in grupos.iter().zip(nombres(&grupos, Idioma::Es)) {
            eprintln!("{:>4}  {n}  [{}]", g.pistas.len(), g.perfil.clave());
        }
    }

    #[test]
    fn una_biblioteca_pequena_da_pocas_emisoras_o_ninguna() {
        let pistas: Vec<Pista> = biblioteca_realista().into_iter().take(150).collect();
        let grupos = repartir(&pistas);
        assert!(
            grupos.len() >= 2 && grupos.len() <= MIN_PERFILES,
            "{}",
            grupos.len()
        );
        assert!(grupos.iter().all(|g| g.pistas.len() >= MIN_PISTAS));
        assert!(repartir(&pistas[..10]).is_empty());
    }

    #[test]
    fn el_animo_es_relativo_a_la_biblioteca() {
        let m: Vec<Option<Medidas>> = (0..100)
            .map(|i| {
                let x = f64::from(i) / 100.0;
                Some(Medidas {
                    energia: x,
                    valencia: 0.5,
                    calma: 1.0 - x,
                    melancolia: 0.3,
                })
            })
            .collect();
        let a = animos(&m);
        assert_eq!(a[99], Some(Animo::Energia));
        assert_eq!(a[0], Some(Animo::Calma));
        assert_eq!(animos(&[None]), vec![None]);
    }

    #[test]
    fn la_configuracion_sigue_al_perfil() {
        let calma = Perfil {
            animo: Some(Animo::Calma),
            ..Perfil::default()
        };
        let c = calma.configuracion(200);
        assert_eq!(c.personalidad, Personalidad::Nocturna);
        assert!(!c.hablar_encima && !c.por_horario);
        let antigua = Perfil {
            epoca: Some((i32::MIN, 1989)),
            ..Perfil::default()
        };
        assert_eq!(antigua.configuracion(200).color, ColorAcustico::Vinilo);
        assert!(antigua.configuracion(200).por_horario);
    }
}
