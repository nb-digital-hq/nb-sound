//! Del sonido de un instrumento a sus notas, con Basic Pitch (Apache-2.0) en ONNX.
//!
//! El modelo mira ventanas de dos segundos y dice, para cada tecla del piano,
//! cuánto suena y si acaba de atacarse. Aquí se decodifica como en la
//! implementación de referencia: cada ataque se sigue hasta que se apaga y lo
//! que queda sin ataque claro se recoge después, empezando por lo más fuerte.

use std::path::Path;

use super::Nota;
use crate::error::{NsError, NsResult};

/// El modelo dentro de su agregado.
pub const ARCHIVO: &str = "nmp.onnx";
/// La tasa a la que oye el modelo.
pub const TASA: u32 = 22_050;
pub const TECLAS: usize = 88;
/// La tecla más grave del piano, en MIDI.
pub const PRIMERA: u8 = 21;

const VENTANA: usize = 43_844;
const MARCO: usize = 256;
const MARCOS: usize = 172;
/// Marcos que se tiran a cada lado de la ventana.
const BORDE: usize = 15;
const UTILES: usize = MARCOS - 2 * BORDE;
const SALTO: usize = VENTANA - 2 * BORDE * MARCO;
/// Ventanas por pasada.
const LOTE: usize = 8;

/// Cuánto suena cada tecla en cada instante.
#[derive(Debug, Clone)]
pub struct Activacion {
    /// Segundos de la canción por cada uno que oyó el modelo: al afinarla, la
    /// canción se estira o se encoge un poco.
    pub escala: f64,
    pub suena: Vec<[f32; TECLAS]>,
    pub ataca: Vec<[f32; TECLAS]>,
}

/// El instante de un marco. Las ventanas no miden un número entero de marcos,
/// así que se cuenta desde la suya: con el paso medio, el error crece.
#[must_use]
pub fn instante(marco: usize) -> f64 {
    ((marco / UTILES) * SALTO + (marco % UTILES) * MARCO) as f64 / f64::from(TASA)
}

fn marco_en(seg: f64) -> usize {
    let m = (seg.max(0.0) * f64::from(TASA)) as usize;
    (m / SALTO) * UTILES + ((m % SALTO) / MARCO).min(UTILES - 1)
}

impl Activacion {
    /// Lo que suena de media cada tecla en un intervalo.
    #[must_use]
    pub fn media(&self, desde: f64, hasta: f64) -> [f32; TECLAS] {
        let a = marco_en(desde / self.escala).min(self.suena.len());
        let b = marco_en(hasta / self.escala).clamp(a, self.suena.len());
        let mut m = [0.0; TECLAS];
        for f in &self.suena[a..b] {
            for (x, v) in m.iter_mut().zip(f) {
                *x += v;
            }
        }
        m.map(|v| v / (b - a).max(1) as f32)
    }
}

pub struct Modelo {
    sesion: ort::session::Session,
}

impl Modelo {
    /// # Errors
    ///
    /// [`NsError::ComponentUnavailable`] si falta el modelo u ONNX Runtime.
    pub fn abrir(dir: &Path, hilos: usize) -> NsResult<Self> {
        let sesion = ort::session::Session::builder(crate::onnx::entorno()?)
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_threads(hilos.max(1))
            .map_err(|_| NsError::ComponentUnavailable)?
            .with_intra_op_spinning(false)
            .map_err(|_| NsError::ComponentUnavailable)?
            .commit_from_file(dir.join(ARCHIVO))
            .map_err(|_| NsError::ComponentUnavailable)?;
        Ok(Self { sesion })
    }

