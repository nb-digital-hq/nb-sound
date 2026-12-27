//! Una receta: todo lo que convierte una canción en otra versión de sí misma.
//!
//! Sirve igual para las versiones de un toque (slowed, 8D, vinilo…) que para lo
//! que se hace en el editor: pistas, cortes, tempo, tono y efectos. Es datos, no
//! audio: el archivo original no se toca nunca y la versión se puede rehacer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cadena::{BandaEq, Cadena, ModoEspacio, TipoBanda, TipoSala};

/// Trozos de una edición como mucho.
pub const MAX_TRAMOS: usize = 200;
/// Lo más que puede durar una versión, en segundos.
pub const MAX_SEGUNDOS: f64 = 3600.0;

/// Las versiones de un toque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
// En el puente lleva otro nombre: `Estilo` es el de los mashups.
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "EstiloVersion"
)]
#[serde(rename_all = "camelCase")]
pub enum Estilo {
    Slowed,
    Nightcore,
    OchoD,
    Acapella,
    Instrumental,
    Bateria,
    Bajo,
    Melodia,
    Estadio,
    RadioVieja,
    Vinilo,
    HabitacionDeAlLado,
    Lofi,
    Intima,
}

impl Estilo {
    pub const TODOS: [Self; 14] = [
        Self::Slowed,
        Self::Nightcore,
        Self::OchoD,
        Self::Estadio,
        Self::Lofi,
        Self::Vinilo,
        Self::RadioVieja,
        Self::HabitacionDeAlLado,
        Self::Intima,
        Self::Acapella,
        Self::Instrumental,
        Self::Bateria,
        Self::Bajo,
        Self::Melodia,
    ];
}

/// Los ajustes de una de las cuatro pistas de la canción.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct AjustePista {
    /// Lineal: 0 callada, 1 como en la canción, 2 el doble.
    pub volumen: f32,
    /// −1 izquierda, 1 derecha.
    pub paneo: f32,
    pub cadena: Option<Cadena>,
}

impl Default for AjustePista {
    fn default() -> Self {
        Self {
            volumen: 1.0,
            paneo: 0.0,
            cadena: None,
        }
    }
}

impl AjustePista {
    #[must_use]
    pub fn intacta(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct Pistas {
    pub voz: AjustePista,
    pub bateria: AjustePista,
    pub bajo: AjustePista,
    pub otros: AjustePista,
}

/// Un trozo de la canción original, en segundos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Tramo {
    pub desde: f64,
    pub hasta: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct Receta {
    /// Como cambiar las vueltas de un disco: tempo y tono van juntos.
    pub velocidad: f64,
    /// Más rápido o más lento sin cambiar el tono.
    pub tempo: f64,
    /// Más agudo o más grave sin cambiar el tempo.
    pub semitonos: i32,
    /// La voz conserva su timbre al cambiar de tono.
    pub conservar_voz: bool,
    pub pistas: Pistas,
    /// En el orden en que suenan; vacía es la canción entera.
    /// Cota: [`MAX_TRAMOS`].
    pub tramos: Vec<Tramo>,
    pub fundido_entrada: f64,
    pub fundido_salida: f64,
    /// Un público que ruge y canta con la voz.
    pub publico: f32,
    pub cadena: Cadena,
}

impl Default for Receta {
    fn default() -> Self {
        Self {
            velocidad: 1.0,
            tempo: 1.0,
            semitonos: 0,
            conservar_voz: true,
            pistas: Pistas::default(),
            tramos: Vec::new(),
            fundido_entrada: 0.0,
            fundido_salida: 0.0,
            publico: 0.0,
            cadena: Cadena::default(),
        }
    }
}

fn acotar(x: f64, min: f64, max: f64, si_no: f64) -> f64 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        si_no
    }
}

fn banda(tipo: TipoBanda, hz: f32, db: f32, q: f32) -> BandaEq {
    BandaEq {
        tipo,
        hz,
        db,
        q,
        activa: true,
    }
}

