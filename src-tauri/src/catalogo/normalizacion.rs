//! De las etiquetas crudas, AcoustID y el nombre del archivo a unos datos listos
//! para buscar.
//!
//! Primero las etiquetas; AcoustID sube la confianza; y el nombre del archivo es el
//! último recurso, sin títulos genéricos.

use super::etiquetas::Cruda;
use super::modelo::{CancionOida, CausaCuarentena, DeAcoustid, Fuente, Normalizada};
use super::texto::{
    extraer_anio_del_texto, extraer_featuring_del_titulo, limpiar_numero_pista,
    limpiar_version_titulo, normalizar_artista, normalizar_base, normalizar_isrc,
    normalizar_titulo, para_comparacion, parsear_nombre_archivo, separar_artista_principal,
};

const MIN_ARTISTA: usize = 2;
const MIN_TITULO: usize = 1;
const MIN_ARTISTA_NOMBRE_ARCHIVO: usize = 3;

const TITULOS_GENERICOS: [&str; 19] = [
    "track",
    "audio",
    "music",
    "song",
    "untitled",
    "sin titulo",
    "unknown",
    "pista",
    "tema",
    "cancion",
    "new recording",
    "recording",
    "new track",
    "vocal",
    "instrumental",
    "demo",
    "draft",
    "test",
    "sample",
];

fn largo(s: &str) -> usize {
    s.chars().count()
}

/// Lo bajado de YouTube trae de artista el canal y de título «Artista - Canción»:
/// devuelve el título y el artista de verdad, o lo que había.
fn sin_canal(titulo: String, artista: String) -> (String, String) {
    const DEL_CANAL: [&str; 7] = [
        "vevo", "topic", "oficial", "official", "channel", "canal", "tv",
    ];
    let junto = |s: &str| para_comparacion(s).replace(' ', "");
    let canal = junto(&artista);
    if canal.is_empty() {
        return (titulo, artista);
    }
    let nombre = DEL_CANAL
        .iter()
        .find_map(|f| canal.strip_suffix(f))
        .filter(|s| largo(s) >= MIN_ARTISTA)
        .unwrap_or(&canal);
    for guion in [" - ", " – ", " — "] {
        if let Some((a, t)) = titulo.split_once(guion) {
            let quien = junto(&separar_artista_principal(a).0);
            if !t.trim().is_empty() && (quien == nombre || quien == canal) {
                return (t.trim().to_owned(), a.trim().to_owned());
            }
        }
    }
    match artista.strip_suffix(" - Topic") {
        Some(a) => (titulo, a.trim().to_owned()),
        None => (titulo, artista),
    }
}

fn desde_etiquetas(c: &Cruda, n: &mut Normalizada) {
    let (titulo, artista) = sin_canal(
        normalizar_base(c.titulo.as_deref().unwrap_or_default()),
        normalizar_base(c.artista.as_deref().unwrap_or_default()),
    );
    let (sin_feat, feat_titulo) = extraer_featuring_del_titulo(&titulo);
    n.titulo = normalizar_titulo(&sin_feat);
    n.titulo_para_match = para_comparacion(&limpiar_version_titulo(&n.titulo));
    let (principal, feat_artista) = separar_artista_principal(&artista);
    n.artista = normalizar_artista(&principal);
    n.artista_para_match = para_comparacion(&n.artista);
    n.featuring = feat_titulo.or(feat_artista);
    n.album = normalizar_base(c.album.as_deref().unwrap_or_default());
    n.album_para_match = para_comparacion(&n.album);
    n.numero = limpiar_numero_pista(c.numero.as_deref().unwrap_or_default());
    n.anio = extraer_anio_del_texto(c.anio.as_deref().unwrap_or_default());
    // El ISRC de las etiquetas, si lo trae: identifica la grabación sin preguntar a
    // nadie, y MusicBrainz lo busca antes que el texto.
    n.isrc = c.isrc.as_deref().and_then(normalizar_isrc);
    let (t, a) = (
        largo(&n.titulo_para_match) >= MIN_TITULO,
        largo(&n.artista_para_match) >= MIN_ARTISTA,
    );
    n.confianza = match (t, a) {
        (true, true) => 0.40,
        (true, false) | (false, true) => 0.20,
        (false, false) => 0.0,
    };
}

fn fusionar(n: &mut Normalizada, acoustid: Option<&DeAcoustid>) {
    if let Some(a) = acoustid.filter(|a| !a.grabaciones.is_empty()) {
        let m = a.mejor();
        let b = if m >= 0.90 {
            0.25
        } else if m >= 0.75 {
            0.15
        } else {
            0.05
        };
        n.confianza = f64::min(1.0, n.confianza + b);
    }
}

