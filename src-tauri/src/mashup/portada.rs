//! La portada de un mashup: un dibujo hecho en el equipo con su forma.
//!
//! No hay fotos de artistas ni imágenes descargadas: un mashup no es de ninguno
//! de ellos. La portada dibuja la obra misma: una barra por frase con la energía
//! que tiene, sobre un fondo oscuro con un halo de dos acentos de la paleta de
//! NB Sound, y un anillo por canción. Sale de la semilla y del plan, así que el
//! mismo mashup da siempre la misma imagen (la caché de portadas y la del
//! teléfono la guardan por su hash) y dos mashups distintos se distinguen a
//! simple vista. Cuesta unos milisegundos.

use std::io::Cursor;

use image::{ImageFormat, Rgb, RgbImage};

use crate::error::{NsError, NsResult};

/// El lado, en píxeles: lo que pide la vista más grande y el teléfono.
pub const LADO: u32 = 600;

/// Acentos de la interfaz (`src/lib/ui/acentos.ts`) que se leen bien sobre el
/// fondo oscuro.
const ACENTOS: [[u8; 3]; 12] = [
    [0x00, 0xe5, 0xff],
    [0xe0, 0x7a, 0x52],
    [0xf2, 0xb9, 0x0f],
    [0xff, 0x4d, 0x73],
    [0x4d, 0xb8, 0xff],
    [0x5e, 0xff, 0xb3],
    [0xd7, 0x7d, 0xff],
    [0x1a, 0xbc, 0x9c],
    [0xff, 0xb0, 0x73],
    [0xd5, 0x80, 0xff],
    [0xff, 0x8c, 0x00],
    [0xff, 0x80, 0xc0],
];
const FONDO: [f32; 3] = [14.0, 16.0, 22.0];

/// Un generador congruencial: lo justo para variar la composición desde la
/// semilla sin depender de otro crate.
struct Lcg(u64);

impl Lcg {
    fn siguiente(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn mezclar(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn color(c: [u8; 3]) -> [f32; 3] {
    [f32::from(c[0]), f32::from(c[1]), f32::from(c[2])]
}

/// Cobertura suave de un borde a distancia `d` (negativa dentro), con un píxel
/// de transición: el antialias sin supermuestreo.
fn cobertura(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

/// Dibuja la portada. `energias` es la energía de cada frase (0 a 1), en orden;
/// `canciones`, cuántas suenan.
///
/// # Errors
///
/// [`NsError::Internal`] si la imagen no se puede codificar.
pub fn generar(semilla: i64, energias: &[f32], canciones: u32) -> NsResult<Vec<u8>> {
    let mut azar = Lcg(semilla.unsigned_abs() ^ 0x9e37_79b9_7f4a_7c15);
    let i = (azar.siguiente() * ACENTOS.len() as f32) as usize % ACENTOS.len();
    let salto = 3 + (azar.siguiente() * 5.0) as usize;
    let (a, b) = (
        color(ACENTOS[i]),
        color(ACENTOS[(i + salto) % ACENTOS.len()]),
    );
    let lado = LADO as f32;
    let (cx, cy) = (
        lado * (0.3 + 0.4 * azar.siguiente()),
        lado * (0.25 + 0.3 * azar.siguiente()),
    );
    let giro = azar.siguiente() * std::f32::consts::PI;
    let barras: Vec<f32> = if energias.is_empty() {
        (0..16).map(|_| 0.3 + 0.6 * azar.siguiente()).collect()
    } else {
        energias.iter().map(|e| e.clamp(0.05, 1.0)).collect()
    };
    let n = barras.len().max(1);
    let margen = lado * 0.1;
    let ancho = (lado - 2.0 * margen) / n as f32;
    let base = lado * 0.82;
    let alto_max = lado * 0.42;
    let anillos = canciones.clamp(1, 24);

    let mut img = RgbImage::new(LADO, LADO);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        // El halo: un degradado radial de los dos acentos sobre el fondo.
        let r = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt() / lado;
        let halo = (1.0 - r * 1.6).max(0.0).powf(1.8);
        let angulo = (fy - cy).atan2(fx - cx) + giro;
        let tono = 0.5 + 0.5 * angulo.sin();
        let mut c = mezclar(FONDO, mezclar(a, b, tono), halo * 0.55);
        // Los anillos, uno por canción, finos y tenues.
        for k in 0..anillos {
            let radio = lado * (0.08 + 0.035 * k as f32);
            let d = (r * lado - radio).abs() - 0.7;
            let t = cobertura(d) * 0.18;
            if t > 0.0 {
                c = mezclar(c, mezclar(a, b, k as f32 / anillos as f32), t);
            }
        }
        // Las barras: la energía de cada frase, del acento a al b.
        if fx >= margen && fx < lado - margen {
            let k = (((fx - margen) / ancho) as usize).min(n - 1);
            let izq = margen + k as f32 * ancho;
            let hueco = ancho * 0.22;
            let dentro_x = (fx - izq - hueco).min(izq + ancho - hueco - fx);
            let alto = barras[k] * alto_max;
            let dentro_y = (fy - (base - alto)).min(base - fy);
            let d = -dentro_x.min(dentro_y);
            let t = cobertura(d) * 0.92;
            if t > 0.0 {
                let ton = k as f32 / (n - 1).max(1) as f32;
                c = mezclar(c, mezclar(a, b, ton), t);
            }
        }
        *p = Rgb([c[0] as u8, c[1] as u8, c[2] as u8]);
    }
    let mut bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
        .map_err(|_| NsError::Internal)?;
    Ok(bytes)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_misma_semilla_da_la_misma_portada_y_otra_una_distinta() {
        let e = [0.3, 0.6, 0.9, 0.5];
        let a = generar(7, &e, 4).unwrap();
        assert_eq!(a, generar(7, &e, 4).unwrap());
        assert_ne!(a, generar(8, &e, 4).unwrap());
        assert_ne!(a, generar(7, &[0.9, 0.1], 4).unwrap());
        // Es un JPEG de 600×600 y pesa poco.
        let (ancho, alto, mime) = crate::portadas::dimensiones_de(&a).unwrap();
        assert_eq!((ancho, alto, mime), (LADO, LADO, "image/jpeg"));
        assert!(a.len() < 120_000, "{}", a.len());
    }

    #[test]
    fn sin_plan_tambien_hay_portada() {
        assert!(!generar(-3, &[], 0).unwrap().is_empty());
    }
}
