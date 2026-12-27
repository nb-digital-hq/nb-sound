//! El sonido que se pone solo: uno para cada salida (los auriculares, el altavoz)
//! y otro para cada familia de géneros.
//!
//! Manda el género, luego la salida y, si ninguno tiene regla, el sonido que puso
//! la persona. Una regla solo se vuelve a poner cuando cambia cuál toca: lo que se
//! ajusta a mano mientras tanto se queda. Con Studio apagado no hacen nada.

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::control::{self, Sonido, SonidoBase};
use super::salida::{self, Salida, MAX_TEXTO};
use super::vivo::Mando;
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};
use crate::radio::perfiles::Familia;

/// Salidas con sonido propio como mucho.
pub const MAX_SALIDAS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum ClaseRegla {
    Salida,
    Genero,
}

impl ClaseRegla {
    const fn clave(self) -> &'static str {
        match self {
            Self::Salida => "salida",
            Self::Genero => "genero",
        }
    }
}

/// Qué sonido pone una regla: uno de fábrica, uno propio o, sin ninguno, el
/// original sin cambios.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct SonidoDeRegla {
    pub base: Option<SonidoBase>,
    #[ts(type = "number | null")]
    pub guardado: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Regla {
    pub clase: ClaseRegla,
    pub clave: String,
    /// El nombre de la salida; en un género, su clave.
    pub nombre: String,
    pub sonido: SonidoDeRegla,
}

/// Una salida que se puede preparar, esté conectada o no.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SalidaConocida {
    pub clave: String,
    pub nombre: String,
    pub conectada: bool,
}

/// Lo que se puso solo y lo que hace falta para enseñarlo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Automatico {
    pub regla: Regla,
    pub sonido: Sonido,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoReglas {
    /// Cota: [`MAX_SALIDAS`] y las familias de géneros.
    pub reglas: Vec<Regla>,
    /// Las claves de los géneros. Cota: las familias.
    pub generos: Vec<String>,
    pub salida: Option<Salida>,
    /// Las del equipo, las que tienen regla y las que ya se usaron. Cota: el doble
    /// de [`MAX_SALIDAS`] más las del equipo.
    pub salidas: Vec<SalidaConocida>,
    /// El género de lo que suena.
    pub genero: Option<String>,
    pub automatico: Option<Automatico>,
}

#[derive(Default)]
struct Dentro {
    pista: Option<i64>,
    genero: Option<&'static str>,
    salida: Option<Salida>,
    /// La regla que toca ahora, se haya cambiado a mano o no.
    toca: Option<Regla>,
    automatico: Option<Automatico>,
}

/// El servicio.
#[derive(Clone)]
pub struct Reglas {
    db: BaseDeDatos,
    mando: Arc<Mando>,
    dentro: Arc<Mutex<Dentro>>,
    pistas: Sender<Option<i64>>,
    aviso: Arc<dyn Fn() + Send + Sync>,
}

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la base de las reglas del sonido");
        NsError::StorageFailure
    })
}

impl Reglas {
    /// `aviso` suena cuando cambia el sonido puesto, la salida o el género.
    pub fn arrancar(
        db: BaseDeDatos,
        mando: Arc<Mando>,
        aviso: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (pistas, cola) = mpsc::channel();
        let yo = Self {
            db,
            mando,
            dentro: Arc::default(),
            pistas,
            aviso: Arc::new(aviso),
        };
        let mio = yo.clone();
        let hilo = std::thread::Builder::new().name("ns-reglas".into());
        let r = hilo.spawn(move || {
            while let Ok(mut pista) = cola.recv() {
                // De varios saltos seguidos solo cuenta el último.
                while let Ok(p) = cola.try_recv() {
                    pista = p;
                }
                #[cfg(not(target_os = "linux"))]
                mio.salida(super::salida::actual());
                mio.pista(pista);
            }
        });
        if let Err(error) = r {
            tracing::warn!(error = %error, "el sonido automático no arrancó");
        }
        yo
    }

