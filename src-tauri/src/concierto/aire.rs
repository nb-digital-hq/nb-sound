//! De dónde sale el aire de cada cantante: una foto donde se le vea la cara.
//!
//! Se miran varias, las de la biblioteca y las de los servicios de imágenes, y de la
//! piel se queda el tono del medio: una sola puede estar quemada o a contraluz. Se
//! miran aquí y se sueltan: solo quedan los rasgos ([`super::rostro`]). El cuerpo sale
//! de lo que declaran las fichas públicas, nunca de la foto. Vale para cualquiera con
//! crédito, esté o no en la biblioteca.

use std::path::Path;

use image::RgbImage;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::caras::Cara;
use super::rostro::{self, Rostro};
use super::{acuerdo, bd, caras, partes};
use crate::catalogo::musicbrainz;
use crate::catalogo::portadas_red::{
    self, discos_en_deezer, ficha_artista, fotos_en_wikipedia, servicio_de, Fuente,
};
use crate::catalogo::texto::{construir_slug, para_comparacion, sin_artista};
use crate::db::{self, BaseDeDatos};
use crate::error::{NsError, NsResult};

/// Sube cuando cambia cómo se leen los rasgos: lo guardado se vuelve a mirar.
const VERSION: i64 = 4;
/// Días hasta volver a buscar a quien le falta una foto clara o el género: una hora,
/// por si lo que falló fue la conexión.
const DIAS_SIN_FOTO: f64 = 1.0 / 24.0;
const MAX_NOMBRE: usize = 200;
/// Lado máximo de la foto al mirarla.
const LADO: u32 = 1000;

/// Lo que se sabe de quien canta para vestir a su personaje.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AireArtista {
    /// `None`: no hay una foto donde se le vea la cara.
    pub rostro: Option<Rostro>,
    /// De 0 a 1, según el género que declara su ficha; `None` si no lo dice.
    pub cuerpo: Option<f32>,
}

/// Cuánto sirve una foto: que se vea a una sola persona, de frente y en color.
fn leer(foto: &RgbImage) -> Option<(u8, Rostro, Cara)> {
    let caras = caras::detectar(foto).ok()?;
    let cara = caras.first()?;
    // Dos caras igual de grandes: no se sabe de quién es la foto.
    let sola = caras.get(1).is_none_or(|o| o.ancho < cara.ancho * 0.6);
    let r = rostro::leer(foto, cara);
    let puntos = u8::from(r.piel.is_some()) * 4 + u8::from(sola) * 2 + u8::from(cara.de_frente());
    Some((puntos, r, *cara))
}

/// La nota mínima de una foto en color donde sale una sola persona.
const SOLA: u8 = 6;
/// Lo que suma no ser la portada de un disco.
const DE_VERDAD: u8 = 8;

fn abrir(bytes: &[u8]) -> Option<RgbImage> {
    let i = image::load_from_memory(bytes).ok()?;
    let i = if i.width().max(i.height()) > LADO {
        i.thumbnail(LADO, LADO)
    } else {
        i
    };
    Some(i.to_rgb8())
}

/// Si en una imagen se ve una cara, para preferirla como foto de un artista.
#[must_use]
pub fn con_cara(bytes: &[u8]) -> bool {
    abrir(bytes).is_some_and(|f| caras::detectar(&f).is_ok_and(|c| !c.is_empty()))
}

fn cuerpo_de(genero: &str) -> Option<f32> {
    match genero.to_lowercase().as_str() {
        "male" => Some(0.0),
        "female" => Some(1.0),
        "non-binary" => Some(0.5),
        _ => None,
    }
}

