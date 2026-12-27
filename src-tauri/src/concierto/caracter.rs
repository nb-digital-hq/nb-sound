//! Cómo se vive una canción en un concierto (ADR-027).
//!
//! No todo se recibe a gritos: un coro sacro o un adagio se escuchan en silencio, y se
//! aplaude al acabar. Sale de lo que la aplicación ya sabe de la canción: el análisis
//! profundo, los rasgos del sonido, el género y el título.

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::catalogo::texto::para_comparacion;
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};

/// De más a menos callada.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS,
)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Caracter {
    /// Se escucha en silencio.
    Solemne,
    /// Se canta bajito y con las luces en alto.
    Intima,
    #[default]
    Animada,
    /// Se salta de principio a fin.
    Explosiva,
}

impl Caracter {
    #[must_use]
    pub fn tranquila(self) -> bool {
        self <= Self::Intima
    }
}

/// Lo que dice el análisis profundo, de 0 a 1.
#[derive(Debug, Clone, Default)]
pub struct Profundo {
    pub relajada: f64,
    pub fiesta: f64,
    pub bailable: f64,
    pub agresiva: f64,
    /// Los estilos más probables y cuánto.
    pub estilos: Vec<(String, f64)>,
}

impl Profundo {
    /// Cinco columnas de `analisis_profundo` desde la `i`: relajada, fiesta, bailable,
    /// agresiva y etiquetas. `None` si esa canción no está analizada.
    ///
    /// # Errors
    ///
    /// Los de leer la fila.
    pub fn de_fila(f: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Option<Self>> {
        let v = |k: usize| f.get::<_, Option<f64>>(i + k);
        let (Some(relajada), Some(fiesta), Some(bailable), Some(agresiva)) =
            (v(0)?, v(1)?, v(2)?, v(3)?)
        else {
            return Ok(None);
        };
        let etiquetas: Option<String> = f.get(i + 4)?;
        Ok(Some(Self {
            relajada,
            fiesta,
            bailable,
            agresiva,
            estilos: etiquetas
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default(),
        }))
    }

    /// Cuánto se parece a un estilo, de 0 a 1.
    #[must_use]
    pub fn estilo(&self, nombre: &str) -> f64 {
        self.estilos
            .iter()
            .find(|(n, _)| n == nombre)
            .map_or(0.0, |(_, v)| *v)
    }

    /// Si se oyen voces. El modelo casi solo nombra las de mujer, también en los coros.
    #[must_use]
    pub fn con_voces(&self) -> bool {
        self.estilo("female vocalists") + self.estilo("male vocalists") >= 0.08
    }
}

/// Lo que dice el análisis profundo de una canción, si está hecho.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn profundo(db: &BaseDeDatos, pista: i64) -> NsResult<Option<Profundo>> {
    db.conexion()?
        .query_row(
            "SELECT relajada, fiesta, bailable, agresiva, etiquetas
             FROM analisis_profundo WHERE pista_id = ?1",
            [pista],
            |f| Profundo::de_fila(f, 0),
        )
        .optional()
        .map(Option::flatten)
        .map_err(|_| NsError::StorageFailure)
}

#[derive(Debug, Clone, Default)]
pub struct Indicios<'a> {
    pub titulo: &'a str,
    pub genero: &'a str,
    pub profundo: Option<Profundo>,
    pub energia: Option<f64>,
    pub ataques_por_seg: Option<f64>,
}

/// Palabras de un género o de un título que no se tocan para bailar.
const DE_SILENCIO: [&str; 34] = [
    "adagio",
    "andante",
    "aria",
    "ave maria",
    "baroque",
    "barroca",
    "barroco",
    "cantata",
    "chamber",
    "choral",
    "choir",
    "clasica",
    "classica",
    "classical",
    "concerto",
    "coral",
    "erudita",
    "gregorian",
    "gregoriano",
    "larghetto",
    "nocturne",
    "nocturno",
    "opera",
    "oratorio",
    "orchestral",
    "orquestal",
    "requiem",
    "sacra",
    "sacred",
    "score",
    "sonata",
    "stabat mater",
    "string quartet",
    "symphonic",
];

