//! El aire de un artista: unos pocos rasgos de su foto para vestir a su personaje.
//!
//! No es un retrato: tono de piel, cómo lleva el pelo, la barba, las gafas, lo que
//! lleva en la cabeza y la ropa, que son opciones del vestuario. El tono de piel se
//! mira en su sitio, medido desde los ojos y la boca ([`super::caras`]); lo demás, en
//! la foto separada en partes ([`super::partes`]). Lo que no se ve claro queda en
//! `None`, y quien lo usa pone algo neutro: nunca una tez sorteada.

use image::RgbImage;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::caras::Cara;
use super::partes::{Parte, Partes, Rgb, Zona};

/// Lo que se lleva en la cabeza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Tocado {
    Gorra,
    /// De lana o tela, ceñido.
    Gorro,
    /// De ala ancha.
    Sombrero,
    /// La capucha puesta.
    Capucha,
    /// Una cinta o un pañuelo, con el pelo por encima.
    Banda,
}

/// La ropa de arriba, por lo que deja ver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Prenda {
    Camiseta,
    /// Abierta, con otra prenda debajo.
    Chaqueta,
    /// Hombros al aire.
    Tirantes,
}

/// Cada rasgo en `None` es que no se ve claro.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", default)]
pub struct Rostro {
    /// Colores en `#rrggbb`.
    pub piel: Option<String>,
    pub pelo: Option<String>,
    pub ropa: Option<String>,
    /// La de debajo, si va abierta.
    pub ropa_dentro: Option<String>,
    pub labios: Option<String>,
    pub color_tocado: Option<String>,
    /// 0 rapado, 1 corto, 2 por las orejas, 3 por los hombros, 4 más largo.
    pub largo: Option<u8>,
    /// 0 pegado, 1 normal, 2 con cuerpo, 3 muy voluminoso.
    pub volumen: Option<u8>,
    /// 0 frente despejada, 1 cae a un lado, 2 la tapa.
    pub flequillo: Option<u8>,
    /// 0 liso, 1 ondulado, 2 rizado.
    pub rizo: Option<u8>,
    /// 0 sin barba, 1 de pocos días, 2 poblada, 3 solo bigote, 4 perilla.
    pub barba: Option<u8>,
    /// 0 sin gafas, 1 oscuras, 2 de ver.
    pub gafas: u8,
    pub tocado: Option<Tocado>,
    pub prenda: Option<Prenda>,
    pub aretes: bool,
    pub cadena: bool,
}

/// Lo que un labio pintado pasa en rojo a la piel; sin pintar se queda en la mitad.
const LABIOS_PINTADOS: f32 = 0.16;

fn luz(c: Rgb) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn lejos(a: Rgb, b: Rgb) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn hex(c: Rgb) -> String {
    let [r, g, b] = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// El color a esa altura entre los puntos, de oscuro a claro, con los de alrededor.
fn a_la_altura(v: &[Rgb], parte: f32) -> Option<Rgb> {
    if v.is_empty() {
        return None;
    }
    let mut v = v.to_vec();
    v.sort_by(|a, b| luz(*a).total_cmp(&luz(*b)));
    let n = v.len();
    let centro = (n as f32 * parte) as usize;
    let (a, b) = (centro.saturating_sub(n / 10), (centro + n / 10 + 1).min(n));
    let mut s = [0.0; 3];
    for c in &v[a..b] {
        for k in 0..3 {
            s[k] += c[k] / (b - a) as f32;
        }
    }
    Some(s)
}

/// La foto medida desde la cara: el origen entre los ojos, la `x` por donde miran
/// los dos y la unidad, lo que se separan.
struct Medida<'a> {
    foto: &'a RgbImage,
    centro: (f32, f32),
    eje: (f32, f32),
}