    /// Empieza a saber por dónde suena. Aparte, para que las pruebas no dependan
    /// del equipo.
    pub fn vigilar_salida(&self) {
        #[cfg(target_os = "linux")]
        {
            let yo = self.clone();
            super::salida::vigilar(move |s| {
                yo.salida(Some(s));
                true
            });
        }
        #[cfg(not(target_os = "linux"))]
        let _ = self.pistas.send(None);
    }

    /// Lo que suena; se atiende en segundo plano y no espera a la base.
    pub fn suena(&self, pista: Option<i64>) {
        let mut d = self.dentro();
        if d.pista != pista {
            d.pista = pista;
            let _ = self.pistas.send(pista);
        }
    }

    fn dentro(&self) -> std::sync::MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn salida(&self, s: Option<Salida>) {
        let mut d = self.dentro();
        if d.salida == s {
            return;
        }
        d.salida.clone_from(&s);
        self.revisar(d, false);
        if let Some(s) = s {
            if let Err(e) = self.recordar(&s) {
                tracing::warn!(codigo = e.code(), "no se recordó la salida");
            }
        }
    }

    /// Apunta una salida usada: unos auriculares inalámbricos no están en la lista
    /// del equipo mientras no se conectan.
    fn recordar(&self, s: &Salida) -> NsResult<()> {
        let conn = self.db.conexion()?;
        bd(conn.execute(
            "INSERT INTO estudio_salidas (clave, nombre) VALUES (?1, ?2)
             ON CONFLICT (clave) DO UPDATE SET nombre = excluded.nombre,
                 vista_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![s.clave, s.nombre],
        ))?;
        bd(conn.execute(
            "DELETE FROM estudio_salidas WHERE clave NOT IN
                 (SELECT clave FROM estudio_salidas ORDER BY vista_en DESC LIMIT ?1)",
            [MAX_SALIDAS as i64],
        ))?;
        Ok(())
    }

    fn recordadas(&self) -> NsResult<Vec<Salida>> {
        let conn = self.db.conexion()?;
        let mut s = bd(conn
            .prepare("SELECT clave, nombre FROM estudio_salidas ORDER BY vista_en DESC LIMIT ?1"))?;
        let filas = bd(s.query_map([MAX_SALIDAS as i64], |f| {
            Ok(Salida {
                clave: f.get(0)?,
                nombre: f.get(1)?,
            })
        }))?;
        bd(filas.collect())
    }

    /// La puesta primero, luego las del equipo y al final las que no están.
    fn conocidas(
        &self,
        reglas: &[Regla],
        del_equipo: Vec<Salida>,
    ) -> NsResult<Vec<SalidaConocida>> {
        let puesta = self.dentro().salida.clone();
        let con_regla = reglas
            .iter()
            .filter(|r| r.clase == ClaseRegla::Salida)
            .map(|r| Salida {
                clave: r.clave.clone(),
                nombre: r.nombre.clone(),
            });
        let presentes = puesta.into_iter().chain(del_equipo).map(|s| (s, true));
        let ausentes = self.recordadas()?.into_iter().chain(con_regla);
        let mut y: Vec<SalidaConocida> = Vec::new();
        for (s, conectada) in presentes.chain(ausentes.map(|s| (s, false))) {
            if y.iter().all(|x| x.clave != s.clave) {
                y.push(SalidaConocida {
                    clave: s.clave,
                    nombre: s.nombre,
                    conectada,
                });
            }
        }
        Ok(y)
    }

    fn pista(&self, pista: Option<i64>) {
        // Una pausa o el final no cambian de sonido: espera a la siguiente.
        let Some(p) = pista else { return };
        let genero = self.genero_de(p).unwrap_or_default();
        let mut d = self.dentro();
        if d.genero == genero {
            return;
        }
        d.genero = genero;
        self.revisar(d, false);
    }

