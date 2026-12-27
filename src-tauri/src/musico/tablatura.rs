//! En qué cuerda y traste se toca cada nota.
//!
//! Una misma nota está en varios sitios del mástil. Se busca el camino más
//! cómodo de la canción entera: la mano poco abierta, cerca de donde estaba y
//! mejor abajo que arriba.

use super::partitura::Evento;

/// Trastes de una guitarra corriente.
const TRASTES: u8 = 19;
/// Lo que abarca la mano sin moverse.
const MANO: u8 = 4;
/// Maneras de tocar un mismo ataque que se comparan.
const OPCIONES: usize = 24;

/// Una nota en el mástil. La cuerda 1 es la más aguda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sitio {
    pub midi: u8,
    pub cuerda: u8,
    pub traste: u8,
}

#[derive(Clone)]
struct Postura {
    sitios: Vec<Sitio>,
    coste: f32,
    /// Dónde está la mano; `None` si todo va al aire.
    mano: Option<f32>,
}

fn posturas(tonos: &[u8], cuerdas: &[u8]) -> Vec<Postura> {
    fn seguir(tonos: &[u8], cuerdas: &[u8], llevo: &mut Vec<Sitio>, salida: &mut Vec<Vec<Sitio>>) {
        let Some((t, resto)) = tonos.split_first() else {
            salida.push(llevo.clone());
            return;
        };
        if salida.len() > 4_000 {
            return;
        }
        for (i, c) in cuerdas.iter().enumerate() {
            let cuerda = i as u8 + 1;
            let Some(traste) = t.checked_sub(*c).filter(|x| *x <= TRASTES) else {
                continue;
            };
            if llevo.iter().any(|s| s.cuerda == cuerda) {
                continue;
            }
            let pisados = llevo
                .iter()
                .map(|s| s.traste)
                .chain([traste])
                .filter(|x| *x > 0);
            let (a, b) = pisados.fold((u8::MAX, 0), |(a, b), x| (a.min(x), b.max(x)));
            if b > 0 && b - a > MANO {
                continue;
            }
            llevo.push(Sitio {
                midi: *t,
                cuerda,
                traste,
            });
            seguir(resto, cuerdas, llevo, salida);
            llevo.pop();
        }
    }
    let mut todas = Vec::new();
    seguir(tonos, cuerdas, &mut Vec::new(), &mut todas);
    let mut r: Vec<Postura> = todas
        .into_iter()
        .map(|sitios| {
            let pisados: Vec<f32> = sitios
                .iter()
                .filter(|s| s.traste > 0)
                .map(|s| f32::from(s.traste))
                .collect();
            let n = pisados.len() as f32;
            let menor = pisados.iter().copied().fold(f32::MAX, f32::min);
            let mayor = pisados.iter().copied().fold(0.0, f32::max);
            let mano = (n > 0.0).then_some(menor);
            Postura {
                coste: mano.map_or(0.0, |m| m * 0.12 + (mayor - m) * 0.5) + n * 0.15,
                sitios,
                mano,
            }
        })
        .collect();
    r.sort_by(|a, b| a.coste.total_cmp(&b.coste));
    r.truncate(OPCIONES);
    r
}

/// Lleva una nota a la octava donde el instrumento la alcanza.
fn a_su_alcance(mut t: u8, cuerdas: &[u8]) -> u8 {
    let grave = cuerdas.iter().copied().min().unwrap_or(40);
    let agudo = cuerdas.iter().copied().max().unwrap_or(64) + TRASTES;
    while t < grave {
        t += 12;
    }
    while t > agudo {
        t -= 12;
    }
    t
}

