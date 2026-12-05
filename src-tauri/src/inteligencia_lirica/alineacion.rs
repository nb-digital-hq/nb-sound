//! Alineación de una letra conocida con lo que el modelo oyó.
//!
//! El texto de referencia manda: la transcripción solo aporta **anclas**, palabras
//! de la letra que se reconocen en el audio con su tiempo. Se alinean las dos
//! secuencias con programación dinámica (Needleman-Wunsch), con un parecido que
//! combina la escritura y una clave fonética, de modo que una palabra omitida o
//! añadida por la transcripción, una variante de escritura o un estribillo que la
//! letra repite son huecos y emparejamientos, no un desplazamiento de todo lo que
//! viene detrás.
//!
//! Con las anclas, la letra se trocea en **tramos** de menos de 30 s y cada tramo
//! se alinea acústicamente contra su audio forzando el texto en el modelo
//! (`whisper::Modelo::alinear`): es ahí donde cada palabra recibe su tiempo. Las
//! palabras que caen entre dos anclas demasiado separadas (una estrofa que esta
//! versión no canta, un instrumental largo) se quedan **sin tiempo** y marcadas
//! como poco fiables, en lugar de repartirlas a ojo.

use super::texto;

/// Una palabra oída, con su tiempo en segundos.
#[derive(Debug, Clone, PartialEq)]
pub struct Oida {
    pub normal: String,
    pub inicio: f64,
    pub fin: f64,
}

/// Lo que la alineación sabe de cada palabra de la referencia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ancla {
    pub inicio: f64,
    pub fin: f64,
    /// El parecido con la palabra oída.
    pub parecido: f32,
}

const HUECO: f32 = -0.6;
/// Por debajo de esto, dos palabras no se emparejan: es un hueco en cada lado.
const UMBRAL_PAR: f32 = 0.55;

