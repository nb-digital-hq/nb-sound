//! El protocolo nativo del servidor de sonido de Linux, solo lo justo para saber
//! qué salida está puesta.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use super::salida::{recortar, Salida};

const RESPUESTA: u32 = 2;
const AUTENTICAR: u32 = 8;
const PRESENTARSE: u32 = 9;
const DATOS_DE_SALIDA: u32 = 21;
const LISTA_DE_SALIDAS: u32 = 22;
const SUSCRIBIRSE: u32 = 35;
/// La versión del protocolo que ya cuenta los conectores de cada salida.
const VERSION: u32 = 16;
/// Cambios de las salidas y de cuál es la de siempre.
const QUE_AVISE: u32 = 0x0001 | 0x0080;
/// Ninguna respuesta de las que se piden se acerca a esto.
const MAX_PAQUETE: usize = 1 << 20;

fn mal() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn socket() -> Option<PathBuf> {
    if let Some(s) = std::env::var_os("PULSE_SERVER") {
        return s.to_str()?.strip_prefix("unix:").map(PathBuf::from);
    }
    let base = std::env::var_os("XDG_RUNTIME_DIR")?;
    Some(PathBuf::from(base).join("pulse/native"))
}

/// PulseAudio pide su galleta; PipeWire no la mira.
fn galleta() -> Vec<u8> {
    let ruta = std::env::var_os("PULSE_COOKIE")
        .map(PathBuf::from)
        .or_else(|| {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
            Some(base.join("pulse/cookie"))
        });
    let mut g = ruta.and_then(|r| std::fs::read(r).ok()).unwrap_or_default();
    g.resize(256, 0);
    g
}

fn numero(b: &mut Vec<u8>, n: u32) {
    b.push(b'L');
    b.extend(n.to_be_bytes());
}

fn enviar(s: &mut UnixStream, orden: u32, turno: u32, resto: &[u8]) -> io::Result<()> {
    let mut p = Vec::with_capacity(30 + resto.len());
    p.extend((10 + resto.len() as u32).to_be_bytes());
    p.extend(u32::MAX.to_be_bytes());
    p.extend([0; 12]);
    numero(&mut p, orden);
    numero(&mut p, turno);
    p.extend(resto);
    s.write_all(&p)
}

fn recibir(s: &mut UnixStream) -> io::Result<Vec<u8>> {
    let mut cabecera = [0; 20];
    s.read_exact(&mut cabecera)?;
    let largo = u32::from_be_bytes([cabecera[0], cabecera[1], cabecera[2], cabecera[3]]);
    if largo as usize > MAX_PAQUETE {
        return Err(mal());
    }
    let mut p = vec![0; largo as usize];
    s.read_exact(&mut p)?;
    Ok(p)
}

/// Un valor del protocolo: solo interesan los números y los textos.
#[derive(Debug, PartialEq)]
enum Valor {
    Numero(u32),
    Texto(String),
    Otro,
}

fn tomar<'a>(p: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (a, b) = p.split_at_checked(n)?;
    *p = b;
    Some(a)
}

fn tomar_numero(p: &mut &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(tomar(p, 4)?.try_into().ok()?))
}

fn tomar_texto(p: &mut &[u8]) -> Option<String> {
    let fin = p.iter().position(|b| *b == 0)?;
    let t = String::from_utf8_lossy(tomar(p, fin)?).into_owned();
    tomar(p, 1)?;
    Some(t)
}

fn leer(p: &mut &[u8]) -> Option<Valor> {
    let salto = match tomar(p, 1)?[0] {
        b'L' => return tomar_numero(p).map(Valor::Numero),
        b't' => return tomar_texto(p).map(Valor::Texto),
        b'N' => return Some(Valor::Texto(String::new())),
        b'0' | b'1' => 0,
        b'B' => 1,
        b'V' => 4,
        b'a' => 6,
        b'R' | b'r' | b'U' | b'u' | b'T' => 8,
        b'm' => usize::from(tomar(p, 1)?[0]),
        b'v' => 4 * usize::from(tomar(p, 1)?[0]),
        b'x' => tomar_numero(p)? as usize,
        // Las propiedades: clave, tamaño y dato, hasta un texto vacío.
        b'P' => {
            while tomar(p, 1)?[0] == b't' {
                tomar_texto(p)?;
                tomar(p, 1)?;
                tomar_numero(p)?;
                tomar(p, 1)?;
                let n = tomar_numero(p)? as usize;
                tomar(p, n)?;
            }
            0
        }
        _ => return None,
    };
    tomar(p, salto)?;
    Some(Valor::Otro)
}

