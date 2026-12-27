//! La canción transcrita como archivo MIDI (formato 1).
//!
//! El tempo se escribe pulso a pulso, así que el archivo dura lo mismo que la
//! grabación y se puede poner encima de ella.

use super::partitura::{Evento, PULSO};
use super::Parte;

/// Divisiones por negra: 40 por cada parte de pulso.
const NEGRA: u32 = 480;

fn largo(mut n: u32, v: &mut Vec<u8>) {
    let mut b = [0u8; 5];
    let mut i = 4;
    b[i] = (n & 0x7f) as u8;
    n >>= 7;
    while n > 0 {
        i -= 1;
        b[i] = (n & 0x7f) as u8 | 0x80;
        n >>= 7;
    }
    v.extend_from_slice(&b[i..]);
}

/// Junta sucesos con su momento en una pista con sus tiempos relativos.
fn pista(mut s: Vec<(u32, u8, Vec<u8>)>) -> Vec<u8> {
    // Con el mismo momento, primero se sueltan las notas que acaban.
    s.sort_by_key(|(t, orden, _)| (*t, *orden));
    let mut v = Vec::new();
    let mut antes = 0;
    for (t, _, b) in s {
        largo(t - antes, &mut v);
        v.extend(b);
        antes = t;
    }
    v.extend([0, 0xff, 0x2f, 0]);
    let mut p = b"MTrk".to_vec();
    p.extend((v.len() as u32).to_be_bytes());
    p.extend(v);
    p
}

fn texto(clase: u8, t: &str) -> Vec<u8> {
    let mut v = vec![0xff, clase];
    largo(t.len() as u32, &mut v);
    v.extend(t.as_bytes());
    v
}

/// Una parte y sus compases, ya en el tono en que se exporta.
pub struct Voz<'a> {
    pub parte: Parte,
    pub nombre: &'a str,
    pub compases: Vec<&'a [Evento]>,
}

#[must_use]
pub fn escribir(
    titulo: &str,
    pulsos: &[f64],
    por_compas: usize,
    quintas: i32,
    menor: bool,
    voces: &[Voz],
) -> Vec<u8> {
    let parte = NEGRA / u32::from(PULSO);
    let mut s = vec![
        (0, 0, texto(3, titulo)),
        (0, 1, vec![0xff, 0x58, 4, por_compas as u8, 2, 24, 8]),
        (
            0,
            1,
            vec![0xff, 0x59, 2, quintas as i8 as u8, u8::from(menor)],
        ),
    ];
    let mut previo = 0;
    for (i, w) in pulsos.windows(2).enumerate() {
        let us = ((w[1] - w[0]) * 1e6).clamp(1.0, 16_777_215.0) as u32;
        if us.abs_diff(previo) > 500 {
            let b = us.to_be_bytes();
            s.push((i as u32 * NEGRA, 2, vec![0xff, 0x51, 3, b[1], b[2], b[3]]));
            previo = us;
        }
    }
    let mut v = b"MThd".to_vec();
    v.extend(6u32.to_be_bytes());
    v.extend(1u16.to_be_bytes());
    v.extend((voces.len() as u16 + 1).to_be_bytes());
    v.extend((NEGRA as u16).to_be_bytes());
    v.extend(pista(s));
    for (k, voz) in voces.iter().enumerate() {
        let (canal, programa) = match voz.parte {
            Parte::Bateria => (9, 0),
            Parte::Voz => (k as u8, 53),
            Parte::Armonia => (k as u8, 0),
            Parte::Bajo => (k as u8, 33),
        };
        let mut s = vec![
            (0, 0, texto(3, voz.nombre)),
            (0, 1, vec![0xc0 | canal, programa]),
        ];
        // Lo que se liga al compás siguiente es una sola nota.
        let mut abiertas: Vec<u8> = Vec::new();
        for (c, eventos) in voz.compases.iter().enumerate() {
            let base = (c * por_compas) as u32 * NEGRA;
            for e in *eventos {
                let a = base + u32::from(e.paso) * parte;
                let b = a + u32::from(e.dura) * parte;
                let sigue = std::mem::take(&mut abiertas);
                for t in &e.tonos {
                    if !(e.paso == 0 && sigue.contains(t)) {
                        s.push((a, 3, vec![0x90 | canal, *t, 88]));
                    }
                    if e.ligado {
                        abiertas.push(*t);
                    } else {
                        s.push((b, 2, vec![0x80 | canal, *t, 0]));
                    }
                }
                for t in sigue
                    .iter()
                    .filter(|t| !(e.paso == 0 && e.tonos.contains(t)))
                {
                    s.push((a, 2, vec![0x80 | canal, *t, 0]));
                }
            }
        }
        let fin = (pulsos.len().saturating_sub(1)) as u32 * NEGRA;
        for t in abiertas {
            s.push((fin, 2, vec![0x80 | canal, t, 0]));
        }
        v.extend(pista(s));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_nota_que_empieza_acaba_y_la_ligada_suena_una_vez() {
        let e = |paso, dura, tono, ligado| Evento {
            paso,
            dura,
            tonos: vec![tono],
            ligado,
        };
        let a = [e(0, 12, 60, false), e(36, 12, 62, true)];
        let b = [e(0, 24, 62, false), e(24, 24, 64, false)];
        let pulsos: Vec<f64> = (0..=8).map(|i| f64::from(i) * 0.5).collect();
        let m = escribir(
            "Prueba",
            &pulsos,
            4,
            -1,
            false,
            &[Voz {
                parte: Parte::Voz,
                nombre: "Voz",
                compases: vec![&a, &b],
            }],
        );
        assert_eq!(&m[..4], b"MThd");
        assert_eq!(m.windows(4).filter(|w| w == b"MTrk").count(), 2);
        // Medio millón de microsegundos por negra: 120.
        assert!(m.windows(6).any(|w| w == [0xff, 0x51, 3, 0x07, 0xa1, 0x20]));
        let suenan = |t: u8| m.windows(3).filter(|w| *w == [0x90, t, 88]).count();
        let callan = |t: u8| m.windows(3).filter(|w| *w == [0x80, t, 0]).count();
        for t in [60, 62, 64] {
            assert_eq!((suenan(t), callan(t)), (1, 1), "{t}");
        }
    }

    #[test]
    fn los_tiempos_largos_se_parten_en_septetos() {
        let l = |n| {
            let mut v = Vec::new();
            largo(n, &mut v);
            v
        };
        assert_eq!(l(0), [0]);
        assert_eq!(l(0x7f), [0x7f]);
        assert_eq!(l(0x80), [0x81, 0]);
        assert_eq!(l(0x1f_ffff), [0xff, 0xff, 0x7f]);
    }
}
