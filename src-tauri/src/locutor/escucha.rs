//! Prueba de escucha objetiva de las voces (`cargo test escucha -- --ignored`).
//!
//! Sintetiza frases de muestra en es/en/pt con las voces instaladas, guarda cada
//! WAV y mide lo que delata una voz robótica: milisegundos por fonema, pausas
//! dentro de una frase que no pide pausa, el tono medio y la curva final del
//! tono (las afirmaciones bajan; las preguntas suben). También vuelca los
//! fonemas para compararlos con la referencia de cada voz.
//!
//! No corre en la batería normal: necesita las voces descargadas.
//! `NB_ESCUCHA_VOCES`: la carpeta de modelos; `NB_ESCUCHA_SALIDA`: dónde dejar
//! los WAV y el informe; `NB_ESCUCHA_CANDIDATAS`: voces sueltas por probar,
//! `carpeta|dialecto|hablante;…` (dialecto `es-ES`, `es-MX`, `en-US`, `en-GB`,
//! `pt-BR` o `pt-PT`; hablante vacío si no tiene varios).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::fonemas::Dialecto;
use super::voces::{Genero, Sintetizador, Voz, VOCES};
use crate::agregados::IdAgregado;

const FRASES_ES: [&str; 4] = [
    "¡Hola! Esta es tu radio, y ahora suena Despacito, de Luis Fonsi.",
    "¿Te gusta lo que estás escuchando esta noche?",
    "Seguimos con un gato, la calle y el cielo: canciones de siempre para un miércoles cualquiera.",
    "Y hasta aquí la emisión de hoy. Gracias por escucharnos, y que descanses.",
];
const FRASES_EN: [&str; 4] = [
    "Hello! This is your radio, and now playing, Bohemian Rhapsody by Queen.",
    "Do you like what you are hearing tonight?",
    "We keep going with a few old favourites for a quiet Wednesday evening.",
    "And that is all for today. Thanks for listening, and sleep well.",
];
const FRASES_PT: [&str; 4] = [
    "Olá! Esta é a sua rádio, e agora toca Garota de Ipanema, de Tom Jobim.",
    "Você gosta do que está ouvindo esta noite?",
    "Seguimos com canções de sempre para uma quarta-feira tranquila.",
    "E por hoje é só. Obrigado por escutar, e até amanhã.",
];

/// Tono fundamental por tramos de 40 ms (cada 10 ms), por autocorrelación;
/// `None` en los tramos sordos o en silencio.
fn tono(m: &[f32], tasa: u32) -> Vec<Option<f32>> {
    let ventana = tasa as usize * 40 / 1000;
    let paso = tasa as usize / 100;
    let (min, max) = (tasa as usize / 400, tasa as usize / 70);
    let mut v = Vec::new();
    let mut i = 0;
    while i + ventana + max < m.len() {
        let t = &m[i..i + ventana + max];
        let energia: f32 = t[..ventana].iter().map(|x| x * x).sum::<f32>() / ventana as f32;
        if energia < 1e-4 {
            v.push(None);
            i += paso;
            continue;
        }
        let r0: f32 = t[..ventana].iter().map(|x| x * x).sum();
        let mut mejor = (0usize, 0f32);
        for d in min..max {
            let r: f32 = (0..ventana).map(|k| t[k] * t[k + d]).sum();
            if r > mejor.1 {
                mejor = (d, r);
            }
        }
        v.push((mejor.1 / r0 > 0.55).then(|| tasa as f32 / mejor.0 as f32));
        i += paso;
    }
    v
}

/// Pausas de más de 180 ms dentro de la voz (sin contar el silencio de los
/// bordes ni el que se añade entre frases).
fn pausas(m: &[f32], tasa: u32) -> Vec<f32> {
    let tramo = tasa as usize / 100;
    let activos: Vec<bool> = m
        .chunks(tramo)
        .map(|c| c.iter().map(|x| x.abs()).fold(0.0, f32::max) > 0.02)
        .collect();
    let (Some(a), Some(b)) = (
        activos.iter().position(|x| *x),
        activos.iter().rposition(|x| *x),
    ) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    let mut corrido = 0;
    for x in &activos[a..=b] {
        if *x {
            if corrido >= 18 {
                v.push(corrido as f32 * 10.0);
            }
            corrido = 0;
        } else {
            corrido += 1;
        }
    }
    v
}

