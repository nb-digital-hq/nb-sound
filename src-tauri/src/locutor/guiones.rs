//! Los micro-guiones del locutor (ADR-022): plantillas locales con lo que NB
//! Sound sabe de la música y de la hora. Nada se inventa ni se busca fuera:
//! títulos, artistas, años y álbumes salen de la biblioteca; las efemérides, de
//! sus metadatos y del historial; las cuñas hablan solo de la suite NB Digital.
//!
//! La elección entre variantes es determinista (semilla de la transición), así
//! que el escritorio y el teléfono, con los mismos datos, dicen lo mismo.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::radio::emisoras::Personalidad;
use crate::radio::reloj::splitmix64;

/// Lo que se sabe de una canción para presentarla.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cancion {
    pub titulo: String,
    pub artista: String,
    pub anio: Option<u32>,
    pub album: Option<String>,
}

/// Un dato del archivo para el boletín.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", tag = "tipo")]
pub enum Efemeride {
    /// El álbum de la siguiente cumple años redondos.
    Aniversario { anios: u32, album: String },
    /// La más escuchada de la semana.
    MasEscuchada { titulo: String, artista: String },
    /// La más pedida de la fiesta.
    MasPedida { titulo: String, veces: u32 },
    /// Hace mucho que no sonaba.
    Olvidada { dias: u32 },
    /// Nunca había sonado en este equipo.
    Estreno,
}

/// Una línea del guion y quién la dice (0, 1 o 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Linea {
    pub locutor: u8,
    pub texto: String,
}

/// Lo que el guion necesita de la emisora y del momento.
#[derive(Debug, Clone)]
pub struct Contexto {
    pub idioma: String,
    pub personalidad: Personalidad,
    /// El nombre de la emisora tal como se dice («NB Salsa»).
    pub emisora: String,
    pub dial: f64,
    pub anterior: Option<Cancion>,
    pub siguiente: Option<Cancion>,
    /// Hora local (0–23) y minuto.
    pub hora: Option<(u32, u32)>,
    pub locutores: u8,
    pub semilla: u64,
    pub efemeride: Option<Efemeride>,
}

fn elegir<'a>(semilla: &mut u64, opciones: &[&'a str]) -> &'a str {
    let i = (splitmix64(semilla) % opciones.len() as u64) as usize;
    opciones[i]
}

fn rellenar(plantilla: &str, pares: &[(&str, &str)]) -> String {
    let mut s = plantilla.to_owned();
    for (k, v) in pares {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// El dial como se dice: «noventa y cuatro punto tres».
fn dial_dicho(dial: f64, idioma: &str) -> String {
    let entero = dial.trunc() as u32;
    let decimal = ((dial.fract() * 10.0).round() as u32).min(9);
    let punto = match idioma {
        "en" => "point",
        "pt" => "ponto",
        _ => "punto",
    };
    format!(
        "{} {punto} {}",
        super::numeros::en_letra(entero, idioma),
        super::numeros::en_letra(decimal, idioma)
    )
}

fn hora_dicha(h: u32, m: u32, idioma: &str) -> String {
    let h12 = match h % 12 {
        0 => 12,
        x => x,
    };
    let n = |x: u32| super::numeros::en_letra(x, idioma);
    match idioma {
        "en" => match m {
            0 => format!("{} o'clock", n(h12)),
            1..=9 => format!("{} oh {}", n(h12), n(m)),
            _ => format!("{} {}", n(h12), n(m)),
        },
        "pt" => {
            let horas = if h12 == 1 {
                "uma".to_owned()
            } else if h12 == 2 {
                "duas".into()
            } else {
                n(h12)
            };
            match m {
                0 => format!("{horas} em ponto"),
                _ => format!("{horas} e {}", n(m)),
            }
        }
        _ => {
            let horas = if h12 == 1 {
                "la una".to_owned()
            } else {
                format!("las {}", n(h12))
            };
            match m {
                0 => format!("{horas} en punto"),
                15 => format!("{horas} y cuarto"),
                30 => format!("{horas} y media"),
                _ => format!("{horas} y {}", n(m)),
            }
        }
    }
}

/// Las frases de cada idioma. Huecos: {titulo}, {artista}, {anio}, {album},
/// {emisora}, {dial}, {hora}.
struct Frases {
    presenta: &'static [&'static str],
    presenta_con_anio: &'static [&'static str],
    despide: &'static [&'static str],
    hora: &'static [&'static str],
    identidad: &'static [&'static str],
    aniversario: &'static str,
    mas_escuchada: &'static str,
    mas_pedida: &'static str,
    olvidada: &'static str,
    estreno: &'static str,
    replica: &'static [&'static str],
}