impl Medida<'_> {
    /// Los puntos de un rectángulo alrededor de `(x, y)`; los de fuera no cuentan.
    fn zona(&self, x: f32, y: f32, ancho: f32, alto: f32) -> Vec<Rgb> {
        const N: i32 = 14;
        let mut v = Vec::with_capacity((N * N) as usize);
        for i in 0..N {
            for j in 0..N {
                let u = x + ancho * ((i as f32 + 0.5) / N as f32 - 0.5);
                let w = y + alto * ((j as f32 + 0.5) / N as f32 - 0.5);
                let px = self.centro.0 + u * self.eje.0 - w * self.eje.1;
                let py = self.centro.1 + u * self.eje.1 + w * self.eje.0;
                if px >= 0.0
                    && py >= 0.0
                    && px < self.foto.width() as f32
                    && py < self.foto.height() as f32
                {
                    v.push(self.foto.get_pixel(px as u32, py as u32).0.map(f32::from));
                }
            }
        }
        v
    }

    fn ambos(&self, x: f32, y: f32, ancho: f32, alto: f32) -> Vec<Rgb> {
        let mut v = self.zona(-x, y, ancho, alto);
        v.extend(self.zona(x, y, ancho, alto));
        v
    }
}

/// Una foto en blanco y negro o muy teñida no dice de qué color es la piel.
fn parece_piel([r, g, b]: Rgb) -> bool {
    r > g && g >= b * 0.82 && r - b > 12.0 && r - b < 150.0 && r > 40.0
}

/// Los rasgos de una cara de la foto.
#[must_use]
pub fn leer(foto: &RgbImage, cara: &Cara) -> Rostro {
    let [a, b] = cara.ojos;
    let m = Medida {
        foto,
        centro: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
        eje: (b.0 - a.0, b.1 - a.1),
    };
    // La boca dice cuánto mide la cara hacia abajo: con la cabeza inclinada se acorta.
    let boca = {
        let (x, y) = (
            (cara.boca[0].0 + cara.boca[1].0) / 2.0 - m.centro.0,
            (cara.boca[0].1 + cara.boca[1].1) / 2.0 - m.centro.1,
        );
        let d2 = m.eje.0.powi(2) + m.eje.1.powi(2);
        ((y * m.eje.0 - x * m.eje.1) / d2.max(1e-6)).clamp(0.7, 1.6)
    };
    // Mejillas y frente; más bien los puntos claros: la sombra no es la tez.
    let mejillas = m.ambos(0.52, boca * 0.55, 0.3, 0.3);
    let mut tez = mejillas.clone();
    tez.extend(m.zona(0.0, -0.55, 0.7, 0.2));
    tez.extend(m.zona(0.0, boca * 0.35, 0.2, 0.3));
    let Some(piel) = a_la_altura(&tez, 0.62) else {
        return Rostro::default();
    };
    Rostro {
        piel: parece_piel(piel).then(|| hex(piel)),
        barba: barba(&m, &mejillas, boca),
        ..Rostro::default()
    }
}

/// Cuánta luz queda en el mentón, los lados y el bigote, frente a las mejillas.
fn sombras(m: &Medida<'_>, mejillas: &[Rgb], boca: f32) -> Option<[f32; 3]> {
    let clara = luz(a_la_altura(mejillas, 0.5)?);
    let baja = |v: &[Rgb]| a_la_altura(v, 0.4).map(|c| luz(c) / clara.max(1.0));
    Some([
        baja(&m.zona(0.0, boca + 0.48, 0.4, 0.16))?,
        baja(&m.ambos(0.55, boca + 0.2, 0.2, 0.25))?,
        baja(&m.zona(0.0, boca - 0.27, 0.5, 0.09))?,
    ])
}

fn barba(m: &Medida<'_>, mejillas: &[Rgb], boca: f32) -> Option<u8> {
    let [menton, lados, bigote] = sombras(m, mejillas, boca)?;
    // El bigote es lo que mejor la distingue de una sombra: bajo la nariz no suele
    // haberla, y en el mentón y a los lados sí.
    Some(if menton < 0.62 && lados < 0.66 && bigote < 0.72 {
        2
    } else if bigote >= 0.62 {
        0
    } else if menton < 0.6 && lados > 0.8 {
        4
    } else if menton + lados + bigote < 1.86 {
        2
    } else if lados > 0.78 || menton > 0.9 {
        3
    } else {
        1
    })
}