/// Para cada palabra de la referencia (ya normalizada), su ancla si se oyó.
#[must_use]
pub fn anclar(referencia: &[String], oidas: &[Oida]) -> Vec<Option<Ancla>> {
    let (n, m) = (referencia.len(), oidas.len());
    let mut salida = vec![None; n];
    if n == 0 || m == 0 {
        return salida;
    }
    // Puntuación: un par suma su parecido escalado (-1 a 1); los huecos restan.
    let ix = |i: usize, j: usize| i * (m + 1) + j;
    let mut p = vec![0f32; (n + 1) * (m + 1)];
    let mut t = vec![0u8; (n + 1) * (m + 1)];
    for i in 1..=n {
        p[ix(i, 0)] = HUECO * i as f32;
        t[ix(i, 0)] = 1;
    }
    for j in 1..=m {
        p[ix(0, j)] = HUECO * j as f32;
        t[ix(0, j)] = 2;
    }
    for i in 1..=n {
        for j in 1..=m {
            let s = texto::parecido(&referencia[i - 1], &oidas[j - 1].normal);
            let par = if s >= UMBRAL_PAR { 2.0 * s - 0.5 } else { -1.0 };
            let d = p[ix(i - 1, j - 1)] + par;
            let a = p[ix(i - 1, j)] + HUECO;
            let b = p[ix(i, j - 1)] + HUECO;
            let (v, k) = if d >= a && d >= b {
                (d, 0)
            } else if a >= b {
                (a, 1)
            } else {
                (b, 2)
            };
            p[ix(i, j)] = v;
            t[ix(i, j)] = k;
        }
    }
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        match t[ix(i, j)] {
            0 => {
                let s = texto::parecido(&referencia[i - 1], &oidas[j - 1].normal);
                if s >= UMBRAL_PAR {
                    let o = &oidas[j - 1];
                    salida[i - 1] = Some(Ancla {
                        inicio: o.inicio,
                        fin: o.fin,
                        parecido: s,
                    });
                }
                i -= 1;
                j -= 1;
            }
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    salida
}

/// Un tramo de la referencia para alinear acústicamente: palabras `desde..hasta`
/// contra el audio `[inicio, fin]` en segundos.
#[derive(Debug, Clone, PartialEq)]
pub struct Tramo {
    pub desde: usize,
    pub hasta: usize,
    pub inicio: f64,
    pub fin: f64,
}

/// Lo que puede durar un tramo: una ventana del modelo (30 s) con margen.
pub const MAX_TRAMO_SEG: f64 = 28.0;
/// Margen antes y después de las anclas de un tramo.
const MARGEN: f64 = 0.6;

/// Trocea la referencia en tramos que caben en una ventana. Las palabras que no
/// caben en ninguno (entre dos anclas a más de una ventana de distancia y sin
/// anclas propias) no van en ningún tramo.
#[must_use]
pub fn tramos(anclas: &[Option<Ancla>], duracion: f64) -> Vec<Tramo> {
    let n = anclas.len();
    let mut salida = Vec::new();
    let anclada: Vec<usize> = (0..n).filter(|i| anclas[*i].is_some()).collect();
    if anclada.is_empty() {
        return salida;
    }
    // Los límites de tiempo de cada palabra: entre el fin del ancla anterior y el
    // inicio de la siguiente.
    let antes = |i: usize| -> f64 {
        (0..i)
            .rev()
            .find_map(|k| anclas[k].map(|a| a.fin))
            .unwrap_or(0.0)
    };
    let despues = |i: usize| -> f64 {
        (i + 1..n)
            .find_map(|k| anclas[k].map(|a| a.inicio))
            .unwrap_or(duracion)
    };
    let mut i = 0;
    while i < n {
        let lo = anclas[i].map_or_else(|| antes(i), |a| a.inicio);
        let inicio = (lo - MARGEN).max(0.0);
        let mut hasta = i;
        let mut fin = inicio;
        while hasta < n {
            let hi = anclas[hasta].map_or_else(|| despues(hasta), |a| a.fin);
            let candidato = (hi + MARGEN).min(duracion);
            if candidato - inicio > MAX_TRAMO_SEG {
                break;
            }
            fin = candidato;
            hasta += 1;
        }
        if hasta == i {
            // Ni una palabra cabe: queda sin tiempo.
            i += 1;
            continue;
        }
        salida.push(Tramo {
            desde: i,
            hasta,
            inicio,
            fin,
        });
        i = hasta;
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ref_(s: &str) -> Vec<String> {
        s.split_whitespace().map(texto::normalizar).collect()
    }

    fn oidas(s: &[(&str, f64)]) -> Vec<Oida> {
        s.iter()
            .map(|(w, t)| Oida {
                normal: texto::normalizar(w),
                inicio: *t,
                fin: t + 0.3,
            })
            .collect()
    }

    #[test]
    fn una_palabra_omitida_por_la_transcripcion_no_desplaza_las_siguientes() {
        let r = ref_("yo te quiero tanto mi amor");
        let o = oidas(&[
            ("yo", 1.0),
            ("te", 1.4),
            ("tanto", 2.2),
            ("mi", 2.6),
            ("amor", 3.0),
        ]);
        let a = anclar(&r, &o);
        assert_eq!(a[2], None, "quiero no se oyó");
        assert_eq!(a[3].unwrap().inicio, 2.2);
        assert_eq!(a[5].unwrap().inicio, 3.0);
    }

    #[test]
    fn una_palabra_anadida_por_la_transcripcion_se_salta() {
        let r = ref_("dame tu mano");
        let o = oidas(&[("dame", 1.0), ("eh", 1.2), ("tu", 1.5), ("mano", 1.9)]);
        let a = anclar(&r, &o);
        assert_eq!(
            a.iter().map(|x| x.unwrap().inicio).collect::<Vec<_>>(),
            [1.0, 1.5, 1.9]
        );
    }

    #[test]
    fn un_estribillo_repetido_se_empareja_en_orden() {
        let r = ref_("oh oh oh la noche es nuestra oh oh oh la noche es nuestra");
        let mut v = Vec::new();
        let mut t = 0.0;
        for w in "oh oh oh la noche es nuestra oh oh oh la noche es nuestra".split(' ') {
            v.push((w, t));
            t += 0.5;
        }
        let a = anclar(&r, &oidas(&v));
        let tiempos: Vec<f64> = a.iter().map(|x| x.unwrap().inicio).collect();
        assert!(tiempos.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(tiempos[7], 3.5, "el segundo estribillo es el segundo");
    }

    #[test]
    fn las_variantes_de_escritura_se_reconocen() {
        let r = ref_("vamos pa' la calle");
        let o = oidas(&[("bamos", 0.0), ("pa", 0.4), ("la", 0.6), ("caye", 0.9)]);
        assert!(anclar(&r, &o).iter().all(Option::is_some));
    }

    #[test]
    fn un_instrumental_largo_deja_sin_tiempo_lo_que_no_cabe() {
        // Ancla a los 10 s, un hueco de 80 s con dos palabras no oídas y otra ancla.
        let mut a = vec![None; 4];
        a[0] = Some(Ancla {
            inicio: 10.0,
            fin: 10.3,
            parecido: 1.0,
        });
        a[3] = Some(Ancla {
            inicio: 90.0,
            fin: 90.3,
            parecido: 1.0,
        });
        let t = tramos(&a, 120.0);
        let cubiertas: Vec<usize> = t.iter().flat_map(|t| t.desde..t.hasta).collect();
        assert!(cubiertas.contains(&0) && cubiertas.contains(&3));
        assert!(t.iter().all(|t| t.fin - t.inicio <= MAX_TRAMO_SEG + 1e-9));
    }

    #[test]
    fn sin_anclas_no_hay_tramos() {
        assert!(tramos(&[None, None], 60.0).is_empty());
    }
}
