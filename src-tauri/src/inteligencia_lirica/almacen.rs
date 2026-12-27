//! Lo preparado en la base: leer, guardar sin pisar correcciones, corregir y
//! borrar.

use rusqlite::{params, OptionalExtension};

use super::modelo::{
    self, Granularidad, LetraPreparada, LineaTemporizada, OrigenTexto, OrigenTiempos,
};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// La versión del procedimiento de preparación. Sube cuando cambia la forma de
/// alinear o de partir en líneas; lo preparado antes sigue valiendo.
pub const VERSION_ANALISIS: i64 = 1;

/// Diferencia de duración a partir de la cual la grabación ya no es la misma:
/// los tiempos se calcularon para otra. Una reetiqueta no cambia la duración
/// decodificada; recortar silencio o cambiar de master, sí.
pub const TOLERANCIA_MS: i64 = 300;

/// Una letra preparada para guardar.
pub struct Nueva {
    pub lineas: Vec<LineaTemporizada>,
    pub texto_origen: OrigenTexto,
    pub tiempos_origen: OrigenTiempos,
    pub modelo: Option<(String, String)>,
    pub confianza: Option<f32>,
    pub idioma: Option<String>,
}

fn duracion_ms(conn: &rusqlite::Connection, pista: i64) -> NsResult<Option<i64>> {
    conn.query_row(
        "SELECT duracion_seg FROM pistas WHERE id = ?1",
        [pista],
        |f| f.get::<_, Option<f64>>(0),
    )
    .optional()
    .map_err(|_| NsError::StorageFailure)
    .map(|d| d.flatten().map(|s| (s * 1000.0).round() as i64))
}

/// La letra preparada de una pista, si es de esta grabación.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn leer(conn: &rusqlite::Connection, pista: i64) -> NsResult<Option<LetraPreparada>> {
    type Fila = (
        String,
        String,
        String,
        String,
        Option<String>,
        Option<f64>,
        i64,
        i64,
        Option<String>,
    );
    let fila: Option<Fila> = conn
        .query_row(
            "SELECT granularidad, lineas, texto_origen, tiempos_origen, modelo, confianza,
                    corregida, duracion_ms, idioma
               FROM letras_tiempos WHERE pista_id = ?1",
            [pista],
            |f| {
                Ok((
                    f.get(0)?,
                    f.get(1)?,
                    f.get(2)?,
                    f.get(3)?,
                    f.get(4)?,
                    f.get(5)?,
                    f.get(6)?,
                    f.get(7)?,
                    f.get(8)?,
                ))
            },
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?;
    let Some((g, lineas, to, ti, modelo, confianza, corregida, dur, idioma)) = fila else {
        return Ok(None);
    };
    if let Some(actual) = duracion_ms(conn, pista)? {
        if (actual - dur).abs() > TOLERANCIA_MS {
            return Ok(None);
        }
    }
    let (Some(granularidad), Some(texto_origen), Some(tiempos_origen), Ok(lineas)) = (
        Granularidad::desde_clave(&g),
        OrigenTexto::desde_clave(&to),
        OrigenTiempos::desde_clave(&ti),
        modelo::desde_json(&lineas),
    ) else {
        tracing::warn!("una letra preparada no se pudo leer");
        return Ok(None);
    };
    Ok(Some(LetraPreparada {
        granularidad,
        lineas,
        texto_origen,
        tiempos_origen,
        modelo,
        confianza: confianza.map(|c| c as f32),
        corregida: corregida != 0,
        idioma,
    }))
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn de_pista(db: &BaseDeDatos, pista: i64) -> NsResult<Option<LetraPreparada>> {
    let conn = db.conexion()?;
    leer(&conn, pista)
}

/// La letra que se puede seguir de una pista: la preparada en el equipo o, si aún no
/// la hay, la del proveedor por líneas.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn seguible(db: &BaseDeDatos, pista: i64) -> NsResult<Option<LetraPreparada>> {
    let conn = db.conexion()?;
    if let Some(l) = leer(&conn, pista)?.filter(|l| !l.lineas.is_empty()) {
        return Ok(Some(l));
    }
    let dur = duracion_ms(&conn, pista)?.and_then(|d| u32::try_from(d).ok());
    drop(conn);
    let lrc = crate::letras::de_pista(db, pista)?.sincronizada;
    let Some(ultima) = lrc.last() else {
        return Ok(None);
    };
    let mut lineas = modelo::desde_lrc(&lrc, dur.unwrap_or(ultima.ms));
    lineas.truncate(modelo::MAX_LINEAS);
    Ok(Some(LetraPreparada {
        granularidad: Granularidad::Linea,
        lineas,
        texto_origen: OrigenTexto::Proveedor,
        tiempos_origen: OrigenTiempos::Proveedor,
        modelo: None,
        confianza: None,
        corregida: false,
        idioma: None,
    }))
}

