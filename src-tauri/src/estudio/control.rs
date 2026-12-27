//! Lo que se ajusta de Studio en directo: el sonido puesto, los de fábrica, los
//! propios y los medidores.

use rusqlite::{params, OptionalExtension};
use rustfft::num_complex::Complex32;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cadena::{BandaEq, Cadena, ModoEspacio, TipoBanda, TipoSala, MAX_BANDAS};
use super::receta::Receta;
use super::vivo::{Mando, VENTANA};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Sonidos y recetas propios como mucho, de cada tipo.
pub const MAX_GUARDADOS: usize = 200;
/// Barras del espectro.
pub const BARRAS: usize = 64;

const CLAVE: &str = "estudio_sonido";

fn bd<T>(r: rusqlite::Result<T>) -> NsResult<T> {
    r.map_err(|error| {
        tracing::error!(error = %error, "falló la base del estudio");
        NsError::StorageFailure
    })
}

/// Los ajustes del sonido de una regla; `None` si era uno propio que ya no está.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn cadena_de(db: &BaseDeDatos, s: &super::reglas::SonidoDeRegla) -> NsResult<Option<Cadena>> {
    let Some(id) = s.guardado else {
        return Ok(Some(s.base.map(SonidoBase::cadena).unwrap_or_default()));
    };
    let conn = db.conexion()?;
    let datos: Option<String> = bd(conn
        .query_row(
            "SELECT datos FROM estudio_guardados WHERE id = ?1 AND tipo = 'sonido'",
            [id],
            |f| f.get(0),
        )
        .optional())?;
    Ok(datos
        .and_then(|d| serde_json::from_str::<Cadena>(&d).ok())
        .map(Cadena::saneada))
}

/// Los sonidos de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum SonidoBase {
    Brillante,
    GravesProfundos,
    VozCercana,
    AltavocesEnAuriculares,
    Auriculares,
    Noche,
    Fiesta,
    AltavocesPequenos,
    Concierto,
    Calido,
}

impl SonidoBase {
    pub const TODOS: [Self; 10] = [
        Self::Brillante,
        Self::GravesProfundos,
        Self::VozCercana,
        Self::Auriculares,
        Self::AltavocesEnAuriculares,
        Self::AltavocesPequenos,
        Self::Fiesta,
        Self::Noche,
        Self::Concierto,
        Self::Calido,
    ];

    #[must_use]
    pub fn cadena(self) -> Cadena {
        let b = |tipo, hz, db, q| BandaEq {
            tipo,
            hz,
            db,
            q,
            activa: true,
        };
        let c = Cadena::default();
        match self {
            Self::Brillante => Cadena {
                claridad: 0.45,
                graves: 0.25,
                pegada: 0.2,
                anchura: 1.15,
                entrada_db: -2.0,
                ..c
            },
            Self::GravesProfundos => Cadena {
                graves: 0.75,
                pegada: 0.2,
                entrada_db: -3.0,
                bandas: vec![b(TipoBanda::Campana, 280.0, -1.5, 0.9)],
                ..c
            },
            Self::VozCercana => Cadena {
                claridad: 0.2,
                pegada: 0.3,
                anchura: 0.9,
                entrada_db: -1.5,
                bandas: vec![
                    b(TipoBanda::EstanteBajo, 140.0, -2.0, 0.7),
                    b(TipoBanda::Campana, 2600.0, 3.0, 0.9),
                ],
                ..c
            },
            Self::Auriculares => Cadena {
                espacio: ModoEspacio::Cruzado,
                espacio_cantidad: 0.8,
                graves: 0.2,
                claridad: 0.2,
                ..c
            },
            Self::AltavocesEnAuriculares => Cadena {
                espacio: ModoEspacio::Altavoces,
                sala: TipoSala::Estudio,
                ambiente: 0.12,
                graves: 0.25,
                claridad: 0.15,
                ..c
            },
            Self::AltavocesPequenos => Cadena {
                graves: 0.6,
                claridad: 0.3,
                pegada: 0.5,
                anchura: 1.3,
                entrada_db: -3.0,
                bandas: vec![b(TipoBanda::PasoAlto, 70.0, 0.0, 0.7)],
                ..c
            },
            Self::Fiesta => Cadena {
                graves: 0.55,
                claridad: 0.35,
                pegada: 0.6,
                anchura: 1.2,
                entrada_db: -2.0,
                ..c
            },
            Self::Noche => Cadena {
                pegada: 0.8,
                entrada_db: -6.0,
                bandas: vec![
                    b(TipoBanda::EstanteBajo, 120.0, -4.0, 0.7),
                    b(TipoBanda::EstanteAlto, 8000.0, -2.0, 0.7),
                ],
                ..c
            },
            Self::Concierto => Cadena {
                sala: TipoSala::Teatro,
                ambiente: 0.3,
                anchura: 1.25,
                graves: 0.3,
                entrada_db: -1.5,
                ..c
            },
            Self::Calido => Cadena {
                cinta: 0.3,
                bandas: vec![
                    b(TipoBanda::EstanteBajo, 200.0, 1.5, 0.7),
                    b(TipoBanda::EstanteAlto, 7000.0, -2.0, 0.7),
                ],
                ..c
            },
        }
    }
}