/// Lo que dice la foto separada en partes, encima de lo ya leído en `antes`.
#[must_use]
pub fn completar(p: &Partes, antes: Rostro) -> Rostro {
    let Some(c) = Cabeza::medir(p) else {
        return antes;
    };
    let en_color = antes.piel.is_some();
    let tono = |v: Vec<Rgb>, parte: f32, minimo: usize| {
        (en_color && v.len() >= minimo)
            .then(|| a_la_altura(&v, parte).map(hex))
            .flatten()
    };
    let tocado = tocado(p, &c);
    let largo = largo(p, &c, tocado);
    let con_pelo = largo.is_some_and(|l| l > 0);
    let pelo = Zona(c.eje - 3.0, c.eje + 3.0, -3.6, 4.0);
    let (prenda, ropa, dentro) = ropa(p, &c);
    Rostro {
        pelo: con_pelo
            .then(|| p.colores(pelo, Parte::Pelo))
            // Un pelo claro se reconoce por sus mechones; uno oscuro, sin sus brillos.
            .and_then(|v| {
                let claro = a_la_altura(&v, 0.5).is_some_and(|c| luz(c) > 90.0);
                tono(v, if claro { 0.64 } else { 0.45 }, 80)
            }),
        volumen: con_pelo
            .then(|| volumen(p, &c))
            .filter(|_| tocado.is_none()),
        flequillo: con_pelo
            .then(|| flequillo(p, &c))
            .flatten()
            .filter(|_| tocado.is_none()),
        rizo: con_pelo.then(|| rizo(p)).flatten(),
        largo,
        gafas: gafas(p),
        color_tocado: tocado.and_then(|t| tono(t.colores(p, &c), 0.5, 20)),
        tocado,
        labios: labios(p, &c).filter(|_| en_color).map(hex),
        ropa: tono(ropa, 0.5, 60),
        ropa_dentro: tono(dentro, 0.5, 60),
        prenda,
        aretes: aretes(p, &c),
        cadena: cadena(p, &c),
        ..antes
    }
}

/// Dónde está la cabeza y cuánto mide, en separaciones de ojos.
struct Cabeza {
    /// Por dónde pasa el eje: de medio lado no es el punto entre los ojos.
    eje: f32,
    /// La mitad del ancho de la cara.
    medio: f32,
    frente: f32,
    barbilla: f32,
}

impl Cabeza {
    fn medir(p: &Partes) -> Option<Self> {
        let (a, b) = p.ancho(0.15, 0.7, &[Parte::Cara])?;
        let eje = (a + b) / 2.0;
        let medio = ((b - a) / 2.0).clamp(0.7, 1.7);
        let (frente, barbilla) = p.alto(eje - 0.45, eje + 0.45, &[Parte::Cara, Parte::Puesto])?;
        Some(Self {
            eje,
            medio,
            frente: frente.clamp(-1.7, -0.1),
            barbilla: barbilla.clamp(1.2, 2.4),
        })
    }

    /// Lo que hay por encima de la frente.
    fn encima(&self) -> Zona {
        Zona(
            self.eje - self.medio * 0.8,
            self.eje + self.medio * 0.8,
            -2.3,
            -0.85,
        )
    }

    /// Los dos lados de la cabeza: de `d0` a `d1` medias caras, a esas alturas.
    fn lados(&self, d0: f32, d1: f32, v0: f32, v1: f32) -> [Zona; 2] {
        let (a, b) = (self.medio * d0, self.medio * d1);
        [
            Zona(self.eje - b, self.eje - a, v0, v1),
            Zona(self.eje + a, self.eje + b, v0, v1),
        ]
    }
}

impl Tocado {
    fn colores(self, p: &Partes, c: &Cabeza) -> Vec<Rgb> {
        let mut ropa = p.colores(c.encima(), Parte::Ropa);
        if self == Self::Capucha {
            // Echada hacia atrás, se ve a los lados y no encima.
            for z in c.lados(1.12, 1.6, -0.4, 0.9) {
                ropa.extend(p.colores(z, Parte::Ropa));
            }
            return ropa;
        }
        let puesto = p.colores(c.encima(), Parte::Puesto);
        if puesto.len() > ropa.len() {
            puesto
        } else {
            ropa
        }
    }
}

