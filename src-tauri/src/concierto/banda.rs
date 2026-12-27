//! El aspecto de la banda de un artista: personas inventadas, nunca réplicas.
//!
//! La interfaz propone una banda a partir de la portada y la persona la cambia.
//! Aquí solo se valida y se guarda.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bd;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Músicos en escena. Cota.
pub const MAX_MIEMBROS: usize = 6;
/// Lo más largo que puede ser el nombre de alguien de la galería.
const MAX_PERSONA: usize = 8;
/// Las gafas: como venga, o de sol.
const MAX_GAFAS: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum PapelBanda {
    Voz,
    Guitarra,
    Bajo,
    Bateria,
    Teclado,
    Coros,
}

/// Cómo es en el concierto en 2D, donde cada quien se dibuja desde cero. Los números
/// son posiciones en las listas de `ui/concierto/mundo/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Dibujo {
    pub mujer: bool,
    pub piel: String,
    pub pelo: String,
    pub peinado: u8,
    pub barba: u8,
    pub gafas: u8,
    pub tocado: u8,
    pub color_tocado: String,
    pub prenda: u8,
    pub arriba: String,
    /// Lo que se ve bajo una prenda abierta.
    pub dentro: String,
    pub bajo: u8,
    pub abajo: String,
    pub zapatos: String,
    pub labios: Option<String>,
    pub aretes: bool,
    pub cadena: bool,
    /// De 0,9 a 1,1.
    pub altura: f32,
}

/// Lo que cabe en las listas del dibujo, con sitio para crecer.
const MAX_OPCION: u8 = 63;