impl Receta {
    /// La receta de un estilo. `bpm` acompasa el giro del 8D: una vuelta cada
    /// ocho compases, que se siente parte de la canción.
    #[must_use]
    pub fn de(estilo: Estilo, bpm: Option<f64>) -> Self {
        let mut r = Self::default();
        let solo = |cual: usize| {
            let p = |i: usize| AjustePista {
                volumen: if i == cual { 1.0 } else { 0.0 },
                ..AjustePista::default()
            };
            Pistas {
                voz: p(0),
                bateria: p(1),
                bajo: p(2),
                otros: p(3),
            }
        };
        let c = &mut r.cadena;
        match estilo {
            Estilo::Slowed => {
                r.velocidad = 0.84;
                c.sala = TipoSala::Catedral;
                c.ambiente = 0.3;
                c.graves = 0.35;
                c.bandas = vec![banda(TipoBanda::EstanteAlto, 7000.0, -2.5, 0.7)];
            }
            Estilo::Nightcore => {
                r.velocidad = 1.25;
                c.claridad = 0.25;
                c.pegada = 0.25;
            }
            Estilo::OchoD => {
                c.espacio = ModoEspacio::Giro;
                c.giro_vpm = bpm
                    .filter(|b| (40.0..=240.0).contains(b))
                    .map_or(6.0, |b| (b / 32.0) as f32);
                c.sala = TipoSala::Teatro;
                c.ambiente = 0.16;
            }
            Estilo::Acapella => r.pistas = solo(0),
            Estilo::Instrumental => r.pistas.voz.volumen = 0.0,
            Estilo::Bateria => r.pistas = solo(1),
            Estilo::Bajo => r.pistas = solo(2),
            Estilo::Melodia => r.pistas = solo(3),
            Estilo::Estadio => {
                r.publico = 0.7;
                c.sala = TipoSala::Estadio;
                c.ambiente = 0.42;
                c.graves = 0.3;
                c.anchura = 1.15;
                c.bandas = vec![
                    banda(TipoBanda::EstanteAlto, 5500.0, -4.0, 0.7),
                    banda(TipoBanda::Campana, 300.0, 1.5, 0.8),
                ];
            }
            Estilo::RadioVieja => {
                c.bandas = vec![
                    banda(TipoBanda::PasoAlto, 320.0, 0.0, 0.8),
                    banda(TipoBanda::PasoAlto, 320.0, 0.0, 0.8),
                    banda(TipoBanda::PasoBajo, 3600.0, 0.0, 0.8),
                    banda(TipoBanda::PasoBajo, 3600.0, 0.0, 0.8),
                    banda(TipoBanda::Campana, 1400.0, 5.0, 1.2),
                ];
                c.anchura = 0.0;
                c.cinta = 0.6;
                c.soplo = 0.55;
                c.pegada = 0.6;
            }
            Estilo::Vinilo => {
                c.crujido = 0.6;
                c.vaiven = 0.16;
                c.cinta = 0.25;
                c.bandas = vec![
                    banda(TipoBanda::PasoAlto, 35.0, 0.0, 0.7),
                    banda(TipoBanda::EstanteAlto, 9000.0, -3.5, 0.7),
                    banda(TipoBanda::Campana, 180.0, 1.5, 0.7),
                ];
            }
            Estilo::HabitacionDeAlLado => {
                c.bandas = vec![
                    banda(TipoBanda::PasoBajo, 480.0, 0.0, 0.7),
                    banda(TipoBanda::PasoBajo, 900.0, 0.0, 0.6),
                    banda(TipoBanda::Campana, 110.0, 4.0, 1.0),
                ];
                c.anchura = 0.35;
                c.sala = TipoSala::Intima;
                c.ambiente = 0.4;
            }
            Estilo::Lofi => {
                r.velocidad = 0.94;
                c.grano = 0.3;
                c.cinta = 0.5;
                c.vaiven = 0.24;
                c.crujido = 0.3;
                c.bandas = vec![
                    banda(TipoBanda::PasoBajo, 7500.0, 0.0, 0.7),
                    banda(TipoBanda::EstanteBajo, 120.0, 2.0, 0.7),
                ];
            }
            Estilo::Intima => {
                r.pistas.bateria.volumen = 0.25;
                r.pistas.bajo.volumen = 0.7;
                r.pistas.voz.volumen = 1.12;
                c.sala = TipoSala::Intima;
                c.ambiente = 0.25;
                c.bandas = vec![banda(TipoBanda::EstanteAlto, 8000.0, -1.5, 0.7)];
            }
        }
        r
    }

    #[must_use]
    pub fn saneada(mut self) -> Self {
        // Pasos de un 1 %: el remuestreo trabaja con razones exactas.
        self.velocidad = (acotar(self.velocidad, 0.5, 2.0, 1.0) * 100.0).round() / 100.0;
        self.tempo = acotar(self.tempo, 0.25, 2.0, 1.0);
        self.semitonos = self.semitonos.clamp(-12, 12);
        self.fundido_entrada = acotar(self.fundido_entrada, 0.0, 30.0, 0.0);
        self.fundido_salida = acotar(self.fundido_salida, 0.0, 30.0, 0.0);
        self.publico = acotar(f64::from(self.publico), 0.0, 1.0, 0.0) as f32;
        self.tramos.truncate(MAX_TRAMOS);
        self.tramos.retain(|t| {
            t.desde.is_finite() && t.hasta.is_finite() && t.desde >= 0.0 && t.hasta - t.desde > 0.02
        });
        self.cadena = self.cadena.saneada();
        for p in [
            &mut self.pistas.voz,
            &mut self.pistas.bateria,
            &mut self.pistas.bajo,
            &mut self.pistas.otros,
        ] {
            p.volumen = acotar(f64::from(p.volumen), 0.0, 2.0, 1.0) as f32;
            p.paneo = acotar(f64::from(p.paneo), -1.0, 1.0, 0.0) as f32;
            p.cadena = p.cadena.take().map(Cadena::saneada);
        }
        self
    }