fn tocado(p: &Partes, c: &Cabeza) -> Option<Tocado> {
    const DE_TELA: [Parte; 2] = [Parte::Puesto, Parte::Ropa];
    let encima = p.cuanto(c.encima(), &DE_TELA)?;
    let pelo = p.cuanto(c.encima(), &[Parte::Pelo])?;
    // La capucha rodea la cara por los dos lados; un cuello alto o un hombro, no.
    let lados = c
        .lados(1.12, 1.6, -0.4, 0.9)
        .map(|z| p.cuanto(z, &[Parte::Ropa]).unwrap_or(0.0));
    if lados[0].max(lados[1]) > 0.75 && lados[0].min(lados[1]) > 0.3 {
        return Some(Tocado::Capucha);
    }
    // Sin nada de pelo a la vista basta con menos.
    if encima < if pelo < 0.05 { 0.15 } else { 0.3 } {
        return None;
    }
    if pelo > encima {
        return Some(Tocado::Banda);
    }
    // Un ala sobresale por los dos lados; la visera de una gorra ladeada, solo por uno.
    // Ladeado o de medio perfil, un sombrero enseña más ala de un lado que del otro.
    let de_ala = p.ancho(-1.7, -0.3, &DE_TELA).is_some_and(|(a, b)| {
        let (un, otro) = ((c.eje - a) / c.medio, (b - c.eje) / c.medio);
        un.min(otro) > 1.2 && un + otro > 3.0
    });
    let de_ropa = p.cuanto(c.encima(), &[Parte::Ropa])? > encima * 0.6;
    Some(if de_ala {
        Tocado::Sombrero
    } else if de_ropa {
        Tocado::Gorro
    } else {
        Tocado::Gorra
    })
}

/// Hasta dónde cae el pelo por el lado que más se ve.
fn largo(p: &Partes, c: &Cabeza, tocado: Option<Tocado>) -> Option<u8> {
    let arriba = p
        .cuanto(
            Zona(c.eje - c.medio, c.eje + c.medio, -2.0, c.frente),
            &[Parte::Pelo],
        )
        .unwrap_or(0.0);
    let mut cae = f32::MIN;
    // Se baja mientras siga habiendo pelo al lado de la cara o sobre los hombros.
    for lado in [-1.0f32, 1.0] {
        let mut v = -0.3;
        let mut huecos = 0;
        while v < 6.0 && huecos < 2 {
            let (a, b) = (c.eje + lado * c.medio * 0.8, c.eje + lado * c.medio * 2.4);
            let z = Zona(a.min(b), a.max(b), v, v + 0.3);
            if p.cuanto(z, &[Parte::Pelo]).unwrap_or(0.0) > 0.14 {
                cae = cae.max(v + 0.3);
                huecos = 0;
            } else {
                huecos += 1;
            }
            v += 0.3;
        }
    }
    Some(if cae > 3.9 {
        4
    } else if cae > c.barbilla + 0.35 {
        3
    } else if cae > 0.75 {
        2
    } else if arriba > 0.05 || cae > 0.0 {
        1
    } else if tocado.is_some() {
        // No se ve: como mucho, lo lleva muy corto.
        1
    } else {
        0
    })
}

fn volumen(p: &Partes, c: &Cabeza) -> u8 {
    let alto = p
        .alto(c.eje - c.medio * 0.6, c.eje + c.medio * 0.6, &[Parte::Pelo])
        .map_or(0.0, |(a, _)| c.frente.min(-0.8) - a);
    let ancho = p
        .ancho(-1.1, 0.0, &[Parte::Pelo])
        .map_or(1.0, |(a, b)| (b - a) / 2.0 / c.medio);
    let v = alto + (ancho - 1.1).max(0.0) * 1.6;
    match v {
        v if v < 0.42 => 0,
        v if v < 1.0 => 1,
        v if v < 1.9 => 2,
        _ => 3,
    }
}

fn flequillo(p: &Partes, c: &Cabeza) -> Option<u8> {
    let de = |a: f32, b: f32| {
        p.cuanto(
            Zona(c.eje + a * c.medio, c.eje + b * c.medio, -0.85, -0.35),
            &[Parte::Pelo],
        )
    };
    let (i, m, d) = (de(-0.75, -0.25)?, de(-0.25, 0.25)?, de(0.25, 0.75)?);
    Some(if m > 0.5 && i > 0.4 && d > 0.4 {
        2
    } else if i.max(d).max(m) > 0.35 {
        1
    } else {
        0
    })
}

