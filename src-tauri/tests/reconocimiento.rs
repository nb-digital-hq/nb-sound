//! Mide cuánto reconoce NB Sound con una lista de canciones de respuesta conocida,
//! cada una como suelen llegar los archivos. Las respuestas de MusicBrainz se
//! guardan en disco: la segunda vuelta no usa la red y dos versiones del código se
//! comparan con los mismos datos.
//!
//! `NB_RECONOCIMIENTO=<carpeta con canciones.json> cargo test --test reconocimiento -- --ignored --nocapture`

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use nb_sound_lib::catalogo::canalizacion::decidir;
use nb_sound_lib::catalogo::etiquetas::Cruda;
use nb_sound_lib::catalogo::musicbrainz::{Cliente, Fuente};
use nb_sound_lib::catalogo::normalizacion::normalizar;
use nb_sound_lib::catalogo::texto::{limpiar_version_titulo, para_comparacion};
use nb_sound_lib::error::{NsError, NsResult};
use serde_json::Value;

static PEDIDAS: AtomicUsize = AtomicUsize::new(0);

/// MusicBrainz con las respuestas guardadas en `<carpeta>/respuestas`.
struct Guardada(PathBuf);

fn clave(ruta: &str) -> String {
    // FNV-1a: basta para nombrar un archivo y no añade dependencias.
    let h = ruta.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}.json")
}

impl Fuente for Guardada {
    fn pedir(&self, ruta: &str) -> NsResult<Option<Value>> {
        PEDIDAS.fetch_add(1, Ordering::Relaxed);
        let archivo = self.0.join(clave(ruta));
        if let Ok(b) = std::fs::read(&archivo) {
            return serde_json::from_slice(&b).map_err(|_| NsError::NetworkFailure);
        }
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(1100));
            let s = Command::new("curl")
                .args([
                    "-s",
                    "-m",
                    "25",
                    "-A",
                    "music-catalog-test/1.0",
                    "-w",
                    "\n%{http_code}",
                ])
                .arg(format!("https://musicbrainz.org/ws/2/{ruta}"))
                .output()
                .map_err(|_| NsError::NetworkFailure)?;
            let t = String::from_utf8_lossy(&s.stdout).into_owned();
            let (cuerpo, estado) = t.rsplit_once('\n').unwrap_or(("", "0"));
            let v = match estado {
                "200" => Some(
                    serde_json::from_str::<Value>(cuerpo).map_err(|_| NsError::NetworkFailure)?,
                ),
                "400" | "404" => None,
                _ => continue,
            };
            std::fs::write(&archivo, serde_json::to_vec(&v).unwrap()).unwrap();
            return Ok(v);
        }
        Err(NsError::NetworkFailure)
    }
}

/// Las formas en las que llega un archivo: etiquetas, nombre y duración.
fn formas(c: &Value) -> Vec<(&'static str, Cruda, String, f64)> {
    let s = |k: &str| c[k].as_str().unwrap_or_default().to_owned();
    let (artista, titulo) = (s("artista"), s("titulo"));
    let d = c["duracion"].as_f64().unwrap();
    let solo = Cruda {
        titulo: Some(titulo.clone()),
        artista: Some(artista.clone()),
        ..Cruda::default()
    };
    let archivo = format!("{artista} - {titulo}.mp3").replace('/', "_");
    let mut f = vec![
        (
            "disco bien etiquetado",
            Cruda {
                album: Some(s("album")),
                numero: Some(s("numero")),
                anio: Some(s("anio")),
                ..solo.clone()
            },
            archivo.clone(),
            d + 0.4,
        ),
        (
            "solo título y artista",
            solo.clone(),
            archivo.clone(),
            d - 0.8,
        ),
        (
            "solo el nombre del archivo",
            Cruda::default(),
            archivo.clone(),
            d + 1.1,
        ),
        (
            "sacada de YouTube",
            Cruda {
                titulo: Some(format!("{artista} - {titulo} (Official Video)")),
                artista: Some(format!("{}VEVO", artista.replace(' ', ""))),
                ..Cruda::default()
            },
            format!("{artista} - {titulo} (Official Video).mp3").replace('/', "_"),
            d + 4.0,
        ),
    ];
    if let Some(i) = c["isrc"].as_str() {
        f.push((
            "con ISRC",
            Cruda {
                titulo: Some(format!("{titulo} - Remastered 2011")),
                isrc: Some(i.to_owned()),
                ..solo
            },
            archivo,
            d + 0.3,
        ));
    }
    f
}

