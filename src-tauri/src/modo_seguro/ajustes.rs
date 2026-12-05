//! Los ajustes del Modo seguro y del karaoke en la reproducción.
//!
//! Viven en `preferencias` como JSON (claves `modo_seguro` y `karaoke`). Lo que
//! llega de la interfaz se valida aquí y no se guarda a ciegas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Categoria, Region};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Cómo se tapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum EfectoSeguro {
    Silencio,
    Atenuar,
    Pitido,
}

/// Qué hacer con una canción que no tiene lo necesario para filtrarse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum SinPreparar {
    /// Pasar a la siguiente. Es lo de fábrica: no suena nada sin filtrar.
    Omitir,
    /// Sonar el original, diciendo claramente que no está filtrada.
    OriginalConAviso,
    /// Pausar y preparar su letra; sigue sola cuando esté.
    PausarYPreparar,
}

/// Qué hacer con una canción sin instrumental cuando el karaoke está activo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum SinInstrumental {
    /// Sonar el original; el karaoke sigue activo para las siguientes.
    Original,
    Omitir,
    PausarYPreparar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct AjustesModoSeguro {
    /// Cota: las siete categorías, como mucho.
    pub categorias: Vec<Categoria>,
    /// Palabras o expresiones propias. Cota: [`MAX_EXPRESIONES`].
    pub propias: Vec<String>,
    /// Lo que no se tapa nunca. Cota: [`MAX_EXPRESIONES`].
    pub excepciones: Vec<String>,
    pub efecto: EfectoSeguro,
    /// Al atenuar, cuánto baja, en dB (de -6 a -40).
    pub atenuacion_db: f32,
    /// Con el karaoke sonando, tapar también el instrumental (por si quedan
    /// restos de voz).
    pub estricto_sobre_instrumental: bool,
    /// Si hay instrumental preparado, sonarlo en lugar de tapar con silencio.
    pub usar_instrumental: bool,
    /// Si una palabra no tiene tiempo pero su línea sí, tapar la línea entera.
    pub linea_completa: bool,
    pub sin_preparar: SinPreparar,
    /// Recordar el modo persistente al cerrar la aplicación.
    pub recordar: bool,
    /// Tapar también las palabras suaves de las categorías elegidas.
    pub suaves: bool,
    /// Los paquetes de jerga regional. Cota: las doce regiones, como mucho.
    pub regiones: Vec<Region>,
    /// Ocultar también en la vista de letras las palabras que se tapan.
    pub ocultar_en_letras: bool,
}

pub const MAX_EXPRESIONES: usize = 500;
pub const MAX_LARGO_EXPRESION: usize = 80;