    fn genero_de(&self, pista: i64) -> NsResult<Option<&'static str>> {
        let conn = self.db.conexion()?;
        let f: Option<(Option<String>, Option<String>)> = bd(conn
            .query_row(
                "SELECT p.genero, a.etiquetas FROM pistas p
                 LEFT JOIN analisis_profundo a ON a.pista_id = p.id WHERE p.id = ?1",
                [pista],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .optional())?;
        let Some((escrito, etiquetas)) = f else {
            return Ok(None);
        };
        let familia = escrito.as_deref().and_then(Familia::de_texto).or_else(|| {
            let v: Vec<(String, f64)> = serde_json::from_str(etiquetas.as_deref()?).ok()?;
            let nombres: Vec<String> = v.into_iter().map(|e| e.0).collect();
            Familia::de_etiquetas(&nombres)
        });
        Ok(familia.map(Familia::clave))
    }

    fn que_toca(&self, d: &Dentro) -> NsResult<Option<Automatico>> {
        let elegido = control::leer(&self.db)?;
        if !elegido.encendido {
            return Ok(None);
        }
        let salida = d.salida.as_ref().map(|s| s.clave.as_str());
        for (clase, clave) in [(ClaseRegla::Genero, d.genero), (ClaseRegla::Salida, salida)] {
            let Some(clave) = clave else { continue };
            let Some(regla) = self.regla(clase, clave)? else {
                continue;
            };
            let Some(cadena) = control::cadena_de(&self.db, &regla.sonido)? else {
                continue;
            };
            let sonido = Sonido {
                encendido: true,
                cadena,
                base: regla.sonido.base,
                guardado: regla.sonido.guardado,
                igualar: elegido.igualar,
            };
            return Ok(Some(Automatico { regla, sonido }));
        }
        Ok(None)
    }

    /// Pone lo que toca si ha cambiado o si se `obliga`.
    fn revisar(&self, mut d: std::sync::MutexGuard<'_, Dentro>, obliga: bool) {
        match self.que_toca(&d) {
            Ok(nuevo) => {
                let regla = nuevo.as_ref().map(|a| a.regla.clone());
                if obliga || regla != d.toca {
                    match &nuevo {
                        Some(a) => control::aplicar(&self.mando, &a.sonido),
                        None => match control::leer(&self.db) {
                            Ok(s) => control::aplicar(&self.mando, &s),
                            Err(e) => tracing::warn!(codigo = e.code(), "no se leyó el sonido"),
                        },
                    }
                    d.toca = regla;
                    d.automatico = nuevo;
                }
            }
            Err(e) => tracing::warn!(codigo = e.code(), "no se revisó el sonido automático"),
        }
        drop(d);
        (self.aviso)();
    }

    fn regla(&self, clase: ClaseRegla, clave: &str) -> NsResult<Option<Regla>> {
        Ok(self
            .todas()?
            .into_iter()
            .find(|r| r.clase == clase && r.clave == clave))
    }

    fn todas(&self) -> NsResult<Vec<Regla>> {
        #[derive(Deserialize)]
        struct Datos {
            nombre: String,
            sonido: SonidoDeRegla,
        }
        let conn = self.db.conexion()?;
        let mut s = bd(conn.prepare(
            "SELECT clase, clave, datos FROM estudio_reglas ORDER BY clase, clave LIMIT 100",
        ))?;
        let filas = bd(s.query_map([], |f| {
            Ok((f.get::<_, String>(0)?, f.get(1)?, f.get::<_, String>(2)?))
        }))?;
        Ok(filas
            .filter_map(Result::ok)
            .filter_map(|(clase, clave, datos)| {
                let d: Datos = serde_json::from_str(&datos).ok()?;
                Some(Regla {
                    clase: if clase == "genero" {
                        ClaseRegla::Genero
                    } else {
                        ClaseRegla::Salida
                    },
                    clave,
                    nombre: d.nombre,
                    sonido: d.sonido,
                })
            })
            .collect())
    }

    /// # Errors
    ///
    /// [`NsError::StorageFailure`].
    pub fn estado(&self) -> NsResult<EstadoReglas> {
        let reglas = self.todas()?;
        let salidas = self.conocidas(&reglas, salida::todas())?;
        let d = self.dentro();
        Ok(EstadoReglas {
            reglas,
            generos: Familia::TODAS.iter().map(|f| f.clave().into()).collect(),
            salida: d.salida.clone(),
            salidas,
            genero: d.genero.map(Into::into),
            automatico: d.automatico.clone(),
        })
    }

