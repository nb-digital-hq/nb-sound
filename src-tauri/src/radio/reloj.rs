//! El reloj virtual de las emisoras propias (ADR-021).
//!
//! Una emisora no tiene cola: tiene una programación infinita que depende solo
//! de su semilla, de sus pistas y de la hora. Quien sintoniza a las 10:42 oye lo
//! que suena a las 10:42, a mitad de canción si toca, igual que una radio de
//! verdad; y dos aparatos con los mismos datos oyen lo mismo sin hablar entre sí
//! (el teléfono por NB Sound Mobile o los invitados de la fiesta por la red
//! local), porque calcularlo no necesita servidor ni estado guardado.
//!
//! El algoritmo es deliberadamente simple para que otra implementación (Dart,
//! JavaScript) lo reproduzca bit a bit:
//!
//! 1. Las pistas se ordenan por id: el orden de llegada no cuenta.
//! 2. El tiempo se mide en milisegundos desde [`EPOCA_MS`] (1 de enero de 2026,
//!    00:00 UTC). Un **ciclo** dura la suma de las duraciones; todos los ciclos
//!    duran lo mismo, así que el ciclo `k` empieza en `k · total`.
//! 3. El orden de las pistas dentro del ciclo `k` es una permutación de
//!    Fisher–Yates con un generador SplitMix64 sembrado con
//!    `mezclar(semilla, k)`. Si el ciclo empezaría con la pista con que acabó
//!    el anterior, se intercambian sus dos primeras: nunca suena dos veces
//!    seguida la misma.
//! 4. Dentro del ciclo, se recorren las duraciones hasta caer en el instante.
//!
//! Se descartó guardar la programación generada (habría que sincronizarla) y
//! usar el reloj del sistema como semilla directa (dos equipos con relojes
//! desfasados unos segundos oirían canciones distintas en los bordes; con el
//! ciclo, solo se desfasan esos segundos).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 2026-01-01T00:00:00Z en milisegundos Unix.
pub const EPOCA_MS: i64 = 1_767_225_600_000;

/// Duración mínima que se le reconoce a una pista: una pista de cero segundos
/// (etiquetas rotas) haría un ciclo vacío.
const DURACION_MINIMA_MS: u64 = 1_000;

/// Una pista de la emisora con su duración.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PistaReloj {
    pub id: i64,
    pub duracion_ms: u64,
}

/// Lo que suena (o sonó, o sonará) en un instante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Emision {
    #[ts(type = "number")]
    pub pista_id: i64,
    /// Cuándo empezó, en milisegundos Unix.
    #[ts(type = "number")]
    pub inicio_ms: i64,
    #[ts(type = "number")]
    pub duracion_ms: u64,
}

impl Emision {
    #[must_use]
    pub fn fin_ms(&self) -> i64 {
        self.inicio_ms
            .saturating_add(i64::try_from(self.duracion_ms).unwrap_or(i64::MAX))
    }
}