/// El género que declara MusicBrainz, si hay una sola persona con ese nombre exacto.
fn genero_en_musicbrainz(mb: &dyn musicbrainz::Fuente, nombre: &str) -> Option<String> {
    let consulta: String = nombre
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let v = mb
        .pedir(&format!(
            "artist?query=artist:%22{}%22&limit=5&fmt=json",
            portadas_red::quote(consulta.trim())
        ))
        .ok()??;
    let buscado = para_comparacion(nombre);
    let mut iguales = v.get("artists")?.as_array()?.iter().filter(|a| {
        a.get("name")
            .and_then(|n| n.as_str())
            .is_some_and(|n| para_comparacion(n) == buscado)
    });
    let primero = iguales.next()?;
    let genero = |a: &serde_json::Value| Some(a.get("gender")?.as_str()?.to_owned());
    let g = genero(primero)?;
    iguales
        .all(|a| genero(a).is_none_or(|o| o == g))
        .then_some(g)
}

/// Lo que pesa cada foto al decidir el tono de piel: en la portada de un disco el
/// color suele ir retocado y puede salir otra persona.
const DE_FOTO: u32 = 2;
const DE_DISCO: u32 = 1;
/// Con esto ya se sabe el tono: cuatro fotos, o tres y dos discos.
const BASTA: u32 = 8;
/// Lo que se llega a descargar para una persona.
const MAX_FOTOS: usize = 14;

/// Cuántas fotos se miran con calma: con cinco, una rara no decide.
const CON_CALMA: usize = 5;

struct Mejor {
    puntos: u8,
    rostro: Rostro,
    foto: RgbImage,
    cara: Cara,
}

/// Lo leído en varias fotos de la misma persona.
#[derive(Default)]
struct Vistas {
    /// Las que mejor se ven, de más a menos, para mirarlas con calma al final.
    mejores: Vec<Mejor>,
    pieles: Vec<(String, u32)>,
}

impl Vistas {
    fn mirar(&mut self, bytes: &[u8], peso: u32) {
        let Some(foto) = abrir(bytes) else { return };
        let Some((mut puntos, mut r, cara)) = leer(&foto) else {
            return;
        };
        // Con la foto teñida tampoco valen los demás colores.
        if r.piel.as_ref().is_some_and(|p| !es_piel(p)) {
            r.piel = None;
            puntos -= 4;
        }
        if let (Some(p), true) = (&r.piel, puntos >= SOLA) {
            // El mismo tono exacto es la misma foto en otro servicio.
            if self.pieles.iter().any(|(o, _)| iguales(o, p)) {
                return;
            }
            self.pieles.push((p.clone(), peso));
        }
        // De un disco solo vale el tono, salvo que no haya nada más.
        let puntos = if peso == DE_FOTO {
            puntos + DE_VERDAD
        } else {
            puntos
        };
        let lugar = self.mejores.partition_point(|m| m.puntos >= puntos);
        self.mejores.insert(
            lugar,
            Mejor {
                puntos,
                rostro: r,
                foto,
                cara,
            },
        );
        self.mejores.truncate(CON_CALMA);
    }

    fn bastan(&self) -> bool {
        self.pieles.iter().map(|p| p.1).sum::<u32>() >= BASTA
    }

    fn rostro(self) -> Option<Rostro> {
        #[cfg(test)]
        println!("  {:?}", self.pieles);
        let piel = del_medio(self.pieles);
        // Con una buena, las que no lo son estorban: puede salir otra persona.
        let pide = self.mejores.first()?.puntos.min(DE_VERDAD + SOLA);
        let leidos: Vec<Rostro> = self
            .mejores
            .into_iter()
            .filter(|m| m.puntos >= pide)
            .map(|m| match partes::separar(&m.foto, &m.cara) {
                Ok(p) => rostro::completar(&p, m.rostro),
                Err(_) => m.rostro,
            })
            .collect();
        partes::soltar();
        let r = acuerdo::acordar(&leidos)?;
        Some(Rostro {
            piel: piel.or(r.piel),
            ..r
        })
    }
}

fn rgb(color: &str) -> [f32; 3] {
    [1, 3, 5].map(|i| {
        color
            .get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .map_or(0.0, f32::from)
    })
}

/// Si dos colores solo se distinguen por la compresión de la imagen.
fn iguales(a: &str, b: &str) -> bool {
    rgb(a).iter().zip(rgb(b)).all(|(x, y)| (x - y).abs() <= 5.0)
}

