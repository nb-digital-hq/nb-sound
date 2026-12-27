//! Las secciones de una canción en segundos (verso, coro, puente), a partir de
//! la estructura que ya calcula la inteligencia musical (ADR-019). Las usan el
//! bucle por sección del karaoke, el temporizador de sueño («al acabar el
//! coro») y el reparto de duetos.

use rusqlite::OptionalExtension;
use serde::Serialize;
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::inteligencia_musical::estructura::{Estructura, TipoSeccion};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TramoSeccion {
    /// `intro`, `verso`, `coro`, `puente` o `final`.
    pub tipo: String,
    /// Las secciones que se repiten comparten grupo (el coro y sus vueltas).
    pub grupo: u32,
    pub desde_seg: f64,
    pub hasta_seg: f64,
    /// La energía de la sección (0 a 1), para el modo «Pulso» de la letra.
    pub energia: f32,
}

/// Lo que la interfaz usa de la estructura: el pulso y las secciones.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstructuraVisible {
    /// Pulsos por minuto, si la rejilla es fiable.
    pub bpm: Option<f64>,
    /// El primer pulso, para la fase.
    pub primer_pulso_seg: Option<f64>,
    /// Cota: las secciones de la estructura, pocas decenas.
    pub secciones: Vec<TramoSeccion>,
}

fn clave(t: TipoSeccion) -> &'static str {
    match t {
        TipoSeccion::Intro => "intro",
        TipoSeccion::Verso => "verso",
        TipoSeccion::Coro => "coro",
        TipoSeccion::Puente => "puente",
        TipoSeccion::Final => "final",
    }
}

/// Las secciones de una estructura, en segundos.
#[must_use]
pub fn de_estructura(e: &Estructura) -> Vec<TramoSeccion> {
    e.secciones
        .iter()
        .filter_map(|s| {
            let desde = *e.compases.get(s.desde)?;
            let hasta = e
                .compases
                .get(s.hasta)
                .copied()
                .unwrap_or(e.duracion)
                .min(e.duracion);
            (hasta > desde).then(|| TramoSeccion {
                tipo: clave(s.tipo).into(),
                grupo: s.grupo,
                desde_seg: desde,
                hasta_seg: hasta,
                energia: s.energia,
            })
        })
        .collect()
}

/// Las secciones guardadas de una pista; vacío si aún no se analizó.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn de_pista(db: &BaseDeDatos, pista: i64) -> NsResult<Vec<TramoSeccion>> {
    Ok(visible(db, pista)?.secciones)
}

/// El pulso y las secciones guardadas de una pista.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si falla la base.
pub fn visible(db: &BaseDeDatos, pista: i64) -> NsResult<EstructuraVisible> {
    let conn = db.conexion()?;
    let datos: Option<String> = conn
        .query_row(
            "SELECT datos FROM estructura_pistas WHERE pista_id = ?1 AND version = ?2
             ORDER BY rowid DESC LIMIT 1",
            rusqlite::params![pista, crate::inteligencia_musical::estructura::VERSION],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    let Some(e) = datos.and_then(|d| serde_json::from_str::<Estructura>(&d).ok()) else {
        return Ok(EstructuraVisible {
            bpm: None,
            primer_pulso_seg: None,
            secciones: Vec::new(),
        });
    };
    let fiable = e.rejilla_fiable();
    Ok(EstructuraVisible {
        bpm: e.bpm.filter(|_| fiable),
        primer_pulso_seg: e.pulsos.first().copied().filter(|_| fiable),
        secciones: de_estructura(&e),
    })
}

/// El final del primer coro que termina después de `desde_seg`, si lo hay.
#[must_use]
pub fn fin_de_coro(secciones: &[TramoSeccion], desde_seg: f64) -> Option<f64> {
    secciones
        .iter()
        .filter(|s| s.tipo == "coro" && s.hasta_seg > desde_seg + 1.0)
        .map(|s| s.hasta_seg)
        .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_fin_de_coro_es_el_primero_que_queda_por_delante() {
        let s = vec![
            TramoSeccion {
                tipo: "verso".into(),
                grupo: 0,
                desde_seg: 0.0,
                hasta_seg: 30.0,
                energia: 0.5,
            },
            TramoSeccion {
                tipo: "coro".into(),
                grupo: 1,
                desde_seg: 30.0,
                hasta_seg: 50.0,
                energia: 0.5,
            },
            TramoSeccion {
                tipo: "coro".into(),
                grupo: 1,
                desde_seg: 90.0,
                hasta_seg: 110.0,
                energia: 0.5,
            },
        ];
        assert_eq!(fin_de_coro(&s, 10.0), Some(50.0));
        assert_eq!(fin_de_coro(&s, 49.5), Some(110.0));
        assert_eq!(fin_de_coro(&s, 120.0), None);
    }
}