    /// Fija el sonido de una salida conocida, esté puesta o no, o de un género, o lo quita con `None`.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] con un género que no existe, una salida que no se
    /// conoce o demasiadas; [`NsError::StorageFailure`].
    pub fn fijar(
        &self,
        clase: ClaseRegla,
        clave: &str,
        sonido: Option<SonidoDeRegla>,
    ) -> NsResult<()> {
        let Some(sonido) = sonido else {
            let conn = self.db.conexion()?;
            bd(conn.execute(
                "DELETE FROM estudio_reglas WHERE clase = ?1 AND clave = ?2",
                params![clase.clave(), clave],
            ))?;
            drop(conn);
            self.revisar(self.dentro(), true);
            return Ok(());
        };
        let nombre = match clase {
            ClaseRegla::Genero => Familia::TODAS
                .iter()
                .find(|f| f.clave() == clave)
                .map(|f| f.clave().to_owned()),
            ClaseRegla::Salida => self
                .conocidas(&self.todas()?, salida::todas())?
                .into_iter()
                .find(|s| s.clave == clave)
                .map(|s| s.nombre),
        }
        .filter(|n| n.chars().count() <= MAX_TEXTO)
        .ok_or(NsError::InvalidInput)?;
        if control::cadena_de(&self.db, &sonido)?.is_none() {
            return Err(NsError::InvalidInput);
        }
        let datos = serde_json::json!({ "nombre": nombre, "sonido": sonido }).to_string();
        let mut conn = self.db.conexion()?;
        let tx = db::transaccion_de_escritura(&mut conn)?;
        let n: i64 = bd(tx.query_row(
            "SELECT count(*) FROM estudio_reglas WHERE clase = 'salida' AND clave <> ?1",
            [clave],
            |f| f.get(0),
        ))?;
        if clase == ClaseRegla::Salida && n >= MAX_SALIDAS as i64 {
            return Err(NsError::InvalidInput);
        }
        bd(tx.execute(
            "INSERT INTO estudio_reglas (clase, clave, datos) VALUES (?1, ?2, ?3)
             ON CONFLICT (clase, clave) DO UPDATE SET datos = excluded.datos",
            params![clase.clave(), clave, datos],
        ))?;
        bd(tx.commit())?;
        drop(conn);
        self.revisar(self.dentro(), true);
        Ok(())
    }

    /// Pone y recuerda lo que eligió la persona. Si solo encendió, apagó o igualó
    /// el volumen, las reglas siguen mandando; si cambió el sonido, se queda el
    /// suyo hasta que toque otra regla.
    ///
    /// # Errors
    ///
    /// Los de [`control::poner`].
    pub fn poner(&self, s: Sonido) -> NsResult<()> {
        let antes = control::leer(&self.db)?;
        let mismo = antes.cadena == s.cadena.clone().saneada();
        control::poner(&self.db, &self.mando, s)?;
        let mut d = self.dentro();
        if mismo {
            self.revisar(d, true);
        } else {
            d.automatico = None;
        }
        Ok(())
    }

