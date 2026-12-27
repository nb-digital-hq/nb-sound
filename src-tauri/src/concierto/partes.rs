//! Qué es cada cosa en la foto de alguien: pelo, cara, cuerpo, ropa o accesorios
//! (ADR-027).
//!
//! Con el segmentador de varias clases de `MediaPipe` (`modelos/partes.onnx`,
//! Apache-2.0). Mira la foto ya enderezada y a la medida de la cara, así que un
//! punto dice siempre lo mismo: el origen está entre los ojos, `u` va por donde
//! miran los dos, `v` hacia la barbilla, y la unidad es lo que se separan. No
//! reconoce a nadie y la foto no sale del equipo.

use std::sync::{Mutex, PoisonError};

use image::RgbImage;
use ort::session::Session;
use ort::value::Tensor;

use super::caras::Cara;
use crate::error::{NsError, NsResult};

const MODELO: &[u8] = include_bytes!("../../modelos/partes.onnx");
/// Lado de la entrada y de la salida del modelo.
const LADO: usize = 256;
/// Lo que entra en el cuadro, en separaciones de ojos: cabeza, hombros y pecho.
const ABARCA: f32 = 10.0;
/// Lo que se deja por encima de los ojos.
const ARRIBA: f32 = 3.8;

static SESION: Mutex<Option<Session>> = Mutex::new(None);

pub type Rgb = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parte {
    Fondo,
    Pelo,
    Cuerpo,
    Cara,
    Ropa,
    /// Lo que se lleva puesto y no es ropa: gafas, sombreros, joyas.
    Puesto,
    /// Fuera de la foto.
    Fuera,
}

impl Parte {
    /// En el orden de salida del modelo.
    const TODAS: [Self; 6] = [
        Self::Fondo,
        Self::Pelo,
        Self::Cuerpo,
        Self::Cara,
        Self::Ropa,
        Self::Puesto,
    ];
}

/// La foto enderezada, con lo que es cada punto.
pub struct Partes {
    color: Vec<Rgb>,
    que: Vec<Parte>,
}

/// Un rectángulo en la medida de la cara: `u0..u1` por `v0..v1`.
#[derive(Clone, Copy)]
pub struct Zona(pub f32, pub f32, pub f32, pub f32);

fn sesion() -> NsResult<Session> {
    let fallo = |error: ort::Error<ort::session::builder::SessionBuilder>| {
        tracing::error!(error = %error, "no se pudo preparar el separador de partes");
        NsError::ComponentUnavailable
    };
    Session::builder(crate::onnx::entorno()?)
        .map_err(|_| NsError::ComponentUnavailable)?
        .with_intra_threads(2)
        .map_err(fallo)?
        .with_intra_op_spinning(false)
        .map_err(fallo)?
        .commit_from_memory(MODELO)
        .map_err(|error| {
            tracing::error!(error = %error, "no se pudo cargar el separador de partes");
            NsError::ComponentUnavailable
        })
}

