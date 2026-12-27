//! Pone de acuerdo lo leído en varias fotos de la misma persona.
//!
//! Con una sola, una sombra parece barba y unas gafas prestadas parecen suyas. Con
//! varias, manda lo que más se repite.

use super::rostro::Rostro;

/// Lo que más se repite, sin contar lo que no se ve; en un empate, lo de antes.
fn lo_comun<T: PartialEq + Copy>(v: impl Iterator<Item = Option<T>>) -> Option<T> {
    let v: Vec<T> = v.flatten().collect();
    let veces = |x: &T| v.iter().filter(|o| *o == x).count();
    let mas = v.iter().map(veces).max()?;
    v.iter().find(|x| veces(x) == mas).copied()
}

/// Si lo lleva en más de la mitad de las fotos.
fn suele(v: &[Rostro], tiene: impl Fn(&Rostro) -> bool) -> bool {
    v.iter().filter(|r| tiene(r)).count() * 2 > v.len()
}

fn rgb(c: &str) -> [f32; 3] {
    [1, 3, 5].map(|i| {
        c.get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .map_or(0.0, f32::from)
    })
}

/// El color que menos se aleja de los demás: uno de verdad, no una mezcla.
fn color_comun(v: &[Rostro]) -> Option<String> {
    let colores: Vec<&String> = v.iter().filter_map(|r| r.pelo.as_ref()).collect();
    let resto = |c: &str| -> f32 {
        let c = rgb(c);
        let lejos = |o: &&String| {
            let o = rgb(o);
            (0..3).map(|k| (c[k] - o[k]).powi(2)).sum::<f32>().sqrt()
        };
        colores.iter().map(lejos).sum()
    };
    colores
        .iter()
        .min_by(|a, b| resto(a).total_cmp(&resto(b)))
        .map(|c| (*c).clone())
}

/// Los rasgos de alguien a partir de sus fotos, de la mejor a la peor. La ropa es la
/// de la primera.
#[must_use]
pub fn acordar(v: &[Rostro]) -> Option<Rostro> {
    let mejor = v.first()?;
    let tocado = suele(v, |r| r.tocado.is_some())
        .then(|| v.iter().find(|r| r.tocado.is_some()))
        .flatten();
    let barba = if suele(v, |r| r.barba.is_some_and(|b| b > 0)) {
        lo_comun(v.iter().map(|r| r.barba.filter(|b| *b > 0)))
    } else {
        mejor.barba.map(|_| 0)
    };
    let gafas = suele(v, |r| r.gafas > 0)
        .then(|| lo_comun(v.iter().map(|r| Some(r.gafas).filter(|g| *g > 0))))
        .flatten();
    // Bajo un sombrero no se ve cómo es el pelo.
    let libres = || v.iter().filter(|r| r.tocado.is_none());
    let largo = lo_comun(libres().map(|r| r.largo));
    Some(Rostro {
        pelo: color_comun(v),
        largo: largo.or_else(|| lo_comun(v.iter().map(|r| r.largo))),
        volumen: lo_comun(libres().map(|r| r.volumen)),
        flequillo: lo_comun(libres().map(|r| r.flequillo)),
        rizo: lo_comun(libres().map(|r| r.rizo)),
        barba,
        gafas: gafas.unwrap_or(0),
        tocado: tocado.and_then(|r| r.tocado),
        color_tocado: tocado.and_then(|r| r.color_tocado.clone()),
        aretes: suele(v, |r| r.aretes),
        cadena: suele(v, |r| r.cadena),
        ..mejor.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::super::rostro::Tocado;
    use super::*;

    fn con(barba: u8, gafas: u8, pelo: &str, ropa: &str) -> Rostro {
        Rostro {
            barba: Some(barba),
            gafas,
            pelo: Some(pelo.into()),
            ropa: Some(ropa.into()),
            largo: Some(1),
            ..Rostro::default()
        }
    }

    #[test]
    fn una_foto_rara_no_decide() {
        let r = acordar(&[
            con(2, 1, "#202020", "#aa0000"),
            con(0, 0, "#241c18", "#00aa00"),
            con(0, 0, "#f0e0a0", "#0000aa"),
        ])
        .unwrap();
        assert_eq!((r.barba, r.gafas), (Some(0), 0));
        assert_eq!(r.pelo.as_deref(), Some("#202020"));
        assert_eq!(r.ropa.as_deref(), Some("#aa0000"));
    }

    #[test]
    fn lo_que_se_repite_se_queda() {
        let con_gorra = Rostro {
            tocado: Some(Tocado::Gorra),
            ..con(3, 2, "#202020", "#aa0000")
        };
        let sin = con(1, 0, "#202020", "#fff000");
        let r = acordar(&[sin, con_gorra.clone(), con_gorra]).unwrap();
        assert_eq!(
            (r.barba, r.gafas, r.tocado),
            (Some(3), 2, Some(Tocado::Gorra))
        );
        assert_eq!(acordar(&[]), None);
    }
}
