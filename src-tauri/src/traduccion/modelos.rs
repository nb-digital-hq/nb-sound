//! Los motores de traducción, qué agregados necesita cada uno y cuál se usa.
//!
//! * **Básico** (se instala solo): Opus-MT ROMANCE→inglés e inglés→ROMANCE.
//!   Cubre español, inglés y portugués entre sí (con el inglés de pivote entre
//!   los dos romances) y, de origen, francés, italiano y catalán.
//! * **Muchos idiomas** (gama baja, bajo pedido): Opus-MT multilingüe→inglés,
//!   sobre el básico. Cualquier origen pasa por el inglés.
//! * **MADLAD-400 3B** (gama media, bajo pedido): más de 400 idiomas directos,
//!   mejor calidad, más memoria y más lento.
//!
//! Todos Apache-2.0 (`docs/legal/model-licenses.md`). NLLB y SeamlessM4T se
//! descartaron por su licencia no comercial.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agregados::{self, IdAgregado};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum MotorTraduccion {
    Basico,
    Amplio,
    Madlad,
}

impl MotorTraduccion {
    pub const TODOS: [Self; 3] = [Self::Basico, Self::Amplio, Self::Madlad];

    /// Los agregados que tienen que estar instalados para usarlo.
    #[must_use]
    pub fn necesita(self) -> &'static [IdAgregado] {
        match self {
            Self::Basico => &[IdAgregado::TraduccionBasica],
            Self::Amplio => &[IdAgregado::TraduccionBasica, IdAgregado::TraduccionAmplia],
            Self::Madlad => &[IdAgregado::TraduccionMadlad],
        }
    }

    /// El agregado propio del motor (el que se instala al elegirlo).
    #[must_use]
    pub fn agregado(self) -> IdAgregado {
        match self {
            Self::Basico => IdAgregado::TraduccionBasica,
            Self::Amplio => IdAgregado::TraduccionAmplia,
            Self::Madlad => IdAgregado::TraduccionMadlad,
        }
    }

    #[must_use]
    pub fn desde_agregado(id: IdAgregado) -> Option<Self> {
        Self::TODOS.into_iter().find(|m| m.agregado() == id)
    }

    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Basico => "basico",
            Self::Amplio => "amplio",
            Self::Madlad => "madlad",
        }
    }

    #[must_use]
    pub fn desde_clave(c: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|m| m.clave() == c)
    }

    #[must_use]
    pub fn instalado(self, rutas: &Rutas) -> bool {
        self.necesita()
            .iter()
            .all(|id| agregados::instalado(rutas, *id).is_some())
    }

    /// Los idiomas a los que traduce, los de la interfaz primero.
    #[must_use]
    pub fn destinos(self) -> &'static [&'static str] {
        match self {
            // El inglés y los que el modelo inglés→romances distingue.
            Self::Basico | Self::Amplio => &["es", "en", "pt", "fr", "it", "ca"],
            Self::Madlad => &[
                "es", "en", "pt", "fr", "it", "ca", "de", "nl", "ru", "ja", "ko", "zh",
            ],
        }
    }

    /// Si vale la pena rehacer con este lo que hizo `otro`.
    #[must_use]
    pub fn mejora(self, otro: Self) -> bool {
        self as u8 > otro as u8
    }

    /// Hilos para inferir: una fracción del equipo, para no competir con el audio.
    #[must_use]
    pub fn hilos(self) -> usize {
        match self {
            Self::Basico | Self::Amplio => crate::onnx::hilos_de_fondo(4),
            Self::Madlad => crate::onnx::hilos_de_fondo(2),
        }
    }
}

/// La clave de preferencias del motor elegido.
pub const PREFERENCIA: &str = "traduccion_motor";

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn elegido(db: &BaseDeDatos) -> NsResult<Option<MotorTraduccion>> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, PREFERENCIA)?
        .and_then(|v| v.as_str().and_then(MotorTraduccion::desde_clave)))
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn elegir(db: &BaseDeDatos, motor: MotorTraduccion) -> NsResult<()> {
    fijar(db, PREFERENCIA, motor.clave())
}

/// La clave de preferencias del idioma al que se traduce; `auto`, el de la interfaz.
pub const DESTINO: &str = "traduccion_destino";

/// El idioma que la persona eligió, o ninguno si sigue al de la interfaz.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn destino_elegido(db: &BaseDeDatos) -> NsResult<Option<String>> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, DESTINO)?
        .and_then(|v| v.as_str().map(str::to_owned))
        .filter(|d| es_destino(d)))
}