fn rizo(p: &Partes) -> Option<u8> {
    let e = p.enredo()?;
    Some(match e {
        e if e < 0.42 => 0,
        e if e < 0.56 => 1,
        _ => 2,
    })
}

fn gafas(p: &Partes) -> u8 {
    let ojo = |x: f32| Zona(x - 0.38, x + 0.38, -0.22, 0.28);
    let puestas = [-0.5, 0.5].map(|x| p.cuanto(ojo(x), &[Parte::Puesto]).unwrap_or(0.0));
    let (menos, mas) = (puestas[0].min(puestas[1]), puestas[0].max(puestas[1]));
    if mas > 0.5 && menos > 0.05 {
        1
    } else if mas > 0.08 && menos > 0.04 {
        2
    } else {
        0
    }
}

fn aretes(p: &Partes, c: &Cabeza) -> bool {
    c.lados(0.85, 1.35, 0.5, 1.7)
        .iter()
        .any(|z| p.cuanto(*z, &[Parte::Puesto]).is_some_and(|x| x > 0.05))
}

fn cadena(p: &Partes, c: &Cabeza) -> bool {
    let z = Zona(c.eje - 1.2, c.eje + 1.2, c.barbilla + 0.4, c.barbilla + 2.2);
    p.cuanto(z, &[Parte::Puesto]).is_some_and(|x| x > 0.05)
}

/// Cuánto tira un color a rojo, sin contar lo claro que es.
fn rojez(c: Rgb) -> f32 {
    (c[0] - f32::midpoint(c[1], c[2])) / (c[0] + c[1] + c[2]).max(1.0)
}

/// Los labios, solo si van pintados: bastante más vivos que la piel de alrededor.
fn labios(p: &Partes, c: &Cabeza) -> Option<Rgb> {
    let mejillas = p.colores(Zona(c.eje - 0.8, c.eje + 0.8, 0.45, 0.75), Parte::Cara);
    let piel = rojez(a_la_altura(&mejillas, 0.5)?);
    let mut boca = p.colores(Zona(c.eje - 0.4, c.eje + 0.4, 0.8, 1.35), Parte::Cara);
    if boca.len() < 60 {
        return None;
    }
    boca.sort_by(|a, b| rojez(*b).total_cmp(&rojez(*a)));
    boca.truncate(boca.len() / 5);
    let color = a_la_altura(&boca, 0.5)?;
    (rojez(color) > piel + LABIOS_PINTADOS).then_some(color)
}

