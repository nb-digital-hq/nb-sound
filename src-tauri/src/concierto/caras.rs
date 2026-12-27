//! Dónde hay una cara en una foto (ADR-027).
//!
//! Con `YuNet` (`modelos/yunet.onnx`, MIT): da la caja y cinco puntos (ojos, nariz
//! y comisuras). No dice de quién es ni compara unas con otras; la foto no sale del
//! equipo. Solo sirve para mirar los colores en el sitio correcto y para preferir,
//! entre varias fotos de un artista, una en la que se le vea la cara.

use std::sync::{Mutex, PoisonError};

use image::RgbImage;
use ort::session::Session;
use ort::value::Tensor;

use crate::error::{NsError, NsResult};

const MODELO: &[u8] = include_bytes!("../../modelos/yunet.onnx");
/// Lado de la entrada del modelo.
const LADO: usize = 640;
const PASOS: [usize; 3] = [8, 16, 32];
const SEGURIDAD: f32 = 0.7;
/// Cuánto se pueden pisar dos cajas sin ser la misma cara.
const SOLAPE: f32 = 0.3;

static SESION: Mutex<Option<Session>> = Mutex::new(None);

pub type Punto = (f32, f32);

/// Una cara, en puntos de la imagen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cara {
    pub x: f32,
    pub y: f32,
    pub ancho: f32,
    pub alto: f32,
    pub seguridad: f32,
    /// Los dos ojos, de izquierda a derecha en la imagen.
    pub ojos: [Punto; 2],
    pub boca: [Punto; 2],
}

fn sesion() -> NsResult<Session> {
    let fallo = |error: ort::Error<ort::session::builder::SessionBuilder>| {
        tracing::error!(error = %error, "no se pudo preparar el detector de caras");
        NsError::ComponentUnavailable
    };
    Session::builder(crate::onnx::entorno()?)
        .map_err(|_| NsError::ComponentUnavailable)?
        .with_intra_threads(1)
        .map_err(fallo)?
        .with_intra_op_spinning(false)
        .map_err(fallo)?
        .commit_from_memory(MODELO)
        .map_err(|error| {
            tracing::error!(error = %error, "no se pudo cargar el detector de caras");
            NsError::ComponentUnavailable
        })
}