/// Si algún traductor sabe traducir a ese idioma.
#[must_use]
pub fn es_destino(d: &str) -> bool {
    MotorTraduccion::Madlad.destinos().contains(&d)
}

/// # Errors
///
/// [`NsError::InvalidInput`] si ningún traductor sabe ese idioma;
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn elegir_destino(db: &BaseDeDatos, destino: Option<&str>) -> NsResult<()> {
    if destino.is_some_and(|d| !es_destino(d)) {
        return Err(NsError::InvalidInput);
    }
    fijar(db, DESTINO, destino.unwrap_or("auto"))
}

/// El idioma al que se traduce si no se dice otro: el elegido o, si el traductor en
/// uso no lo sabe, el de la interfaz.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn destino(db: &BaseDeDatos, rutas: &Rutas) -> NsResult<String> {
    let motor = activo(db, rutas)?;
    Ok(destino_elegido(db)?
        .filter(|d| motor.is_none_or(|m| m.destinos().contains(&d.as_str())))
        .unwrap_or_else(|| crate::idioma::actual().codigo().to_owned()))
}

/// `valor` es siempre una clave propia, sin nada que escapar en JSON.
fn fijar(db: &BaseDeDatos, clave: &str, valor: &str) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        rusqlite::params![clave, format!("\"{valor}\"")],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// El motor que se usa: el elegido si está instalado; si no, el mejor que lo
/// esté. Sin ninguno instalado, ninguno.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn activo(db: &BaseDeDatos, rutas: &Rutas) -> NsResult<Option<MotorTraduccion>> {
    if let Some(m) = elegido(db)?.filter(|m| m.instalado(rutas)) {
        return Ok(Some(m));
    }
    Ok([
        MotorTraduccion::Madlad,
        MotorTraduccion::Amplio,
        MotorTraduccion::Basico,
    ]
    .into_iter()
    .find(|m| m.instalado(rutas)))
}

/// Tras instalar el agregado de un motor que se pidió a mano, pasa a ser el
/// elegido (el básico se instala solo y no cambia la elección).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn al_instalar(db: &BaseDeDatos, rutas: &Rutas, id: IdAgregado) -> NsResult<()> {
    match MotorTraduccion::desde_agregado(id) {
        Some(m) if m != MotorTraduccion::Basico && m.instalado(rutas) => elegir(db, m),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instalar(r: &Rutas, id: IdAgregado) {
        let c = agregados::carpeta(r, id);
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(c.join("agregado.json"), r#"{"version":"1"}"#).unwrap();
    }

    #[test]
    fn el_destino_es_el_elegido_mientras_el_traductor_lo_sepa() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let d = std::env::temp_dir().join(format!("ns-trad-destino-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let r = Rutas::bajo(&d).unwrap();
        crate::idioma::fijar(crate::idioma::Idioma::Es);
        assert_eq!(destino(&db, &r).unwrap(), "es");
        elegir_destino(&db, Some("ja")).unwrap();
        instalar(&r, IdAgregado::TraduccionBasica);
        assert_eq!(destino(&db, &r).unwrap(), "es");
        instalar(&r, IdAgregado::TraduccionMadlad);
        assert_eq!(destino(&db, &r).unwrap(), "ja");
        assert_eq!(elegir_destino(&db, Some("xx")), Err(NsError::InvalidInput));
        elegir_destino(&db, None).unwrap();
        assert_eq!(destino_elegido(&db).unwrap(), None);
        assert!(MotorTraduccion::Madlad.mejora(MotorTraduccion::Basico));
        assert!(!MotorTraduccion::Basico.mejora(MotorTraduccion::Basico));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn el_motor_activo_es_el_elegido_si_esta_instalado_y_si_no_el_mejor() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let d = std::env::temp_dir().join(format!("ns-trad-modelos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let r = Rutas::bajo(&d).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), None);
        instalar(&r, IdAgregado::TraduccionBasica);
        assert_eq!(activo(&db, &r).unwrap(), Some(MotorTraduccion::Basico));
        // El amplio sin el básico no sirve; con él, se elige al instalarlo.
        instalar(&r, IdAgregado::TraduccionAmplia);
        al_instalar(&db, &r, IdAgregado::TraduccionAmplia).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), Some(MotorTraduccion::Amplio));
        elegir(&db, MotorTraduccion::Basico).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), Some(MotorTraduccion::Basico));
        // Elegido pero sin instalar: el mejor instalado.
        elegir(&db, MotorTraduccion::Madlad).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), Some(MotorTraduccion::Amplio));
        let _ = std::fs::remove_dir_all(&d);
    }
}