const ES: Frases = Frases {
    presenta: &[
        "Ahora suena {titulo}, de {artista}.",
        "Sigue {artista} con {titulo}.",
        "Aquí viene {titulo}. {artista}.",
        "Para ti, {titulo}, de {artista}.",
    ],
    presenta_con_anio: &[
        "Viajamos a {anio}: {titulo}, de {artista}.",
        "De {anio}, {artista} con {titulo}.",
    ],
    despide: &[
        "Eso fue {titulo}, de {artista}.",
        "Acabas de escuchar a {artista}.",
        "{artista}, con {titulo}.",
    ],
    hora: &["Son {hora}.", "En este momento son {hora}."],
    identidad: &[
        "Estás escuchando {emisora}, en el {dial}.",
        "{emisora}. Tu música, siempre sonando.",
        "Esto es {emisora}.",
    ],
    aniversario: "Este disco, {album}, cumple {anios} años.",
    mas_escuchada: "La más escuchada de tu semana: {titulo}, de {artista}.",
    mas_pedida: "La más pedida de la noche: {titulo}.",
    olvidada: "Hacía {dias} días que no sonaba esta.",
    estreno: "Y esta suena por primera vez en esta emisora.",
    replica: &[
        "¡Qué buena!",
        "Me encanta esta.",
        "Sube el volumen.",
        "Una joya.",
    ],
};

const EN: Frases = Frases {
    presenta: &[
        "Now playing {titulo}, by {artista}.",
        "Here is {artista} with {titulo}.",
        "Coming up, {titulo}. {artista}.",
        "This one is for you: {titulo}, by {artista}.",
    ],
    presenta_con_anio: &[
        "Back to {anio}: {titulo}, by {artista}.",
        "From {anio}, {artista} with {titulo}.",
    ],
    despide: &[
        "That was {titulo}, by {artista}.",
        "You just heard {artista}.",
        "{artista}, with {titulo}.",
    ],
    hora: &["It is {hora}.", "The time is {hora}."],
    identidad: &[
        "You are listening to {emisora}, on {dial}.",
        "{emisora}. Your music, always on.",
        "This is {emisora}.",
    ],
    aniversario: "This album, {album}, turns {anios} this year.",
    mas_escuchada: "Your most played this week: {titulo}, by {artista}.",
    mas_pedida: "Most requested tonight: {titulo}.",
    olvidada: "This one had not played in {dias} days.",
    estreno: "And this one plays for the first time on this station.",
    replica: &[
        "What a song!",
        "I love this one.",
        "Turn it up.",
        "A real gem.",
    ],
};