/// Suelta el modelo: solo hace falta mientras se miran fotos.
pub fn soltar() {
    *SESION.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Las caras de una foto, de más a menos grande.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si el modelo no se puede usar.
pub fn detectar(foto: &RgbImage) -> NsResult<Vec<Cara>> {
    let (w, h) = foto.dimensions();
    if w == 0 || h == 0 {
        return Ok(Vec::new());
    }
    // Encajada en el cuadrado, sin deformarla.
    let escala = LADO as f32 / w.max(h) as f32;
    let (nw, nh) = (
        ((w as f32 * escala) as u32).max(1),
        ((h as f32 * escala) as u32).max(1),
    );
    let chica = image::imageops::resize(foto, nw, nh, image::imageops::FilterType::Triangle);
    let mut entrada = vec![0.0f32; 3 * LADO * LADO];
    for (x, y, p) in chica.enumerate_pixels() {
        let i = y as usize * LADO + x as usize;
        // El modelo la quiere en azul, verde y rojo, sin normalizar.
        for c in 0..3 {
            entrada[c * LADO * LADO + i] = f32::from(p.0[2 - c]);
        }
    }
    let mut guardada = SESION.lock().unwrap_or_else(PoisonError::into_inner);
    if guardada.is_none() {
        *guardada = Some(sesion()?);
    }
    let s = guardada.as_mut().ok_or(NsError::Internal)?;
    let fallo = |error: ort::Error| {
        tracing::error!(error = %error, "falló el detector de caras");
        NsError::ComponentUnavailable
    };
    let t = Tensor::from_array(([1usize, 3, LADO, LADO], entrada)).map_err(fallo)?;
    let salidas = s.run(ort::inputs!["input" => t]).map_err(fallo)?;
    let mut caras = Vec::new();
    for paso in PASOS {
        let de = |nombre: &str| {
            salidas[format!("{nombre}_{paso}").as_str()]
                .try_extract_tensor::<f32>()
                .map(|(_, v)| v)
                .map_err(fallo)
        };
        caras.extend(leer(paso, de("cls")?, de("obj")?, de("bbox")?, de("kps")?));
    }
    let mut caras = sin_repetir(caras);
    for c in &mut caras {
        *c = c.por(1.0 / escala);
    }
    caras.sort_by(|a, b| (b.ancho * b.alto).total_cmp(&(a.ancho * a.alto)));
    Ok(caras)
}

/// Las caras seguras de una de las tres cuadrículas del modelo.
fn leer(paso: usize, cls: &[f32], obj: &[f32], caja: &[f32], puntos: &[f32]) -> Vec<Cara> {
    let columnas = LADO / paso;
    let s = paso as f32;
    let mut v = Vec::new();
    for (i, (c, o)) in cls.iter().zip(obj).enumerate() {
        let seguridad = (c.clamp(0.0, 1.0) * o.clamp(0.0, 1.0)).sqrt();
        let (Some(b), Some(k)) = (caja.get(i * 4..i * 4 + 4), puntos.get(i * 10..i * 10 + 10))
        else {
            break;
        };
        if seguridad < SEGURIDAD {
            continue;
        }
        let (col, fila) = ((i % columnas) as f32, (i / columnas) as f32);
        let (ancho, alto) = (b[2].exp() * s, b[3].exp() * s);
        let punto = |n: usize| ((k[n * 2] + col) * s, (k[n * 2 + 1] + fila) * s);
        v.push(Cara {
            x: (col + b[0]) * s - ancho / 2.0,
            y: (fila + b[1]) * s - alto / 2.0,
            ancho,
            alto,
            seguridad,
            ojos: en_orden(punto(0), punto(1)),
            boca: en_orden(punto(3), punto(4)),
        });
    }
    v
}

fn en_orden(a: Punto, b: Punto) -> [Punto; 2] {
    if a.0 <= b.0 {
        [a, b]
    } else {
        [b, a]
    }
}

fn sin_repetir(mut v: Vec<Cara>) -> Vec<Cara> {
    v.sort_by(|a, b| b.seguridad.total_cmp(&a.seguridad));
    let mut quedan: Vec<Cara> = Vec::new();
    for c in v {
        if quedan.iter().all(|q| q.pisa(&c) < SOLAPE) {
            quedan.push(c);
        }
    }
    quedan
}

impl Cara {
    fn por(self, k: f32) -> Self {
        let p = |(x, y): Punto| (x * k, y * k);
        Self {
            x: self.x * k,
            y: self.y * k,
            ancho: self.ancho * k,
            alto: self.alto * k,
            seguridad: self.seguridad,
            ojos: self.ojos.map(p),
            boca: self.boca.map(p),
        }
    }

    /// La parte común de las dos cajas entre lo que ocupan juntas.
    fn pisa(&self, o: &Self) -> f32 {
        let w = (self.x + self.ancho).min(o.x + o.ancho) - self.x.max(o.x);
        let h = (self.y + self.alto).min(o.y + o.alto) - self.y.max(o.y);
        let comun = w.max(0.0) * h.max(0.0);
        comun / (self.ancho * self.alto + o.ancho * o.alto - comun).max(1e-6)
    }

    /// Lo que se separan los ojos, que hace de medida para todo lo demás.
    #[must_use]
    pub fn medida(&self) -> f32 {
        let [a, b] = self.ojos;
        (b.0 - a.0).hypot(b.1 - a.1)
    }

    /// De frente o casi: de perfil, los ojos se juntan y las medidas engañan.
    #[must_use]
    pub fn de_frente(&self) -> bool {
        self.medida() > self.ancho * 0.28
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Deja listo ONNX Runtime si está en `binarios/`.
    pub fn con_biblioteca() -> bool {
        let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("binarios")
            .join(crate::onnx::nombre_biblioteca());
        if ruta.is_file() {
            crate::onnx::fijar_ruta(&ruta);
        }
        ruta.is_file()
    }

    fn cara(x: f32, seguridad: f32) -> Cara {
        Cara {
            x,
            y: 0.0,
            ancho: 10.0,
            alto: 10.0,
            seguridad,
            ojos: [(x + 3.0, 4.0), (x + 7.0, 4.0)],
            boca: [(x + 3.5, 8.0), (x + 6.5, 8.0)],
        }
    }

    #[test]
    fn de_dos_cajas_de_la_misma_cara_queda_la_mas_segura() {
        let v = sin_repetir(vec![cara(0.0, 0.8), cara(1.0, 0.9), cara(40.0, 0.75)]);
        assert_eq!(v.iter().map(|c| c.x).collect::<Vec<_>>(), [1.0, 40.0]);
    }

    #[test]
    fn se_lee_la_caja_de_su_casilla_y_lo_dudoso_se_descarta() {
        let (mut cls, obj) = (vec![0.0; 400], vec![1.0; 400]);
        cls[21] = 0.9;
        cls[22] = 0.2;
        let mut caja = vec![0.0; 1600];
        caja[21 * 4 + 2] = 1.0;
        let v = leer(32, &cls, &obj, &caja, &vec![0.0; 4000]);
        assert_eq!(v.len(), 1);
        assert!((v[0].x + v[0].ancho / 2.0 - 32.0).abs() < 1e-3);
        assert!((v[0].y + v[0].alto / 2.0 - 32.0).abs() < 1e-3);
        assert!((v[0].ancho - 32.0 * 1f32.exp()).abs() < 1e-3);
    }

    #[test]
    fn una_foto_lisa_no_tiene_caras() {
        if !con_biblioteca() {
            return;
        }
        let v = detectar(&RgbImage::from_pixel(300, 200, image::Rgb([180, 140, 120]))).unwrap();
        assert!(v.is_empty());
        soltar();
    }
}