/// El sonido puesto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct Sonido {
    pub encendido: bool,
    pub cadena: Cadena,
    /// El sonido de fábrica del que salió, si no se ha tocado.
    pub base: Option<SonidoBase>,
    /// El sonido propio del que salió, si no se ha tocado.
    #[ts(type = "number | null")]
    pub guardado: Option<i64>,
    /// Al comparar, el volumen se iguala con el original: más fuerte siempre
    /// parece mejor.
    pub igualar: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Guardado<T: TS> {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub datos: T,
}

/// Un sonido de fábrica con sus ajustes.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SonidoDeFabrica {
    pub base: SonidoBase,
    pub cadena: Cadena,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoEstudio {
    pub sonido: Sonido,
    /// Cota: los diez.
    pub fabrica: Vec<SonidoDeFabrica>,
    /// Cota: [`MAX_GUARDADOS`].
    pub sonidos: Vec<Guardado<Cadena>>,
    /// Cota: [`MAX_GUARDADOS`].
    pub recetas: Vec<Guardado<Receta>>,
}

/// Lo que marcan los medidores ahora mismo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Medidores {
    /// Sonoridad de los últimos 400 ms; `None` en silencio.
    pub lufs: Option<f32>,
    /// El pico más alto, en dBFS.
    pub pico_db: f32,
    /// En decibelios, de 20 Hz a 20 kHz por octavas. Cota: [`BARRAS`].
    pub espectro: Vec<f32>,
}

/// El sonido guardado.
///
/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn leer(db: &BaseDeDatos) -> NsResult<Sonido> {
    let conn = db.conexion()?;
    let v: Option<String> = bd(conn
        .query_row(
            "SELECT valor FROM preferencias WHERE clave = ?1",
            [CLAVE],
            |f| f.get(0),
        )
        .optional())?;
    let mut s: Sonido = v
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default();
    s.cadena = s.cadena.saneada();
    Ok(s)
}

/// Pone un sonido y lo recuerda.
///
/// # Errors
///
/// [`NsError::InvalidInput`] con demasiadas bandas o si se enciende con el
/// ecualizador de diez bandas puesto; [`NsError::StorageFailure`].
pub fn poner(db: &BaseDeDatos, mando: &Mando, mut s: Sonido) -> NsResult<()> {
    if s.cadena.bandas.len() > MAX_BANDAS || (s.encendido && mando.hay_sencillo()) {
        return Err(NsError::InvalidInput);
    }
    s.cadena = s.cadena.saneada();
    aplicar(mando, &s);
    let texto = serde_json::to_string(&s).map_err(|_| NsError::Internal)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor,
             actualizada_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![CLAVE, texto],
    ))?;
    bd(tx.commit())
}