/// La digitación de una serie de ataques. `cuerdas` va de la más aguda a la más
/// grave, en MIDI. Si un ataque no cabe en la mano, se sueltan sus notas de
/// dentro.
#[must_use]
pub fn digitar(eventos: &[&Evento], cuerdas: &[u8]) -> Vec<Vec<Sitio>> {
    let opciones: Vec<Vec<Postura>> = eventos
        .iter()
        .map(|e| {
            let mut t: Vec<u8> = e.tonos.iter().map(|t| a_su_alcance(*t, cuerdas)).collect();
            t.sort_unstable();
            t.dedup();
            t.truncate(8);
            loop {
                if t.len() <= cuerdas.len() {
                    let p = posturas(&t, cuerdas);
                    if !p.is_empty() || t.is_empty() {
                        return p;
                    }
                }
                // El bajo y la melodía son lo último que se quita.
                let medio = t.len() / 2;
                t.remove(medio);
            }
        })
        .collect();
    let mut suma: Vec<Vec<(f32, usize, Option<f32>)>> = Vec::with_capacity(opciones.len());
    for (i, o) in opciones.iter().enumerate() {
        let fila = o
            .iter()
            .map(|p| {
                let (antes, de, mano) = match i.checked_sub(1).map(|j| &suma[j]) {
                    None => (0.0, 0, None),
                    Some(previas) => previas
                        .iter()
                        .enumerate()
                        .map(|(k, (s, _, m))| {
                            let mover = match (m, p.mano) {
                                (Some(a), Some(b)) => (a - b).abs() * 0.35,
                                _ => 0.0,
                            };
                            (s + mover, k, *m)
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .unwrap_or((0.0, 0, None)),
                };
                // Con todo al aire la mano se queda donde estaba.
                (antes + p.coste, de, p.mano.or(mano))
            })
            .collect();
        suma.push(fila);
    }
    let mut r = vec![Vec::new(); eventos.len()];
    let mut k = suma.last().map_or(0, |f| {
        (0..f.len())
            .min_by(|a, b| f[*a].0.total_cmp(&f[*b].0))
            .unwrap_or(0)
    });
    for i in (0..eventos.len()).rev() {
        if let Some(p) = opciones[i].get(k) {
            r[i].clone_from(&p.sitios);
            k = suma[i][k].1;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUITARRA: [u8; 6] = [64, 59, 55, 50, 45, 40];

    fn e(tonos: &[u8]) -> Evento {
        Evento {
            paso: 0,
            dura: 12,
            tonos: tonos.to_vec(),
            ligado: false,
        }
    }

    #[test]
    fn el_do_mayor_sale_en_su_postura_de_siempre() {
        let d = digitar(&[&e(&[48, 52, 55, 60, 64])], &GUITARRA);
        let mut s: Vec<(u8, u8)> = d[0].iter().map(|s| (s.cuerda, s.traste)).collect();
        s.sort_unstable();
        assert_eq!(s, [(1, 0), (2, 1), (3, 0), (4, 2), (5, 3)]);
    }

    #[test]
    fn una_escala_arriba_no_salta_por_el_mastil_y_todo_suena_bien() {
        let ev: Vec<Evento> = [67, 69, 71, 72, 74, 76].map(|t| e(&[t])).into();
        let d = digitar(&ev.iter().collect::<Vec<_>>(), &GUITARRA);
        for (s, x) in d.iter().zip(&ev) {
            assert_eq!(
                GUITARRA[usize::from(s[0].cuerda - 1)] + s[0].traste,
                x.tonos[0]
            );
        }
        let t: Vec<i32> = d.iter().map(|s| i32::from(s[0].traste)).collect();
        assert!(t.windows(2).all(|w| (w[0] - w[1]).abs() <= 5), "{t:?}");
    }

    #[test]
    fn lo_que_no_cabe_se_adapta_y_nunca_falla() {
        let d = digitar(
            &[
                &e(&[28, 100]),
                &e(&[40, 41, 42, 43, 44, 45, 46, 47]),
                &e(&[60]),
            ],
            &GUITARRA,
        );
        assert!(d.iter().all(|s| !s.is_empty()));
    }
}