const PT: Frases = Frases {
    presenta: &[
        "Agora toca {titulo}, de {artista}.",
        "Segue {artista} com {titulo}.",
        "Aí vem {titulo}. {artista}.",
        "Para você, {titulo}, de {artista}.",
    ],
    presenta_con_anio: &[
        "Voltamos a {anio}: {titulo}, de {artista}.",
        "De {anio}, {artista} com {titulo}.",
    ],
    despide: &[
        "Essa foi {titulo}, de {artista}.",
        "Você acabou de ouvir {artista}.",
        "{artista}, com {titulo}.",
    ],
    hora: &["São {hora}.", "Agora são {hora}."],
    identidad: &[
        "Você está ouvindo {emisora}, no {dial}.",
        "{emisora}. Sua música, sempre tocando.",
        "Esta é a {emisora}.",
    ],
    aniversario: "Este disco, {album}, completa {anios} anos.",
    mas_escuchada: "A mais ouvida da sua semana: {titulo}, de {artista}.",
    mas_pedida: "A mais pedida da noite: {titulo}.",
    olvidada: "Fazia {dias} dias que esta não tocava.",
    estreno: "E esta toca pela primeira vez nesta rádio.",
    replica: &[
        "Que música!",
        "Adoro esta.",
        "Aumenta o volume.",
        "Uma joia.",
    ],
};

fn frases(idioma: &str) -> &'static Frases {
    match idioma {
        "en" => &EN,
        "pt" => &PT,
        _ => &ES,
    }
}

/// El saludo de la personalidad, al empezar una intervención.
fn saludo(p: Personalidad, idioma: &str, semilla: &mut u64) -> Option<&'static str> {
    let opciones: &[&str] = match (p, idioma) {
        (Personalidad::Energica, "en") => &["Let's go!", "Turn it up!"],
        (Personalidad::Energica, "pt") => &["Vamos nessa!", "Aumenta o som!"],
        (Personalidad::Energica, _) => &["¡Vamos!", "¡Arriba ese ánimo!"],
        (Personalidad::Nocturna, "en") => &["Easy now.", "Still with you."],
        (Personalidad::Nocturna, "pt") => &["Com calma.", "Seguimos juntos."],
        (Personalidad::Nocturna, _) => &["Con calma.", "Seguimos contigo."],
        (Personalidad::Divertida, "en") => &["Okay, okay.", "Here we go again."],
        (Personalidad::Divertida, "pt") => &["Olha só.", "Lá vamos nós."],
        (Personalidad::Divertida, _) => &["Atención.", "Ojo a esta."],
        (Personalidad::Elegante, "en") => &["Good evening."],
        (Personalidad::Elegante, "pt") => &["Muito bem."],
        (Personalidad::Elegante, _) => &["Muy bien."],
        (Personalidad::Cercana, _) => return None,
    };
    // La mitad de las veces sin saludo: si no, cansa.
    if splitmix64(semilla).is_multiple_of(2) {
        Some(elegir(semilla, opciones))
    } else {
        None
    }
}

fn texto_efemeride(e: &Efemeride, idioma: &str) -> String {
    let f = frases(idioma);
    match e {
        Efemeride::Aniversario { anios, album } => rellenar(
            f.aniversario,
            &[("album", album), ("anios", &anios.to_string())],
        ),
        Efemeride::MasEscuchada { titulo, artista } => {
            rellenar(f.mas_escuchada, &[("titulo", titulo), ("artista", artista)])
        }
        Efemeride::MasPedida { titulo, .. } => rellenar(f.mas_pedida, &[("titulo", titulo)]),
        Efemeride::Olvidada { dias } => rellenar(f.olvidada, &[("dias", &dias.to_string())]),
        Efemeride::Estreno => f.estreno.to_owned(),
    }
}

