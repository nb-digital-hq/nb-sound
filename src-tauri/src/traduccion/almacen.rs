//! Las traducciones guardadas: una por canción e idioma. Valen mientras no cambien
//! las líneas de la letra (su huella).

use std::path::Path;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use super::modelos::MotorTraduccion;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guardada {
    pub huella: String,
    pub motor: MotorTraduccion,
    /// Una por línea; vacía donde no hace falta o no se supo.
    pub lineas: Vec<String>,
    pub idiomas: Vec<Option<String>>,
}

/// Un idioma en el que ya está una letra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TraduccionHecha {
    pub destino: String,
    pub motor: MotorTraduccion,
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|_| NsError::StorageFailure)
}

fn json<T: Serialize + ?Sized>(x: &T) -> NsResult<String> {
    serde_json::to_string(x).map_err(|_| NsError::Internal)
}

#[must_use]
pub fn huella(lineas: &[String]) -> String {
    let mut h = Sha256::new();
    for l in lineas {
        h.update(l.as_bytes());
        h.update([0u8]);
    }
    h.finalize()[..12].iter().fold(String::new(), |mut s, b| {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Los idiomas de una letra, el que más líneas tiene primero. Un par de versos
/// sueltos en otro idioma no la hacen de ese idioma.
#[must_use]
pub fn origen<S: AsRef<str>>(idiomas: &[Option<S>]) -> Vec<String> {
    let mut cuenta: Vec<(&str, usize)> = Vec::new();
    for c in idiomas.iter().flatten().map(AsRef::as_ref) {
        match cuenta.iter_mut().find(|(x, _)| *x == c) {
            Some((_, n)) => *n += 1,
            None => cuenta.push((c, 1)),
        }
    }
    let total: usize = cuenta.iter().map(|c| c.1).sum();
    cuenta.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    cuenta
        .into_iter()
        .enumerate()
        .filter(|(i, (_, n))| *i == 0 || n * 8 >= total)
        .map(|(_, (c, _))| c.to_owned())
        .collect()
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn leer(db: &BaseDeDatos, pista: i64, destino: &str) -> NsResult<Option<Guardada>> {
    let fila: Option<(String, String, String, String)> = bd(db
        .conexion()?
        .query_row(
            "SELECT huella, motor, lineas, idiomas FROM traducciones
              WHERE pista_id = ?1 AND destino = ?2",
            params![pista, destino],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .optional())?;
    Ok(fila.and_then(|(huella, motor, lineas, idiomas)| {
        Some(Guardada {
            huella,
            motor: MotorTraduccion::desde_clave(&motor)?,
            lineas: serde_json::from_str(&lineas).ok()?,
            idiomas: serde_json::from_str(&idiomas).ok()?,
        })
    }))
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn guardar(db: &BaseDeDatos, pista: i64, destino: &str, g: &Guardada) -> NsResult<()> {
    let vacia =
        g.lineas.iter().all(String::is_empty) && g.idiomas.iter().flatten().all(|i| i == destino);
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "INSERT INTO traducciones (pista_id, destino, motor, huella, origen, lineas, idiomas, vacia)
         SELECT id, ?2, ?3, ?4, ?5, ?6, ?7, ?8 FROM pistas WHERE id = ?1
         ON CONFLICT (pista_id, destino) DO UPDATE SET motor = excluded.motor,
            huella = excluded.huella, origen = excluded.origen, lineas = excluded.lineas,
            idiomas = excluded.idiomas, vacia = excluded.vacia,
            hecha_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            pista,
            destino,
            g.motor.clave(),
            g.huella,
            json(&origen(&g.idiomas))?,
            json(&g.lineas)?,
            json(&g.idiomas)?,
            vacia
        ],
    ))?;
    bd(tx.commit())
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn borrar(db: &BaseDeDatos, pista: i64, destino: &str) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "DELETE FROM traducciones WHERE pista_id = ?1 AND destino = ?2",
        params![pista, destino],
    ))?;
    bd(tx.commit())
}

/// En qué idiomas está la letra de una canción que sigue siendo la misma.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn de_pista(db: &BaseDeDatos, pista: i64, huella: &str) -> NsResult<Vec<TraduccionHecha>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT destino, motor FROM traducciones
          WHERE pista_id = ?1 AND huella = ?2 AND vacia = 0 ORDER BY hecha_en, destino",
    ))?;
    let filas = bd(s.query_map(params![pista, huella], |f| {
        Ok((f.get::<_, String>(0)?, f.get::<_, String>(1)?))
    }))?;
    let mut hechas = Vec::new();
    for f in filas {
        let (destino, motor) = bd(f)?;
        if let Some(motor) = MotorTraduccion::desde_clave(&motor) {
            hechas.push(TraduccionHecha { destino, motor });
        }
    }
    Ok(hechas)
}

