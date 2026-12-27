//! Preferencias del usuario que la interfaz lee y cambia (Ajustes).
//!
//! Viven en la tabla `preferencias` como JSON (V3). La interfaz solo puede escribir
//! las claves de esta lista, y cada una
//! con su tipo: una clave nueva se añade aquí con su validación, no se acepta a
//! ciegas lo que llegue del webview.

use rusqlite::OptionalExtension;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

pub const TEMA_DE_FABRICA: &str = "sound_terciopelo_borgona";
pub const LENGUAJES: [&str; 3] = ["material", "cupertino", "fluent"];

/// El mismo mapa versionado que usa la interfaz evita divergencias al restaurar una base.
fn migrar_tema(id: &str) -> String {
    let mapa: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../src/lib/ui/migracion-temas.json"))
            .expect("mapa de temas incluido y validado");
    mapa.get(id).cloned().unwrap_or_else(|| id.to_owned())
}

/// Las tipografías que viajan con la aplicación (`src/fuentes.css`).
pub const TIPOGRAFIAS: [&str; 5] = [
    "Inter",
    "Fira Sans",
    "IBM Plex Sans",
    "Atkinson Hyperlegible",
    "Source Sans 3",
];

/// Lo que la interfaz necesita para pintarse como la dejó el usuario.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Apariencia {
    /// El id de un tema.
    pub tema: String,
    #[ts(type = "'material' | 'cupertino' | 'fluent'")]
    pub lenguaje_diseno: String,
    pub tipografia: String,
    /// En porcentaje (`ui_scale`).
    pub escala: f64,
    /// La vista de reproducción toma el color de la portada.
    pub color_por_portada: bool,
    /// Cerrar la ventana la esconde en la bandeja en vez de salir. Apagado de
    /// fábrica: quien cierra con la X espera que NB Sound se cierre.
    pub seguir_en_bandeja: bool,
    /// Las versiones creadas en Estudio se ven también en el resto de la aplicación.
    pub mostrar_versiones: bool,
    pub nombre_usuario: Option<String>,
    /// `es`, `en` o `pt`; `None` la primera vez, cuando aún no se eligió ninguno.
    pub idioma: Option<String>,
}

