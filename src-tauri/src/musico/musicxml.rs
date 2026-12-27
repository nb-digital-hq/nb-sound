//! La partitura en MusicXML 4.0, que abren MuseScore, Finale, Sibelius y casi
//! cualquier editor.

use std::fmt::Write as _;

use super::acordes::{Acorde, TipoAcorde, Tonalidad};
use super::partitura::{escribir as escribir_nota, CompasNotado, Figura, Tono, PULSO};
use super::percusion::{BOMBO, CAJA};
use super::Parte;

pub struct Pentagrama<'a> {
    pub parte: Parte,
    pub nombre: &'a str,
    pub compases: &'a [CompasNotado],
    /// Se escribe una octava por encima de lo que suena: guitarra y bajo.
    pub octava_arriba: bool,
}

pub struct Obra<'a> {
    pub titulo: &'a str,
    pub artista: &'a str,
    pub bpm: f64,
    pub por_compas: usize,
    pub tonalidad: Tonalidad,
    /// Compás, parte de pulso y acorde.
    pub acordes: &'a [(usize, u16, Acorde)],
    pub partes: &'a [Pentagrama<'a>],
}

fn limpio(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            // XML 1.0 no admite caracteres de control.
            c if c.is_control() => s.push(' '),
            c => s.push(c),
        }
    }
    s
}

fn letra(t: &Tono) -> char {
    ['C', 'D', 'E', 'F', 'G', 'A', 'B'][usize::from(t.letra.min(6))]
}

fn clase(t: TipoAcorde) -> &'static str {
    match t {
        TipoAcorde::Mayor => "major",
        TipoAcorde::Menor => "minor",
        TipoAcorde::Septima => "dominant",
        TipoAcorde::MayorSeptima => "major-seventh",
        TipoAcorde::MenorSeptima => "minor-seventh",
        TipoAcorde::Sus2 => "suspended-second",
        TipoAcorde::Sus4 => "suspended-fourth",
        TipoAcorde::Disminuido => "diminished",
        TipoAcorde::Semidisminuido => "half-diminished",
        TipoAcorde::DisminuidoSeptima => "diminished-seventh",
        TipoAcorde::Aumentado => "augmented",
    }
}

fn poner_acorde(s: &mut String, a: Acorde, tono: Tonalidad) {
    let nota = |n: u8, que: &str| {
        let t = escribir_nota(60 + n, tono);
        let mut r = format!("<{que}-step>{}</{que}-step>", letra(&t));
        if t.alteracion != 0 {
            let _ = write!(r, "<{que}-alter>{}</{que}-alter>", t.alteracion);
        }
        r
    };
    let _ = write!(
        s,
        "<harmony><root>{}</root><kind>{}</kind>",
        nota(a.raiz, "root"),
        clase(a.tipo)
    );
    if let Some(b) = a.bajo {
        let _ = write!(s, "<bass>{}</bass>", nota(b, "bass"));
    }
    s.push_str("</harmony>\n");
}

/// Dónde se dibuja cada pieza de la batería.
fn pieza(midi: u8) -> (&'static str, i8, bool) {
    match midi {
        BOMBO => ("F", 4, false),
        CAJA => ("C", 5, false),
        _ => ("G", 5, true),
    }
}