/// SplitMix64: un paso. Es el generador de referencia para sembrar otros y se
/// implementa en tres líneas en cualquier lenguaje.
#[must_use]
pub fn splitmix64(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *estado;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// La semilla del ciclo `k` de una emisora.
#[must_use]
pub fn mezclar(semilla: u64, ciclo: u64) -> u64 {
    let mut s = semilla ^ ciclo.wrapping_mul(0xD1B5_4A32_D192_ED03);
    splitmix64(&mut s)
}

/// Un entero uniforme en `0..n` sin sesgo apreciable (multiplicación de 128
/// bits, el método de Lemire sin rechazo: para `n` de miles el sesgo es de
/// 1e-15).
fn por_debajo(estado: &mut u64, n: u64) -> u64 {
    let x = u128::from(splitmix64(estado));
    ((x * u128::from(n)) >> 64) as u64
}

/// El reloj de una emisora.
#[derive(Debug, Clone)]
pub struct Reloj {
    semilla: u64,
    pistas: Vec<PistaReloj>,
    total_ms: u64,
}

impl Reloj {
    /// `None` si no hay pistas.
    #[must_use]
    pub fn nuevo(semilla: u64, mut pistas: Vec<PistaReloj>) -> Option<Self> {
        pistas.sort_by_key(|p| p.id);
        pistas.dedup_by_key(|p| p.id);
        for p in &mut pistas {
            p.duracion_ms = p.duracion_ms.max(DURACION_MINIMA_MS);
        }
        let total_ms = pistas.iter().map(|p| p.duracion_ms).sum::<u64>();
        (total_ms > 0).then_some(Self {
            semilla,
            pistas,
            total_ms,
        })
    }

    #[must_use]
    pub fn total_ms(&self) -> u64 {
        self.total_ms
    }

    #[must_use]
    pub fn cantidad(&self) -> usize {
        self.pistas.len()
    }

    /// El orden de las pistas (índices en `self.pistas`) en el ciclo `k`.
    #[must_use]
    pub fn orden_del_ciclo(&self, ciclo: u64) -> Vec<usize> {
        let mut orden = self.permutacion(ciclo);
        if ciclo > 0 && orden.len() > 1 {
            let ultima_anterior = *self.permutacion(ciclo - 1).last().unwrap_or(&0);
            if orden[0] == ultima_anterior {
                orden.swap(0, 1);
            }
        }
        orden
    }

    fn permutacion(&self, ciclo: u64) -> Vec<usize> {
        let mut orden: Vec<usize> = (0..self.pistas.len()).collect();
        let mut estado = mezclar(self.semilla, ciclo);
        for i in (1..orden.len()).rev() {
            let j = por_debajo(&mut estado, i as u64 + 1) as usize;
            orden.swap(i, j);
        }
        orden
    }

    /// Lo que suena en `ahora_ms` (Unix) y cuánto lleva sonando.
    #[must_use]
    pub fn en(&self, ahora_ms: i64) -> (Emision, u64) {
        let t = ahora_ms.saturating_sub(EPOCA_MS);
        let total = i64::try_from(self.total_ms).unwrap_or(i64::MAX);
        let ciclo = t.div_euclid(total);
        let mut dentro = u64::try_from(t.rem_euclid(total)).unwrap_or(0);
        let inicio_ciclo = EPOCA_MS + ciclo * total;
        let ciclo_u = u64::try_from(ciclo).unwrap_or(0);
        let orden = self.orden_del_ciclo(ciclo_u);
        let mut inicio = inicio_ciclo;
        for &i in &orden {
            let p = self.pistas[i];
            if dentro < p.duracion_ms {
                return (
                    Emision {
                        pista_id: p.id,
                        inicio_ms: inicio,
                        duracion_ms: p.duracion_ms,
                    },
                    dentro,
                );
            }
            dentro -= p.duracion_ms;
            inicio += i64::try_from(p.duracion_ms).unwrap_or(0);
        }
        // Inalcanzable: `dentro < total`. Por si acaso, la primera.
        let p = self.pistas[orden[0]];
        (
            Emision {
                pista_id: p.id,
                inicio_ms: inicio_ciclo,
                duracion_ms: p.duracion_ms,
            },
            0,
        )
    }

    /// Las `n` emisiones que siguen a la que suena en `ahora_ms` (sin incluirla).
    #[must_use]
    pub fn siguientes(&self, ahora_ms: i64, n: usize) -> Vec<Emision> {
        let mut v = Vec::with_capacity(n);
        let (mut actual, _) = self.en(ahora_ms);
        for _ in 0..n {
            let (sig, _) = self.en(actual.fin_ms());
            v.push(sig);
            actual = sig;
        }
        v
    }

    /// Las `n` emisiones anteriores a la que suena en `ahora_ms`, de la más
    /// reciente a la más antigua: «¿Qué acaba de sonar?».
    #[must_use]
    pub fn anteriores(&self, ahora_ms: i64, n: usize) -> Vec<Emision> {
        let mut v = Vec::with_capacity(n);
        let (mut actual, _) = self.en(ahora_ms);
        for _ in 0..n {
            let (prev, _) = self.en(actual.inicio_ms - 1);
            v.push(prev);
            actual = prev;
        }
        v
    }
}

/// La semilla de una emisora a partir de un texto estable (su clave), con
/// FNV-1a de 64 bits: también es trivial de portar.
#[must_use]
pub fn semilla_de(texto: &str) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in texto.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pistas(n: i64) -> Vec<PistaReloj> {
        (1..=n)
            .map(|id| PistaReloj {
                id,
                duracion_ms: 120_000 + u64::try_from(id).unwrap() * 7_000,
            })
            .collect()
    }

    #[test]
    fn el_mismo_instante_da_lo_mismo_en_dos_relojes_construidos_en_otro_orden() {
        let a = Reloj::nuevo(42, pistas(25)).unwrap();
        let mut desordenadas = pistas(25);
        desordenadas.reverse();
        let b = Reloj::nuevo(42, desordenadas).unwrap();
        for t in [EPOCA_MS, EPOCA_MS + 1, 1_800_000_000_000, 1_900_123_456_789] {
            assert_eq!(a.en(t), b.en(t));
        }
    }

    #[test]
    fn entrar_a_mitad_de_pista_da_el_desfase_exacto() {
        let r = Reloj::nuevo(7, pistas(20)).unwrap();
        let t = 1_800_000_000_000;
        let (e, dentro) = r.en(t);
        assert_eq!(e.inicio_ms + i64::try_from(dentro).unwrap(), t);
        assert!(dentro < e.duracion_ms);
        // Un milisegundo después sigue la misma pista con un ms más.
        let (e2, dentro2) = r.en(t + 1);
        if dentro + 1 < e.duracion_ms {
            assert_eq!(e2, e);
            assert_eq!(dentro2, dentro + 1);
        }
    }

    #[test]
    fn un_ciclo_contiene_cada_pista_una_vez_y_nunca_repite_en_la_frontera() {
        let r = Reloj::nuevo(99, pistas(21)).unwrap();
        for ciclo in 0..200 {
            let mut o = r.orden_del_ciclo(ciclo);
            if ciclo > 0 {
                let anterior = r.orden_del_ciclo(ciclo - 1);
                assert_ne!(anterior.last(), o.first(), "ciclo {ciclo}");
            }
            o.sort_unstable();
            assert_eq!(o, (0..21).collect::<Vec<_>>());
        }
    }

    #[test]
    fn siguientes_y_anteriores_son_contiguos() {
        let r = Reloj::nuevo(5, pistas(22)).unwrap();
        let t = 1_850_000_000_000;
        let (actual, _) = r.en(t);
        let sig = r.siguientes(t, 30);
        assert_eq!(sig[0].inicio_ms, actual.fin_ms());
        for par in sig.windows(2) {
            assert_eq!(par[0].fin_ms(), par[1].inicio_ms);
            assert_ne!(par[0].pista_id, par[1].pista_id);
        }
        let ant = r.anteriores(t, 30);
        assert_eq!(ant[0].fin_ms(), actual.inicio_ms);
        for par in ant.windows(2) {
            assert_eq!(par[1].fin_ms(), par[0].inicio_ms);
        }
    }

    #[test]
    fn antes_de_la_epoca_tambien_hay_programacion() {
        let r = Reloj::nuevo(1, pistas(20)).unwrap();
        let (e, dentro) = r.en(EPOCA_MS - 10);
        assert_eq!(e.inicio_ms + i64::try_from(dentro).unwrap(), EPOCA_MS - 10);
    }

    #[test]
    fn la_semilla_y_el_generador_son_los_documentados() {
        // Valores de referencia para las otras implementaciones (móvil, web).
        let mut s = 0u64;
        assert_eq!(splitmix64(&mut s), 0xE220_A839_7B1D_CDAF);
        assert_eq!(semilla_de(""), 0xCBF2_9CE4_8422_2325);
        assert_eq!(semilla_de("a"), 0xAF63_DC4C_8601_EC8C);
    }

    #[test]
    fn sin_pistas_no_hay_reloj() {
        assert!(Reloj::nuevo(1, Vec::new()).is_none());
    }
}