/// El guion de una transición: despide la anterior, presenta la siguiente y, a
/// veces, dice la hora, la emisora o un dato del archivo. Con varios locutores,
/// se reparten las frases y a veces uno le responde al otro.
#[must_use]
pub fn transicion(c: &Contexto) -> Vec<Linea> {
    let f = frases(&c.idioma);
    let mut s = c.semilla;
    let mut partes: Vec<String> = Vec::new();
    if let Some(x) = saludo(c.personalidad, &c.idioma, &mut s) {
        partes.push(x.to_owned());
    }
    if let Some(a) = &c.anterior {
        if splitmix64(&mut s).is_multiple_of(3) {
            partes.push(rellenar(
                elegir(&mut s, f.despide),
                &[("titulo", &a.titulo), ("artista", &a.artista)],
            ));
        }
    }
    let tirada = splitmix64(&mut s) % 6;
    match (tirada, c.hora) {
        (0, Some((h, m))) => partes.push(rellenar(
            elegir(&mut s, f.hora),
            &[("hora", &hora_dicha(h, m, &c.idioma))],
        )),
        (1, _) => partes.push(rellenar(
            elegir(&mut s, f.identidad),
            &[
                ("emisora", &c.emisora),
                ("dial", &dial_dicho(c.dial, &c.idioma)),
            ],
        )),
        _ => {}
    }
    if let Some(e) = &c.efemeride {
        partes.push(texto_efemeride(e, &c.idioma));
    }
    if let Some(n) = &c.siguiente {
        let plantilla = match n.anio {
            Some(_) if splitmix64(&mut s).is_multiple_of(3) => elegir(&mut s, f.presenta_con_anio),
            _ => elegir(&mut s, f.presenta),
        };
        partes.push(rellenar(
            plantilla,
            &[
                ("titulo", &n.titulo),
                ("artista", &n.artista),
                ("anio", &n.anio.map(|a| a.to_string()).unwrap_or_default()),
            ],
        ));
    }
    repartir(partes, c.locutores.max(1), &mut s, f)
}

fn repartir(partes: Vec<String>, locutores: u8, s: &mut u64, f: &Frases) -> Vec<Linea> {
    let mut v: Vec<Linea> = Vec::new();
    for (i, t) in partes.into_iter().enumerate() {
        let locutor = (i % usize::from(locutores)) as u8;
        v.push(Linea { locutor, texto: t });
    }
    // Con dos o más, a veces el segundo comenta antes de que entre la canción.
    if locutores > 1 && v.len() > 1 && splitmix64(s).is_multiple_of(3) {
        let ultimo = v.last().map_or(0, |l| l.locutor);
        let otro = (ultimo + 1) % locutores;
        let pos = v.len() - 1;
        v.insert(
            pos,
            Linea {
                locutor: otro,
                texto: elegir(s, f.replica).to_owned(),
            },
        );
    }
    v
}

/// Las cuñas: solo sobre la suite NB Digital, nunca publicidad externa.
const CUNAS_ES: [&str; 7] = [
    "NB Books: tu biblioteca de libros, sin cuentas y en tu equipo.",
    "NB Capital: tus cuentas claras, privadas y siempre tuyas.",
    "NB SelfCare: hábitos y bienestar, a tu ritmo y sin vigilancia.",
    "NB Vault: tus documentos importantes, guardados y cifrados en casa.",
    "NB Memory: tus fotos, ordenadas sin subirlas a ninguna nube.",
    "NB Hub conecta todas tus apps NB y tu teléfono en tu propia red.",
    "Llévate esta emisora en el bolsillo con NB Sound Mobile.",
];
const CUNAS_EN: [&str; 7] = [
    "NB Books: your book library, with no accounts, on your own computer.",
    "NB Capital: your finances, clear, private and always yours.",
    "NB SelfCare: habits and wellbeing, at your pace, with no tracking.",
    "NB Vault: your important documents, kept and encrypted at home.",
    "NB Memory: your photos, organised without uploading them to any cloud.",
    "NB Hub connects all your NB apps and your phone on your own network.",
    "Take this station in your pocket with NB Sound Mobile.",
];
const CUNAS_PT: [&str; 7] = [
    "NB Books: sua biblioteca de livros, sem contas e no seu computador.",
    "NB Capital: suas finanças claras, privadas e sempre suas.",
    "NB SelfCare: hábitos e bem-estar, no seu ritmo e sem vigilância.",
    "NB Vault: seus documentos importantes, guardados e cifrados em casa.",
    "NB Memory: suas fotos organizadas sem subir para nenhuma nuvem.",
    "NB Hub conecta todos os seus apps NB e o seu telefone na sua própria rede.",
    "Leve esta rádio no bolso com o NB Sound Mobile.",
];