impl Dibujo {
    fn valido(&self) -> bool {
        [
            &self.piel,
            &self.pelo,
            &self.color_tocado,
            &self.arriba,
            &self.dentro,
            &self.abajo,
            &self.zapatos,
        ]
        .into_iter()
        .chain(self.labios.as_ref())
        .all(|c| color(c))
            && [
                self.peinado,
                self.barba,
                self.gafas,
                self.tocado,
                self.prenda,
                self.bajo,
            ]
            .iter()
            .all(|n| *n <= MAX_OPCION)
            && (0.9..=1.1).contains(&self.altura)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MusicoEscena {
    pub papel: PapelBanda,
    /// Quién es, de la galería (`ui/concierto/gente.ts`).
    pub persona: String,
    /// Colores `#rrggbb`; `None` deja el suyo.
    pub piel: Option<String>,
    pub pelo: Option<String>,
    pub color_arriba: Option<String>,
    pub color_abajo: Option<String>,
    /// El de su instrumento.
    pub color_detalle: String,
    pub gafas: u8,
    /// De 0,9 a 1,1.
    pub altura: f32,
    /// `None` en las bandas de antes del concierto en 2D: se dibuja a partir de lo demás.
    #[serde(default)]
    pub dibujo: Option<Dibujo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BandaConcierto {
    /// Cota: [`MAX_MIEMBROS`].
    pub miembros: Vec<MusicoEscena>,
    /// Los colores del escenario; el primero manda. Son tres.
    pub colores: Vec<String>,
}

pub(super) fn color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl MusicoEscena {
    fn valido(&self) -> bool {
        (1..=MAX_PERSONA).contains(&self.persona.len())
            && self.persona.bytes().all(|b| b.is_ascii_alphanumeric())
            && [
                &self.piel,
                &self.pelo,
                &self.color_arriba,
                &self.color_abajo,
            ]
            .into_iter()
            .flatten()
            .chain([&self.color_detalle])
            .all(|c| color(c))
            && self.gafas <= MAX_GAFAS
            && self.dibujo.as_ref().is_none_or(Dibujo::valido)
            && (0.9..=1.1).contains(&self.altura)
    }
}

impl BandaConcierto {
    fn valida(&self) -> bool {
        !self.miembros.is_empty()
            && self.miembros.len() <= MAX_MIEMBROS
            && self.miembros.iter().all(MusicoEscena::valido)
            && self.colores.len() == 3
            && self.colores.iter().all(|c| color(c))
    }
}

/// La banda que la persona guardó para un artista.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn leer(db: &BaseDeDatos, artista: i64) -> NsResult<Option<BandaConcierto>> {
    let datos: Option<String> = bd(db
        .conexion()?
        .query_row(
            "SELECT datos FROM concierto_bandas WHERE artista_id = ?1",
            [artista],
            |f| f.get(0),
        )
        .optional())?;
    Ok(datos.and_then(|d| serde_json::from_str(&d).ok()))
}

/// Guarda la banda de un artista; `None` vuelve a la propuesta.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si algún rasgo no vale; [`NsError::StorageFailure`].
pub fn guardar(db: &BaseDeDatos, artista: i64, banda: Option<&BandaConcierto>) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    match banda {
        Some(b) if b.valida() => {
            let datos = serde_json::to_string(b).map_err(|_| NsError::Internal)?;
            bd(tx.execute(
                "INSERT INTO concierto_bandas (artista_id, datos)
                 SELECT id, ?2 FROM artistas WHERE id = ?1
                 ON CONFLICT (artista_id) DO UPDATE SET datos = excluded.datos,
                    cambiada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
                params![artista, datos],
            ))?;
        }
        Some(_) => return Err(NsError::InvalidInput),
        None => {
            bd(tx.execute(
                "DELETE FROM concierto_bandas WHERE artista_id = ?1",
                [artista],
            ))?;
        }
    }
    bd(tx.commit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn banda() -> BandaConcierto {
        let c = || "#8a1c2c".to_owned();
        BandaConcierto {
            miembros: vec![MusicoEscena {
                papel: PapelBanda::Voz,
                persona: "h07".into(),
                piel: Some(c()),
                pelo: None,
                color_arriba: Some(c()),
                color_abajo: None,
                color_detalle: c(),
                gafas: 1,
                altura: 1.0,
                dibujo: Some(Dibujo {
                    mujer: false,
                    piel: c(),
                    pelo: c(),
                    peinado: 3,
                    barba: 1,
                    gafas: 0,
                    tocado: 2,
                    color_tocado: c(),
                    prenda: 2,
                    arriba: c(),
                    dentro: c(),
                    bajo: 0,
                    abajo: c(),
                    zapatos: c(),
                    labios: None,
                    aretes: false,
                    cadena: true,
                    altura: 1.0,
                }),
            }],
            colores: vec![c(), c(), c()],
        }
    }

    #[test]
    fn se_guarda_se_cambia_y_se_olvida() {
        let dir = std::env::temp_dir().join(format!("ns-banda-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = BaseDeDatos::abrir(&dir.join("a.sqlite")).unwrap();
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO artistas (id, nombre, clave) VALUES (1, 'A', 'a')",
                [],
            )
            .unwrap();
        assert_eq!(leer(&db, 1).unwrap(), None);
        let mut b = banda();
        guardar(&db, 1, Some(&b)).unwrap();
        b.miembros[0].persona = "m03".into();
        guardar(&db, 1, Some(&b)).unwrap();
        assert_eq!(leer(&db, 1).unwrap(), Some(b.clone()));
        for malo in [
            |b: &mut BandaConcierto| b.colores[0] = "rojo".into(),
            |b: &mut BandaConcierto| b.miembros[0].persona = "../../x".into(),
            |b: &mut BandaConcierto| b.miembros[0].pelo = Some("#12".into()),
            |b: &mut BandaConcierto| b.miembros[0].altura = 3.0,
            |b: &mut BandaConcierto| {
                if let Some(d) = &mut b.miembros[0].dibujo {
                    d.zapatos = "blancos".into();
                }
            },
        ] {
            let mut otra = b.clone();
            malo(&mut otra);
            assert_eq!(guardar(&db, 1, Some(&otra)), Err(NsError::InvalidInput));
        }
        assert_eq!(leer(&db, 1).unwrap(), Some(b.clone()));
        // Las de antes del concierto en 2D no llevan dibujo y siguen valiendo.
        db.conexion()
            .unwrap()
            .execute(
                "UPDATE concierto_bandas SET datos = json_remove(datos, '$.miembros[0].dibujo')",
                [],
            )
            .unwrap();
        assert_eq!(leer(&db, 1).unwrap().unwrap().miembros[0].dibujo, None);
        // Una banda de antes de la galería no se puede leer: vuelve la propuesta.
        db.conexion()
            .unwrap()
            .execute(
                r#"UPDATE concierto_bandas SET datos = '{"miembros":[{"papel":"voz","piel":2}],"colores":[]}'"#,
                [],
            )
            .unwrap();
        assert_eq!(leer(&db, 1).unwrap(), None);
        guardar(&db, 1, None).unwrap();
        assert_eq!(leer(&db, 1).unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