fn lo_dice(texto: &str) -> bool {
    let t = format!(" {} ", para_comparacion(texto));
    DE_SILENCIO.iter().any(|p| t.contains(&format!(" {p} ")))
}

#[must_use]
pub fn de(i: &Indicios<'_>) -> Caracter {
    let ataques = i.ataques_por_seg.unwrap_or(1.5);
    let energia = i.energia.unwrap_or(0.5);
    let Some(p) = &i.profundo else {
        // Sin el análisis profundo solo se afirma lo que está escrito o es evidente.
        return if lo_dice(i.genero) || lo_dice(i.titulo) && energia < 0.5 {
            Caracter::Solemne
        } else if energia < 0.35 && ataques < 1.3 && i.energia.is_some() {
            Caracter::Intima
        } else {
            Caracter::Animada
        };
    };
    // Lo escrito vale si el sonido no lo desmiente: hay «sonatas» para bailar.
    if (lo_dice(i.genero) || lo_dice(i.titulo)) && p.bailable < 0.5 && p.fiesta < 0.3 {
        return Caracter::Solemne;
    }
    // Lo que distingue un coro o un preludio de una balada pop, que se canta.
    let de_escuchar = p.estilo("ambient")
        + p.estilo("instrumental")
        + 0.5 * p.estilo("experimental")
        + 0.4 * p.estilo("jazz");
    let quieta = p.relajada > 0.9 && p.fiesta < 0.05 && p.agresiva < 0.1 && p.bailable < 0.26;
    if quieta && ataques < 1.4 && de_escuchar > 0.2 {
        Caracter::Solemne
    } else if p.relajada > 0.75 && p.fiesta < 0.25 && p.bailable < 0.45 {
        Caracter::Intima
    } else if p.fiesta > 0.9 && p.bailable > 0.6 && energia > 0.8
        || p.agresiva > 0.85 && p.relajada < 0.3 && energia > 0.6
    {
        Caracter::Explosiva
    } else {
        Caracter::Animada
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(r: f64, f: f64, b: f64, a: f64, estilos: &[(&str, f64)]) -> Indicios<'static> {
        Indicios {
            profundo: Some(Profundo {
                relajada: r,
                fiesta: f,
                bailable: b,
                agresiva: a,
                estilos: estilos.iter().map(|(n, v)| ((*n).into(), *v)).collect(),
            }),
            energia: Some(0.3),
            ataques_por_seg: Some(1.1),
            ..Indicios::default()
        }
    }

    #[test]
    fn un_coro_se_escucha_en_silencio_y_una_balada_se_canta() {
        let coro = con(
            0.98,
            0.01,
            0.22,
            0.02,
            &[
                ("ambient", 0.15),
                ("instrumental", 0.05),
                ("experimental", 0.09),
            ],
        );
        assert_eq!(de(&coro), Caracter::Solemne);
        let balada = con(
            0.94,
            0.01,
            0.05,
            0.0,
            &[("female vocalists", 0.26), ("folk", 0.15), ("jazz", 0.14)],
        );
        assert_eq!(de(&balada), Caracter::Intima);
    }

    #[test]
    fn lo_que_se_baila_no_se_calla_aunque_lo_diga_el_titulo() {
        let mut i = con(0.02, 0.97, 0.98, 0.3, &[("dance", 0.4)]);
        i.titulo = "Requiem (Club Mix)";
        i.energia = Some(0.9);
        assert_eq!(de(&i), Caracter::Explosiva);
        i.energia = Some(0.5);
        assert_eq!(de(&i), Caracter::Animada);
    }

    #[test]
    fn sin_analisis_vale_lo_escrito() {
        let i = |titulo, genero, energia| {
            de(&Indicios {
                titulo,
                genero,
                energia,
                ..Indicios::default()
            })
        };
        assert_eq!(i("Pavane", "Clásica", None), Caracter::Solemne);
        assert_eq!(i("Adagio for Strings", "", Some(0.2)), Caracter::Solemne);
        assert_eq!(i("Opereta del barrio", "", Some(0.2)), Caracter::Animada);
        assert_eq!(i("Cualquiera", "Pop", None), Caracter::Animada);
    }
}