pub fn aplicar(mando: &Mando, s: &Sonido) {
    mando.fijar(s.cadena.clone());
    mando.igualar(s.igualar);
    mando.encender(s.encendido);
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn estado(db: &BaseDeDatos) -> NsResult<EstadoEstudio> {
    Ok(EstadoEstudio {
        sonido: leer(db)?,
        fabrica: SonidoBase::TODOS
            .into_iter()
            .map(|base| SonidoDeFabrica {
                base,
                cadena: base.cadena(),
            })
            .collect(),
        sonidos: guardados(db, "sonido")?,
        recetas: guardados(db, "receta")?,
    })
}

fn guardados<T: TS + serde::de::DeserializeOwned>(
    db: &BaseDeDatos,
    tipo: &str,
) -> NsResult<Vec<Guardado<T>>> {
    let conn = db.conexion()?;
    let mut s = bd(conn.prepare(
        "SELECT id, nombre, datos FROM estudio_guardados WHERE tipo = ?1
         ORDER BY nombre COLLATE NOCASE LIMIT ?2",
    ))?;
    let filas = bd(s.query_map(params![tipo, MAX_GUARDADOS as i64], |f| {
        Ok((f.get(0)?, f.get(1)?, f.get::<_, String>(2)?))
    }))?;
    Ok(filas
        .filter_map(Result::ok)
        .filter_map(|(id, nombre, d)| {
            Some(Guardado {
                id,
                nombre,
                datos: serde_json::from_str(&d).ok()?,
            })
        })
        .collect())
}

/// Lo que se puede guardar con nombre.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", tag = "tipo", content = "datos")]
pub enum Guardable {
    Sonido(Cadena),
    Receta(Box<Receta>),
}

/// Guarda con nombre; si ya hay uno del mismo tipo que se llama igual, lo
/// sustituye. Devuelve su identificador.
///
/// # Errors
///
/// [`NsError::InvalidInput`] sin nombre, con uno demasiado largo o con
/// demasiados guardados; [`NsError::StorageFailure`].
pub fn guardar(db: &BaseDeDatos, nombre: &str, g: Guardable) -> NsResult<i64> {
    let nombre = nombre.trim();
    if nombre.is_empty() || nombre.chars().count() > 60 {
        return Err(NsError::InvalidInput);
    }
    let (tipo, datos) = match g {
        Guardable::Sonido(c) => ("sonido", serde_json::to_string(&c.saneada())),
        Guardable::Receta(r) => ("receta", serde_json::to_string(&r.saneada())),
    };
    let datos = datos.map_err(|_| NsError::Internal)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let n: i64 = bd(tx.query_row(
        "SELECT count(*) FROM estudio_guardados WHERE tipo = ?1 AND nombre <> ?2",
        params![tipo, nombre],
        |f| f.get(0),
    ))?;
    if n >= MAX_GUARDADOS as i64 {
        return Err(NsError::InvalidInput);
    }
    let id = bd(tx.query_row(
        "INSERT INTO estudio_guardados (tipo, nombre, datos) VALUES (?1, ?2, ?3)
         ON CONFLICT (tipo, nombre) DO UPDATE SET datos = excluded.datos RETURNING id",
        params![tipo, nombre, datos],
        |f| f.get(0),
    ))?;
    bd(tx.commit())?;
    Ok(id)
}

/// # Errors
///
/// [`NsError::StorageFailure`].
pub fn olvidar(db: &BaseDeDatos, id: i64) -> NsResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    // Las reglas que lo usaban se van con él.
    bd(tx.execute(
        "DELETE FROM estudio_reglas WHERE json_extract(datos, '$.sonido.guardado') = ?1",
        [id],
    ))?;
    bd(tx.execute("DELETE FROM estudio_guardados WHERE id = ?1", [id]))?;
    bd(tx.commit())
}