#[test]
#[ignore = "mide el reconocimiento; la primera vuelta usa la red"]
fn cuanto_reconoce() {
    let carpeta = PathBuf::from(std::env::var("NB_RECONOCIMIENTO").expect("NB_RECONOCIMIENTO"));
    std::fs::create_dir_all(carpeta.join("respuestas")).unwrap();
    let canciones: Vec<Value> =
        serde_json::from_slice(&std::fs::read(carpeta.join("canciones.json")).unwrap()).unwrap();
    // Por forma: total, bien, mal, sin decidir y peticiones.
    let mut cuentas: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    let detalle = Cell::new(String::new());
    for c in &canciones {
        for (forma, cruda, nombre, duracion) in formas(c) {
            let antes = PEDIDAS.load(Ordering::Relaxed);
            let mb = Cliente::new(Guardada(carpeta.join("respuestas")));
            let cuenta = cuentas.entry(forma).or_default();
            cuenta[0] += 1;
            let mut linea = format!("{forma} | {nombre} | ");
            match normalizar(&cruda, duracion, &nombre, None) {
                Err(e) => {
                    cuenta[3] += 1;
                    linea += &format!("SIN DATOS {e:?}");
                }
                Ok(n) => {
                    let r = decidir(&mb, &|_, _| None, None, n, None);
                    let igual = |a: &str, b: &str| {
                        para_comparacion(&limpiar_version_titulo(a))
                            == para_comparacion(&limpiar_version_titulo(b))
                    };
                    match r.elegido.as_ref().filter(|_| r.veredicto.entra()) {
                        Some(e)
                            if igual(&e.titulo, c["titulo"].as_str().unwrap())
                                && igual(&e.artista, c["artista"].as_str().unwrap()) =>
                        {
                            cuenta[1] += 1;
                            linea += &format!("BIEN {:.2} {} ({:?})", r.puntaje, e.album, e.anio);
                        }
                        Some(e) => {
                            cuenta[2] += 1;
                            linea += &format!("MAL {:.2} {} - {}", r.puntaje, e.artista, e.titulo);
                        }
                        None => {
                            cuenta[3] += 1;
                            linea += &format!(
                                "SIN DECIDIR {:?} {:.2} con {} candidatas; la mejor: {}",
                                r.veredicto,
                                r.puntaje,
                                r.candidatos.len(),
                                r.elegido.map_or(String::new(), |e| format!(
                                    "{} - {} [{}] {:?}",
                                    e.artista, e.titulo, e.album, e.penalizaciones
                                ))
                            );
                        }
                    }
                }
            }
            cuenta[4] += PEDIDAS.load(Ordering::Relaxed) - antes;
            detalle.set(detalle.take() + &linea + "\n");
        }
    }
    std::fs::write(
        carpeta.join(std::env::var("NB_SALIDA").unwrap_or_else(|_| "detalle.txt".into())),
        detalle.take(),
    )
    .unwrap();
    println!(
        "{:<28} {:>5} {:>5} {:>4} {:>12} {:>11}",
        "forma", "total", "bien", "mal", "sin decidir", "peticiones"
    );
    let mut t = [0usize; 5];
    for (f, c) in &cuentas {
        println!(
            "{f:<28} {:>5} {:>5} {:>4} {:>12} {:>11.1}",
            c[0],
            c[1],
            c[2],
            c[3],
            c[4] as f64 / c[0] as f64
        );
        for (a, b) in t.iter_mut().zip(c) {
            *a += b;
        }
    }
    println!(
        "{:<28} {:>5} {:>5} {:>4} {:>12} {:>11.1}",
        "TODO",
        t[0],
        t[1],
        t[2],
        t[3],
        t[4] as f64 / t[0] as f64
    );
}