    /// Escucha un instrumento en mono a [`TASA`]. `desafinado` es cuánto se
    /// desvía la grabación, en semitonos: el modelo la oye ya afinada, que si no
    /// duda entre dos teclas. `seguir` recibe el avance de 0 a 1 y para el
    /// trabajo al devolver `false`.
    ///
    /// # Errors
    ///
    /// [`NsError::Cancelled`]; [`NsError::Internal`] si la inferencia falla.
    pub fn escuchar(
        &mut self,
        x: &[f32],
        desafinado: f64,
        seguir: &mut dyn FnMut(f64) -> bool,
    ) -> NsResult<Activacion> {
        let escala = if desafinado.abs() < 0.04 {
            1.0
        } else {
            2f64.powf(-desafinado / 12.0)
        };
        let x = &*afinar(x, escala);
        let margen = BORDE * MARCO;
        let ventanas = (x.len() + margen).div_ceil(SALTO);
        let mut a = Activacion {
            escala,
            suena: Vec::new(),
            ataca: Vec::new(),
        };
        for lote in (0..ventanas).collect::<Vec<_>>().chunks(LOTE) {
            if !seguir(lote[0] as f64 / ventanas as f64) {
                return Err(NsError::Cancelled);
            }
            let mut entrada = vec![0f32; lote.len() * VENTANA];
            for (i, v) in lote.iter().enumerate() {
                for j in 0..VENTANA {
                    if let Some(m) = (v * SALTO + j).checked_sub(margen).and_then(|k| x.get(k)) {
                        entrada[i * VENTANA + j] = *m;
                    }
                }
            }
            let t = ort::value::Tensor::from_array(([lote.len(), VENTANA, 1], entrada))
                .map_err(|_| NsError::Internal)?;
            let salidas = self
                .sesion
                .run(ort::inputs!["serving_default_input_2:0" => t])
                .map_err(|_| NsError::Internal)?;
            for (nombre, destino) in [
                ("StatefulPartitionedCall:1", &mut a.suena),
                ("StatefulPartitionedCall:2", &mut a.ataca),
            ] {
                let (_, datos) = salidas
                    .get(nombre)
                    .ok_or(NsError::Internal)?
                    .try_extract_tensor::<f32>()
                    .map_err(|_| NsError::Internal)?;
                if datos.len() != lote.len() * MARCOS * TECLAS {
                    return Err(NsError::Internal);
                }
                for v in datos.as_chunks::<{ MARCOS * TECLAS }>().0 {
                    destino.extend(
                        v.as_chunks::<TECLAS>()
                            .0
                            .iter()
                            .skip(BORDE)
                            .take(UTILES)
                            .copied(),
                    );
                }
            }
        }
        let n = marco_en(x.len() as f64 / f64::from(TASA)).min(a.suena.len());
        a.suena.truncate(n);
        a.ataca.truncate(n);
        Ok(a)
    }
}

/// Lee el audio a otro paso, que cambia su tono.
fn afinar(x: &[f32], paso: f64) -> std::borrow::Cow<'_, [f32]> {
    if paso == 1.0 || x.len() < 4 {
        return x.into();
    }
    let n = ((x.len() - 1) as f64 / paso) as usize;
    let en = |i: usize| x[i.min(x.len() - 1)];
    (0..n)
        .map(|k| {
            let p = k as f64 * paso;
            let i = p as usize;
            let t = (p - i as f64) as f32;
            // Hermite de cuatro puntos: con pasos casi de uno no se nota.
            let (a, b, c, d) = (en(i.saturating_sub(1)), en(i), en(i + 1), en(i + 2));
            let (m, n) = ((c - a) * 0.5, (d - b) * 0.5);
            let r = b - c;
            (((m + n + 2.0 * r) * t - (2.0 * m + n + 3.0 * r)) * t + m) * t + b
        })
        .collect()
}

/// Cómo de exigente es la lectura de un instrumento.
#[derive(Debug, Clone, Copy)]
pub struct Umbrales {
    pub ataque: f32,
    pub sonido: f32,
    /// Lo más corto que cuenta como nota, en marcos de 11,6 ms.
    pub minimo: usize,
    pub grave: u8,
    pub agudo: u8,
}

/// Marcos por debajo del umbral que cierran una nota.
const SILENCIO: usize = 11;