/// Una cuña de la suite.
#[must_use]
pub fn cuna(idioma: &str, semilla: u64) -> Vec<Linea> {
    let lista: &[&str] = match idioma {
        "en" => &CUNAS_EN,
        "pt" => &CUNAS_PT,
        _ => &CUNAS_ES,
    };
    let mut s = semilla;
    vec![Linea {
        locutor: 0,
        texto: elegir(&mut s, lista).to_owned(),
    }]
}

/// Una dedicatoria del Modo fiesta. `para` y `de` son nombres que escribió un
/// invitado: se recortan y se limpian.
#[must_use]
pub fn dedicatoria(idioma: &str, de: &str, mensaje: &str, cancion: &Cancion) -> Vec<Linea> {
    // Cualquier texto vale: tildes, signos, emojis (se omiten), cifras…
    let limpio = |t: &str, n: usize| -> String {
        let corto: String = t.chars().filter(|c| !c.is_control()).take(n).collect();
        super::texto::preparar(&corto, idioma)
    };
    let de = limpio(de, 24)
        .trim_end_matches(['.', ',', '!', '?', ';', ':'])
        .trim_start_matches(['¡', '¿'])
        .to_owned();
    let mensaje = limpio(mensaje, 80);
    let cabeza = match (idioma, de.is_empty()) {
        ("en", false) => format!("A dedication from {de}."),
        ("en", true) => "A dedication from the party.".to_owned(),
        ("pt", false) => format!("Uma dedicatória de {de}."),
        ("pt", true) => "Uma dedicatória da festa.".to_owned(),
        (_, false) => format!("Una dedicatoria de parte de {de}."),
        (_, true) => "Una dedicatoria desde la fiesta.".to_owned(),
    };
    let cancion_txt = match idioma {
        "en" => format!("Here is {}, by {}.", cancion.titulo, cancion.artista),
        "pt" => format!("Aqui vai {}, de {}.", cancion.titulo, cancion.artista),
        _ => format!("Va {}, de {}.", cancion.titulo, cancion.artista),
    };
    let mut v = vec![Linea {
        locutor: 0,
        texto: cabeza,
    }];
    if !mensaje.is_empty() {
        v.push(Linea {
            locutor: 0,
            texto: mensaje,
        });
    }
    v.push(Linea {
        locutor: 0,
        texto: cancion_txt,
    });
    v
}

/// La entrada o el cierre de una sesión del DJ Privado.
#[must_use]
pub fn sesion_dj(idioma: &str, titulo: &str, cierre: bool, semilla: u64) -> Vec<Linea> {
    let mut s = semilla;
    let opciones: &[&str] = match (idioma, cierre) {
        ("en", false) => &[
            "Welcome to {titulo}. Let the mix begin.",
            "Tonight's session: {titulo}. Enjoy.",
        ],
        ("en", true) => &[
            "That was {titulo}. Thanks for listening.",
            "End of the session. See you next time.",
        ],
        ("pt", false) => &[
            "Isto é {titulo}. Começa a mixagem.",
            "A sessão de hoje: {titulo}. Aproveite.",
        ],
        ("pt", true) => &[
            "Essa foi {titulo}. Obrigado por ouvir.",
            "Fim da sessão. Até a próxima.",
        ],
        (_, false) => &[
            "Esto es {titulo}. Empieza la mezcla.",
            "La sesión de hoy: {titulo}. Disfrútala.",
        ],
        (_, true) => &[
            "Eso fue {titulo}. Gracias por escuchar.",
            "Fin de la sesión. Hasta la próxima.",
        ],
    };
    vec![Linea {
        locutor: 0,
        texto: rellenar(elegir(&mut s, opciones), &[("titulo", titulo)]),
    }]
}

