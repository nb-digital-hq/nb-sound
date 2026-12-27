//! Un PDF con una imagen por página: la partitura tal como se ve.
//!
//! Las páginas las dibuja la interfaz, que es quien sabe grabar música, y llegan
//! en JPEG, que el PDF admite tal cual.

use std::io::Write as _;

use crate::error::{NsError, NsResult};
use crate::identidad_movil::base64;

pub const MAX_PAGINAS: usize = 60;
/// Una página a 200 puntos por pulgada ocupa medio mega.
const MAX_BYTES: usize = 6 * 1024 * 1024;
/// Un A4 en puntos.
const A4: (f64, f64) = (595.28, 841.89);

/// El ancho y el alto de un JPEG en color, leídos de su cabecera.
fn medidas(j: &[u8]) -> Option<(u16, u16)> {
    if !j.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut i = 2;
    loop {
        let m = j.get(i..i + 4)?;
        if m[0] != 0xff {
            return None;
        }
        let largo = usize::from(u16::from_be_bytes([m[2], m[3]]));
        if matches!(m[1], 0xc0..=0xc2) {
            let d = j.get(i + 5..i + 10)?;
            return (d[4] == 3).then(|| {
                (
                    u16::from_be_bytes([d[2], d[3]]),
                    u16::from_be_bytes([d[0], d[1]]),
                )
            });
        }
        i += 2 + largo;
    }
}

/// # Errors
///
/// [`NsError::InvalidInput`] sin páginas, con demasiadas o si alguna no es un
/// JPEG en color.
pub fn escribir(titulo: &str, paginas: &[String]) -> NsResult<Vec<u8>> {
    if paginas.is_empty()
        || paginas.len() > MAX_PAGINAS
        || paginas.iter().any(|p| p.len() > MAX_BYTES)
    {
        return Err(NsError::InvalidInput);
    }
    let mut v = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut sitios = Vec::new();
    let mut objeto = |v: &mut Vec<u8>, cuerpo: &[u8]| {
        sitios.push(v.len());
        let _ = writeln!(v, "{} 0 obj", sitios.len());
        v.extend_from_slice(cuerpo);
        v.extend_from_slice(b"\nendobj\n");
    };
    let hijas: Vec<String> = (0..paginas.len())
        .map(|i| format!("{} 0 R", 4 + i * 3))
        .collect();
    objeto(&mut v, b"<< /Type /Catalog /Pages 2 0 R >>");
    objeto(
        &mut v,
        format!(
            "<< /Type /Pages /Count {} /Kids [{}] >>",
            hijas.len(),
            hijas.join(" ")
        )
        .as_bytes(),
    );
    // El título en UTF-16, que es como un PDF admite cualquier letra.
    let hex: String = titulo
        .encode_utf16()
        .take(200)
        .map(|u| format!("{u:04X}"))
        .collect();
    objeto(
        &mut v,
        format!("<< /Title <FEFF{hex}> /Producer (NB Sound) >>").as_bytes(),
    );
    for (i, p) in paginas.iter().enumerate() {
        let jpeg = base64(p).ok_or(NsError::InvalidInput)?;
        let (ancho, alto) = medidas(&jpeg)
            .filter(|(a, b)| *a > 0 && *b > 0)
            .ok_or(NsError::InvalidInput)?;
        let escala = (A4.0 / f64::from(ancho)).min(A4.1 / f64::from(alto));
        let (w, h) = (f64::from(ancho) * escala, f64::from(alto) * escala);
        let n = 4 + i * 3;
        objeto(
            &mut v,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R /Resources << /XObject << /I {} 0 R >> >> >>",
                A4.0, A4.1, n + 1, n + 2
            )
            .as_bytes(),
        );
        let dibujo = format!(
            "q {w:.2} 0 0 {h:.2} {:.2} {:.2} cm /I Do Q",
            (A4.0 - w) / 2.0,
            A4.1 - h
        );
        objeto(
            &mut v,
            format!(
                "<< /Length {} >>\nstream\n{dibujo}\nendstream",
                dibujo.len()
            )
            .as_bytes(),
        );
        let mut imagen = format!(
            "<< /Type /XObject /Subtype /Image /Width {ancho} /Height {alto} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpeg.len()
        )
        .into_bytes();
        imagen.extend_from_slice(&jpeg);
        imagen.extend_from_slice(b"\nendstream");
        objeto(&mut v, &imagen);
    }
    let tabla = v.len();
    let _ = write!(v, "xref\n0 {}\n0000000000 65535 f \n", sitios.len() + 1);
    for s in &sitios {
        let _ = writeln!(v, "{s:010} 00000 n ");
    }
    let _ = write!(
        v,
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{tabla}\n%%EOF\n",
        sitios.len() + 1
    );
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en_base64(v: &[u8]) -> String {
        const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        v.chunks(3)
            .flat_map(|c| {
                let n = c.iter().fold(0u32, |a, b| a << 8 | u32::from(*b)) << (8 * (3 - c.len()));
                (0..=c.len()).map(move |i| char::from(L[(n >> (18 - 6 * i) & 63) as usize]))
            })
            .collect()
    }

    fn pagina(ancho: u32, alto: u32) -> String {
        let mut j = Vec::new();
        image::RgbImage::from_pixel(ancho, alto, image::Rgb([250, 250, 250]))
            .write_to(&mut std::io::Cursor::new(&mut j), image::ImageFormat::Jpeg)
            .unwrap();
        en_base64(&j)
    }

    #[test]
    fn cada_objeto_esta_donde_dice_la_tabla() {
        let v = escribir("Canción (1)", &[pagina(80, 113), pagina(80, 60)]).unwrap();
        let t = String::from_utf8_lossy(&v);
        assert!(t.contains("/Count 2"));
        assert!(t.contains("/Width 80 /Height 113"));
        let inicio: usize = t
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let tabla = std::str::from_utf8(&v[inicio..]).unwrap();
        for (i, l) in tabla.lines().skip(3).take(9).enumerate() {
            let en: usize = l[..10].parse().unwrap();
            assert!(v[en..].starts_with(format!("{} 0 obj", i + 1).as_bytes()));
        }
    }

    #[test]
    fn lo_que_no_es_una_pagina_se_rechaza() {
        assert!(escribir("x", &[]).is_err());
        assert!(escribir("x", &["aG9sYQ==".into()]).is_err());
        assert!(escribir("x", &["no base 64!".into()]).is_err());
    }
}