fn poner_figura(
    s: &mut String,
    f: &Figura,
    antes: Option<&Figura>,
    (parte, octava_arriba): (Parte, bool),
    (pentagrama, entero): (Option<usize>, bool),
    (abre, cierra): (bool, bool),
) {
    let cola = |s: &mut String| {
        let v = pentagrama.map_or(1, |p| p * 4 + 1);
        let _ = write!(s, "<voice>{v}</voice>");
        if !(entero && f.tonos.is_empty()) {
            let tipo = match f.valor {
                1 => "whole",
                2 => "half",
                4 => "quarter",
                8 => "eighth",
                _ => "16th",
            };
            let _ = write!(s, "<type>{tipo}</type>");
            if f.puntillo {
                s.push_str("<dot/>");
            }
        }
    };
    let tres = if f.tresillo {
        "<time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>"
    } else {
        ""
    };
    let casa = pentagrama.map_or(String::new(), |p| format!("<staff>{}</staff>", p + 1));
    let mut corchete = String::new();
    if abre {
        corchete.push_str("<tuplet type=\"start\" bracket=\"yes\"/>");
    }
    if cierra {
        corchete.push_str("<tuplet type=\"stop\"/>");
    }
    if f.tonos.is_empty() {
        s.push_str(if entero {
            "<note><rest measure=\"yes\"/>"
        } else {
            "<note><rest/>"
        });
        let _ = write!(s, "<duration>{}</duration>", f.dura);
        cola(s);
        s.push_str(tres);
        s.push_str(&casa);
        if !corchete.is_empty() {
            let _ = write!(s, "<notations>{corchete}</notations>");
        }
        s.push_str("</note>\n");
        return;
    }
    for (i, t) in f.tonos.iter().enumerate() {
        s.push_str("<note>");
        if i > 0 {
            s.push_str("<chord/>");
        }
        let viene = antes.is_some_and(|a| a.ligada && a.tonos.iter().any(|x| x.midi == t.midi));
        if parte == Parte::Bateria {
            let (paso, octava, _) = pieza(t.midi);
            let _ = write!(
                s,
                "<unpitched><display-step>{paso}</display-step><display-octave>{octava}</display-octave></unpitched>"
            );
        } else {
            let _ = write!(s, "<pitch><step>{}</step>", letra(t));
            if t.alteracion != 0 {
                let _ = write!(s, "<alter>{}</alter>", t.alteracion);
            }
            let _ = write!(
                s,
                "<octave>{}</octave></pitch>",
                t.octava - i8::from(octava_arriba)
            );
        }
        let _ = write!(s, "<duration>{}</duration>", f.dura);
        if viene {
            s.push_str("<tie type=\"stop\"/>");
        }
        if f.ligada {
            s.push_str("<tie type=\"start\"/>");
        }
        cola(s);
        s.push_str(tres);
        if parte == Parte::Bateria && pieza(t.midi).2 {
            s.push_str("<notehead>x</notehead>");
        }
        s.push_str(&casa);
        let mut n = String::new();
        if viene {
            n.push_str("<tied type=\"stop\"/>");
        }
        if f.ligada {
            n.push_str("<tied type=\"start\"/>");
        }
        if i == 0 {
            n.push_str(&corchete);
        }
        if let (Some(c), Some(x)) = (t.cuerda, t.traste) {
            let _ = write!(
                n,
                "<technical><string>{c}</string><fret>{x}</fret></technical>"
            );
        }
        if !n.is_empty() {
            let _ = write!(s, "<notations>{n}</notations>");
        }
        if let Some(p) = f.palabra.as_ref().filter(|_| i == 0) {
            let _ = write!(
                s,
                "<lyric><syllabic>single</syllabic><text>{}</text></lyric>",
                limpio(p)
            );
        }
        s.push_str("</note>\n");
    }
}