/// Si un color puede ser el de una piel. De la más clara a la más oscura todas son
/// anaranjadas; si no lo es, la foto está teñida.
fn es_piel(color: &str) -> bool {
    let [r, g, b] = rgb(color);
    if !(r > g && g > b) {
        return false;
    }
    let viveza = (r - b) / r;
    let tono = 60.0 * (g - b) / (r - b);
    (0.18..=0.66).contains(&viveza) && (8.0..=36.0).contains(&tono)
}

/// El tono que deja la mitad del peso a cada lado. Una foto quemada o a contraluz
/// queda en un extremo y no decide.
fn del_medio(mut pieles: Vec<(String, u32)>) -> Option<String> {
    let luz = |c: &str| {
        let [r, g, b] = rgb(c);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    pieles.sort_by(|a, b| luz(&a.0).total_cmp(&luz(&b.0)));
    let total: u32 = pieles.iter().map(|p| p.1).sum();
    let mut van = 0;
    let i = pieles.iter().position(|p| {
        van += p.1;
        van * 2 >= total
    })?;
    let uno = &pieles.get(i)?.0;
    // Justo a la mitad quedan dos: entre ellos.
    let otro = pieles
        .get(i + 1)
        .filter(|_| van * 2 == total)
        .map_or(uno, |p| &p.0);
    let (a, b) = (rgb(uno), rgb(otro));
    let m = |k: usize| ((a[k] + b[k]) / 2.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2)))
}

/// Las fotos que ya están en la biblioteca.
#[derive(Default)]
pub struct Propias {
    pub foto: Option<Vec<u8>>,
    pub discos: Vec<Vec<u8>>,
}

/// Mira varias fotos: con una sola, la luz del estudio o un retrato a contraluz
/// cambian el tono de piel de una persona.
pub fn averiguar(
    f: &dyn Fuente,
    mb: &dyn musicbrainz::Fuente,
    nombre: &str,
    clave: Option<&str>,
    propias: &Propias,
) -> AireArtista {
    let mut v = Vistas::default();
    if let Some(b) = &propias.foto {
        v.mirar(b, DE_FOTO);
    }
    let ficha = ficha_artista(f, nombre, clave);
    let fotos = ficha
        .candidatas
        .iter()
        .filter(|c| c.seguro)
        .map(|c| (c.origen, c.url.clone()))
        .chain(ficha.mas.iter().cloned());
    let mut bajadas = 0;
    let mut ver = |v: &mut Vistas, origen: &str, url: &str, peso: u32| {
        if v.bastan() || bajadas >= MAX_FOTOS {
            return;
        }
        bajadas += 1;
        if let Some(b) = f.bytes(servicio_de(origen), url) {
            v.mirar(&b, peso);
        }
    };
    for (origen, url) in fotos {
        ver(&mut v, origen, &url, DE_FOTO);
    }
    if ficha.conocida && !v.bastan() {
        for url in fotos_en_wikipedia(f, nombre) {
            ver(&mut v, "wikipedia", &url, DE_FOTO);
        }
    }
    for b in &propias.discos {
        if !v.bastan() {
            v.mirar(b, DE_DISCO);
        }
    }
    if let (Some(id), false) = (ficha.deezer, v.bastan()) {
        for url in discos_en_deezer(f, id) {
            ver(&mut v, "deezer", &url, DE_DISCO);
        }
    }
    let genero = ficha.genero.filter(|g| cuerpo_de(g).is_some()).or_else(|| {
        (!ficha.conocida)
            .then(|| genero_en_musicbrainz(mb, nombre))
            .flatten()
    });
    AireArtista {
        rostro: v.rostro(),
        cuerpo: genero.as_deref().and_then(cuerpo_de),
    }
}