/// Cómo es la prenda, su color y el de lo que se ve debajo.
fn ropa(p: &Partes, c: &Cabeza) -> (Option<Prenda>, Vec<Rgb>, Vec<Rgb>) {
    let (v0, v1) = (c.barbilla + 1.3, 6.2);
    let todo = Zona(c.eje - 3.2, c.eje + 3.2, v0, v1);
    let colores = p.colores(todo, Parte::Ropa);
    if p.cuanto(todo, &[Parte::Ropa]).is_none_or(|x| x < 0.12) {
        return (None, Vec::new(), Vec::new());
    }
    let hombros = c
        .lados(1.0, 2.1, c.barbilla + 0.7, c.barbilla + 1.9)
        .iter()
        .filter_map(|z| p.cuanto(*z, &[Parte::Cuerpo]))
        .fold(0.0f32, f32::max);
    if hombros > 0.45 {
        return (Some(Prenda::Tirantes), colores, Vec::new());
    }
    let centro = p.colores(Zona(c.eje - 0.45, c.eje + 0.45, v0 + 0.4, v1), Parte::Ropa);
    let mut lados = p.colores(Zona(c.eje - 3.0, c.eje - 1.5, v0, v1), Parte::Ropa);
    lados.extend(p.colores(Zona(c.eje + 1.5, c.eje + 3.0, v0, v1), Parte::Ropa));
    if let (Some(a), Some(b)) = (a_la_altura(&centro, 0.5), a_la_altura(&lados, 0.5)) {
        if centro.len() > 120 && lados.len() > 200 && lejos(a, b) > 75.0 {
            return (Some(Prenda::Chaqueta), lados, centro);
        }
    }
    (Some(Prenda::Camiseta), colores, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    const PIEL: [u8; 3] = [222, 170, 140];
    const PELO: [u8; 3] = [60, 36, 22];

    /// Un muñeco plano: fondo claro, pelo, cara y camisa. Los ojos se separan 60.
    fn foto(piel: [u8; 3], largo: u32, barba: bool, gafas: bool) -> (RgbImage, Cara) {
        let mut f = RgbImage::from_pixel(600, 600, Rgb([235, 238, 242]));
        let mut caja = |x0: u32, x1: u32, y0: u32, y1: u32, c: [u8; 3]| {
            for y in y0..y1 {
                for x in x0..x1 {
                    f.put_pixel(x, y, Rgb(c));
                }
            }
        };
        caja(215, 385, 90, 200 + largo, PELO);
        caja(240, 360, 150, 320, piel);
        caja(180, 420, 345, 600, [30, 60, 160]);
        if largo > 100 {
            caja(215, 240, 200, 200 + largo, PELO);
            caja(360, 385, 200, 200 + largo, PELO);
        }
        if barba {
            caja(240, 360, 243, 320, [70, 50, 40]);
        }
        if gafas {
            caja(245, 355, 185, 220, [12, 12, 14]);
        }
        let cara = Cara {
            x: 240.0,
            y: 140.0,
            ancho: 120.0,
            alto: 180.0,
            seguridad: 0.9,
            ojos: [(270.0, 200.0), (330.0, 200.0)],
            boca: [(280.0, 262.0), (320.0, 262.0)],
        };
        (f, cara)
    }

    fn rgb(h: &str) -> Rgb8 {
        Rgb8(std::array::from_fn(|i| {
            u8::from_str_radix(&h[1 + i * 2..3 + i * 2], 16).unwrap()
        }))
    }
    struct Rgb8([u8; 3]);

    #[test]
    fn la_tez_sale_de_la_cara_y_no_del_pelo_ni_de_la_ropa() {
        for piel in [PIEL, [246, 215, 195], [96, 60, 42]] {
            let (f, c) = foto(piel, 60, false, false);
            let r = leer(&f, &c);
            let leida = rgb(r.piel.as_deref().unwrap());
            assert!(leida.0.iter().zip(piel).all(|(a, b)| a.abs_diff(b) < 6));
        }
    }

    #[test]
    fn la_barba() {
        let de = |b| {
            let (f, c) = foto(PIEL, 0, b, false);
            leer(&f, &c).barba
        };
        assert_eq!((de(false), de(true)), (Some(0), Some(2)));
    }

    const PELO_F: crate::concierto::partes::Rgb = [60.0, 36.0, 22.0];

    /// Alguien de frente, pintado por partes: cara, pelo hasta `cae`, y lo que ponga
    /// `encima`, que manda.
    fn persona(
        cae: f32,
        encima: impl Fn(f32, f32) -> Option<(Parte, crate::concierto::partes::Rgb)>,
    ) -> Rostro {
        let p = Partes::de_prueba(|u, v| {
            if let Some(x) = encima(u, v) {
                return x;
            }
            let en_cara = (u / 1.2).powi(2) + ((v - 0.4) / 1.5).powi(2) < 1.0;
            let en_pelo = u.abs() < 1.6 && v > -1.9 && v < cae && (v < 0.0 || u.abs() > 1.1);
            if en_cara {
                (Parte::Cara, [222.0, 170.0, 140.0])
            } else if en_pelo {
                (Parte::Pelo, PELO_F)
            } else if u.abs() < 3.0 && v > 2.6 {
                (Parte::Ropa, [30.0, 60.0, 160.0])
            } else {
                (Parte::Fondo, [235.0, 238.0, 242.0])
            }
        });
        completar(
            &p,
            Rostro {
                piel: Some("#deaa8c".into()),
                ..Rostro::default()
            },
        )
    }

    #[test]
    fn el_pelo_y_la_ropa_por_partes() {
        let largos = [0.2, 1.2, 3.2, 5.0].map(|c| persona(c, |_, _| None).largo);
        assert_eq!(largos, [Some(1), Some(2), Some(3), Some(4)]);
        let r = persona(0.2, |_, _| None);
        assert_eq!(r.pelo.as_deref(), Some("#3c2416"));
        assert_eq!(r.ropa.as_deref(), Some("#1e3ca0"));
        assert_eq!(
            (r.prenda, r.tocado, r.gafas),
            (Some(Prenda::Camiseta), None, 0)
        );
        // El centro de otro color es lo que se ve bajo una chaqueta abierta.
        let r = persona(0.2, |u, v| {
            (u.abs() < 0.8 && v > 2.6).then_some((Parte::Ropa, [240.0; 3]))
        });
        assert_eq!(r.prenda, Some(Prenda::Chaqueta));
        assert_eq!(r.ropa_dentro.as_deref(), Some("#f0f0f0"));
    }

    #[test]
    fn lo_que_se_lleva_en_la_cabeza_y_en_los_ojos() {
        let con = |ancho: f32, que: Parte| {
            persona(0.2, move |u, v| {
                (u.abs() < ancho && (-2.4..-0.7).contains(&v)).then_some((que, [200.0, 20.0, 20.0]))
            })
        };
        assert_eq!(con(1.3, Parte::Puesto).tocado, Some(Tocado::Gorra));
        assert_eq!(con(1.3, Parte::Ropa).tocado, Some(Tocado::Gorro));
        let ala = con(2.8, Parte::Puesto);
        assert_eq!(ala.tocado, Some(Tocado::Sombrero));
        assert_eq!(ala.color_tocado.as_deref(), Some("#c81414"));
        let ladeado = |izq: f32, der: f32| {
            persona(0.2, move |u, v| {
                let copa = u.abs() < 1.1 && (-2.4..-0.9).contains(&v);
                let ala = (-izq..der).contains(&u) && (-1.0..-0.6).contains(&v);
                (copa || ala).then_some((Parte::Puesto, [120.0, 80.0, 40.0]))
            })
            .tocado
        };
        // La cara de prueba mide 1,2 a cada lado: 1,6 y 2,6 son un ala de 1,3 y 2,2 medias caras.
        assert_eq!(ladeado(1.6, 2.6), Some(Tocado::Sombrero));
        assert_eq!(ladeado(1.05, 2.2), Some(Tocado::Gorra));
        let gafas = |hondo: f32| {
            persona(0.2, move |u, v| {
                let d = ((u.abs() - 0.5) / 0.4).hypot(v / 0.3);
                (hondo..1.0)
                    .contains(&d)
                    .then_some((Parte::Puesto, [10.0; 3]))
            })
            .gafas
        };
        assert_eq!((gafas(0.0), gafas(0.8)), (1, 2));
    }

    #[test]
    fn en_blanco_y_negro_no_se_inventa_el_color() {
        let (f, c) = foto([170, 170, 170], 60, false, false);
        let r = leer(&f, &c);
        assert_eq!((r.piel, r.pelo, r.ropa), (None, None, None));
    }

    /// Mira una carpeta de fotos (`NS_FOTOS`) y escribe lo leído en `NS_SALIDA`.
    #[test]
    #[ignore = "necesita una carpeta de fotos"]
    fn revisar_una_carpeta() {
        let (Some(fotos), Some(salida)) =
            (std::env::var_os("NS_FOTOS"), std::env::var_os("NS_SALIDA"))
        else {
            return;
        };
        assert!(super::super::caras::tests::con_biblioteca());
        let lista = std::fs::read_to_string(fotos).unwrap();
        let filas: Vec<_> = lista
            .lines()
            .map(|ruta| {
                let bytes = std::fs::read(ruta).unwrap_or_default();
                let Ok(i) = image::load_from_memory(&bytes) else {
                    return serde_json::json!({ "ruta": ruta });
                };
                let f = i.to_rgb8();
                let v = super::super::caras::detectar(&f).unwrap();
                let c = v.first();
                serde_json::json!({
                    "ruta": ruta, "caras": v.len(),
                    "caja": c.map(|c| [c.x, c.y, c.ancho, c.alto]),
                    "frente": c.map(Cara::de_frente),
                    "rostro": c.map(|c| {
                        let p = crate::concierto::partes::separar(&f, c).unwrap();
                        completar(&p, leer(&f, c))
                    }),
                })
            })
            .collect();
        std::fs::write(salida, serde_json::to_string(&filas).unwrap()).unwrap();
    }
}