#[must_use]
pub fn escribir(o: &Obra) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \"http://www.musicxml.org/dtds/partwise.dtd\">\n<score-partwise version=\"4.0\">\n",
    );
    let _ = write!(
        s,
        "<work><work-title>{}</work-title></work>\n<identification><creator type=\"composer\">{}</creator><encoding><software>NB Sound</software></encoding></identification>\n<part-list>\n",
        limpio(o.titulo),
        limpio(o.artista)
    );
    for (i, p) in o.partes.iter().enumerate() {
        let _ = writeln!(
            s,
            "<score-part id=\"P{}\"><part-name>{}</part-name></score-part>",
            i + 1,
            limpio(p.nombre)
        );
    }
    s.push_str("</part-list>\n");
    let total = o.por_compas as u16 * PULSO;
    for (i, p) in o.partes.iter().enumerate() {
        let _ = writeln!(s, "<part id=\"P{}\">", i + 1);
        let doble = p.compases.iter().any(|c| c.pentagramas.len() > 1);
        let mut previas: [Option<&Figura>; 2] = [None, None];
        for (n, c) in p.compases.iter().enumerate() {
            let _ = writeln!(s, "<measure number=\"{}\">", n + 1);
            if n == 0 {
                let _ = write!(
                    s,
                    "<attributes><divisions>{PULSO}</divisions><key><fifths>{}</fifths><mode>{}</mode></key><time><beats>{}</beats><beat-type>4</beat-type></time>",
                    if p.parte == Parte::Bateria { 0 } else { o.tonalidad.quintas() },
                    if o.tonalidad.menor { "minor" } else { "major" },
                    o.por_compas
                );
                s.push_str(match (p.parte, doble) {
                    (Parte::Bateria, _) => "<clef><sign>percussion</sign></clef>",
                    (Parte::Bajo, _) if p.octava_arriba => "<clef><sign>F</sign><line>4</line><clef-octave-change>-1</clef-octave-change></clef>",
                    (_, false) if p.octava_arriba => "<clef><sign>G</sign><line>2</line><clef-octave-change>-1</clef-octave-change></clef>",
                    (Parte::Bajo, _) => "<clef><sign>F</sign><line>4</line></clef>",
                    (_, true) => "<staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>F</sign><line>4</line></clef>",
                    _ => "<clef><sign>G</sign><line>2</line></clef>",
                });
                s.push_str("</attributes>\n");
                if i == 0 {
                    let _ = writeln!(
                        s,
                        "<direction placement=\"above\"><direction-type><metronome><beat-unit>quarter</beat-unit><per-minute>{0:.0}</per-minute></metronome></direction-type><sound tempo=\"{0:.2}\"/></direction>",
                        o.bpm
                    );
                }
            }
            let mut suyos = o
                .acordes
                .iter()
                .filter(|(c, _, _)| i == 0 && *c == n)
                .peekable();
            for (k, figuras) in c.pentagramas.iter().enumerate().take(2) {
                if k > 0 {
                    let _ = writeln!(s, "<backup><duration>{total}</duration></backup>");
                }
                let entero = figuras.len() == 1;
                let mut en_tresillo = false;
                for (j, f) in figuras.iter().enumerate() {
                    while k == 0 && suyos.peek().is_some_and(|(_, p, _)| *p <= f.paso) {
                        if let Some((_, _, a)) = suyos.next() {
                            poner_acorde(&mut s, *a, o.tonalidad);
                        }
                    }
                    let acaba = (f.paso + f.dura) % PULSO == 0 || j + 1 == figuras.len();
                    let marcas = (f.tresillo && !en_tresillo, f.tresillo && acaba);
                    en_tresillo = f.tresillo && !acaba;
                    poner_figura(
                        &mut s,
                        f,
                        previas[k],
                        (p.parte, p.octava_arriba),
                        (doble.then_some(k), entero),
                        marcas,
                    );
                    previas[k] = Some(f);
                }
                if k == 0 {
                    for (_, _, a) in suyos.by_ref() {
                        poner_acorde(&mut s, *a, o.tonalidad);
                    }
                }
            }
            if n + 1 == p.compases.len() {
                s.push_str(
                    "<barline location=\"right\"><bar-style>light-heavy</bar-style></barline>\n",
                );
            }
            s.push_str("</measure>\n");
        }
        s.push_str("</part>\n");
    }
    s.push_str("</score-partwise>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::musico::partitura::{figuras, Evento};

    #[test]
    fn el_documento_cierra_todo_y_cada_compas_dura_lo_suyo() {
        let tono = Tonalidad {
            tonica: 5,
            menor: false,
        };
        let e = |paso, dura, tonos: &[u8], ligado| Evento {
            paso,
            dura,
            tonos: tonos.to_vec(),
            ligado,
        };
        let compas = |ev: Vec<Evento>| CompasNotado {
            pentagramas: vec![
                figuras(&ev, 4, tono, &|e| {
                    e.tonos.iter().copied().filter(|t| *t >= 60).collect()
                }),
                figuras(&ev, 4, tono, &|e| {
                    e.tonos.iter().copied().filter(|t| *t < 60).collect()
                }),
            ],
            eventos: ev,
            confianza: 1.0,
            corregido: false,
        };
        let mut c = vec![
            compas(vec![
                e(0, 4, &[48, 70], false),
                e(4, 4, &[72], false),
                e(8, 4, &[74], false),
                e(36, 12, &[65, 69], true),
            ]),
            compas(vec![e(0, 24, &[65, 69], false)]),
        ];
        c[0].pentagramas[0][0].palabra = Some("<Tú & yo>".into());
        let x = escribir(&Obra {
            titulo: "A & B",
            artista: "\u{1}Alguien",
            bpm: 120.0,
            por_compas: 4,
            tonalidad: tono,
            acordes: &[(
                0,
                0,
                Acorde {
                    raiz: 10,
                    tipo: TipoAcorde::MayorSeptima,
                    bajo: Some(2),
                },
            )],
            partes: &[Pentagrama {
                parte: Parte::Armonia,
                nombre: "Piano",
                compases: &c,
                octava_arriba: false,
            }],
        });
        assert!(x.contains("<text>&lt;Tú &amp; yo&gt;</text>"));
        assert!(x.contains("<root-step>B</root-step><root-alter>-1</root-alter>"));
        assert_eq!(x.matches("<tie type=\"start\"/>").count(), 2);
        assert_eq!(x.matches("<tie type=\"stop\"/>").count(), 2);
        assert_eq!(
            x.matches("<tuplet type=\"start\"").count(),
            x.matches("<tuplet type=\"stop\"").count()
        );
        // Todo lo que se abre se cierra, en orden.
        let mut pila: Vec<&str> = Vec::new();
        for t in x.split('<').skip(1) {
            let t = t.split('>').next().unwrap();
            if t.starts_with(['?', '!']) || t.ends_with('/') {
                continue;
            }
            match t.strip_prefix('/') {
                Some(c) => assert_eq!(pila.pop(), Some(c)),
                None => pila.push(t.split(' ').next().unwrap()),
            }
        }
        assert!(pila.is_empty());
        for m in x.split("<measure ").skip(1) {
            let mut suma = 0;
            for n in m
                .split("<note>")
                .skip(1)
                .filter(|n| !n.starts_with("<chord/>"))
            {
                let d = n.split("<duration>").nth(1).unwrap();
                suma += d.split('<').next().unwrap().parse::<u32>().unwrap();
            }
            assert_eq!(suma, 96);
        }
    }
}