/// Suelta el modelo: solo hace falta mientras se miran fotos.
pub fn soltar() {
    *SESION.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Separa las partes de quien tiene esa cara.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si el modelo no se puede usar.
pub fn separar(foto: &RgbImage, cara: &Cara) -> NsResult<Partes> {
    let (color, dentro) = enderezar(foto, cara);
    let entrada: Vec<f32> = color.iter().flatten().map(|v| v / 255.0).collect();
    let mut guardada = SESION.lock().unwrap_or_else(PoisonError::into_inner);
    if guardada.is_none() {
        *guardada = Some(sesion()?);
    }
    let s = guardada.as_mut().ok_or(NsError::Internal)?;
    let fallo = |error: ort::Error| {
        tracing::error!(error = %error, "falló el separador de partes");
        NsError::ComponentUnavailable
    };
    let t = Tensor::from_array(([1usize, LADO, LADO, 3], entrada)).map_err(fallo)?;
    let salidas = s.run(ort::inputs!["foto" => t]).map_err(fallo)?;
    let (_, v) = salidas["partes"]
        .try_extract_tensor::<f32>()
        .map_err(fallo)?;
    let que = v
        .as_chunks::<{ Parte::TODAS.len() }>()
        .0
        .iter()
        .zip(dentro)
        .map(|(p, dentro)| {
            let mejor = (0..p.len()).max_by(|a, b| p[*a].total_cmp(&p[*b]));
            match mejor {
                Some(i) if dentro => Parte::TODAS[i],
                _ => Parte::Fuera,
            }
        })
        .collect();
    Ok(Partes { color, que })
}

/// Lleva la foto a la medida de la cara; dice qué puntos caen dentro de ella.
fn enderezar(foto: &RgbImage, cara: &Cara) -> (Vec<Rgb>, Vec<bool>) {
    let [a, b] = cara.ojos;
    let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (ex, ey) = (b.0 - a.0, b.1 - a.1);
    let ojos = ex.hypot(ey).max(1e-3);
    let boca = {
        let (x, y) = (
            (cara.boca[0].0 + cara.boca[1].0) / 2.0 - cx,
            (cara.boca[0].1 + cara.boca[1].1) / 2.0 - cy,
        );
        x.hypot(y)
    };
    // De medio lado los ojos se juntan: la boca dice entonces cuánto mide la cara.
    let unidad = ojos.max(boca * 0.92);
    let (dx, dy) = (ex / ojos * unidad, ey / ojos * unidad);
    let paso = ABARCA / LADO as f32;
    let (w, h) = (foto.width() as f32, foto.height() as f32);
    let mut color = Vec::with_capacity(LADO * LADO);
    let mut dentro = Vec::with_capacity(LADO * LADO);
    for j in 0..LADO {
        for i in 0..LADO {
            let mut s = [0.0f32; 3];
            let mut n = 0.0f32;
            // Cuatro lecturas por punto: reducir sin ellas deja dientes.
            for (di, dj) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let u = (i as f32 + di) * paso - ABARCA / 2.0;
                let v = (j as f32 + dj) * paso - ARRIBA;
                let (x, y) = (cx + u * dx - v * dy, cy + u * dy + v * dx);
                if x >= 0.0 && y >= 0.0 && x < w && y < h {
                    let p = foto.get_pixel(x as u32, y as u32).0;
                    for k in 0..3 {
                        s[k] += f32::from(p[k]);
                    }
                    n += 1.0;
                }
            }
            color.push(s.map(|v| v / n.max(1.0)));
            dentro.push(n > 0.0);
        }
    }
    (color, dentro)
}

impl Partes {
    #[cfg(test)]
    pub(super) fn de_prueba(pinta: impl Fn(f32, f32) -> (Parte, Rgb)) -> Self {
        let paso = ABARCA / LADO as f32;
        let (que, color) = (0..LADO * LADO)
            .map(|k| {
                pinta(
                    ((k % LADO) as f32 + 0.5) * paso - ABARCA / 2.0,
                    ((k / LADO) as f32 + 0.5) * paso - ARRIBA,
                )
            })
            .unzip();
        Self { color, que }
    }

    /// Los puntos de una zona, con lo que son y su color.
    fn puntos(&self, z: Zona) -> impl Iterator<Item = (usize, usize)> {
        let paso = ABARCA / LADO as f32;
        let a = |v: f32| ((v / paso).round().max(0.0) as usize).min(LADO);
        let (i0, i1) = (a(z.0 + ABARCA / 2.0), a(z.1 + ABARCA / 2.0));
        let (j0, j1) = (a(z.2 + ARRIBA), a(z.3 + ARRIBA));
        (j0..j1).flat_map(move |j| (i0..i1).map(move |i| (i, j)))
    }

