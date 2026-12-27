//! Lo que pasa en una canción, para que el escenario lo represente.
//!
//! La primera versión sale de la mezcla en segundos. Cuando la canción está
//! separada en pistas, se rehace con ellas: cada músico sigue la suya y el
//! público puede cantar.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::suenan::{self, Suenan};
use crate::error::{NsError, NsResult};
use crate::estudio::filtros::{Biquad, Coefs};
use crate::estudio::render::Stems;
use crate::inteligencia_musical::estructura::{Estructura, TipoSeccion};
use crate::karaoke::{Estereo, TASA};
use crate::musico::percusion::{self, BOMBO, CAJA};
use crate::paths::Rutas;

pub const VERSION: u32 = 2;
/// Valores por segundo de cada envolvente.
pub const POR_SEG: u32 = 20;
const TRAMO: usize = (TASA / POR_SEG) as usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoMomento {
    Intro,
    Verso,
    Coro,
    Puente,
    Final,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Momento {
    pub desde: f64,
    pub hasta: f64,
    pub tipo: TipoMomento,
    /// De 0 a 1, respecto al resto de la canción.
    pub energia: f32,
    /// Lo más alto de la canción: ahí van los fuegos.
    pub climax: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Guion {
    pub version: u32,
    /// Hecho con la canción separada en pistas.
    pub con_pistas: bool,
    /// Con qué se toca: al escenario suben solo esos músicos.
    pub suenan: Suenan,
    pub duracion: f64,
    pub bpm: Option<f64>,
    /// En segundos. Cota: los de la canción, como mucho unos 3.000.
    pub pulsos: Vec<f64>,
    pub compases: Vec<f64>,
    /// Cota: las secciones de la canción.
    pub momentos: Vec<Momento>,
    /// Los golpes de la batería, en segundos.
    pub bombo: Vec<f32>,
    pub caja: Vec<f32>,
    pub platos: Vec<f32>,
    /// Veinte valores por segundo, uno por carácter: `(código - 48) / 63`.
    pub voz: String,
    pub bajo: String,
    pub otros: String,
    pub bateria: String,
    /// La energía de todo junto.
    pub energia: String,
}

fn mono(x: &Estereo) -> Vec<f32> {
    x.0.iter().zip(&x.1).map(|(a, b)| (a + b) * 0.5).collect()
}

fn filtrada(x: &[f32], filtros: &[Coefs]) -> Vec<f32> {
    let mut v = x.to_vec();
    for c in filtros {
        let mut f = Biquad::nuevo(*c);
        for y in &mut v {
            *y = f.canal(0, *y);
        }
    }
    v
}

/// La fuerza de una pista en el tiempo, de 0 a 1 respecto a sus partes fuertes.
fn envolvente(x: &[f32]) -> Vec<f32> {
    let v: Vec<f32> = x
        .chunks(TRAMO)
        .map(|c| (c.iter().map(|y| y * y).sum::<f32>() / c.len() as f32).sqrt())
        .collect();
    let mut orden = v.clone();
    orden.sort_by(f32::total_cmp);
    let alto = orden
        .get(orden.len() * 97 / 100)
        .copied()
        .unwrap_or(0.0)
        // Una pista casi muda no se infla hasta parecer que suena.
        .max(0.01);
    v.iter()
        .map(|y| (y / alto).clamp(0.0, 1.0).powf(0.7))
        .collect()
}

fn texto(v: &[f32]) -> String {
    v.iter()
        .map(|x| char::from(48 + (x.clamp(0.0, 1.0) * 63.0).round() as u8))
        .collect()
}

fn momentos(e: &Estructura) -> Vec<Momento> {
    let en = |c: usize| {
        e.compases
            .get(c)
            .or(e.compases.last())
            .copied()
            .unwrap_or(0.0)
    };
    let mut v: Vec<Momento> = e
        .secciones
        .iter()
        .filter(|s| s.hasta > s.desde)
        .map(|s| Momento {
            desde: en(s.desde),
            hasta: en(s.hasta),
            tipo: match s.tipo {
                TipoSeccion::Intro => TipoMomento::Intro,
                TipoSeccion::Verso => TipoMomento::Verso,
                TipoSeccion::Coro => TipoMomento::Coro,
                TipoSeccion::Puente => TipoMomento::Puente,
                TipoSeccion::Final => TipoMomento::Final,
            },
            energia: s.energia.clamp(0.0, 1.0),
            climax: false,
        })
        .collect();
    let techo = v.iter().map(|m| m.energia).fold(0.0, f32::max);
    // El último coro fuerte es el momento de la canción; el resto de los que
    // llegan igual de alto pasada la mitad, también.
    let mitad = e.duracion * 0.5;
    if let Some(m) = v
        .iter_mut()
        .rev()
        .find(|m| m.tipo == TipoMomento::Coro && m.energia >= techo * 0.85)
    {
        m.climax = true;
    } else if let Some(m) = v
        .iter_mut()
        .filter(|m| m.desde >= mitad * 0.5)
        .max_by(|a, b| a.energia.total_cmp(&b.energia))
    {
        m.climax = true;
    }
    for m in &mut v {
        m.climax |= m.tipo == TipoMomento::Coro && m.desde > mitad && m.energia >= techo * 0.95;
    }
    v
}

/// El guion de una canción. Las pistas van en el orden de siempre: batería, bajo,
/// otros y voz.
///
/// # Errors
///
/// Los de remuestrear.
pub fn hacer(mezcla: &Estereo, pistas: Option<&Stems>, e: &Estructura) -> NsResult<Guion> {
    let d = f64::from(TASA);
    let m = mono(mezcla);
    let (bateria, bajo, otros, voz) = match pistas {
        Some([bateria, bajo, otros, voz]) => (mono(bateria), mono(bajo), mono(otros), mono(voz)),
        // Sin separar, cada músico sigue la parte del sonido donde suele estar.
        None => (
            filtrada(&m, &[Coefs::paso_alto(5000.0, 0.7, d)]),
            filtrada(&m, &[Coefs::paso_bajo(150.0, 0.7, d)]),
            filtrada(
                &m,
                &[
                    Coefs::paso_alto(900.0, 0.7, d),
                    Coefs::paso_bajo(5000.0, 0.7, d),
                ],
            ),
            filtrada(
                &m,
                &[
                    Coefs::paso_alto(250.0, 0.7, d),
                    Coefs::paso_bajo(2500.0, 0.7, d),
                ],
            ),
        ),
    };
    let origen = if pistas.is_some() { &bateria } else { &m };
    let (y, _) = crate::karaoke::remuestrear_a(origen, origen, TASA, crate::musico::notas::TASA)?;
    let suenan = if pistas.is_some() {
        suenan::en_pistas(&m, &bateria, &bajo, &otros)
    } else {
        suenan::en_mezcla(&y)
    };
    // Sin batería, lo que parece un golpe es otra cosa.
    let golpes = if suenan.bateria {
        percusion::golpes(&y)
    } else {
        Vec::new()
    };
    let de = |f: &dyn Fn(u8) -> bool| -> Vec<f32> {
        golpes
            .iter()
            .filter(|n| f(n.tono))
            .map(|n| (n.inicio * 1000.0).round() as f32 / 1000.0)
            .collect()
    };
    Ok(Guion {
        version: VERSION,
        con_pistas: pistas.is_some(),
        suenan,
        duracion: m.len() as f64 / d,
        bpm: e.bpm,
        pulsos: e.pulsos.clone(),
        compases: e.compases.clone(),
        momentos: momentos(e),
        bombo: de(&|t| t == BOMBO),
        caja: de(&|t| t == CAJA),
        platos: de(&|t| t != BOMBO && t != CAJA),
        voz: texto(&envolvente(&voz)),
        bajo: texto(&envolvente(&bajo)),
        otros: texto(&envolvente(&otros)),
        bateria: texto(&envolvente(&bateria)),
        energia: texto(&envolvente(&m)),
    })
}

/// La carpeta de los guiones. Es caché: se rehace sola.
#[must_use]
pub fn carpeta(rutas: &Rutas) -> PathBuf {
    rutas.cache.join("concierto")
}

fn archivo(rutas: &Rutas, sha: &str) -> PathBuf {
    carpeta(rutas).join(format!("{sha}.json"))
}

#[must_use]
pub fn leer(rutas: &Rutas, sha: &str) -> Option<Guion> {
    let datos = std::fs::read(archivo(rutas, sha)).ok()?;
    serde_json::from_slice::<Guion>(&datos)
        .ok()
        .filter(|g| g.version == VERSION)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede escribir.
pub fn guardar(rutas: &Rutas, sha: &str, g: &Guion) -> NsResult<()> {
    let destino = archivo(rutas, sha);
    let datos = serde_json::to_vec(g).map_err(|_| NsError::Internal)?;
    let escribir = |d: &Path| {
        std::fs::create_dir_all(carpeta(rutas))?;
        let parcial = d.with_extension("parcial");
        std::fs::write(&parcial, datos)?;
        std::fs::rename(parcial, d)
    };
    escribir(&destino).map_err(|_| NsError::StorageFailure)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Doce segundos a 120: bajo siempre, voz en la segunda mitad.
    pub fn cancion() -> (Estereo, Stems) {
        let n = TASA as usize * 12;
        let onda = |hz: f32, amp: &dyn Fn(f32) -> f32| -> Estereo {
            let v: Vec<f32> = (0..n)
                .map(|i| {
                    let s = i as f32 / TASA as f32;
                    amp(s) * (std::f32::consts::TAU * hz * s).sin()
                })
                .collect();
            (v.clone(), v)
        };
        let s: Stems = [
            onda(60.0, &|s| 0.5 * (-(s % 0.5) * 20.0).exp()),
            onda(90.0, &|_| 0.15),
            onda(1000.0, &|s| if s < 6.0 { 0.15 } else { 0.05 }),
            onda(440.0, &|s| if s >= 6.0 { 0.2 } else { 0.0 }),
        ];
        let mut m = (vec![0.0; n], vec![0.0; n]);
        for p in &s {
            for i in 0..n {
                m.0[i] += p.0[i];
                m.1[i] += p.1[i];
            }
        }
        (m, s)
    }

    pub fn valor(t: &str, seg: f64) -> f32 {
        let i = (seg * f64::from(POR_SEG)) as usize;
        f32::from(t.as_bytes()[i] - 48) / 63.0
    }

    #[test]
    fn cada_musico_sigue_su_pista() {
        let (m, s) = cancion();
        let e: Estructura = crate::musico::analisis::pruebas::ejemplo().estructura;
        let g = hacer(&m, Some(&s), &e).unwrap();
        assert!(g.con_pistas);
        assert_eq!(g.voz.len(), 12 * POR_SEG as usize);
        assert!(valor(&g.voz, 3.0) < 0.05 && valor(&g.voz, 9.0) > 0.9);
        assert!(valor(&g.bajo, 3.0) > 0.9);
        assert!(valor(&g.otros, 9.0) < 0.6 && valor(&g.otros, 3.0) > 0.9);
        assert!((20..=25).contains(&g.bombo.len()), "{:?}", g.bombo);
        assert!(g.suenan.bateria && g.suenan.bajo && g.suenan.otros);
        let sin = hacer(&m, None, &e).unwrap();
        assert!(!sin.con_pistas);
        assert!(!sin.bombo.is_empty());
        assert!(valor(&sin.voz, 9.0) > valor(&sin.voz, 3.0));
    }

    #[test]
    fn hay_un_climax_y_es_un_coro_si_lo_hay() {
        let mut e: Estructura = crate::musico::analisis::pruebas::ejemplo().estructura;
        e.compases = (0..=8).map(|i| f64::from(i) * 2.0).collect();
        e.duracion = 16.0;
        let sec = |desde, hasta, tipo, energia| crate::inteligencia_musical::estructura::Seccion {
            desde,
            hasta,
            tipo,
            grupo: 0,
            confianza: 1.0,
            energia,
            frases: vec![],
        };
        e.secciones = vec![
            sec(0, 2, TipoSeccion::Verso, 0.5),
            sec(2, 4, TipoSeccion::Coro, 0.9),
            sec(4, 6, TipoSeccion::Puente, 0.4),
            sec(6, 8, TipoSeccion::Coro, 1.0),
        ];
        let m = momentos(&e);
        assert_eq!(
            m.iter().map(|m| m.climax).collect::<Vec<_>>(),
            [false, false, false, true]
        );
        assert_eq!((m[3].desde, m[3].hasta), (12.0, 16.0));
        for s in &mut e.secciones {
            s.tipo = TipoSeccion::Verso;
        }
        assert_eq!(momentos(&e).iter().filter(|m| m.climax).count(), 1);
    }
}