pub(crate) fn leer(conn: &rusqlite::Connection, clave: &str) -> NsResult<Option<Value>> {
    let v: Option<String> = conn
        .query_row(
            "SELECT valor FROM preferencias WHERE clave = ?1",
            [clave],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    Ok(v.and_then(|v| serde_json::from_str(&v).ok()))
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn apariencia(db: &BaseDeDatos) -> NsResult<Apariencia> {
    let conn = db.conexion()?;
    let texto = |v: Option<Value>| v.and_then(|v| v.as_str().map(str::to_owned));
    Ok(Apariencia {
        tema: migrar_tema(
            texto(leer(&conn, "tema")?)
                .as_deref()
                .unwrap_or(TEMA_DE_FABRICA),
        ),
        lenguaje_diseno: texto(leer(&conn, "lenguaje_diseno")?)
            .filter(|v| LENGUAJES.contains(&v.as_str()))
            .unwrap_or_else(|| "material".into()),
        tipografia: texto(leer(&conn, "tipografia")?)
            .filter(|t| TIPOGRAFIAS.contains(&t.as_str()))
            .unwrap_or_else(|| "Inter".to_owned()),
        escala: leer(&conn, "escala")?
            .and_then(|v| v.as_f64())
            .filter(|e| (75.0..=150.0).contains(e))
            .unwrap_or(100.0),
        color_por_portada: leer(&conn, "color_por_portada")?
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        seguir_en_bandeja: seguir_en_bandeja_en(&conn)?,
        mostrar_versiones: mostrar_versiones(&conn)?,
        nombre_usuario: texto(leer(&conn, "nombre_usuario")?).filter(|n| !n.trim().is_empty()),
        idioma: texto(leer(&conn, "idioma")?)
            .filter(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
    })
}

fn seguir_en_bandeja_en(conn: &rusqlite::Connection) -> NsResult<bool> {
    Ok(leer(conn, CLAVE_BANDEJA)?
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

pub const CLAVE_BANDEJA: &str = "seguir_en_bandeja";
pub const CLAVE_VERSIONES: &str = "mostrar_versiones";

/// Encendido de fábrica: una versión nueva se ve en la biblioteca.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn mostrar_versiones(conn: &rusqlite::Connection) -> NsResult<bool> {
    Ok(leer(conn, CLAVE_VERSIONES)?
        .and_then(|v| v.as_bool())
        .unwrap_or(true))
}

/// Lo que se usa al arrancar para saber qué hace la X de la ventana.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn seguir_en_bandeja(db: &BaseDeDatos) -> NsResult<bool> {
    let conn = db.conexion()?;
    seguir_en_bandeja_en(&conn)
}

/// Comprueba que un valor vale para su clave. Las claves fuera de la lista se
/// rechazan.
fn validar(clave: &str, valor: &Value) -> NsResult<()> {
    let ok = match clave {
        "tema" => valor.as_str().is_some_and(|t| {
            !t.is_empty()
                && t.len() <= 64
                && t.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        }),
        "lenguaje_diseno" => valor.as_str().is_some_and(|v| LENGUAJES.contains(&v)),
        "tipografia" => valor.as_str().is_some_and(|t| TIPOGRAFIAS.contains(&t)),
        "escala" => valor.as_f64().is_some_and(|e| (75.0..=150.0).contains(&e)),
        "color_por_portada"
        | "analisis_activado"
        | "servidor_movil_al_arrancar"
        | CLAVE_BANDEJA
        | CLAVE_VERSIONES => valor.is_boolean(),
        "nombre_usuario" => valor.as_str().is_some_and(|n| n.chars().count() <= 60),
        "idioma" => valor
            .as_str()
            .is_some_and(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
        crate::almacenamiento::CLAVE_TOPE => valor
            .as_u64()
            .is_some_and(|b| b >= crate::almacenamiento::TOPE_MINIMO),
        _ => return Err(NsError::PathNotAllowed),
    };
    if ok {
        Ok(())
    } else {
        Err(NsError::InvalidInput)
    }
}

/// # Errors
///
/// - [`NsError::PathNotAllowed`] si la clave no es una de las que la interfaz
///   puede cambiar.
/// - [`NsError::InvalidInput`] si el valor no vale para esa clave.
pub fn guardar(db: &BaseDeDatos, clave: &str, valor: &Value) -> NsResult<()> {
    validar(clave, valor)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        rusqlite::params![clave, valor.to_string()],
    )
    .map_err(|_| NsError::StorageFailure)?;
    if clave == CLAVE_VERSIONES {
        crate::estudio::versiones::mostrar(&tx, valor.as_bool().unwrap_or(true))?;
    }
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    if clave == CLAVE_BANDEJA {
        crate::bandeja::fijar_seguir(valor.as_bool().unwrap_or(false));
    }
    if clave == "idioma" {
        if let Some(i) = valor.as_str().and_then(crate::idioma::Idioma::desde_codigo) {
            crate::idioma::fijar(i);
            // Las playlists que nombra NB Sound siguen al idioma; si falla, se
            // quedan con el nombre anterior hasta la próxima regeneración.
            if let Err(error) = crate::playlists::traducir_automaticas(db) {
                tracing::warn!(
                    codigo = error.code(),
                    "no se pudieron traducir las playlists automáticas"
                );
            }
        }
    }
    Ok(())
}

/// Fija el idioma del runtime con el que está guardado. Se llama al arrancar.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn cargar_idioma(db: &BaseDeDatos) -> NsResult<()> {
    let conn = db.conexion()?;
    if let Some(i) = leer(&conn, "idioma")?
        .as_ref()
        .and_then(Value::as_str)
        .and_then(crate::idioma::Idioma::desde_codigo)
    {
        crate::idioma::fijar(i);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lenguajes_validos_se_persisten_y_los_invalidos_se_rechazan() {
        let db = BaseDeDatos::en_memoria().unwrap();
        assert_eq!(apariencia(&db).unwrap().lenguaje_diseno, "material");
        for lenguaje in LENGUAJES {
            guardar(&db, "lenguaje_diseno", &json!(lenguaje)).unwrap();
            assert_eq!(apariencia(&db).unwrap().lenguaje_diseno, lenguaje);
        }
        assert_eq!(
            guardar(&db, "lenguaje_diseno", &json!("otro")),
            Err(NsError::InvalidInput)
        );
        guardar(&db, "tema", &json!("negro_puro")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, TEMA_DE_FABRICA);
        assert!(apariencia(&db).unwrap().color_por_portada);
    }

    #[test]
    fn seguir_en_bandeja_esta_apagado_de_fabrica_y_se_persiste() {
        let db = BaseDeDatos::en_memoria().unwrap();
        assert!(!seguir_en_bandeja(&db).unwrap());
        assert!(!apariencia(&db).unwrap().seguir_en_bandeja);
        guardar(&db, CLAVE_BANDEJA, &json!(true)).unwrap();
        assert!(seguir_en_bandeja(&db).unwrap());
        assert!(apariencia(&db).unwrap().seguir_en_bandeja);
        assert_eq!(
            guardar(&db, CLAVE_BANDEJA, &json!("si")),
            Err(NsError::InvalidInput)
        );
    }

    #[test]
    fn sin_preferencias_la_apariencia_es_la_de_fabrica() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = apariencia(&db).unwrap();
        assert_eq!(
            (a.tema.as_str(), a.tipografia.as_str(), a.escala),
            (TEMA_DE_FABRICA, "Inter", 100.0)
        );
    }

    #[test]
    fn lo_que_trajo_el_importador_se_respeta() {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO preferencias (clave, valor) VALUES
                     ('tema', '\"sangre_dragon\"'), ('tipografia', '\"Fira Sans\"'), ('escala', '110');",
            )
            .unwrap();
        let a = apariencia(&db).unwrap();
        assert_eq!(
            (a.tema.as_str(), a.tipografia.as_str(), a.escala),
            ("personal_sangre_dragon", "Fira Sans", 110.0)
        );
    }

    #[test]
    fn una_tipografia_que_no_viaja_con_la_aplicacion_cae_en_la_de_fabrica() {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO preferencias (clave, valor) VALUES ('tipografia', '\"Comic Sans\"')",
                [],
            )
            .unwrap();
        assert_eq!(apariencia(&db).unwrap().tipografia, "Inter");
    }

    #[test]
    fn solo_se_guardan_las_claves_de_la_lista_con_su_tipo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "tema", &json!("lava")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, migrar_tema("lava"));
        assert_eq!(
            guardar(&db, "politica_de_red", &json!({})),
            Err(NsError::PathNotAllowed)
        );
        assert_eq!(
            guardar(&db, "escala", &json!(400)),
            Err(NsError::InvalidInput)
        );
        assert_eq!(
            guardar(&db, "tema", &json!("<script>")),
            Err(NsError::InvalidInput)
        );
        assert_eq!(
            guardar(&db, "tipografia", &json!("Comic Sans")),
            Err(NsError::InvalidInput)
        );
    }
}