/// Las notas de una activación, por orden de inicio.
#[must_use]
pub fn decodificar(a: &Activacion, u: Umbrales) -> Vec<Nota> {
    let n = a.suena.len();
    if n < 4 {
        return Vec::new();
    }
    let vale = |k: usize| (u.grave..=u.agudo).contains(&(PRIMERA + k as u8));
    let limpia = |m: &Vec<[f32; TECLAS]>| -> Vec<[f32; TECLAS]> {
        m.iter()
            .map(|f| std::array::from_fn(|k| if vale(k) { f[k] } else { 0.0 }))
            .collect()
    };
    let suena = limpia(&a.suena);
    let mut ataca = limpia(&a.ataca);
    // Una subida brusca del sonido también es un ataque.
    let mut tope = 0f32;
    let mut subida = vec![[0f32; TECLAS]; n];
    for i in 2..n {
        for k in 0..TECLAS {
            let d = (suena[i][k] - suena[i - 1][k])
                .min(suena[i][k] - suena[i - 2][k])
                .max(0.0);
            subida[i][k] = d;
            tope = tope.max(d);
        }
    }
    let mayor = ataca.iter().flatten().fold(0f32, |m, v| m.max(*v));
    if tope > 0.0 {
        for (f, s) in ataca.iter_mut().zip(&subida) {
            for (v, d) in f.iter_mut().zip(s) {
                *v = v.max(d / tope * mayor);
            }
        }
    }

    let mut queda = suena.clone();
    let mut notas = Vec::new();
    let borrar = |q: &mut Vec<[f32; TECLAS]>, i: usize, k: usize| {
        q[i][k] = 0.0;
        if k > 0 {
            q[i][k - 1] = 0.0;
        }
        if k + 1 < TECLAS {
            q[i][k + 1] = 0.0;
        }
    };
    let escala = a.escala;
    let mut poner = |a: usize, b: usize, k: usize| {
        let fuerza = suena[a..b].iter().map(|f| f[k]).sum::<f32>() / (b - a) as f32;
        notas.push(Nota {
            inicio: instante(a) * escala,
            fin: instante(b) * escala,
            tono: PRIMERA + k as u8,
            fuerza,
        });
    };
    // Del final al principio: un ataque corta la nota anterior de su tecla.
    for i in (1..n - 1).rev() {
        for k in (0..TECLAS).rev() {
            let v = ataca[i][k];
            if v < u.ataque || v <= ataca[i - 1][k] || v <= ataca[i + 1][k] {
                continue;
            }
            let (mut j, mut calla) = (i + 1, 0);
            while j < n - 1 && calla < SILENCIO {
                calla = if queda[j][k] < u.sonido { calla + 1 } else { 0 };
                j += 1;
            }
            let fin = j - calla;
            if fin <= i + u.minimo {
                continue;
            }
            for m in i..fin {
                borrar(&mut queda, m, k);
            }
            poner(i, fin, k);
        }
    }
    // Lo que suena sin un ataque claro, de lo más fuerte a lo más flojo.
    let mut resto: Vec<(f32, usize, usize)> = queda
        .iter()
        .enumerate()
        .flat_map(|(i, f)| f.iter().enumerate().map(move |(k, v)| (*v, i, k)))
        .filter(|(v, _, _)| *v > u.sonido)
        .collect();
    resto.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, medio, k) in resto {
        if queda[medio][k] <= u.sonido {
            continue;
        }
        let (mut j, mut calla) = (medio + 1, 0);
        while j < n - 1 && calla < SILENCIO {
            calla = if queda[j][k] < u.sonido { calla + 1 } else { 0 };
            borrar(&mut queda, j, k);
            j += 1;
        }
        let fin = (j - calla).max(medio + 1);
        let (mut i, mut calla) = (medio, 0);
        while i > 0 && calla < SILENCIO {
            i -= 1;
            calla = if queda[i][k] < u.sonido { calla + 1 } else { 0 };
            borrar(&mut queda, i, k);
        }
        borrar(&mut queda, medio, k);
        let inicio = i + calla;
        if fin > inicio + u.minimo {
            poner(inicio, fin, k);
        }
    }
    notas.sort_by(|a, b| a.inicio.total_cmp(&b.inicio).then(a.tono.cmp(&b.tono)));
    notas
}