impl Default for AjustesModoSeguro {
    fn default() -> Self {
        Self {
            categorias: vec![Categoria::Groserias, Categoria::Insultos, Categoria::Sexual],
            propias: Vec::new(),
            excepciones: Vec::new(),
            efecto: EfectoSeguro::Silencio,
            atenuacion_db: -24.0,
            estricto_sobre_instrumental: true,
            usar_instrumental: false,
            linea_completa: true,
            sin_preparar: SinPreparar::Omitir,
            recordar: true,
            suaves: false,
            regiones: Vec::new(),
            ocultar_en_letras: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct AjustesKaraoke {
    pub sin_instrumental: SinInstrumental,
    /// Recordar el modo persistente al cerrar la aplicación.
    pub recordar: bool,
    /// Duración del paso entre original e instrumental, en milisegundos (de 20 a
    /// 300; por debajo de 20 se oye un clic).
    pub transicion_ms: u32,
}

impl Default for AjustesKaraoke {
    fn default() -> Self {
        Self {
            sin_instrumental: SinInstrumental::Original,
            recordar: true,
            transicion_ms: 30,
        }
    }
}

fn limpiar_lista(v: &mut Vec<String>) {
    for s in v.iter_mut() {
        *s = s.trim().chars().take(MAX_LARGO_EXPRESION).collect();
    }
    v.retain(|s| !s.is_empty());
    v.sort();
    v.dedup();
    v.truncate(MAX_EXPRESIONES);
}

impl AjustesModoSeguro {
    /// Lo deja dentro de sus límites.
    #[must_use]
    pub fn validado(mut self) -> Self {
        self.categorias.retain(|c| *c != Categoria::Personalizada);
        self.categorias.sort_by_key(|c| *c as u8);
        self.categorias.dedup();
        if !self.propias.is_empty() {
            self.categorias.push(Categoria::Personalizada);
        }
        self.regiones.sort();
        self.regiones.dedup();
        limpiar_lista(&mut self.propias);
        limpiar_lista(&mut self.excepciones);
        if !self.atenuacion_db.is_finite() {
            self.atenuacion_db = -24.0;
        }
        self.atenuacion_db = self.atenuacion_db.clamp(-40.0, -6.0);
        self
    }
}

impl AjustesKaraoke {
    #[must_use]
    pub fn validado(mut self) -> Self {
        self.transicion_ms = self.transicion_ms.clamp(20, 300);
        self
    }
}

pub const CLAVE_SEGURO: &str = "modo_seguro";
pub const CLAVE_KARAOKE: &str = "karaoke";

fn leer<T: for<'de> Deserialize<'de> + Default>(db: &BaseDeDatos, clave: &str) -> NsResult<T> {
    let conn = db.conexion()?;
    Ok(crate::preferencias::leer(&conn, clave)?
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default())
}

fn escribir<T: Serialize>(db: &BaseDeDatos, clave: &str, v: &T) -> NsResult<()> {
    let json = serde_json::to_string(v).map_err(|_| NsError::Internal)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        rusqlite::params![clave, json],
    )
    .map_err(|_| NsError::StorageFailure)?;
    tx.commit().map_err(|_| NsError::StorageFailure)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn leer_seguro(db: &BaseDeDatos) -> NsResult<AjustesModoSeguro> {
    leer::<AjustesModoSeguro>(db, CLAVE_SEGURO).map(AjustesModoSeguro::validado)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn guardar_seguro(db: &BaseDeDatos, a: AjustesModoSeguro) -> NsResult<AjustesModoSeguro> {
    let a = a.validado();
    escribir(db, CLAVE_SEGURO, &a)?;
    Ok(a)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la consulta falla.
pub fn leer_karaoke(db: &BaseDeDatos) -> NsResult<AjustesKaraoke> {
    leer::<AjustesKaraoke>(db, CLAVE_KARAOKE).map(AjustesKaraoke::validado)
}

/// # Errors
///
/// [`NsError::StorageFailure`] si la escritura falla.
pub fn guardar_karaoke(db: &BaseDeDatos, a: AjustesKaraoke) -> NsResult<AjustesKaraoke> {
    let a = a.validado();
    escribir(db, CLAVE_KARAOKE, &a)?;
    Ok(a)
}

/// Los tres estados de los controles de la barra, como el de repetición.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum EstadoModo {
    #[default]
    Desactivado,
    /// Solo la canción que suena: al cambiar de canción, se apaga.
    Cancion,
    /// Esta y las siguientes.
    Persistente,
}

impl EstadoModo {
    /// La siguiente pulsación: 0 → 1 → 2 → 0.
    #[must_use]
    pub fn siguiente(self) -> Self {
        match self {
            Self::Desactivado => Self::Cancion,
            Self::Cancion => Self::Persistente,
            Self::Persistente => Self::Desactivado,
        }
    }

    #[must_use]
    pub fn activo(self) -> bool {
        self != Self::Desactivado
    }

    /// Al cambiar de canción de verdad.
    #[must_use]
    pub fn al_cambiar_de_cancion(self) -> Self {
        match self {
            Self::Cancion => Self::Desactivado,
            otro => otro,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tres_pulsaciones_vuelven_a_desactivado() {
        let mut e = EstadoModo::default();
        let mut vistos = vec![e];
        for _ in 0..3 {
            e = e.siguiente();
            vistos.push(e);
        }
        assert_eq!(
            vistos,
            [
                EstadoModo::Desactivado,
                EstadoModo::Cancion,
                EstadoModo::Persistente,
                EstadoModo::Desactivado
            ]
        );
    }

    #[test]
    fn solo_la_cancion_actual_se_apaga_al_cambiar_y_la_persistente_sigue() {
        assert_eq!(
            EstadoModo::Cancion.al_cambiar_de_cancion(),
            EstadoModo::Desactivado
        );
        assert_eq!(
            EstadoModo::Persistente.al_cambiar_de_cancion(),
            EstadoModo::Persistente
        );
    }

    #[test]
    fn los_ajustes_se_validan_y_sobreviven_al_guardado() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = AjustesModoSeguro {
            propias: vec!["  mi ex ".into(), "mi ex".into(), String::new()],
            atenuacion_db: -200.0,
            categorias: vec![
                Categoria::Drogas,
                Categoria::Drogas,
                Categoria::Personalizada,
            ],
            ..Default::default()
        };
        let g = guardar_seguro(&db, a).unwrap();
        assert_eq!(g.propias, ["mi ex"]);
        assert_eq!(g.atenuacion_db, -40.0);
        assert_eq!(g.categorias, [Categoria::Drogas, Categoria::Personalizada]);
        assert_eq!(leer_seguro(&db).unwrap(), g);
        assert_eq!(leer_karaoke(&db).unwrap(), AjustesKaraoke::default());
    }

    #[test]
    fn de_fabrica_es_conservador() {
        let a = AjustesModoSeguro::default();
        assert_eq!(
            a.sin_preparar,
            SinPreparar::Omitir,
            "no suena nada sin filtrar como si lo estuviera"
        );
        assert!(a.estricto_sobre_instrumental);
        assert_eq!(
            AjustesKaraoke::default().sin_instrumental,
            SinInstrumental::Original
        );
    }
}