/// La salida de una respuesta: su nombre interno, el que se enseña y, si tiene
/// varios conectores (altavoz, auriculares), el que está puesto.
fn salida(mut p: &[u8]) -> Option<Salida> {
    let mut textos = Vec::new();
    while !p.is_empty() {
        if let Valor::Texto(t) = leer(&mut p)? {
            textos.push(t);
        }
    }
    // Nombre, descripción, monitor y controlador; luego, por parejas, los
    // conectores; el último es el puesto.
    let (nombre, descripcion) = (textos.first()?, textos.get(1)?);
    let conectores = textos.get(4..textos.len().saturating_sub(1)).unwrap_or(&[]);
    let puesto = textos.last().filter(|_| textos.len() > 4);
    let conector = conectores
        .as_chunks::<2>()
        .0
        .iter()
        .find(|c| Some(&c[0]) == puesto)
        .filter(|_| conectores.len() > 2);
    let (clave, visible) = match conector {
        Some([id, rotulo]) => (
            format!("{nombre}|{id}"),
            format!("{rotulo} · {descripcion}"),
        ),
        None => (nombre.clone(), descripcion.clone()),
    };
    (!clave.is_empty()).then(|| Salida {
        clave: recortar(&clave),
        nombre: recortar(if visible.is_empty() { &clave } else { &visible }),
    })
}

/// Todas las salidas de una lista: cada una con cada uno de sus conectores, estén
/// puestos o no, y con las mismas claves que [`salida`].
fn lista(mut p: &[u8]) -> Option<Vec<Salida>> {
    let mut y = Vec::new();
    while !p.is_empty() {
        // Los veinte primeros campos son fijos en esta versión del protocolo; el
        // último dice cuántos conectores siguen.
        let mut textos = Vec::new();
        let mut ultimo = Valor::Otro;
        for _ in 0..20 {
            ultimo = leer(&mut p)?;
            if let Valor::Texto(t) = &ultimo {
                textos.push(t.clone());
            }
        }
        let Valor::Numero(n) = ultimo else {
            return None;
        };
        let [nombre, descripcion, ..] = textos.as_slice() else {
            return None;
        };
        let mut conectores = Vec::new();
        for _ in 0..n {
            let (Valor::Texto(id), Valor::Texto(rotulo), Valor::Numero(_)) =
                (leer(&mut p)?, leer(&mut p)?, leer(&mut p)?)
            else {
                return None;
            };
            conectores.push((id, rotulo));
        }
        leer(&mut p)?;
        let mut poner = |clave: String, visible: String| {
            if !clave.is_empty() {
                y.push(Salida {
                    nombre: recortar(if visible.is_empty() { &clave } else { &visible }),
                    clave: recortar(&clave),
                });
            }
        };
        if conectores.len() > 1 {
            for (id, rotulo) in conectores {
                poner(
                    format!("{nombre}|{id}"),
                    format!("{rotulo} · {descripcion}"),
                );
            }
        } else {
            poner(nombre.clone(), descripcion.clone());
        }
    }
    Some(y)
}

fn entrar() -> io::Result<UnixStream> {
    let mut s = UnixStream::connect(socket().ok_or_else(mal)?)?;
    let mut b = Vec::new();
    numero(&mut b, VERSION);
    b.push(b'x');
    b.extend(256u32.to_be_bytes());
    b.extend(galleta());
    enviar(&mut s, AUTENTICAR, 0, &b)?;
    // Sin propiedades: no hace falta decir quién pregunta.
    enviar(&mut s, PRESENTARSE, 1, b"PN")?;
    Ok(s)
}

/// Las salidas del equipo en este momento.
pub(super) fn todas() -> io::Result<Vec<Salida>> {
    let mut s = entrar()?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    enviar(&mut s, LISTA_DE_SALIDAS, 2, &[])?;
    loop {
        let paquete = recibir(&mut s)?;
        let mut p = paquete.as_slice();
        let (Some(Valor::Numero(orden)), Some(Valor::Numero(de))) = (leer(&mut p), leer(&mut p))
        else {
            return Err(mal());
        };
        if orden != RESPUESTA {
            return Err(mal());
        }
        if de == 2 {
            return lista(p).ok_or_else(mal);
        }
    }
}