/// Una sola nota a la vez: la voz y el bajo. Entre las que se pisan gana la que
/// más se oye, y de la otra queda lo que sobresalga si da para una nota.
#[must_use]
pub fn una_a_una(notas: &[Nota], minimo_seg: f64) -> Vec<Nota> {
    let mut orden: Vec<&Nota> = notas.iter().collect();
    let peso = |n: &Nota| f64::from(n.fuerza) * (n.fin - n.inicio).min(1.0).sqrt();
    orden.sort_by(|a, b| peso(b).total_cmp(&peso(a)));
    let mut puestas: Vec<Nota> = Vec::new();
    for n in orden {
        let mut trozos = vec![(n.inicio, n.fin)];
        for p in &puestas {
            trozos = trozos
                .into_iter()
                .flat_map(|(a, b)| {
                    [(a, b.min(p.inicio)), (a.max(p.fin), b)]
                        .into_iter()
                        .filter(|(a, b)| b > a)
                        .collect::<Vec<_>>()
                })
                .collect();
        }
        for (inicio, fin) in trozos {
            if fin - inicio >= minimo_seg {
                puestas.push(Nota { inicio, fin, ..*n });
            }
        }
    }
    puestas.sort_by(|a, b| a.inicio.total_cmp(&b.inicio));
    puestas
}

#[cfg(test)]
mod tests {
    use super::*;

    const U: Umbrales = Umbrales {
        ataque: 0.5,
        sonido: 0.3,
        minimo: 6,
        grave: 21,
        agudo: 108,
    };

    #[test]
    fn el_reloj_de_los_marcos_va_y_vuelve() {
        assert!((instante(UTILES) - SALTO as f64 / 22_050.0).abs() < 1e-9);
        for m in [0, 1, 100, 141, 142, 5000] {
            assert_eq!(marco_en(instante(m) + 1e-6), m);
        }
    }

    #[test]
    fn un_ataque_parte_dos_notas_iguales_y_lo_debil_no_cuenta() {
        let mut a = Activacion {
            escala: 1.0,
            suena: vec![[0.0; TECLAS]; 120],
            ataca: vec![[0.0; TECLAS]; 120],
        };
        for m in &mut a.suena[10..70] {
            m[39] = 0.8;
            m[60] = 0.1;
        }
        a.ataca[10][39] = 0.9;
        a.ataca[40][39] = 0.9;
        let n = decodificar(&a, U);
        assert_eq!(n.len(), 2, "{n:?}");
        assert!(n.iter().all(|x| x.tono == 60));
        assert!((n[1].inicio - instante(40)).abs() < 0.02);
        assert!(n[0].fin <= n[1].inicio + 0.02);
    }

    #[test]
    fn afinar_corrige_el_tono() {
        let hz = |f: f64| -> Vec<f32> {
            (0..22_050)
                .map(|i| (std::f64::consts::TAU * f * f64::from(i) / 22_050.0).sin() as f32)
                .collect()
        };
        let alto = hz(440.0 * 2f64.powf(0.3 / 12.0));
        let bien = hz(440.0);
        let y = afinar(&alto, 2f64.powf(-0.3 / 12.0));
        assert!(y.len() > alto.len());
        for i in (100..20_000).step_by(501) {
            assert!((y[i] - bien[i]).abs() < 0.02);
        }
    }

    #[test]
    fn la_voz_se_queda_con_una_nota_a_la_vez() {
        let n = |inicio, fin, tono, fuerza| Nota {
            inicio,
            fin,
            tono,
            fuerza,
        };
        let v = una_a_una(
            &[
                n(0.0, 1.0, 60, 0.9),
                n(0.5, 1.5, 72, 0.4),
                n(2.0, 3.0, 62, 0.5),
            ],
            0.1,
        );
        assert_eq!(v.iter().map(|x| x.tono).collect::<Vec<_>>(), [60, 72, 62]);
        assert!(
            v.windows(2).all(|p| p[0].fin <= p[1].inicio + 1e-9),
            "{v:?}"
        );
    }
}
