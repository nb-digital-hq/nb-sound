//! Los cuatro modelos de Whisper y cuál está activo.
//!
//! Se pueden tener varios instalados, pero solo uno prepara letras: el que la
//! persona elige en Ajustes. Cambiar de modelo no regenera nada; lo preparado
//! dice con qué modelo se hizo y la consola permite regenerarlo con el activo.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agregados::{self, IdAgregado};
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum ModeloWhisper {
    Tiny,
    Base,
    Small,
    Medium,
    LargeV3Turbo,
}

impl ModeloWhisper {
    pub const TODOS: [Self; 5] = [
        Self::Tiny,
        Self::Base,
        Self::Small,
        Self::Medium,
        Self::LargeV3Turbo,
    ];

    #[must_use]
    pub fn agregado(self) -> IdAgregado {
        match self {
            Self::Tiny => IdAgregado::WhisperTiny,
            Self::Base => IdAgregado::WhisperBase,
            Self::Small => IdAgregado::WhisperSmall,
            Self::Medium => IdAgregado::WhisperMedium,
            Self::LargeV3Turbo => IdAgregado::WhisperLargeV3Turbo,
        }
    }

    #[must_use]
    pub fn clave(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::Base => "base",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::LargeV3Turbo => "large-v3-turbo",
        }
    }

    #[must_use]
    pub fn desde_clave(c: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|m| m.clave() == c)
    }

    #[must_use]
    pub fn desde_agregado(id: IdAgregado) -> Option<Self> {
        Self::TODOS.into_iter().find(|m| m.agregado() == id)
    }

    /// La versión de los archivos del modelo, para guardarla con lo preparado.
    #[must_use]
    pub fn version(self) -> &'static str {
        agregados::entrada(self.agregado()).map_or("?", |e| e.version)
    }

    /// Los hilos para inferir: una fracción del equipo, como el karaoke, para no
    /// competir con la reproducción ni con la interfaz. Los modelos pequeños son
    /// tan rápidos que con menos hilos van sobrados.
    #[must_use]
    pub fn hilos(self) -> usize {
        match self {
            Self::Tiny | Self::Base => crate::onnx::hilos_de_fondo(4),
            Self::Small | Self::Medium | Self::LargeV3Turbo => crate::onnx::hilos_de_fondo(2),
        }
    }
}

/// La clave de preferencias del modelo elegido.
pub const PREFERENCIA: &str = "letras_modelo";

/// El modelo elegido, esté o no instalado.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn elegido(db: &BaseDeDatos) -> NsResult<Option<ModeloWhisper>> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, PREFERENCIA)?
        .and_then(|v| v.as_str().and_then(ModeloWhisper::desde_clave)))
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn elegir(db: &BaseDeDatos, modelo: Option<ModeloWhisper>) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    match modelo {
        Some(m) => tx.execute(
            "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
             ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
                 actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            rusqlite::params![PREFERENCIA, format!("\"{}\"", m.clave())],
        ),
        None => tx.execute("DELETE FROM preferencias WHERE clave = ?1", [PREFERENCIA]),
    }
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// El modelo activo: el elegido, si está instalado. Sin elección, ninguno: la
/// persona decide cuál usar (Ajustes lo elige solo al instalar el primero).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn activo(db: &BaseDeDatos, rutas: &Rutas) -> NsResult<Option<(ModeloWhisper, PathBuf)>> {
    Ok(elegido(db)?
        .filter(|m| agregados::instalado(rutas, m.agregado()).is_some())
        .map(|m| (m, agregados::carpeta(rutas, m.agregado()))))
}

/// Tras instalar un modelo: si no había ninguno elegido, el recién instalado
/// pasa a serlo. Elegir a mano luego manda.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn al_instalar(db: &BaseDeDatos, rutas: &Rutas, id: IdAgregado) -> NsResult<()> {
    let Some(m) = ModeloWhisper::desde_agregado(id) else {
        return Ok(());
    };
    if activo(db, rutas)?.is_none() {
        elegir(db, Some(m))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_hay_un_modelo_activo_y_debe_estar_instalado() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let d = std::env::temp_dir().join(format!("ns-modelos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let r = Rutas::bajo(&d).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), None);
        elegir(&db, Some(ModeloWhisper::Small)).unwrap();
        assert_eq!(elegido(&db).unwrap(), Some(ModeloWhisper::Small));
        assert_eq!(activo(&db, &r).unwrap(), None, "elegido pero sin instalar");
        // Instalar dos: el primero se elige solo si no había uno activo.
        for m in [ModeloWhisper::Tiny, ModeloWhisper::Base] {
            let c = agregados::carpeta(&r, m.agregado());
            std::fs::create_dir_all(&c).unwrap();
            std::fs::write(c.join("agregado.json"), r#"{"version":"1"}"#).unwrap();
            al_instalar(&db, &r, m.agregado()).unwrap();
        }
        assert_eq!(
            activo(&db, &r).unwrap().map(|x| x.0),
            Some(ModeloWhisper::Tiny)
        );
        elegir(&db, Some(ModeloWhisper::Base)).unwrap();
        assert_eq!(
            activo(&db, &r).unwrap().map(|x| x.0),
            Some(ModeloWhisper::Base)
        );
        // Quitar el activo lo deja sin modelo, no salta a otro por su cuenta.
        agregados::quitar(&r, ModeloWhisper::Base.agregado()).unwrap();
        assert_eq!(activo(&db, &r).unwrap(), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