    /// Qué parte de una zona es de esas clases; `None` si casi toda queda fuera de
    /// la foto.
    pub fn cuanto(&self, z: Zona, cuales: &[Parte]) -> Option<f32> {
        let (mut si, mut todos, mut fuera) = (0u32, 0u32, 0u32);
        for (i, j) in self.puntos(z) {
            match self.que[j * LADO + i] {
                Parte::Fuera => fuera += 1,
                p => {
                    todos += 1;
                    si += u32::from(cuales.contains(&p));
                }
            }
        }
        (todos > 0 && todos * 2 > fuera).then(|| si as f32 / todos as f32)
    }

    /// Los colores de una clase en una zona.
    pub fn colores(&self, z: Zona, cual: Parte) -> Vec<Rgb> {
        self.puntos(z)
            .map(|(i, j)| j * LADO + i)
            .filter(|k| self.que[*k] == cual)
            .map(|k| self.color[k])
            .collect()
    }

    /// De dónde a dónde llega una clase en la franja `v0..v1`, sin contar puntos
    /// sueltos.
    pub fn ancho(&self, v0: f32, v1: f32, cuales: &[Parte]) -> Option<(f32, f32)> {
        let paso = ABARCA / LADO as f32;
        let mut u: Vec<f32> = self
            .puntos(Zona(-ABARCA / 2.0, ABARCA / 2.0, v0, v1))
            .filter(|(i, j)| cuales.contains(&self.que[j * LADO + i]))
            .map(|(i, _)| (i as f32 + 0.5) * paso - ABARCA / 2.0)
            .collect();
        if u.len() < 12 {
            return None;
        }
        u.sort_by(f32::total_cmp);
        let n = u.len();
        Some((u[n / 50], u[n - 1 - n / 50]))
    }

    /// Lo mismo, de arriba abajo, en la franja `u0..u1`.
    pub fn alto(&self, u0: f32, u1: f32, cuales: &[Parte]) -> Option<(f32, f32)> {
        let paso = ABARCA / LADO as f32;
        let mut v: Vec<f32> = self
            .puntos(Zona(u0, u1, -ARRIBA, ABARCA - ARRIBA))
            .filter(|(i, j)| cuales.contains(&self.que[j * LADO + i]))
            .map(|(_, j)| (j as f32 + 0.5) * paso - ARRIBA)
            .collect();
        if v.len() < 12 {
            return None;
        }
        v.sort_by(f32::total_cmp);
        let n = v.len();
        Some((v[n / 50], v[n - 1 - n / 50]))
    }

    /// Cuánto se enreda el pelo, de 0 (todas las hebras van a una) a 1.
    pub fn enredo(&self) -> Option<f32> {
        const R: usize = 3;
        let luz = |i: usize, j: usize| {
            let [r, g, b] = self.color[j * LADO + i];
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let es = |i: usize, j: usize| self.que[j * LADO + i] == Parte::Pelo;
        let (mut suma, mut peso) = (0.0f32, 0.0f32);
        for j in (R + 1..LADO - R - 1).step_by(3) {
            for i in (R + 1..LADO - R - 1).step_by(3) {
                if !(es(i, j) && es(i - R, j) && es(i + R, j) && es(i, j - R) && es(i, j + R)) {
                    continue;
                }
                let (mut xx, mut yy, mut xy) = (0.0f32, 0.0f32, 0.0f32);
                for y in j - R..=j + R {
                    for x in i - R..=i + R {
                        let gx = luz(x + 1, y) - luz(x - 1, y);
                        let gy = luz(x, y + 1) - luz(x, y - 1);
                        xx += gx * gx;
                        yy += gy * gy;
                        xy += gx * gy;
                    }
                }
                let fuerza = xx + yy;
                if fuerza < 60.0 {
                    continue;
                }
                let una = ((xx - yy).powi(2) + 4.0 * xy * xy).sqrt() / fuerza;
                let w = fuerza.sqrt();
                suma += (1.0 - una) * w;
                peso += w;
            }
        }
        (peso > 200.0).then(|| suma / peso)
    }
}