/// Guarda lo preparado. Si lo que había está corregido por la persona, no se
/// toca salvo con `sobre_corregida` (una regeneración que pidió explícitamente).
/// Devuelve si se guardó.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la pista no tiene duración;
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn guardar(
    db: &BaseDeDatos,
    pista: i64,
    mut n: Nueva,
    sobre_corregida: bool,
) -> NsResult<bool> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let dur = duracion_ms(&tx, pista)?
        .filter(|d| *d > 0)
        .ok_or(NsError::InvalidInput)?;
    let corregida: bool = tx
        .query_row(
            "SELECT corregida FROM letras_tiempos WHERE pista_id = ?1",
            [pista],
            |f| f.get::<_, i64>(0),
        )
        .optional()
        .map_err(|_| NsError::StorageFailure)?
        .is_some_and(|c| c != 0);
    if corregida && !sobre_corregida {
        return Ok(false);
    }
    let por_palabra = modelo::sanear(&mut n.lineas, u32::try_from(dur).unwrap_or(u32::MAX));
    if n.lineas.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let json = modelo::a_json(&n.lineas).map_err(|_| NsError::Internal)?;
    let granularidad = if por_palabra {
        Granularidad::Palabra
    } else {
        Granularidad::Linea
    };
    let (modelo_nombre, modelo_version) = n.modelo.unzip();
    tx.execute(
        "INSERT INTO letras_tiempos (pista_id, granularidad, lineas, texto_origen, tiempos_origen,
             modelo, modelo_version, analisis_version, confianza, corregida, duracion_ms, idioma)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11)
         ON CONFLICT (pista_id) DO UPDATE SET granularidad = excluded.granularidad,
             lineas = excluded.lineas, texto_origen = excluded.texto_origen,
             tiempos_origen = excluded.tiempos_origen, modelo = excluded.modelo,
             modelo_version = excluded.modelo_version,
             analisis_version = excluded.analisis_version, confianza = excluded.confianza,
             corregida = 0, duracion_ms = excluded.duracion_ms, idioma = excluded.idioma,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            pista,
            granularidad.clave(),
            json,
            n.texto_origen.clave(),
            n.tiempos_origen.clave(),
            modelo_nombre,
            modelo_version,
            VERSION_ANALISIS,
            n.confianza.map(f64::from),
            dur,
            n.idioma,
        ],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)?;
    Ok(true)
}

/// La persona corrige la letra o sus tiempos: se guarda tal cual (saneada) y
/// queda protegida de las regeneraciones automáticas.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la letra está vacía o la pista no existe;
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn corregir(db: &BaseDeDatos, pista: i64, lineas: Vec<LineaTemporizada>) -> NsResult<()> {
    guardar_de_usuario(db, pista, lineas, false)
}

/// Guarda una letra que pegó la persona: su texto manda desde ahora, aunque
/// coincida con lo que había, y la sincronización por palabra lo respeta.
///
/// # Errors
///
/// Los de [`corregir`].
pub fn pegar(db: &BaseDeDatos, pista: i64, lineas: Vec<LineaTemporizada>) -> NsResult<()> {
    guardar_de_usuario(db, pista, lineas, true)
}

/// Cómo viene una letra pegada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum FormatoLetra {
    /// Una línea por renglón, sin tiempos.
    Plana,
    /// LRC: cada línea con su `[mm:ss.cc]`.
    Lrc,
}

/// Lo más largo que se acepta al pegar una letra, en bytes.
pub const MAX_LETRA_PEGADA: usize = 200_000;

/// Guarda una letra pegada en texto plano o LRC. Devuelve si trae tiempos por
/// línea (LRC): entonces basta afinarla por palabra; si no, hay que situarla.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si el texto es demasiado largo, está vacío o el
/// LRC no tiene ninguna línea con tiempo; los de [`pegar`].
pub fn pegar_texto(
    db: &BaseDeDatos,
    pista: i64,
    texto: &str,
    formato: FormatoLetra,
) -> NsResult<bool> {
    if texto.len() > MAX_LETRA_PEGADA {
        return Err(NsError::InvalidInput);
    }
    let lineas = match formato {
        FormatoLetra::Lrc => {
            let lrc = crate::letras::sincronizada(texto);
            if lrc.iter().all(|l| l.texto.trim().is_empty()) {
                return Err(NsError::InvalidInput);
            }
            let dur = {
                let conn = db.conexion()?;
                duracion_ms(&conn, pista)?
            }
            .and_then(|d| u32::try_from(d).ok())
            .filter(|d| *d > 0)
            .ok_or(NsError::InvalidInput)?;
            modelo::desde_lrc(&lrc, dur)
        }
        FormatoLetra::Plana => {
            super::preparar::desde_plana(&texto.lines().map(str::to_owned).collect::<Vec<_>>())
        }
    };
    if lineas.is_empty() {
        return Err(NsError::InvalidInput);
    }
    pegar(db, pista, lineas)?;
    Ok(formato == FormatoLetra::Lrc)
}