/// Un texto que no dice nada de la canción: «Track 03», «Artista desconocido» o el
/// nombre que pone un programa, como «AUD-20240101-WA0003».
fn sin_datos(texto: &str) -> bool {
    const DE_RELLENO: [&str; 14] = [
        "artist",
        "artista",
        "desconhecido",
        "desconocido",
        "faixa",
        "file",
        "gravacao",
        "grabacion",
        "musica",
        "titulo",
        "video",
        "videoplayback",
        "voice",
        "whatsapp",
    ];
    let t = para_comparacion(texto);
    let mut palabras = t
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| largo(p) >= 4)
        .peekable();
    let cifras = t.chars().filter(char::is_ascii_digit).count();
    (palabras.peek().is_some() || cifras >= 4)
        && palabras.all(|p| DE_RELLENO.contains(&p) || TITULOS_GENERICOS.contains(&p))
}

/// El archivo no dice quién canta, así que lo dice su sonido. Un título propio de las
/// etiquetas se respeta: si no es el que se oye, no se toca nada.
fn desde_sonido(n: &mut Normalizada, c: &CancionOida) {
    let titulo = para_comparacion(&limpiar_version_titulo(&c.titulo));
    let propio = largo(&n.titulo_para_match) >= MIN_TITULO
        && n.fuente_titulo == Fuente::TagLocal
        && !sin_datos(&n.titulo);
    if propio && n.titulo_para_match != titulo {
        return;
    }
    let (principal, featuring) = separar_artista_principal(&c.artista);
    n.artista = normalizar_artista(&principal);
    n.artista_para_match = para_comparacion(&n.artista);
    n.fuente_artista = Fuente::Acoustid;
    n.featuring = n.featuring.take().or(featuring);
    if !propio {
        n.titulo = normalizar_titulo(&c.titulo);
        n.titulo_para_match = titulo;
        n.fuente_titulo = Fuente::Acoustid;
        // El número venía del mismo nombre que no decía nada.
        n.numero = None;
    }
}

fn desde_nombre(nombre: &str, n: &mut Normalizada, tiene_artista: bool, tiene_titulo: bool) {
    let inferido = parsear_nombre_archivo(nombre);
    if let (false, Some(t)) = (tiene_titulo, inferido.titulo.as_deref()) {
        let t = normalizar_titulo(t);
        let tn = para_comparacion(&t);
        let generico = TITULOS_GENERICOS.contains(&tn.as_str()) || largo(&tn) <= 2;
        if !generico {
            n.titulo_para_match = para_comparacion(&limpiar_version_titulo(&t));
            n.titulo = t;
            n.fuente_titulo = Fuente::NombreArchivo;
        }
    }
    if let (false, Some(a)) = (tiene_artista, inferido.artista.as_deref()) {
        let a = normalizar_artista(a);
        let an = para_comparacion(&a);
        if largo(&an) >= MIN_ARTISTA_NOMBRE_ARCHIVO {
            n.artista = a;
            n.artista_para_match = an;
            n.fuente_artista = Fuente::NombreArchivo;
        }
    }
    if n.numero.is_none() {
        n.numero = inferido.numero.and_then(|x| x.parse().ok());
    }
}