/// Las traducciones que las versiones anteriores dejaron en la caché, una por
/// canción. Una vez guardadas aquí, la carpeta sobra.
pub fn adoptar_cache(db: &BaseDeDatos, carpeta: &Path) {
    #[derive(Deserialize)]
    struct Antigua {
        huella: String,
        destino: String,
        motor: MotorTraduccion,
        lineas: Vec<String>,
        idiomas: Vec<Option<String>>,
    }
    let Ok(archivos) = std::fs::read_dir(carpeta) else {
        return;
    };
    let mut entero = true;
    for a in archivos.flatten().map(|a| a.path()) {
        let pista = a.file_stem().and_then(|s| s.to_str()?.parse::<i64>().ok());
        let vieja = std::fs::read_to_string(&a)
            .ok()
            .and_then(|t| serde_json::from_str::<Antigua>(&t).ok());
        let (Some(pista), Some(v)) = (pista, vieja) else {
            continue;
        };
        if matches!(leer(db, pista, &v.destino), Ok(Some(_))) {
            continue;
        }
        let g = Guardada {
            huella: v.huella,
            motor: v.motor,
            lineas: v.lineas,
            idiomas: v.idiomas,
        };
        entero &= guardar(db, pista, &v.destino, &g).is_ok();
    }
    if entero {
        let _ = std::fs::remove_dir_all(carpeta);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> BaseDeDatos {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, titulo, artista_nombre, ruta) VALUES
                   (1, 'Uno', 'Ana', 'a.mp3'), (2, 'Dos', 'Beto', 'b.mp3')",
            )
            .unwrap();
        db
    }

    fn g(huella: &str, linea: &str, idioma: &str) -> Guardada {
        Guardada {
            huella: huella.into(),
            motor: MotorTraduccion::Basico,
            lineas: vec![linea.into()],
            idiomas: vec![Some(idioma.into())],
        }
    }

    #[test]
    fn la_huella_cambia_con_las_lineas_y_no_confunde_sus_cortes() {
        let a = huella(&["ab".into(), "c".into()]);
        assert_ne!(a, huella(&["a".into(), "bc".into()]));
        assert_eq!(a, huella(&["ab".into(), "c".into()]));
    }

    #[test]
    fn el_origen_son_los_idiomas_que_pesan() {
        let mut l = vec![Some("en"); 14];
        l.extend([Some("ko"); 6]);
        l.extend([None, Some("fr")]);
        assert_eq!(origen(&l), ["en", "ko"]);
        assert!(origen::<&str>(&[None]).is_empty());
    }

    #[test]
    fn una_letra_guarda_varios_idiomas_a_la_vez() {
        let db = base();
        guardar(&db, 1, "es", &g("h", "Hola", "en")).unwrap();
        guardar(&db, 1, "pt", &g("h", "Olá", "en")).unwrap();
        guardar(&db, 1, "en", &g("h", "", "en")).unwrap();
        let en = |h: &str| -> Vec<String> {
            let v = de_pista(&db, 1, h).unwrap();
            v.into_iter().map(|t| t.destino).collect()
        };
        // La del mismo idioma no se enseña, y con otra letra ya no vale ninguna.
        assert_eq!(en("h"), ["es", "pt"]);
        assert!(en("otra").is_empty());
        assert_eq!(leer(&db, 1, "pt").unwrap().unwrap().lineas, ["Olá"]);
        borrar(&db, 1, "es").unwrap();
        assert_eq!(en("h"), ["pt"]);
    }

    #[test]
    fn lo_que_estaba_en_la_cache_se_conserva() {
        let db = base();
        let d = std::env::temp_dir().join(format!("ns-trad-antes-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let t =
            r#"{"huella":"h","destino":"es","motor":"basico","lineas":["Hola"],"idiomas":["en"]}"#;
        std::fs::write(d.join("2.json"), t).unwrap();
        std::fs::write(d.join("99.json"), t).unwrap();
        std::fs::write(d.join("nada.json"), "x").unwrap();
        adoptar_cache(&db, &d);
        assert_eq!(leer(&db, 2, "es").unwrap(), Some(g("h", "Hola", "en")));
        assert!(!d.exists());
    }
}