/// Las bandas de una corrección de auriculares en el formato de texto que usan
/// los ecualizadores paramétricos (`Filter 1: ON PK Fc 105 Hz Gain -3.2 dB Q
/// 0.70`). El archivo lo trae la persona: NB Sound no reparte mediciones ajenas.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si no hay ninguna banda que se entienda.
pub fn correccion(texto: &str) -> NsResult<(f32, Vec<BandaEq>)> {
    let mut preamp = 0.0;
    let mut bandas = Vec::new();
    for linea in texto.lines().take(400) {
        let p: Vec<&str> = linea.split_whitespace().collect();
        let tras = |clave: &str| -> Option<f32> {
            let i = p.iter().position(|x| x.eq_ignore_ascii_case(clave))?;
            p.get(i + 1)?.replace(',', ".").parse().ok()
        };
        if linea.trim_start().to_lowercase().starts_with("preamp") {
            preamp = p
                .iter()
                .find_map(|x| x.parse::<f32>().ok())
                .unwrap_or_default();
            continue;
        }
        if !linea.trim_start().to_lowercase().starts_with("filter") {
            continue;
        }
        let Some(i) = p.iter().position(|x| *x == "ON" || *x == "OFF") else {
            continue;
        };
        let tipo = match p.get(i + 1).copied() {
            Some("PK" | "PEQ") => TipoBanda::Campana,
            Some("LS" | "LSC" | "LSQ") => TipoBanda::EstanteBajo,
            Some("HS" | "HSC" | "HSQ") => TipoBanda::EstanteAlto,
            Some("LP" | "LPQ") => TipoBanda::PasoBajo,
            Some("HP" | "HPQ") => TipoBanda::PasoAlto,
            Some("NO") => TipoBanda::Ranura,
            _ => continue,
        };
        let Some(hz) = tras("Fc") else { continue };
        if bandas.len() < MAX_BANDAS {
            bandas.push(BandaEq {
                tipo,
                hz,
                db: tras("Gain").unwrap_or(0.0),
                q: tras("Q").unwrap_or(0.707),
                activa: p[i] == "ON",
            });
        }
    }
    if bandas.is_empty() {
        return Err(NsError::InvalidInput);
    }
    let c = Cadena {
        entrada_db: preamp,
        bandas,
        ..Cadena::default()
    }
    .saneada();
    Ok((c.entrada_db, c.bandas))
}

/// Mide lo último que sonó.
#[must_use]
pub fn medir(mando: &Mando) -> Medidores {
    let (izq, der) = mando.ventana();
    let tasa = mando.tasa().max(8000);
    let pico = izq.iter().chain(&der).fold(0.0f32, |m, v| m.max(v.abs()));
    let lufs = (|| {
        let mut e = ebur128::EbuR128::new(2, tasa, ebur128::Mode::M).ok()?;
        e.add_frames_planar_f32(&[&izq, &der]).ok()?;
        let l = e.loudness_momentary().ok()?;
        (l.is_finite() && l > -70.0).then_some(l as f32)
    })();
    Medidores {
        lufs,
        pico_db: super::filtros::a_db(pico).max(-90.0),
        espectro: espectro(&izq, &der, tasa),
    }
}

/// Puntos de la transformada: 93 ms a 44,1 kHz.
const PUNTOS: usize = 4096;