/// La despedida del temporizador de sueño en la radio.
#[must_use]
pub fn despedida_sueno(idioma: &str, emisora: &str) -> Vec<Linea> {
    let texto = match idioma {
        "en" => format!("That is all for now on {emisora}. Sleep well."),
        "pt" => format!("Por hoje é só na {emisora}. Bom descanso."),
        _ => format!("Esto es todo por hoy en {emisora}. Que descanses."),
    };
    vec![Linea { locutor: 0, texto }]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ctx(semilla: u64, locutores: u8) -> Contexto {
        Contexto {
            idioma: "es".into(),
            personalidad: Personalidad::Cercana,
            emisora: "NB Salsa".into(),
            dial: 94.3,
            anterior: Some(Cancion {
                titulo: "Uno".into(),
                artista: "A".into(),
                anio: None,
                album: None,
            }),
            siguiente: Some(Cancion {
                titulo: "Dos".into(),
                artista: "B".into(),
                anio: Some(1998),
                album: Some("Disco".into()),
            }),
            hora: Some((22, 30)),
            locutores,
            semilla,
            efemeride: None,
        }
    }

    #[test]
    fn el_guion_es_determinista_y_presenta_la_siguiente() {
        for semilla in 0..50 {
            let a = transicion(&ctx(semilla, 1));
            assert_eq!(a, transicion(&ctx(semilla, 1)));
            let ultima = &a.last().unwrap().texto;
            assert!(ultima.contains("Dos") && ultima.contains('B'), "{ultima}");
        }
    }

    #[test]
    fn con_dos_locutores_hablan_los_dos_alguna_vez() {
        let hablan_dos = (0..50).any(|s| {
            let g = transicion(&ctx(s, 2));
            g.iter().any(|l| l.locutor == 1)
        });
        assert!(hablan_dos);
    }

    #[test]
    fn la_hora_y_el_dial_se_dicen_en_letra() {
        assert_eq!(hora_dicha(22, 30, "es"), "las diez y media");
        assert_eq!(hora_dicha(13, 0, "es"), "la una en punto");
        assert_eq!(hora_dicha(9, 5, "en"), "nine oh five");
        assert_eq!(dial_dicho(94.3, "es"), "noventa y cuatro punto tres");
    }

    #[test]
    fn las_cunas_solo_hablan_de_la_suite() {
        for idioma in ["es", "en", "pt"] {
            for s in 0..20 {
                assert!(cuna(idioma, s)[0].texto.contains("NB "));
            }
        }
    }

    #[test]
    fn la_dedicatoria_limpia_lo_que_escribe_el_invitado() {
        let g = dedicatoria(
            "es",
            "Ana<script>",
            "¡Feliz cumple! https://x",
            &Cancion {
                titulo: "T".into(),
                artista: "A".into(),
                ..Default::default()
            },
        );
        assert!(!g
            .iter()
            .any(|l| l.texto.contains('<') || l.texto.contains('/')));
    }

    #[test]
    fn la_dedicatoria_lee_cualquier_texto_en_los_tres_idiomas() {
        let c = Cancion {
            titulo: "Canción".into(),
            artista: "Árbol".into(),
            ..Default::default()
        };
        let g = dedicatoria(
            "es",
            "José!!",
            "¡Feliz cumple, Mamá! 🎂🎉 Te quiero 100%",
            &c,
        );
        assert_eq!(g[0].texto, "Una dedicatoria de parte de José.");
        assert_eq!(g[1].texto, "¡Feliz cumple, Mamá! Te quiero 100 por ciento");
        let g = dedicatoria("pt", "João", "Pra você, coração!!! 💖", &c);
        assert_eq!(g[1].texto, "Pra você, coração!");
        let g = dedicatoria("en", "Zoë", "You're the best… (really)", &c);
        assert_eq!(g[0].texto, "A dedication from Zoe.");
        assert_eq!(g[1].texto, "You're the best. really");
        // Solo emojis: no hay mensaje que leer, pero sí cabecera y canción.
        assert_eq!(dedicatoria("es", "", "🎉🎉", &c).len(), 2);
    }
}