/// Escucha hasta que `aviso` devuelve `false` (`Ok`) o se corta (`Err`).
pub(super) fn escuchar(aviso: &mut dyn FnMut(Salida) -> bool) -> io::Result<()> {
    let mut s = entrar()?;
    let mut b = Vec::new();
    numero(&mut b, QUE_AVISE);
    enviar(&mut s, SUSCRIBIRSE, 2, &b)?;
    let mut turno = 3;
    let mut pedida = false;
    let mut otra = true;
    loop {
        if otra && !pedida {
            let mut b = Vec::new();
            numero(&mut b, u32::MAX);
            b.extend(b"t@DEFAULT_SINK@\0");
            enviar(&mut s, DATOS_DE_SALIDA, turno, &b)?;
            (pedida, otra) = (true, false);
        }
        let paquete = recibir(&mut s)?;
        let mut p = paquete.as_slice();
        let (Some(Valor::Numero(orden)), Some(Valor::Numero(de))) = (leer(&mut p), leer(&mut p))
        else {
            return Err(mal());
        };
        if de == turno && pedida {
            pedida = false;
            turno += 1;
            // Sin ninguna salida responde con un error: ya avisará.
            if let Some(x) = (orden == RESPUESTA).then(|| salida(p)).flatten() {
                if !aviso(x) {
                    return Ok(());
                }
            }
        } else if de <= 2 && orden != RESPUESTA {
            return Err(mal());
        } else if de > 2 {
            otra = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{lista, salida};

    fn respuesta(conectores: &[(&str, &str)], puesto: &str) -> Vec<u8> {
        let mut b = Vec::new();
        let t = |b: &mut Vec<u8>, s: &str| {
            b.push(b't');
            b.extend(s.as_bytes());
            b.push(0);
        };
        let l = |b: &mut Vec<u8>, n: u32| {
            b.push(b'L');
            b.extend(n.to_be_bytes());
        };
        l(&mut b, 64);
        t(&mut b, "salida.interna");
        t(&mut b, "Audio interno");
        b.extend([b'a', 3, 2, 0, 0, 0xbb, 0x80, b'm', 2, 1, 2]);
        l(&mut b, u32::MAX);
        b.extend([b'v', 2, 0, 0, 1, 0, 0, 0, 1, 0, b'0']);
        l(&mut b, 64);
        t(&mut b, "salida.interna.monitor");
        b.extend([b'U', 0, 0, 0, 0, 0, 0, 0, 0]);
        t(&mut b, "PipeWire");
        l(&mut b, 7);
        b.push(b'P');
        t(&mut b, "device.api");
        l(&mut b, 5);
        b.extend([b'x', 0, 0, 0, 5]);
        b.extend(b"alsa\0N");
        b.extend([b'U', 0, 0, 0, 0, 0, 0, 0, 0, b'V', 0, 1, 0, 0]);
        for n in [2, 256, 49, conectores.len() as u32] {
            l(&mut b, n);
        }
        for (id, rotulo) in conectores {
            t(&mut b, id);
            t(&mut b, rotulo);
            l(&mut b, 100);
        }
        t(&mut b, puesto);
        b
    }

    #[test]
    fn distingue_los_auriculares_del_altavoz_de_la_misma_tarjeta() {
        let dos = [("altavoz", "Altavoz"), ("cascos", "Auriculares")];
        let a = salida(&respuesta(&dos, "cascos")).unwrap();
        assert_eq!(a.clave, "salida.interna|cascos");
        assert_eq!(a.nombre, "Auriculares · Audio interno");
        assert_ne!(salida(&respuesta(&dos, "altavoz")).unwrap(), a);
        let una = salida(&respuesta(&dos[..1], "altavoz")).unwrap();
        assert_eq!(
            (una.clave.as_str(), una.nombre.as_str()),
            ("salida.interna", "Audio interno")
        );
    }

    #[test]
    fn la_lista_trae_todos_los_conectores_con_las_claves_de_siempre() {
        let dos = [("altavoz", "Altavoz"), ("cascos", "Auriculares")];
        let mut b = respuesta(&dos, "altavoz");
        b.extend(respuesta(&[("hdmi", "HDMI")], "hdmi"));
        b.extend(respuesta(&[], ""));
        let v = lista(&b).unwrap();
        let claves: Vec<_> = v.iter().map(|s| s.clave.as_str()).collect();
        assert_eq!(
            claves,
            [
                "salida.interna|altavoz",
                "salida.interna|cascos",
                "salida.interna",
                "salida.interna"
            ]
        );
        assert_eq!(v[1], salida(&respuesta(&dos, "cascos")).unwrap());
        for n in 1..b.len() {
            let _ = lista(&b[..n]);
        }
    }

    #[test]
    fn una_respuesta_cortada_no_se_entiende_ni_falla() {
        let b = respuesta(&[("altavoz", "Altavoz")], "altavoz");
        for n in 0..b.len() {
            let _ = salida(&b[..n]);
        }
        assert!(salida(&b[..40]).is_none());
    }
}