fn escribir_wav(ruta: &Path, m: &[f32], tasa: u32) {
    let mut b = Vec::with_capacity(44 + m.len() * 2);
    let datos = (m.len() * 2) as u32;
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + datos).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&tasa.to_le_bytes());
    b.extend_from_slice(&(tasa * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&datos.to_le_bytes());
    for x in m {
        b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(ruta, b).unwrap();
}

fn dialecto(t: &str) -> Dialecto {
    match t {
        "es-MX" => Dialecto::EsAmerica,
        "en-US" => Dialecto::EnEeuu,
        "en-GB" => Dialecto::EnReinoUnido,
        "pt-BR" => Dialecto::PtBrasil,
        "pt-PT" => Dialecto::PtPortugal,
        _ => Dialecto::EsEspana,
    }
}

#[test]
#[ignore = "necesita las voces descargadas"]
fn escucha_objetiva_de_las_voces() {
    let Ok(modelos) = std::env::var("NB_ESCUCHA_VOCES") else {
        return;
    };
    let salida = PathBuf::from(std::env::var("NB_ESCUCHA_SALIDA").unwrap());
    // La biblioteca de ONNX Runtime (la de la instalación, por ejemplo).
    if let Ok(ort) = std::env::var("NB_ESCUCHA_ORT") {
        crate::onnx::fijar_ruta(Path::new(&ort));
    }
    std::fs::create_dir_all(&salida).unwrap();
    let mut voces: Vec<(String, Voz, PathBuf)> = VOCES
        .iter()
        .map(|v| {
            (
                v.id.carpeta().to_owned(),
                *v,
                Path::new(&modelos).join(v.id.carpeta()),
            )
        })
        .collect();
    for c in std::env::var("NB_ESCUCHA_CANDIDATAS")
        .unwrap_or_default()
        .split(';')
        .filter(|c| !c.is_empty())
    {
        let p: Vec<&str> = c.split('|').collect();
        let voz = Voz {
            id: IdAgregado::VozEsEs1,
            dialecto: dialecto(p[1]),
            hablante: p.get(2).and_then(|h| h.parse().ok()),
            nombre: "candidata",
            genero: Genero::Mujer,
        };
        let nombre = Path::new(p[0])
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let nombre = format!("{nombre}-{}", p.get(2).unwrap_or(&""));
        voces.push((nombre, voz, PathBuf::from(p[0])));
    }
    let mut informe = String::from(
        "voz\tfrase\tseg\tfonemas\tms_por_fonema\tpausas_ms\tf0_mediana\tf0_final_pendiente\n",
    );
    let mut fonemas_txt = String::new();
    // Con un modelo de letras, además se transcribe lo dicho: si lo entiende, se entiende.
    let mut oidos = std::env::var("NB_ESCUCHA_WHISPER")
        .ok()
        .map(|c| crate::inteligencia_lirica::whisper::Modelo::cargar(Path::new(&c), 4).unwrap());
    let solo = std::env::var("NB_ESCUCHA_SOLO").unwrap_or_default();
    for (nombre, voz, carpeta) in voces {
        if !solo.is_empty() && !solo.split(',').any(|s| s == nombre) {
            continue;
        }
        let Ok(s) = Sintetizador::cargar(voz, &carpeta) else {
            continue;
        };
        // Otras frases, separadas por «|», para escuchar unos nombres concretos.
        let propias = std::env::var("NB_ESCUCHA_FRASES").unwrap_or_default();
        let frases: Vec<&str> = match voz.dialecto.idioma() {
            _ if !propias.is_empty() => propias.split('|').collect(),
            "en" => FRASES_EN.to_vec(),
            "pt" => FRASES_PT.to_vec(),
            _ => FRASES_ES.to_vec(),
        };
        for (k, frase) in frases.iter().enumerate() {
            let m = s.decir(frase, 1.0).unwrap();
            escribir_wav(&salida.join(format!("{nombre}-{k}.wav")), &m, s.tasa);
            let f = s.fonemas(&super::numeros::expandir(
                &super::texto::preparar(frase, voz.dialecto.idioma()),
                voz.dialecto.idioma(),
            ));
            let _ = writeln!(fonemas_txt, "{nombre}\t{k}\t{f}");
            if let Some(o) = &mut oidos {
                let x = super::servicio::remuestrear(&m, s.tasa, 16_000);
                let t = o
                    .transcribir(&x, Some(voz.dialecto.idioma()), &mut |_| true)
                    .unwrap();
                let dicho: Vec<_> = t.palabras.iter().map(|p| p.texto.as_str()).collect();
                let _ = writeln!(fonemas_txt, "{nombre}\t{k}\toye: {}", dicho.join(" "));
            }
            let n = f
                .chars()
                .filter(|c| !" ˈˌ,.?!;:".contains(*c) && !('\u{300}'..='\u{36f}').contains(c))
                .count();
            let seg = m.len() as f32 / s.tasa as f32;
            let t: Vec<f32> = tono(&m, s.tasa).into_iter().flatten().collect();
            let mut orden = t.clone();
            orden.sort_by(f32::total_cmp);
            let mediana = orden.get(orden.len() / 2).copied().unwrap_or(0.0);
            // Pendiente del tono en los últimos 30 tramos sonoros (Hz por tramo).
            let cola = &t[t.len().saturating_sub(30)..];
            let pendiente = if cola.len() > 4 {
                let n = cola.len() as f32;
                let mx = (n - 1.0) / 2.0;
                let my = cola.iter().sum::<f32>() / n;
                let num: f32 = cola
                    .iter()
                    .enumerate()
                    .map(|(i, y)| (i as f32 - mx) * (y - my))
                    .sum();
                let den: f32 = (0..cola.len()).map(|i| (i as f32 - mx).powi(2)).sum();
                num / den
            } else {
                0.0
            };
            let ps = pausas(&m, s.tasa);
            let _ = writeln!(
                informe,
                "{nombre}\t{k}\t{seg:.2}\t{n}\t{:.0}\t{ps:?}\t{mediana:.0}\t{pendiente:+.2}",
                (seg - 0.125 * f.matches(['.', '?', '!']).count().max(1) as f32) * 1000.0
                    / n.max(1) as f32
            );
        }
    }
    std::fs::write(salida.join("informe.tsv"), &informe).unwrap();
    std::fs::write(salida.join("fonemas.tsv"), &fonemas_txt).unwrap();
    println!("{informe}");
}