/// La imagen que la biblioteca tiene de un artista: su fila y su archivo.
fn imagen_propia(db: &BaseDeDatos, clave: &str) -> NsResult<Option<(i64, String)>> {
    bd(db
        .conexion()?
        .query_row(
            "SELECT p.id, p.ruta FROM artistas a JOIN portadas p ON p.id = a.imagen_id
              WHERE a.clave = ?1",
            [clave],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .optional())
}

/// Las portadas de sus discos en la biblioteca, sin repetir. Cota: 8.
fn discos_propios(db: &BaseDeDatos, clave: &str) -> NsResult<Vec<String>> {
    let conn = db.conexion()?;
    let mut q = bd(conn.prepare(
        "SELECT DISTINCT p.ruta FROM artistas a
           JOIN albumes d ON d.artista_id = a.id JOIN portadas p ON p.id = d.portada_id
          WHERE a.clave = ?1 ORDER BY p.id LIMIT 8",
    ))?;
    let v = bd(q.query_map([clave], |f| f.get(0)))?.collect::<Result<_, _>>();
    bd(v)
}

/// Lo guardado, si todavía vale y con qué versión se leyó.
fn guardado(
    db: &BaseDeDatos,
    clave: &str,
    imagen: Option<i64>,
) -> NsResult<Option<(AireArtista, bool, i64)>> {
    let datos: Option<(String, bool, i64)> = bd(db
        .conexion()?
        .query_row(
            "SELECT datos, julianday('now') - julianday(mirado_en) < ?3, version
               FROM concierto_rostros WHERE clave = ?1 AND imagen_id IS ?2",
            params![clave, imagen, DIAS_SIN_FOTO],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional())?;
    Ok(datos.and_then(|(d, reciente, version)| {
        let a: AireArtista = serde_json::from_str(&d).ok()?;
        let completo = a.rostro.as_ref().is_some_and(|r| r.piel.is_some());
        let vale = version == VERSION && (reciente || (completo && a.cuerpo.is_some()));
        Some((a, vale, version))
    }))
}

/// El aire de un artista: el guardado o, si no hay, el que se averigüe ahora.
///
/// # Errors
///
/// [`NsError::InvalidInput`] sin nombre y [`NsError::StorageFailure`] si falla la base.
pub fn de(
    db: &BaseDeDatos,
    portadas: &Path,
    f: &dyn Fuente,
    mb: &dyn musicbrainz::Fuente,
    nombre: &str,
    clave_theaudiodb: Option<&str>,
) -> NsResult<AireArtista> {
    let nombre = nombre.trim();
    if nombre.is_empty() || nombre.chars().count() > MAX_NOMBRE {
        return Err(NsError::InvalidInput);
    }
    // Varias personas bajo un mismo nombre: no hay un aire que tomar.
    if sin_artista(nombre) {
        return Ok(AireArtista::default());
    }
    let clave = construir_slug(nombre);
    let imagen = imagen_propia(db, &clave)?;
    let id = imagen.as_ref().map(|i| i.0);
    let antes = match guardado(db, &clave, id)? {
        Some((a, true, _)) => return Ok(a),
        otro => otro.map(|(a, _, version)| (a, version)),
    };
    let abrir = |ruta: String| std::fs::read(portadas.join(ruta)).ok();
    let propias = Propias {
        foto: imagen.and_then(|(_, ruta)| abrir(ruta)),
        discos: discos_propios(db, &clave)?
            .into_iter()
            .filter_map(abrir)
            .collect(),
    };
    let mut a = averiguar(f, mb, nombre, clave_theaudiodb, &propias);
    // Sin conexión se averigua menos: lo que ya se sabía no se pierde.
    let mut version = VERSION;
    if let Some((antes, de_antes)) = antes {
        a.cuerpo = a.cuerpo.or(antes.cuerpo);
        let con_piel = |r: &Option<Rostro>| r.as_ref().is_some_and(|r| r.piel.is_some());
        if !con_piel(&a.rostro) && (con_piel(&antes.rostro) || a.rostro.is_none()) {
            // Se leyó como se leía antes: queda por volver a mirar.
            if antes.rostro.is_some() {
                version = de_antes;
            }
            a.rostro = antes.rostro;
        }
    }
    let datos = serde_json::to_string(&a).map_err(|_| NsError::Internal)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    bd(tx.execute(
        "INSERT INTO concierto_rostros (clave, imagen_id, datos, version) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (clave) DO UPDATE SET imagen_id = excluded.imagen_id,
             datos = excluded.datos, version = excluded.version,
             mirado_en = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![clave, id, datos, version],
    ))?;
    bd(tx.commit())?;
    Ok(a)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::{json, Value};

    use super::*;
    use crate::net::Servicio;

    /// Responde lo mismo siempre y cuenta las veces.
    struct Fija {
        json: Value,
        veces: AtomicUsize,
    }

    impl Fija {
        fn con(json: Value) -> Self {
            Self {
                json,
                veces: AtomicUsize::new(0),
            }
        }
    }

    impl Fuente for Fija {
        fn json(&self, _: Servicio, _: &str) -> Option<Value> {
            self.veces.fetch_add(1, Ordering::Relaxed);
            Some(self.json.clone())
        }
        fn bytes(&self, _: Servicio, _: &str) -> Option<Vec<u8>> {
            None
        }
    }

    impl musicbrainz::Fuente for Fija {
        fn pedir(&self, _: &str) -> NsResult<Option<Value>> {
            Ok(Some(self.json.clone()))
        }
    }

    #[test]
    fn el_cuerpo_es_el_que_declara_la_ficha_y_no_se_inventa() {
        let nada = Fija::con(json!({}));
        let mb = |v| Fija::con(json!({ "artists": v }));
        let cuerpo = |m: &Fija| averiguar(&nada, m, "Ana Luz", None, &Propias::default()).cuerpo;
        let ana = json!({"name": "Ana Luz", "gender": "female"});
        assert_eq!(cuerpo(&mb(json!([ana]))), Some(1.0));
        assert_eq!(cuerpo(&mb(json!([{"name": "Ana Luz"}]))), None);
        assert_eq!(
            cuerpo(&mb(json!([{"name": "Otra", "gender": "male"}]))),
            None
        );
        // Dos personas con el mismo nombre: no se sabe cuál es.
        let otra = json!({"name": "ana luz", "gender": "male"});
        assert_eq!(cuerpo(&mb(json!([ana, otra]))), None);
    }

    #[test]
    fn al_reintentar_no_se_olvida_lo_sabido() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let nada = Fija::con(json!({}));
        let mb = Fija::con(json!({"artists": [{"name": "Ana Luz", "gender": "female"}]}));
        let pedir = |m: &Fija| de(&db, Path::new("/no"), &nada, m, "Ana Luz", None).unwrap();
        assert_eq!(pedir(&mb).cuerpo, Some(1.0));
        db.conexion()
            .unwrap()
            .execute(
                "UPDATE concierto_rostros SET mirado_en = '2020-01-01T00:00:00.000Z'",
                [],
            )
            .unwrap();
        // Ahora los servicios no contestan nada.
        assert_eq!(pedir(&nada).cuerpo, Some(1.0));
    }

    #[test]
    fn lo_leido_por_una_version_anterior_se_vuelve_a_mirar_sin_perderlo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let antes = AireArtista {
            rostro: Some(Rostro {
                piel: Some("#c08060".into()),
                ..Rostro::default()
            }),
            cuerpo: Some(1.0),
        };
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO concierto_rostros (clave, datos, version) VALUES (?1, ?2, ?3)",
                params![
                    construir_slug("Ana Luz"),
                    serde_json::to_string(&antes).unwrap(),
                    VERSION - 1
                ],
            )
            .unwrap();
        // Los servicios no contestan: se sigue con lo de antes, y otra vez se intenta.
        let nada = Fija::con(json!({}));
        for _ in 0..2 {
            let veces = nada.veces.load(Ordering::Relaxed);
            let a = de(&db, Path::new("/no"), &nada, &nada, "Ana Luz", None).unwrap();
            assert_eq!(a, antes);
            assert!(nada.veces.load(Ordering::Relaxed) > veces);
        }
    }

    #[test]
    fn una_foto_rara_no_decide_el_tono() {
        let p = |v: &[(&str, u32)]| del_medio(v.iter().map(|(c, n)| ((*c).into(), *n)).collect());
        // Una a contraluz entre tres claras, y una quemada entre dos morenas.
        let claras = [
            ("#7a4030", 2),
            ("#dfb090", 2),
            ("#d8a888", 2),
            ("#e0b8a0", 1),
        ];
        assert_eq!(p(&claras).as_deref(), Some("#d8a888"));
        let morenas = [("#dfc1ad", 2), ("#8a5a40", 2), ("#95654a", 2)];
        assert_eq!(p(&morenas).as_deref(), Some("#95654a"));
        // Entre dos, el punto medio.
        assert_eq!(
            p(&[("#c08060", 2), ("#a06040", 2)]).as_deref(),
            Some("#b07050")
        );
        assert_eq!(p(&[]), None);
        assert!(iguales("#f5cfab", "#f1cca8") && !iguales("#df9d80", "#c77b5a"));
    }

    #[test]
    fn un_color_tenido_no_es_una_piel() {
        for c in ["#f6d7c3", "#dda37c", "#a5683e", "#6b3f29", "#52301f"] {
            assert!(es_piel(c), "{c}");
        }
        for c in [
            "#907e83", "#cc7993", "#b7a888", "#783324", "#808080", "#000000",
        ] {
            assert!(!es_piel(c), "{c}");
        }
    }

    /// `NB_NOMBRES="a;b" cargo test --lib -- --ignored aire_en_vivo --nocapture`
    #[test]
    #[ignore = "consulta los servicios de imágenes"]
    fn aire_en_vivo() {
        let red = crate::net::Red::new(crate::net::PoliticaDeRed {
            general: true,
            servicios: [
                Servicio::Deezer,
                Servicio::Itunes,
                Servicio::Wikipedia,
                Servicio::MusicBrainz,
            ]
            .into(),
        });
        let (f, mb) = (portadas_red::EnLaRed(&red), musicbrainz::EnLaRed::new(&red));
        assert!(caras::tests::con_biblioteca());
        for n in std::env::var("NB_NOMBRES").unwrap_or_default().split(';') {
            let t = std::time::Instant::now();
            let a = averiguar(&f, &mb, n, None, &Propias::default());
            println!("AIRE {n}: {a:?} en {:?}", t.elapsed());
        }
    }

    #[test]
    fn la_ficha_de_theaudiodb_va_antes() {
        let f = Fija::con(json!({"artists": [{"strArtist": "Ana Luz", "strGender": "Male"}]}));
        let mb = Fija::con(json!({"artists": [{"name": "Ana Luz", "gender": "female"}]}));
        assert_eq!(
            averiguar(&f, &mb, "Ana Luz", Some("1"), &Propias::default()).cuerpo,
            Some(0.0)
        );
        // Si la ficha es de otra persona, no cuenta.
        assert_eq!(
            averiguar(&f, &mb, "Ana Luzía", Some("1"), &Propias::default()).cuerpo,
            None
        );
    }

    #[test]
    fn se_mira_una_vez_y_se_recuerda() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let f = Fija::con(json!({}));
        let pedir = |n: &str| de(&db, Path::new("/no"), &f, &f, n, None);
        let a = pedir("José").unwrap();
        assert_eq!(a, AireArtista::default());
        let veces = f.veces.load(Ordering::Relaxed);
        assert!(veces > 0);
        assert_eq!(pedir(" José ").unwrap(), a);
        assert_eq!(f.veces.load(Ordering::Relaxed), veces);
        // Pasados los días se vuelve a buscar.
        db.conexion()
            .unwrap()
            .execute(
                "UPDATE concierto_rostros SET mirado_en = '2020-01-01T00:00:00.000Z'",
                [],
            )
            .unwrap();
        pedir("José").unwrap();
        assert!(f.veces.load(Ordering::Relaxed) > veces);
        assert_eq!(pedir("  ").unwrap_err(), NsError::InvalidInput);
    }
}
