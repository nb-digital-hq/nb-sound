//! Las tres operaciones sobre una letra: **generar** (no hay letra: se
//! transcribe), **sincronizar** (hay texto sin tiempos: se alinea) y
//! **refinar** (hay tiempos por línea: se sitúa cada palabra dentro de su
//! línea). Las tres trabajan sobre el audio original de la canción, decodificado
//! a 16 kHz mono en memoria; ninguna usa el instrumental del karaoke ni lo que
//! sale por el reproductor.
//!
//! El modelo se abstrae en [`Oido`] para que las pruebas usen uno de mentira y
//! comprueben la lógica (troceado, anclas, líneas) sin inferencia.

use super::alineacion::{self, Oida};
use super::modelo::{LineaTemporizada, PalabraTemporizada};
use super::texto;
use super::whisper::{Modelo, PalabraOida, Transcripcion};
use crate::error::{NsError, NsResult};

/// Lo que se necesita de un modelo de voz.
pub trait Oido {
    /// # Errors
    ///
    /// Los de la inferencia, o [`NsError::Cancelled`].
    fn transcribir(
        &mut self,
        audio: &[f32],
        idioma: Option<&str>,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<Transcripcion>;

    /// # Errors
    ///
    /// Los de la inferencia.
    fn alinear(
        &mut self,
        tramo: &[f32],
        desplazamiento: f64,
        texto: &str,
        idioma: Option<&str>,
    ) -> NsResult<Option<Vec<PalabraOida>>>;
}

impl Oido for Modelo {
    fn transcribir(
        &mut self,
        audio: &[f32],
        idioma: Option<&str>,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<Transcripcion> {
        Modelo::transcribir(self, audio, idioma, seguir)
    }

    fn alinear(
        &mut self,
        tramo: &[f32],
        desplazamiento: f64,
        texto: &str,
        idioma: Option<&str>,
    ) -> NsResult<Option<Vec<PalabraOida>>> {
        Modelo::alinear(self, tramo, desplazamiento, texto, idioma)
    }
}

pub const TASA: usize = super::mel::TASA as usize;

/// El resultado de preparar una canción.
#[derive(Debug, Clone, PartialEq)]
pub enum Preparada {
    Letra {
        lineas: Vec<LineaTemporizada>,
        confianza: f32,
        idioma: Option<String>,
    },
    /// No se oye voz: no se inventa una letra.
    Instrumental,
}

fn ms(seg: f64) -> u32 {
    (seg.max(0.0) * 1000.0).round().min(f64::from(u32::MAX)) as u32
}

fn tramo(audio: &[f32], inicio: f64, fin: f64) -> &[f32] {
    let a = ((inicio.max(0.0)) * TASA as f64) as usize;
    let b = ((fin.max(inicio)) * TASA as f64).ceil() as usize;
    &audio[a.min(audio.len())..b.min(audio.len())]
}

/// Frases que Whisper inventa sobre música sin voz (créditos de subtítulos de
/// los datos con los que se entrenó). Una línea que es solo esto se descarta.
const ALUCINACIONES: [&str; 8] = [
    "subtitulos por la comunidad de amaraorg",
    "subtitulos realizados por la comunidad de amaraorg",
    "gracias por ver el video",
    "thanks for watching",
    "thank you for watching",
    "legendas pela comunidade amaraorg",
    "obrigado por assistir",
    "musica",
];

fn es_alucinacion(linea: &[PalabraOida]) -> bool {
    let normal: String = linea
        .iter()
        .map(|p| texto::normalizar(&p.texto))
        .collect::<Vec<_>>()
        .join(" ");
    let compacto: String = normal.chars().filter(|c| !c.is_whitespace()).collect();
    ALUCINACIONES
        .iter()
        .any(|a| a.chars().filter(|c| !c.is_whitespace()).collect::<String>() == compacto)
}

fn palabra(p: &PalabraOida) -> PalabraTemporizada {
    PalabraTemporizada {
        texto: p.texto.clone(),
        inicio_ms: Some(ms(p.inicio)),
        fin_ms: Some(ms(p.fin)),
        confianza: Some(p.confianza),
    }
}

/// Parte una transcripción en líneas por las pausas, el final de frase y la
/// longitud.
fn en_lineas(palabras: &[PalabraOida]) -> Vec<LineaTemporizada> {
    let mut lineas: Vec<Vec<PalabraOida>> = Vec::new();
    let mut actual: Vec<PalabraOida> = Vec::new();
    for p in palabras {
        if let Some(u) = actual.last() {
            let pausa = p.inicio - u.fin;
            let fin_frase = u.texto.ends_with(['.', '?', '!', '…']);
            let n = actual.len();
            if pausa >= 0.8 || fin_frase || n >= 14 || (n >= 9 && pausa > 0.25) {
                lineas.push(std::mem::take(&mut actual));
            }
        }
        actual.push(p.clone());
    }
    if !actual.is_empty() {
        lineas.push(actual);
    }
    lineas
        .into_iter()
        .filter(|l| !es_alucinacion(l))
        .map(|l| LineaTemporizada {
            inicio_ms: l.first().map(|p| ms(p.inicio)),
            fin_ms: l.last().map(|p| ms(p.fin)),
            palabras: l.iter().map(palabra).collect(),
        })
        .collect()
}

fn media(confianzas: impl Iterator<Item = f32>) -> f32 {
    let (s, n) = confianzas.fold((0.0, 0usize), |(s, n), c| (s + c, n + 1));
    if n == 0 {
        0.0
    } else {
        s / n as f32
    }
}

fn confianza_de(lineas: &[LineaTemporizada]) -> f32 {
    media(lineas.iter().flat_map(|l| &l.palabras).map(|p| {
        if p.inicio_ms.is_some() {
            p.confianza.unwrap_or(0.0)
        } else {
            0.0
        }
    }))
}

/// Generar: no hay letra, se transcribe.
///
/// # Errors
///
/// Los del modelo, o [`NsError::Cancelled`].
pub fn generar(
    oido: &mut dyn Oido,
    audio: &[f32],
    idioma: Option<&str>,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Preparada> {
    let t = oido.transcribir(audio, idioma, seguir)?;
    let sin_voz = t.ventanas > 0 && f64::from(t.ventanas_sin_voz) / f64::from(t.ventanas) >= 0.8;
    if t.palabras.len() < 6 && (sin_voz || t.palabras.is_empty()) {
        return Ok(Preparada::Instrumental);
    }
    let lineas = en_lineas(&t.palabras);
    if lineas.is_empty() {
        return Ok(Preparada::Instrumental);
    }
    Ok(Preparada::Letra {
        confianza: confianza_de(&lineas),
        lineas,
        idioma: t.idioma,
    })
}

/// Las palabras de la referencia que cuentan para alinear (las que tienen letras
/// o números), con su línea.
struct Referencia {
    /// (línea, índice en la línea, forma normal)
    palabras: Vec<(usize, usize, String)>,
}

fn referencia(lineas: &[LineaTemporizada]) -> Referencia {
    let mut palabras = Vec::new();
    for (i, l) in lineas.iter().enumerate() {
        for (j, p) in l.palabras.iter().enumerate() {
            let n = texto::normalizar(&p.texto);
            if !n.is_empty() {
                palabras.push((i, j, n));
            }
        }
    }
    Referencia { palabras }
}

/// Alinea las palabras `desde..hasta` de la referencia contra el audio
/// `[inicio, fin]` y escribe sus tiempos en `lineas`. Devuelve cuántas situó.
#[allow(clippy::too_many_arguments)] // Agruparlos en una estructura solo para esta llamada no aclara nada.
fn alinear_tramo(
    oido: &mut dyn Oido,
    audio: &[f32],
    r: &Referencia,
    lineas: &mut [LineaTemporizada],
    desde: usize,
    hasta: usize,
    (inicio, fin): (f64, f64),
    idioma: Option<&str>,
) -> NsResult<usize> {
    let texto: String = r.palabras[desde..hasta]
        .iter()
        .map(|(i, j, _)| lineas[*i].palabras[*j].texto.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let Some(oidas) = oido.alinear(tramo(audio, inicio, fin), inicio, &texto, idioma)? else {
        return Ok(0);
    };
    let normales: Vec<String> = r.palabras[desde..hasta]
        .iter()
        .map(|x| x.2.clone())
        .collect();
    // Normalmente hay una palabra alineada por palabra de la referencia; si la
    // agrupación de tokens las cuenta distinto, se emparejan por su texto.
    let pares: Vec<Option<usize>> = if oidas.len() == normales.len() {
        (0..normales.len()).map(Some).collect()
    } else {
        let o: Vec<Oida> = oidas
            .iter()
            .map(|p| Oida {
                normal: texto::normalizar(&p.texto),
                inicio: p.inicio,
                fin: p.fin,
            })
            .collect();
        let anclas = alineacion::anclar(&normales, &o);
        anclas
            .iter()
            .map(|a| {
                a.and_then(|a| {
                    oidas
                        .iter()
                        .position(|p| p.inicio == a.inicio && p.fin == a.fin)
                })
            })
            .collect()
    };
    let mut n = 0;
    for (k, par) in pares.into_iter().enumerate() {
        let Some(o) = par.and_then(|i| oidas.get(i)) else {
            continue;
        };
        let (i, j, _) = r.palabras[desde + k];
        let p = &mut lineas[i].palabras[j];
        p.inicio_ms = Some(ms(o.inicio));
        p.fin_ms = Some(ms(o.fin));
        p.confianza = Some(o.confianza);
        n += 1;
    }
    Ok(n)
}

/// Sincronizar: una letra sin tiempos, alineada contra el audio. `lineas` trae el
/// texto (sin tiempos); se devuelve con los tiempos que se pudieron situar.
///
/// # Errors
///
/// Los del modelo, o [`NsError::Cancelled`].
pub fn sincronizar(
    oido: &mut dyn Oido,
    audio: &[f32],
    mut lineas: Vec<LineaTemporizada>,
    idioma: Option<&str>,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Preparada> {
    let duracion = audio.len() as f64 / TASA as f64;
    // La transcripción solo da anclas: cuenta como la mitad del trabajo.
    let t = oido.transcribir(audio, idioma, &mut |f| seguir(f * 0.5))?;
    let idioma = idioma.map(str::to_owned).or(t.idioma.clone());
    let r = referencia(&lineas);
    let normales: Vec<String> = r.palabras.iter().map(|x| x.2.clone()).collect();
    let oidas: Vec<Oida> = t
        .palabras
        .iter()
        .map(|p| Oida {
            normal: texto::normalizar(&p.texto),
            inicio: p.inicio,
            fin: p.fin,
        })
        .collect();
    let anclas = alineacion::anclar(&normales, &oidas);
    let tramos = alineacion::tramos(&anclas, duracion);
    for (k, tr) in tramos.iter().enumerate() {
        if !seguir(0.5 + 0.5 * k as f64 / tramos.len().max(1) as f64) {
            return Err(NsError::Cancelled);
        }
        alinear_tramo(
            oido,
            audio,
            &r,
            &mut lineas,
            tr.desde,
            tr.hasta,
            (tr.inicio, tr.fin),
            idioma.as_deref(),
        )?;
    }
    if r.palabras.is_empty() {
        return Err(NsError::InvalidInput);
    }
    Ok(Preparada::Letra {
        confianza: confianza_de(&lineas),
        lineas,
        idioma,
    })
}

/// Refinar: una letra por líneas, palabra a palabra. Solo se analiza el audio de
/// cada línea (agrupando líneas seguidas hasta llenar una ventana), y cada
/// palabra queda dentro de los límites de su línea.
///
/// # Errors
///
/// Los del modelo, o [`NsError::Cancelled`].
pub fn refinar(
    oido: &mut dyn Oido,
    audio: &[f32],
    mut lineas: Vec<LineaTemporizada>,
    idioma: Option<&str>,
    seguir: &mut dyn FnMut(f64) -> bool,
) -> NsResult<Preparada> {
    const MARGEN: f64 = 0.4;
    let duracion = audio.len() as f64 / TASA as f64;
    let r = referencia(&lineas);
    // Los grupos: palabras de líneas seguidas cuyo audio cabe en una ventana.
    let limites: Vec<(f64, f64)> = lineas
        .iter()
        .map(|l| {
            let a = f64::from(l.inicio_ms.unwrap_or(0)) / 1000.0;
            let b = f64::from(l.fin_ms.unwrap_or(0)) / 1000.0;
            (a, b.max(a).min(duracion))
        })
        .collect();
    let mut grupos: Vec<(usize, usize, f64, f64)> = Vec::new();
    let mut k = 0;
    while k < r.palabras.len() {
        let primera = r.palabras[k].0;
        let inicio = (limites[primera].0 - MARGEN).max(0.0);
        let mut h = k;
        let mut fin = inicio;
        while h < r.palabras.len() {
            let linea = r.palabras[h].0;
            let f = (limites[linea].1 + MARGEN).min(duracion);
            if f - inicio > alineacion::MAX_TRAMO_SEG && h > k {
                break;
            }
            fin = f;
            h += 1;
        }
        grupos.push((k, h, inicio, fin.min(inicio + alineacion::MAX_TRAMO_SEG)));
        k = h;
    }
    for (n, (desde, hasta, inicio, fin)) in grupos.iter().enumerate() {
        if !seguir(n as f64 / grupos.len().max(1) as f64) {
            return Err(NsError::Cancelled);
        }
        alinear_tramo(
            oido,
            audio,
            &r,
            &mut lineas,
            *desde,
            *hasta,
            (*inicio, *fin),
            idioma,
        )?;
    }
    // Una palabra que el modelo saca de su línea no se cree: pierde el tiempo.
    for (l, (a, b)) in lineas.iter_mut().zip(&limites) {
        let (lo, hi) = (ms(a - MARGEN), ms(b + MARGEN));
        for p in &mut l.palabras {
            if p.inicio_ms.is_some_and(|i| i < lo || i > hi) {
                p.inicio_ms = None;
                p.fin_ms = None;
            }
        }
    }
    Ok(Preparada::Letra {
        confianza: confianza_de(&lineas),
        lineas,
        idioma: idioma.map(str::to_owned),
    })
}

/// Las líneas de una letra plana, sin tiempos.
#[must_use]
pub fn desde_plana(lineas: &[String]) -> Vec<LineaTemporizada> {
    lineas
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| LineaTemporizada {
            inicio_ms: None,
            fin_ms: None,
            palabras: texto::palabras(l)
                .map(|p| PalabraTemporizada {
                    texto: p.to_owned(),
                    inicio_ms: None,
                    fin_ms: None,
                    confianza: None,
                })
                .collect(),
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;

    /// Una "canción" de mentira: una palabra cada `paso` segundos desde `t0`.
    /// Transcribe lo que hay en `oye` (puede diferir de la letra) y alinea
    /// cualquier texto situando cada palabra en su tiempo verdadero si la conoce.
    pub struct Falso {
        pub verdad: Vec<(String, f64)>,
        pub oye: Vec<(String, f64)>,
        pub alineados: Vec<(f64, f64)>,
        pub sin_voz: bool,
    }

    impl Oido for Falso {
        fn transcribir(
            &mut self,
            _audio: &[f32],
            _idioma: Option<&str>,
            seguir: &mut dyn FnMut(f64) -> bool,
        ) -> NsResult<Transcripcion> {
            if !seguir(0.0) {
                return Err(NsError::Cancelled);
            }
            Ok(Transcripcion {
                palabras: self
                    .oye
                    .iter()
                    .map(|(w, t)| PalabraOida {
                        texto: w.clone(),
                        inicio: *t,
                        fin: t + 0.3,
                        confianza: 0.9,
                    })
                    .collect(),
                idioma: Some("es".into()),
                ventanas_sin_voz: u32::from(self.sin_voz) * 4,
                ventanas: 4,
            })
        }

        fn alinear(
            &mut self,
            tramo: &[f32],
            desplazamiento: f64,
            texto: &str,
            _idioma: Option<&str>,
        ) -> NsResult<Option<Vec<PalabraOida>>> {
            let fin = desplazamiento + tramo.len() as f64 / TASA as f64;
            self.alineados.push((desplazamiento, fin));
            assert!(
                fin - desplazamiento <= 30.0 + 1e-6,
                "un tramo cabe en una ventana"
            );
            // Cada palabra pedida se busca en la verdad dentro del tramo, en orden.
            let mut desde = 0;
            let mut out = Vec::new();
            for w in texto.split_whitespace() {
                let n = texto::normalizar(w);
                let hallada = self.verdad[desde..].iter().position(|(v, t)| {
                    texto::normalizar(v) == n && *t >= desplazamiento - 1e-9 && *t <= fin
                });
                let (inicio, conf) = match hallada {
                    Some(i) => {
                        desde += i + 1;
                        (self.verdad[desde - 1].1, 0.9)
                    }
                    None => (desplazamiento, 0.01),
                };
                out.push(PalabraOida {
                    texto: w.into(),
                    inicio,
                    fin: inicio + 0.3,
                    confianza: conf,
                });
            }
            Ok(Some(out))
        }
    }

    pub fn cancion(texto: &str, t0: f64, paso: f64) -> Vec<(String, f64)> {
        texto
            .split_whitespace()
            .enumerate()
            .map(|(i, w)| (w.to_owned(), t0 + i as f64 * paso))
            .collect()
    }

    fn audio(seg: f64) -> Vec<f32> {
        vec![0.0; (seg * TASA as f64) as usize]
    }

    fn tiempos(l: &[LineaTemporizada]) -> Vec<Option<u32>> {
        l.iter()
            .flat_map(|l| l.palabras.iter().map(|p| p.inicio_ms))
            .collect()
    }

    #[test]
    fn generar_parte_la_transcripcion_en_lineas_por_pausas() {
        let mut oye = cancion("hola que tal", 1.0, 0.4);
        oye.extend(cancion("muy bien gracias", 5.0, 0.4));
        let mut f = Falso {
            verdad: vec![],
            oye,
            alineados: vec![],
            sin_voz: false,
        };
        let Preparada::Letra { lineas, .. } =
            generar(&mut f, &audio(10.0), None, &mut |_| true).unwrap()
        else {
            panic!("no es instrumental");
        };
        assert_eq!(lineas.len(), 2);
        assert_eq!(lineas[1].inicio_ms, Some(5000));
    }

    #[test]
    fn sin_voz_se_reconoce_como_instrumental_y_no_se_inventa_letra() {
        let mut f = Falso {
            verdad: vec![],
            oye: cancion("musica", 3.0, 1.0),
            alineados: vec![],
            sin_voz: true,
        };
        assert_eq!(
            generar(&mut f, &audio(60.0), None, &mut |_| true).unwrap(),
            Preparada::Instrumental
        );
    }

    #[test]
    fn sincronizar_conserva_el_texto_y_situa_las_palabras_aunque_la_transcripcion_falle_algunas() {
        let letra = "yo te quiero tanto mi amor y no me voy";
        let verdad = cancion(letra, 10.0, 0.5);
        // La transcripción omite "quiero", cambia "voy" por "boy" y añade "eh".
        let mut oye = verdad.clone();
        oye.remove(2);
        oye.last_mut().unwrap().0 = "boy".into();
        oye.insert(4, ("eh".into(), 11.6));
        let mut f = Falso {
            verdad: verdad.clone(),
            oye,
            alineados: vec![],
            sin_voz: false,
        };
        let lineas = desde_plana(&["yo te quiero tanto".into(), "mi amor y no me voy".into()]);
        let Preparada::Letra {
            lineas, confianza, ..
        } = sincronizar(&mut f, &audio(30.0), lineas, None, &mut |_| true).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            super::super::modelo::texto_plano(&lineas),
            "yo te quiero tanto\nmi amor y no me voy"
        );
        let esperado: Vec<Option<u32>> = verdad.iter().map(|(_, t)| Some(ms(*t))).collect();
        assert_eq!(
            tiempos(&lineas),
            esperado,
            "cada palabra en su tiempo, también la omitida"
        );
        assert!(confianza > 0.8);
    }

    #[test]
    fn sincronizar_un_estribillo_repetido_respeta_el_orden() {
        let coro = "la noche es nuestra";
        let letra = format!("{coro} {coro} {coro}");
        let verdad = cancion(&letra, 5.0, 0.5);
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: verdad.clone(),
            alineados: vec![],
            sin_voz: false,
        };
        let lineas = desde_plana(&[coro.into(), coro.into(), coro.into()]);
        let Preparada::Letra { lineas, .. } =
            sincronizar(&mut f, &audio(20.0), lineas, None, &mut |_| true).unwrap()
        else {
            panic!()
        };
        let t: Vec<u32> = tiempos(&lineas).into_iter().map(Option::unwrap).collect();
        assert!(t.windows(2).all(|w| w[0] < w[1]), "{t:?}");
        assert_eq!(lineas[2].palabras[0].inicio_ms, Some(ms(5.0 + 8.0 * 0.5)));
    }

    #[test]
    fn sincronizar_trocea_canciones_largas_en_ventanas_y_deja_sin_tiempo_lo_que_no_se_canta() {
        // Dos estrofas separadas por 90 s de instrumental, y una estrofa de la letra
        // que esta versión no canta.
        let a = "primera estrofa que se canta ahora";
        let b = "segunda estrofa muy lejos de la primera";
        let mut verdad = cancion(a, 5.0, 0.5);
        verdad.extend(cancion(b, 120.0, 0.5));
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: verdad.clone(),
            alineados: vec![],
            sin_voz: false,
        };
        let lineas = desde_plana(&[a.into(), "esta no suena nunca jamas".into(), b.into()]);
        let Preparada::Letra { lineas, .. } =
            sincronizar(&mut f, &audio(180.0), lineas, None, &mut |_| true).unwrap()
        else {
            panic!()
        };
        assert!(lineas[0].palabras.iter().all(|p| p.inicio_ms.is_some()));
        assert!(lineas[2].palabras.iter().all(|p| p.inicio_ms.is_some()));
        assert!(lineas[1]
            .palabras
            .iter()
            .all(|p| p.inicio_ms.is_none() || p.confianza < Some(0.1)));
        assert!(f.alineados.iter().all(|(a, b)| b - a <= 30.0));
    }

    #[test]
    fn refinar_solo_analiza_el_audio_de_las_lineas() {
        let verdad = cancion("uno dos tres cuatro", 40.0, 0.5);
        let mut f = Falso {
            verdad: verdad.clone(),
            oye: vec![],
            alineados: vec![],
            sin_voz: false,
        };
        let lineas = vec![LineaTemporizada {
            inicio_ms: Some(40_000),
            fin_ms: Some(42_000),
            palabras: desde_plana(&["uno dos tres cuatro".into()])
                .remove(0)
                .palabras,
        }];
        let Preparada::Letra { lineas, .. } =
            refinar(&mut f, &audio(200.0), lineas, None, &mut |_| true).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            tiempos(&lineas),
            vec![Some(40_000), Some(40_500), Some(41_000), Some(41_500)]
        );
        assert_eq!(f.alineados.len(), 1);
        let (a, b) = f.alineados[0];
        assert!(a >= 39.0 && b <= 43.0, "solo la línea: {a}..{b}");
    }

    #[test]
    fn cancelar_detiene_la_preparacion() {
        let mut f = Falso {
            verdad: vec![],
            oye: cancion("hola", 1.0, 1.0),
            alineados: vec![],
            sin_voz: false,
        };
        assert_eq!(
            generar(&mut f, &audio(5.0), None, &mut |_| false),
            Err(NsError::Cancelled)
        );
    }
}