    /// Un sonido propio ha cambiado o ya no está.
    pub fn guardados_cambiaron(&self) {
        let d = self.dentro();
        if d.automatico.is_some() {
            self.revisar(d, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(nombre: &str) -> (std::path::PathBuf, Reglas) {
        let dir = std::env::temp_dir().join(format!("ns-reglas-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = BaseDeDatos::abrir(&dir.join("a.sqlite")).unwrap();
        let r = Reglas::arrancar(db, Arc::default(), || {});
        r.poner(Sonido {
            encendido: true,
            ..Sonido::default()
        })
        .unwrap();
        (dir, r)
    }

    fn salida(clave: &str) -> Option<Salida> {
        Some(Salida {
            clave: clave.into(),
            nombre: clave.to_uppercase(),
        })
    }

    fn de(base: SonidoBase) -> Option<SonidoDeRegla> {
        Some(SonidoDeRegla {
            base: Some(base),
            guardado: None,
        })
    }

    fn base_puesta(r: &Reglas) -> Option<SonidoBase> {
        r.estado().unwrap().automatico.and_then(|a| a.sonido.base)
    }

    #[test]
    fn manda_el_genero_luego_la_salida_y_luego_la_persona() {
        let (dir, r) = con("orden");
        r.salida(salida("cascos"));
        r.fijar(ClaseRegla::Salida, "cascos", de(SonidoBase::Auriculares))
            .unwrap();
        assert_eq!(base_puesta(&r), Some(SonidoBase::Auriculares));
        r.fijar(ClaseRegla::Genero, "rock", de(SonidoBase::Fiesta))
            .unwrap();
        assert_eq!(base_puesta(&r), Some(SonidoBase::Auriculares));
        r.dentro().genero = Some("rock");
        r.revisar(r.dentro(), false);
        assert_eq!(base_puesta(&r), Some(SonidoBase::Fiesta));
        r.dentro().genero = None;
        r.salida(salida("altavoz"));
        assert_eq!(base_puesta(&r), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_salida_ya_vista_se_prepara_sin_estar_conectada() {
        let (dir, r) = con("lejos");
        r.salida(salida("cascos"));
        r.salida(salida("altavoz"));
        let s = r.conocidas(
            &[],
            vec![salida("altavoz").unwrap(), salida("hdmi").unwrap()],
        );
        let s: Vec<_> = s
            .unwrap()
            .into_iter()
            .map(|s| (s.clave, s.conectada))
            .collect();
        assert_eq!(
            s,
            [
                ("altavoz".to_owned(), true),
                ("hdmi".to_owned(), true),
                ("cascos".to_owned(), false)
            ]
        );
        r.fijar(ClaseRegla::Salida, "cascos", de(SonidoBase::Auriculares))
            .unwrap();
        assert_eq!(base_puesta(&r), None, "suena por otra");
        r.salida(salida("cascos"));
        assert_eq!(base_puesta(&r), Some(SonidoBase::Auriculares));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lo_ajustado_a_mano_se_queda_hasta_que_toque_otra_regla() {
        let (dir, r) = con("mano");
        r.salida(salida("a"));
        r.fijar(ClaseRegla::Salida, "a", de(SonidoBase::Noche))
            .unwrap();
        let mio = Sonido {
            encendido: true,
            cadena: SonidoBase::Calido.cadena(),
            ..Sonido::default()
        };
        r.poner(mio.clone()).unwrap();
        assert_eq!(base_puesta(&r), None);
        r.revisar(r.dentro(), false);
        assert_eq!(base_puesta(&r), None, "la misma regla no lo pisa");
        r.salida(salida("b"));
        r.salida(salida("a"));
        assert_eq!(base_puesta(&r), Some(SonidoBase::Noche));
        // Apagar lo apaga todo; encender devuelve la regla.
        r.poner(Sonido {
            encendido: false,
            ..mio.clone()
        })
        .unwrap();
        assert_eq!(base_puesta(&r), None);
        r.poner(mio).unwrap();
        assert_eq!(base_puesta(&r), Some(SonidoBase::Noche));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn solo_admite_generos_y_salidas_que_existen() {
        let (dir, r) = con("validar");
        let x = de(SonidoBase::Noche);
        assert!(r.fijar(ClaseRegla::Genero, "inventado", x.clone()).is_err());
        assert!(r.fijar(ClaseRegla::Salida, "nunca vista", x).is_err());
        let borrado = Some(SonidoDeRegla {
            base: None,
            guardado: Some(99),
        });
        assert!(r.fijar(ClaseRegla::Genero, "pop", borrado).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn el_genero_sale_de_la_cancion_que_suena() {
        let (dir, r) = con("genero");
        r.db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, ruta, titulo, duracion_seg, estado, genero)
                 VALUES (1, 'a', 'a', 60, 'biblioteca', 'Salsa'), (2, 'b', 'b', 60, 'biblioteca', NULL);",
            )
            .unwrap();
        assert_eq!(r.genero_de(1).unwrap(), Some("latina"));
        assert_eq!(r.genero_de(2).unwrap(), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