fn espectro(izq: &[f32], der: &[f32], tasa: u32) -> Vec<f32> {
    let desde = VENTANA - PUNTOS;
    let mut x: Vec<Complex32> = (0..PUNTOS)
        .map(|i| {
            let w = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / PUNTOS as f32).cos();
            Complex32::new((izq[desde + i] + der[desde + i]) * 0.5 * w, 0.0)
        })
        .collect();
    rustfft::FftPlanner::new()
        .plan_fft_forward(PUNTOS)
        .process(&mut x);
    let hz = tasa as f32 / PUNTOS as f32;
    let borde = |i: usize| 20.0 * 1000f32.powf(i as f32 / BARRAS as f32);
    (0..BARRAS)
        .map(|i| {
            let a = ((borde(i) / hz).round() as usize).clamp(1, PUNTOS / 2 - 1);
            let b = ((borde(i + 1) / hz).round() as usize).clamp(a + 1, PUNTOS / 2);
            // En los graves caben varias barras en un punto: se reparte entre los dos
            // vecinos y no salen escalones.
            let centro = (borde(i) * borde(i + 1)).sqrt() / hz;
            let j = (centro as usize).clamp(1, PUNTOS / 2 - 2);
            let r = (centro - j as f32).clamp(0.0, 1.0);
            let m = if b - a > 1 {
                x[a..b].iter().map(|c| c.norm()).fold(0.0, f32::max)
            } else {
                x[j].norm() * (1.0 - r) + x[j + 1].norm() * r
            };
            super::filtros::a_db(m * 4.0 / PUNTOS as f32).max(-90.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(nombre: &str) -> (std::path::PathBuf, BaseDeDatos) {
        let dir = std::env::temp_dir().join(format!("ns-estudio-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = BaseDeDatos::abrir(&dir.join("a.sqlite")).unwrap();
        (dir, db)
    }

    #[test]
    fn el_sonido_puesto_y_los_guardados_vuelven_al_abrir() {
        let (dir, db) = base("guardar");
        let mando = Mando::default();
        assert_eq!(leer(&db).unwrap(), Sonido::default());
        let s = Sonido {
            encendido: true,
            cadena: SonidoBase::Fiesta.cadena(),
            base: Some(SonidoBase::Fiesta),
            ..Sonido::default()
        };
        poner(&db, &mando, s.clone()).unwrap();
        assert_eq!(leer(&db).unwrap(), s);
        let a = guardar(&db, " Mío ", Guardable::Sonido(s.cadena.clone())).unwrap();
        let b = guardar(&db, "Mío", Guardable::Sonido(Cadena::default())).unwrap();
        assert_eq!(a, b, "el mismo nombre lo sustituye");
        guardar(&db, "Mío", Guardable::Receta(Box::default())).unwrap();
        let e = estado(&db).unwrap();
        assert_eq!(
            (e.sonidos.len(), e.recetas.len(), e.fabrica.len()),
            (1, 1, 10)
        );
        assert_eq!(e.sonidos[0].datos, Cadena::default());
        olvidar(&db, a).unwrap();
        assert!(estado(&db).unwrap().sonidos.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn los_sonidos_de_fabrica_estan_dentro_de_sus_margenes_y_son_distintos() {
        for (i, a) in SonidoBase::TODOS.iter().enumerate() {
            assert_eq!(a.cadena().saneada(), a.cadena());
            for b in &SonidoBase::TODOS[i + 1..] {
                assert_ne!(a.cadena(), b.cadena());
            }
        }
    }

    #[test]
    fn una_correccion_de_auriculares_se_lee_y_lo_que_no_se_entiende_se_salta() {
        let t = "Preamp: -6.1 dB\nFilter 1: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.70\n\
                 Filter 2: ON PK Fc 2300 Hz Gain -3.2 dB Q 1.41\nFilter 3: OFF PK Fc 50 Hz Gain 1 dB Q 1\nhola\n";
        let (p, b) = correccion(t).unwrap();
        assert!((p + 6.1).abs() < 1e-5);
        assert_eq!(b.len(), 3);
        assert_eq!((b[0].tipo, b[0].hz), (TipoBanda::EstanteBajo, 105.0));
        assert!((b[1].db + 3.2).abs() < 1e-5 && !b[2].activa);
        assert!(correccion("nada que ver").is_err());
    }

    #[test]
    fn el_espectro_pone_cada_tono_en_su_barra() {
        for hz in [100.0f32, 1000.0, 8000.0] {
            let x: Vec<f32> = (0..VENTANA)
                .map(|i| (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin())
                .collect();
            let e = espectro(&x, &x, 48_000);
            let i = (0..BARRAS).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap();
            let centro = 20.0 * 1000f32.powf((i as f32 + 0.5) / BARRAS as f32);
            assert!((centro / hz).log2().abs() < 0.2, "{hz} en {centro}");
            assert!(e[i].abs() < 2.0, "{}", e[i]);
        }
    }
}