/// `normalizar_metadata`: los datos, o la cuarentena si no queda ni título ni
/// artista. Con uno de los dos basta para buscar.
///
/// # Errors
///
/// [`CausaCuarentena::MetadataInsuficiente`] sin título ni artista utilizables.
pub fn normalizar(
    cruda: &Cruda,
    duracion_seg: f64,
    nombre_archivo: &str,
    acoustid: Option<&DeAcoustid>,
) -> Result<Normalizada, CausaCuarentena> {
    let mut n = Normalizada {
        duracion_seg: Some(duracion_seg).filter(|d| *d > 0.0),
        ..Normalizada::default()
    };
    desde_etiquetas(cruda, &mut n);
    fusionar(&mut n, acoustid);
    let tiene = |n: &Normalizada| {
        (
            largo(&n.artista_para_match) >= MIN_ARTISTA,
            largo(&n.titulo_para_match) >= MIN_TITULO,
        )
    };
    let (a, t) = tiene(&n);
    if !a || !t {
        desde_nombre(nombre_archivo, &mut n, a, t);
    }
    if let Some(c) = acoustid.and_then(|a| a.cancion.as_ref()).filter(|_| {
        // «AUD-20240101-WA0003» se parte en un artista y un título: se mira entero.
        let del_nombre =
            n.fuente_artista == Fuente::NombreArchivo && n.fuente_titulo == Fuente::NombreArchivo;
        !tiene(&n).0
            || sin_datos(&n.artista)
            || (del_nombre && sin_datos(&format!("{} {}", n.artista, n.titulo)))
    }) {
        desde_sonido(&mut n, c);
    }
    match tiene(&n) {
        (false, false) => Err(CausaCuarentena::MetadataInsuficiente),
        _ => Ok(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cruda(titulo: &str, artista: &str) -> Cruda {
        Cruda {
            titulo: Some(titulo.to_owned()).filter(|s| !s.is_empty()),
            artista: Some(artista.to_owned()).filter(|s| !s.is_empty()),
            numero: Some("3/12".into()),
            anio: Some("2017-05-01".into()),
            ..Cruda::default()
        }
    }

    #[test]
    fn las_etiquetas_dan_titulo_artista_y_featuring() {
        let n = normalizar(
            &cruda(
                "Despacito (feat. Daddy Yankee) [Official Video]",
                "Luis Fonsi",
            ),
            228.0,
            "x.mp3",
            None,
        )
        .unwrap();
        assert_eq!(n.titulo, "Despacito");
        assert_eq!(n.titulo_para_match, "despacito");
        assert_eq!(
            (n.artista.as_str(), n.featuring.as_deref()),
            ("Luis Fonsi", Some("Daddy Yankee"))
        );
        assert_eq!((n.numero, n.anio), (Some(3), Some(2017)));
        assert_eq!(n.confianza, 0.40);
        assert_eq!(n.fuente_titulo, Fuente::TagLocal);
    }

    #[test]
    fn el_canal_de_youtube_no_es_el_artista() {
        for (titulo, artista, esperado) in [
            (
                "Shakira - Ojos así (Official Video)",
                "ShakiraVEVO",
                ("Shakira", "Ojos así"),
            ),
            (
                "Guns N' Roses - Patience",
                "GunsNRosesVEVO",
                ("Guns N' Roses", "Patience"),
            ),
            ("Creep", "Radiohead - Topic", ("Radiohead", "Creep")),
            ("Maná - Oye mi amor", "Maná", ("Maná", "Oye mi amor")),
            // Un guion que es del título, y un canal que no dice quién canta.
            ("Otra - Cosa", "Maná", ("Maná", "Otra - Cosa")),
        ] {
            let n = normalizar(&cruda(titulo, artista), 200.0, "x.mp3", None).unwrap();
            assert_eq!(
                (n.artista.as_str(), n.titulo.as_str()),
                esperado,
                "{titulo}"
            );
        }
    }

    #[test]
    fn acoustid_suma_segun_su_confianza() {
        let a = DeAcoustid {
            grabaciones: vec!["r".into()],
            confianzas: vec![0.93],
            cancion: None,
        };
        let n = normalizar(&cruda("Song", "Artist"), 200.0, "x.mp3", Some(&a)).unwrap();
        assert!((n.confianza - 0.65).abs() < 1e-9);
    }

    #[test]
    fn lo_que_el_archivo_no_dice_lo_dice_su_sonido() {
        let a = DeAcoustid {
            grabaciones: vec!["r".into()],
            confianzas: vec![1.0],
            cancion: Some(CancionOida {
                titulo: "Clavado en un bar".into(),
                artista: "Maná".into(),
                segura: true,
            }),
        };
        let quien = |c: &Cruda, nombre: &str| {
            let n = normalizar(c, 200.0, nombre, Some(&a)).unwrap();
            (n.artista, n.titulo, n.fuente_artista)
        };
        let oida = ("Maná".into(), "Clavado en un bar".into(), Fuente::Acoustid);
        for nombre in ["Track 03.mp3", "AUD-20240101-WA0003.mp3"] {
            assert_eq!(quien(&Cruda::default(), nombre), oida, "{nombre}");
        }
        assert_eq!(quien(&cruda("Clavado en un bar", ""), "x.mp3"), oida);
        assert_eq!(
            quien(&cruda("Track 3", "Artista desconocido"), "x.mp3"),
            oida
        );
        assert_eq!(quien(&cruda("Pista 03", ""), "x.mp3"), oida);
        // Lo que el archivo sí dice no se cambia.
        assert_eq!(quien(&cruda("Voy", "Eva"), "x.mp3").0, "Eva");
        assert_eq!(
            quien(&cruda("Chocolate", "The 1975"), "x.mp3").0,
            "The 1975"
        );
        assert_eq!(quien(&cruda("Otra canción", ""), "x.mp3").1, "Otra canción");
        assert_eq!(quien(&cruda("Otra", "Alguien"), "x.mp3").0, "Alguien");
        assert_eq!(quien(&Cruda::default(), "Alguien - Otra.mp3").0, "Alguien");
    }

    #[test]
    fn el_nombre_del_archivo_es_el_ultimo_recurso() {
        let n = normalizar(
            &Cruda::default(),
            200.0,
            "Maná - 03 - Clavado en un bar.mp3",
            None,
        )
        .unwrap();
        assert_eq!(
            (n.artista.as_str(), n.titulo.as_str(), n.numero),
            ("Maná", "Clavado en un bar", Some(3))
        );
        assert_eq!(n.fuente_artista, Fuente::NombreArchivo);
        assert_eq!(
            normalizar(&Cruda::default(), 200.0, "track.mp3", None),
            Err(CausaCuarentena::MetadataInsuficiente),
            "un título genérico sin artista no sirve"
        );
    }
}