fn guardar_de_usuario(
    db: &BaseDeDatos,
    pista: i64,
    mut lineas: Vec<LineaTemporizada>,
    texto_del_usuario: bool,
) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let dur = duracion_ms(&tx, pista)?
        .filter(|d| *d > 0)
        .ok_or(NsError::InvalidInput)?;
    let previa = leer(&tx, pista)?;
    let por_palabra = modelo::sanear(&mut lineas, u32::try_from(dur).unwrap_or(u32::MAX));
    if lineas.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let texto_cambio = previa
        .as_ref()
        .is_none_or(|p| modelo::texto_plano(&p.lineas) != modelo::texto_plano(&lineas));
    let texto_origen = match (&previa, texto_cambio) {
        (Some(p), false) if !texto_del_usuario => p.texto_origen,
        _ => OrigenTexto::Usuario,
    };
    let granularidad = if por_palabra {
        Granularidad::Palabra
    } else {
        Granularidad::Linea
    };
    let json = modelo::a_json(&lineas).map_err(|_| NsError::Internal)?;
    tx.execute(
        "INSERT INTO letras_tiempos (pista_id, granularidad, lineas, texto_origen, tiempos_origen,
             modelo, modelo_version, analisis_version, confianza, corregida, duracion_ms, idioma)
         VALUES (?1, ?2, ?3, ?4, 'usuario', NULL, NULL, ?5, NULL, 1, ?6, ?7)
         ON CONFLICT (pista_id) DO UPDATE SET granularidad = excluded.granularidad,
             lineas = excluded.lineas, texto_origen = excluded.texto_origen,
             tiempos_origen = 'usuario', corregida = 1, duracion_ms = excluded.duracion_ms,
             -- Lo que queda es de la persona: conservar el modelo anterior haría
             -- que rehacer las de tiny la contara y la consola la atribuyera
             -- a un modelo que ya no la describe.
             modelo = NULL, modelo_version = NULL, confianza = NULL,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            pista,
            granularidad.clave(),
            json,
            texto_origen.clave(),
            VERSION_ANALISIS,
            dur,
            previa.and_then(|p| p.idioma),
        ],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// Borra lo preparado de una pista: vuelve a verse la letra del proveedor.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn borrar(db: &BaseDeDatos, pista: i64) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM letras_tiempos WHERE pista_id = ?1", [pista])
        .map_err(|_| NsError::StorageFailure)?;
    tx.execute(
        "DELETE FROM letras_preparacion WHERE pista_id = ?1",
        [pista],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// Si la pista se dio por instrumental.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn instrumental(conn: &rusqlite::Connection, pista: i64) -> NsResult<bool> {
    conn.query_row(
        "SELECT count(*) FROM letras_preparacion WHERE pista_id = ?1 AND estado = 'instrumental'",
        [pista],
        |f| f.get::<_, i64>(0),
    )
    .map(|n| n > 0)
    .map_err(|_| NsError::StorageFailure)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inteligencia_lirica::modelo::PalabraTemporizada;

    fn base() -> BaseDeDatos {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch("INSERT INTO pistas (id, titulo, ruta, duracion_seg) VALUES (1, 't', 'a.mp3', 60.0)")
            .unwrap();
        db
    }

    fn linea(textos: &[(&str, u32)]) -> LineaTemporizada {
        LineaTemporizada {
            inicio_ms: None,
            fin_ms: None,
            palabras: textos
                .iter()
                .map(|(t, ms)| PalabraTemporizada {
                    texto: (*t).into(),
                    inicio_ms: Some(*ms),
                    fin_ms: Some(ms + 200),
                    confianza: Some(0.9),
                })
                .collect(),
        }
    }

    fn nueva(l: Vec<LineaTemporizada>) -> Nueva {
        Nueva {
            lineas: l,
            texto_origen: OrigenTexto::Transcripcion,
            tiempos_origen: OrigenTiempos::Transcrita,
            modelo: Some(("tiny".into(), "1".into())),
            confianza: Some(0.8),
            idioma: Some("es".into()),
        }
    }

    #[test]
    fn sin_letra_preparada_se_sigue_la_del_proveedor() {
        let db = base();
        assert_eq!(seguible(&db, 1).unwrap(), None);
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO letras (pista_id, sincronizadas) VALUES (1, ?1)",
                ["[00:04.00]uno dos\n[00:10.00]tres"],
            )
            .unwrap();
        let l = seguible(&db, 1).unwrap().unwrap();
        assert_eq!(l.granularidad, Granularidad::Linea);
        assert_eq!(l.lineas.len(), 2);
        assert_eq!(l.lineas[0].inicio_ms, Some(4_000));
        assert_eq!(l.lineas[0].fin_ms, Some(10_000));
        assert_eq!(l.lineas[1].fin_ms, Some(60_000));
        // La preparada en el equipo manda en cuanto existe.
        guardar(&db, 1, nueva(vec![linea(&[("hola", 500)])]), false).unwrap();
        assert_eq!(
            seguible(&db, 1).unwrap().unwrap().lineas[0].palabras[0].texto,
            "hola"
        );
    }

    #[test]
    fn una_correccion_manual_no_la_pisa_una_regeneracion_automatica() {
        let db = base();
        assert!(guardar(&db, 1, nueva(vec![linea(&[("hola", 1000)])]), false).unwrap());
        corregir(&db, 1, vec![linea(&[("hola", 1100), ("amor", 1500)])]).unwrap();
        let antes = de_pista(&db, 1).unwrap().unwrap();
        assert!(antes.corregida);
        assert_eq!(antes.texto_origen, OrigenTexto::Usuario);
        assert!(!guardar(&db, 1, nueva(vec![linea(&[("otra", 2000)])]), false).unwrap());
        assert_eq!(de_pista(&db, 1).unwrap().unwrap(), antes);
        // Pedido explícitamente, sí.
        assert!(guardar(&db, 1, nueva(vec![linea(&[("otra", 2000)])]), true).unwrap());
        assert!(!de_pista(&db, 1).unwrap().unwrap().corregida);
    }

    #[test]
    fn editar_a_mano_quita_el_modelo_que_la_preparo() {
        let db = base();
        assert!(guardar(&db, 1, nueva(vec![linea(&[("hola", 1000)])]), false).unwrap());
        assert_eq!(
            de_pista(&db, 1).unwrap().unwrap().modelo.as_deref(),
            Some("tiny")
        );
        corregir(&db, 1, vec![linea(&[("hola", 1100), ("amor", 1500)])]).unwrap();
        let (modelo, version): (Option<String>, Option<String>) = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT modelo, modelo_version FROM letras_tiempos WHERE pista_id = 1",
                [],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!((modelo, version), (None, None));
    }

    #[test]
    fn cambiar_de_grabacion_invalida_los_tiempos_y_reetiquetar_no() {
        let db = base();
        guardar(&db, 1, nueva(vec![linea(&[("hola", 1000)])]), false).unwrap();
        let conn = db.conexion().unwrap();
        conn.execute_batch(
            "UPDATE pistas SET titulo = 'otro', ruta = 'b.mp3', duracion_seg = 60.1 WHERE id = 1",
        )
        .unwrap();
        assert!(
            leer(&conn, 1).unwrap().is_some(),
            "etiquetas, ruta o una décima no cambian la grabación"
        );
        conn.execute_batch("UPDATE pistas SET duracion_seg = 75.0 WHERE id = 1")
            .unwrap();
        assert!(
            leer(&conn, 1).unwrap().is_none(),
            "otra duración: otra grabación"
        );
    }

    #[test]
    fn granularidad_por_palabra_solo_si_hay_tiempos_por_palabra() {
        let db = base();
        let mut sin = linea(&[("hola", 0)]);
        sin.palabras[0].inicio_ms = None;
        sin.inicio_ms = Some(500);
        sin.fin_ms = Some(900);
        guardar(&db, 1, nueva(vec![sin]), false).unwrap();
        assert_eq!(
            de_pista(&db, 1).unwrap().unwrap().granularidad,
            Granularidad::Linea
        );
        guardar(&db, 1, nueva(vec![linea(&[("hola", 500)])]), false).unwrap();
        assert_eq!(
            de_pista(&db, 1).unwrap().unwrap().granularidad,
            Granularidad::Palabra
        );
    }

    #[test]
    fn guardar_avisa_al_movil_y_borrar_tambien() {
        let db = base();
        let v = |db: &BaseDeDatos| -> i64 {
            db.conexion()
                .unwrap()
                .query_row("SELECT sync_version FROM pistas WHERE id = 1", [], |f| {
                    f.get(0)
                })
                .unwrap()
        };
        let v0 = v(&db);
        guardar(&db, 1, nueva(vec![linea(&[("hola", 1000)])]), false).unwrap();
        let v1 = v(&db);
        assert!(v1 > v0);
        borrar(&db, 1).unwrap();
        assert!(v(&db) > v1);
        assert!(de_pista(&db, 1).unwrap().is_none());
    }
}