    /// Cuántas veces más rápido pasa el tiempo en la versión.
    #[must_use]
    pub fn paso(&self) -> f64 {
        self.velocidad * self.tempo
    }

    /// Si hay que separar la canción en sus cuatro pistas.
    #[must_use]
    pub fn necesita_pistas(&self) -> bool {
        let p = &self.pistas;
        self.publico > 0.0
            || [&p.voz, &p.bateria, &p.bajo, &p.otros]
                .iter()
                .any(|p| !p.intacta())
    }

    /// Dónde cae en la versión cada instante de la canción: uno repetido sale
    /// varias veces y uno cortado, ninguna.
    #[must_use]
    pub fn instantes(&self, seg: f64) -> Vec<f64> {
        if self.tramos.is_empty() {
            return vec![seg / self.paso()];
        }
        let mut antes = 0.0;
        let mut v = Vec::new();
        for t in &self.tramos {
            if (t.desde..t.hasta).contains(&seg) {
                v.push((antes + seg - t.desde) / self.paso());
            }
            antes += t.hasta - t.desde;
        }
        v
    }

    /// La letra LRC de la canción con los tiempos de la versión.
    #[must_use]
    pub fn letra(&self, lrc: &str) -> String {
        let mut v: Vec<(f64, &str)> = Vec::new();
        for linea in lrc.lines() {
            let mut resto = linea.trim();
            let mut tiempos = Vec::new();
            while let Some((seg, r)) = marca(resto) {
                tiempos.push(seg);
                resto = r;
            }
            for t in tiempos {
                v.extend(self.instantes(t).into_iter().map(|t| (t, resto.trim())));
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut s = String::new();
        for (t, texto) in v {
            let cs = (t.max(0.0) * 100.0).round() as u64;
            s += &format!(
                "[{:02}:{:02}.{:02}]{texto}\n",
                cs / 6000,
                cs / 100 % 60,
                cs % 100
            );
        }
        s
    }
}

/// `[mm:ss.xx]` al principio de una línea.
fn marca(s: &str) -> Option<(f64, &str)> {
    let (dentro, resto) = s.strip_prefix('[')?.split_once(']')?;
    let (m, s) = dentro.split_once(':')?;
    let (m, s): (f64, f64) = (m.parse().ok()?, s.parse().ok()?);
    (m >= 0.0 && s >= 0.0).then_some((m * 60.0 + s, resto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_estilo_cambia_algo_y_ya_esta_dentro_de_sus_margenes() {
        for e in Estilo::TODOS {
            let r = Receta::de(e, Some(100.0));
            assert_ne!(r, Receta::default(), "{e:?}");
            assert_eq!(r.clone().saneada(), r, "{e:?}");
        }
    }

    #[test]
    fn la_letra_sigue_a_la_version() {
        let lrc = "[ar:Nadie]\n[00:10.00]uno\n[00:20.00][00:40.00]dos\n[00:30.00]tres\n";
        let lenta = Receta {
            velocidad: 0.8,
            ..Receta::default()
        };
        assert_eq!(
            lenta.letra(lrc),
            "[00:12.50]uno\n[00:25.00]dos\n[00:37.50]tres\n[00:50.00]dos\n"
        );
        // El trozo de «dos» se repite y lo demás se corta.
        let corte = Receta {
            tramos: vec![
                Tramo {
                    desde: 18.0,
                    hasta: 28.0,
                };
                2
            ],
            ..Receta::default()
        };
        assert_eq!(corte.letra(lrc), "[00:02.00]dos\n[00:12.00]dos\n");
    }

    #[test]
    fn solo_se_separa_la_cancion_cuando_hace_falta() {
        assert!(!Receta::de(Estilo::Slowed, None).necesita_pistas());
        assert!(!Receta::de(Estilo::OchoD, None).necesita_pistas());
        assert!(Receta::de(Estilo::Acapella, None).necesita_pistas());
        assert!(Receta::de(Estilo::Estadio, None).necesita_pistas());
    }

    #[test]
    fn una_receta_absurda_se_vuelve_segura() {
        let r = Receta {
            velocidad: f64::NAN,
            tempo: -4.0,
            semitonos: 900,
            tramos: vec![
                Tramo {
                    desde: 5.0,
                    hasta: 1.0
                };
                900
            ],
            ..Receta::default()
        }
        .saneada();
        assert_eq!((r.velocidad, r.tempo, r.semitonos), (1.0, 0.25, 12));
        assert!(r.tramos.is_empty());
    }
}
