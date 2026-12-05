//! Los agregados (ADR-006): lo grande y opcional, que se instala con un clic.
//!
//! **El catálogo se compila dentro del binario**: cada agregado es un ZIP
//! publicado en las Releases del repositorio, con su URL, su tamaño y su SHA-256
//! fijados aquí. Lo que no tiene archivo publicado lleva `url: None`: se
//! ve en Ajustes como "todavía no disponible" y no se puede instalar, en lugar de
//! inventar una dirección.
//!
//! **La instalación**: se descarga a `agregados/.descargas/` como
//! `<id>-<versión>.zip.parcial`, que sobrevive a un cierre y se reanuda con
//! `Range`; se verifica el SHA-256 del ZIP entero antes de abrirlo; se extrae a una
//! carpeta temporal junto a la definitiva y se cambia de nombre al final. Una
//! descarga cortada o un hash alterado no dejan nada instalado. **La lista de
//! instalados es la carpeta** (`paths.rs`): un agregado está instalado si existe
//! `agregados/<id>/agregado.json`; quitarlo es apartar su carpeta y borrarla.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::error::{NsError, NsResult};
use crate::net::{Destino, Red, Servicio};
use crate::paths::Rutas;

/// Los agregados de ADR-006.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum IdAgregado {
    /// `htdemucs` en ONNX fp16.
    Karaoke,
    /// MusiCNN y sus siete cabezas en ONNX.
    Analisis,
    /// `all-MiniLM-L6-v2` en ONNX, para los pedidos al DJ.
    TextoDj,
    /// ONNX Runtime con CUDA para una NVIDIA en Linux.
    Aceleracion,
    /// Whisper Tiny multilingüe, para las letras (ADR-020).
    WhisperTiny,
    /// Whisper Base multilingüe.
    WhisperBase,
    /// Whisper Small multilingüe.
    WhisperSmall,
    /// Whisper Medium multilingüe.
    WhisperMedium,
    /// Whisper Large v3 Turbo multilingüe.
    WhisperLargeV3Turbo,
}

impl IdAgregado {
    pub const TODOS: [IdAgregado; 9] = [
        IdAgregado::Karaoke,
        IdAgregado::Analisis,
        IdAgregado::TextoDj,
        IdAgregado::Aceleracion,
        IdAgregado::WhisperTiny,
        IdAgregado::WhisperBase,
        IdAgregado::WhisperSmall,
        IdAgregado::WhisperMedium,
        IdAgregado::WhisperLargeV3Turbo,
    ];

    /// El nombre de su carpeta.
    #[must_use]
    pub fn carpeta(self) -> &'static str {
        match self {
            Self::Karaoke => "karaoke",
            Self::Analisis => "analisis",
            Self::TextoDj => "texto-dj",
            Self::Aceleracion => "aceleracion",
            Self::WhisperTiny => "whisper-tiny",
            Self::WhisperBase => "whisper-base",
            Self::WhisperSmall => "whisper-small",
            Self::WhisperMedium => "whisper-medium",
            Self::WhisperLargeV3Turbo => "whisper-large-v3-turbo",
        }
    }
}

/// Un archivo de un agregado que no se publica como ZIP sino archivo a archivo,
/// desde una revisión fija de su repositorio de origen: el SHA-256 de cada uno
/// es el que declara ese repositorio para esa revisión, y se comprueba igual que
/// el de un ZIP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchivoRemoto {
    /// El nombre con el que queda en la carpeta del agregado.
    pub nombre: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// Una entrada del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entrada {
    pub id: IdAgregado,
    /// La versión del archivo publicado: si cambia, lo instalado se actualiza.
    pub version: &'static str,
    /// `None` mientras no esté publicado.
    pub url: Option<&'static str>,
    /// El tamaño del ZIP. Sin publicar, el aproximado de ADR-006, para decirlo en
    /// Ajustes.
    pub bytes: u64,
    pub sha256: Option<&'static str>,
    /// Si no está vacío, el agregado son estos archivos y no un ZIP: `url` y
    /// `sha256` no se usan, y `bytes` es su suma.
    pub archivos: &'static [ArchivoRemoto],
}

impl Entrada {
    #[must_use]
    pub fn publicada(&self) -> bool {
        !self.archivos.is_empty() || (self.url.is_some() && self.sha256.is_some())
    }
}

/// El catálogo de agregados, publicados como archivos de la publicación 1.0.0
/// (ADR-006), y los modelos de Whisper desde su revisión fija en Hugging Face
/// (ADR-020).
pub const CATALOGO: [Entrada; 9] = [
    Entrada {
        id: IdAgregado::Karaoke,
        version: "1",
        url: Some(
            "https://github.com/nb-digital-hq/nb-sound/releases/download/v1.0.0/karaoke-1.zip",
        ),
        bytes: 145_667_909,
        sha256: Some("09ebc268fb34f524fccc42bcbe8fb5a0f8d66b5b652dc6571e31c472528de0e6"),
        archivos: &[],
    },
    Entrada {
        id: IdAgregado::Analisis,
        version: "1",
        url: Some(
            "https://github.com/nb-digital-hq/nb-sound/releases/download/v1.0.0/analisis-1.zip",
        ),
        bytes: 3_480_224,
        sha256: Some("67e175121873772a42f4d0cfa6c5cff5c88cfb82c590a4b87d246e62502f8530"),
        archivos: &[],
    },
    Entrada {
        id: IdAgregado::TextoDj,
        version: "1",
        url: Some(
            "https://github.com/nb-digital-hq/nb-sound/releases/download/v1.0.0/texto-dj-1.zip",
        ),
        bytes: 82_967_596,
        sha256: Some("25b67dee0b84cd54b702c89d227bf3c07f8b7990ba700db6094ea9cd1f2bf2b5"),
        archivos: &[],
    },
    // Solo Linux con NVIDIA: ONNX Runtime con CUDA y las bibliotecas de CUDA 12
    // y cuDNN 9 que necesita, 2 GB comprimidos y 3,1 instalados. Se arma con
    // `scripts/agregados/aceleracion-linux.sh`. En Windows y macOS no se publica.
    Entrada {
        id: IdAgregado::Aceleracion,
        version: "1",
        url: if cfg!(target_os = "linux") {
            Some("https://github.com/nb-digital-hq/nb-sound/releases/download/v1.0.0/aceleracion-linux-1.zip")
        } else {
            None
        },
        bytes: 2_012_822_013,
        sha256: if cfg!(target_os = "linux") {
            Some("61ae50b7eb39366d69223cee3011bf8e3f0a125d4f6fa5dff3df4a6d12e29eb9")
        } else {
            None
        },
        archivos: &[],
    },
    whisper(IdAgregado::WhisperTiny, &WHISPER_TINY),
    whisper(IdAgregado::WhisperBase, &WHISPER_BASE),
    whisper(IdAgregado::WhisperSmall, &WHISPER_SMALL),
    whisper(IdAgregado::WhisperMedium, &WHISPER_MEDIUM),
    whisper(IdAgregado::WhisperLargeV3Turbo, &WHISPER_LARGE_V3_TURBO),
];

const fn whisper(id: IdAgregado, archivos: &'static [ArchivoRemoto]) -> Entrada {
    let mut bytes = 0;
    let mut i = 0;
    while i < archivos.len() {
        bytes += archivos[i].bytes;
        i += 1;
    }
    Entrada {
        id,
        version: "1",
        url: None,
        bytes,
        sha256: None,
        archivos,
    }
}

/// Los archivos de un modelo de Whisper de onnx-community, en una revisión fija:
/// el codificador en fp32, el decodificador fusionado cuantizado a int8 (con la
/// atención cruzada que dan las marcas por palabra) y su configuración.
macro_rules! modelo_whisper {
    ($nombre:ident, $repo:literal, $rev:literal,
     enc: ($eb:literal, $es:literal), dec: ($db:literal, $ds:literal),
     tok: ($tb:literal, $ts:literal), gen: ($gb:literal, $gs:literal), cfg: ($cb:literal, $cs:literal)) => {
        const $nombre: [ArchivoRemoto; 5] = [
            ArchivoRemoto {
                nombre: "encoder_model.onnx",
                url: concat!(
                    "https://huggingface.co/onnx-community/",
                    $repo,
                    "/resolve/",
                    $rev,
                    "/onnx/encoder_model.onnx"
                ),
                bytes: $eb,
                sha256: $es,
            },
            ArchivoRemoto {
                nombre: "decoder_model_merged_quantized.onnx",
                url: concat!(
                    "https://huggingface.co/onnx-community/",
                    $repo,
                    "/resolve/",
                    $rev,
                    "/onnx/decoder_model_merged_quantized.onnx"
                ),
                bytes: $db,
                sha256: $ds,
            },
            ArchivoRemoto {
                nombre: "tokenizer.json",
                url: concat!(
                    "https://huggingface.co/onnx-community/",
                    $repo,
                    "/resolve/",
                    $rev,
                    "/tokenizer.json"
                ),
                bytes: $tb,
                sha256: $ts,
            },
            ArchivoRemoto {
                nombre: "generation_config.json",
                url: concat!(
                    "https://huggingface.co/onnx-community/",
                    $repo,
                    "/resolve/",
                    $rev,
                    "/generation_config.json"
                ),
                bytes: $gb,
                sha256: $gs,
            },
            ArchivoRemoto {
                nombre: "config.json",
                url: concat!(
                    "https://huggingface.co/onnx-community/",
                    $repo,
                    "/resolve/",
                    $rev,
                    "/config.json"
                ),
                bytes: $cb,
                sha256: $cs,
            },
        ];
    };
}

modelo_whisper!(WHISPER_TINY, "whisper-tiny_timestamped", "517244293732ee2d58139af5814231b7e6830a0d",
    enc: (32_894_434, "8944ec04111e040305cdb07ac97f50363024255bf0bdc67ab93ecb76645f31ae"),
    dec: (30_730_264, "ced2053c1aa8ff7048927197416a5c169f50010e7b280e5d564b46a991fca011"),
    tok: (2_480_466, "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566"),
    gen: (3_772, "f5c67e5a4f7102f8cb4d058bc95da276bbc19eeec997267c3bb0f25ef68facd1"),
    cfg: (2_243, "46aeea0a406afbeb563fc8e59ca10609203df4299af6a83f73752fef369efd2d"));
modelo_whisper!(WHISPER_BASE, "whisper-base_timestamped", "608c49e61301901684bc36cac8f74b95ff6b5a8e",
    enc: (82_451_730, "7fcea817bb2be4d86729b521e5a7fcbec28fa743edfed67e882b33ff15852540"),
    dec: (53_712_708, "cf9a8d5bcddc0917a0078135b484cedcaf44f28909cd91910abd29dced9171db"),
    tok: (2_480_466, "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566"),
    gen: (3_832, "61070cf8de25b1e9256e8e102ded49d8d24a8369ed36ef84fdf21549e68125a0"),
    cfg: (2_243, "f4d0608f7d918166da7edb3e188de5ef1bfe70d9802e785d271fd88111e9cf4b"));
modelo_whisper!(WHISPER_SMALL, "whisper-small_timestamped", "65caa70f294b46e1c33ff820aae6b16d048ab818",
    enc: (352_791_798, "c0908c1ef2326f5487d1f77e56c6925f910ae56c87fa269ed885682ac851e588"),
    dec: (156_795_750, "c831996a6d5a535cf17447b0d7ecc36da6b72696e6fb906852ba6136b9199abb"),
    tok: (2_480_466, "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566"),
    gen: (3_893, "f538b28220c6a6d6f1af1458d4141cacb4ef4963df3de98a19490440c412ddf0"),
    cfg: (2_227, "457854d452f17661e197d74aee12b8e74fb75ba30ebfaa7426d0d61ea1e08a18"));
modelo_whisper!(WHISPER_MEDIUM, "whisper-medium_timestamped", "9fe933aaa6b0244316eb961f36d33dfedf0c0b0c",
    enc: (1_229_148_954, "14f1c06f35847888421501231f641da6beaa257eb4990ddc063892160d1179b0"),
    dec: (672_561_526, "9ddfe49c075a1ffcdef4738377db2a8681cdd5c5b124fda6df1c902e5722d6d1"),
    tok: (3_930_494, "7b469ff15eb7816315aa45eec391f5943d639b9d73d110f5c003df5192fd54e3"),
    gen: (3_779, "6e52512ad5b2131ce01b4c52378617fe6ec5322b452e1598ce929e903da58f94"),
    cfg: (1_417, "8690388eab438c28ffc0697e2551a60b4f062c7e110e381115c6d9922658293a"));

// Los modelos grandes pasan de 2 GB: el codificador guarda sus pesos aparte, en
// `encoder_model.onnx_data`, con ese nombre exacto porque el grafo lo nombra.
const WHISPER_LARGE_V3_TURBO: [ArchivoRemoto; 6] = {
    modelo_whisper!(BASE_TURBO, "whisper-large-v3-turbo_timestamped", "b3f77bf9a8c4d5ea3415827033d1ffea7955fd9a",
        enc: (500_418, "5f17ad18cf466d382b1544f94c9c22d28360302461dda74a2d64d2f37bdcc60f"),
        dec: (439_997_434, "b4ab1c92a9bcf8c8fdc49deacb57ac51b707d5248bc7868af42371b896c3ae52"),
        tok: (2_480_645, "b3c8202bbf06d8ee4232c5984baa563784ac4737e2e7fdc42fa180200d3cfcdb"),
        gen: (3_797, "8568ddf83476167b4607014956b87142763fa6923e71259a606734beb39bdfc8"),
        cfg: (1_330, "32c02d1dfb9a93ff236cdcf0f741f8f3a4cedb437c407a361a022451ac009131"));
    [
        BASE_TURBO[0],
        ArchivoRemoto {
            nombre: "encoder_model.onnx_data",
            url: "https://huggingface.co/onnx-community/whisper-large-v3-turbo_timestamped/resolve/b3f77bf9a8c4d5ea3415827033d1ffea7955fd9a/onnx/encoder_model.onnx_data",
            bytes: 2_547_875_840,
            sha256: "c87f74d17ea85478cd563a614215868eff35a8a7ec4ff692d1edd49413f56f86",
        },
        BASE_TURBO[1],
        BASE_TURBO[2],
        BASE_TURBO[3],
        BASE_TURBO[4],
    ]
};

/// # Errors
///
/// [`NsError::InvalidInput`] si el id no está en el catálogo.
pub fn entrada(id: IdAgregado) -> NsResult<Entrada> {
    CATALOGO
        .iter()
        .find(|e| e.id == id)
        .copied()
        .ok_or(NsError::InvalidInput)
}

/// Lo que se apunta dentro de cada agregado instalado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Marca {
    version: String,
}

const MARCA: &str = "agregado.json";

/// La carpeta de un agregado instalado.
#[must_use]
pub fn carpeta(rutas: &Rutas, id: IdAgregado) -> PathBuf {
    rutas.agregados().join(id.carpeta())
}

/// La versión instalada, si lo está.
#[must_use]
pub fn instalado(rutas: &Rutas, id: IdAgregado) -> Option<String> {
    let texto = std::fs::read_to_string(carpeta(rutas, id).join(MARCA)).ok()?;
    serde_json::from_str::<Marca>(&texto)
        .ok()
        .map(|m| m.version)
}

fn descargas(rutas: &Rutas) -> PathBuf {
    rutas.agregados().join(".descargas")
}

fn parcial(rutas: &Rutas, e: &Entrada) -> PathBuf {
    descargas(rutas).join(format!("{}-{}.zip.parcial", e.id.carpeta(), e.version))
}

// --- La red, abstraída para las pruebas ----------------------------------------------

/// De dónde se descarga. En la aplicación, la puerta de red; en las pruebas, un
/// servidor de mentira que se puede cortar.
pub trait Origen {
    /// # Errors
    ///
    /// Los de [`Red::descargar`].
    fn descargar(
        &self,
        url: &str,
        desde: u64,
        destino: &mut dyn Destino,
        progreso: &mut dyn FnMut(u64),
    ) -> NsResult<()>;
}

impl Origen for Red {
    fn descargar(
        &self,
        url: &str,
        desde: u64,
        destino: &mut dyn Destino,
        progreso: &mut dyn FnMut(u64),
    ) -> NsResult<()> {
        Red::descargar(self, Servicio::Agregados, url, desde, destino, progreso)
    }
}

struct AlArchivo(File);

impl Destino for AlArchivo {
    fn empezar(&mut self, continuada: bool) -> std::io::Result<()> {
        if continuada {
            self.0.seek(SeekFrom::End(0)).map(|_| ())
        } else {
            self.0.set_len(0)?;
            self.0.seek(SeekFrom::Start(0)).map(|_| ())
        }
    }

    fn escribir(&mut self, bloque: &[u8]) -> std::io::Result<()> {
        self.0.write_all(bloque)
    }
}

fn sha256_de(ruta: &Path) -> NsResult<String> {
    let mut f = File::open(ruta).map_err(|_| NsError::StorageFailure)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|_| NsError::StorageFailure)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize()
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02x}");
            s
        }))
}

/// Descarga, verifica e instala un agregado. `progreso` recibe los bytes que hay
/// del ZIP y el total.
///
/// # Errors
///
/// - [`NsError::ComponentUnavailable`] si aún no está publicado.
/// - [`NsError::NetworkDisabled`] o [`NsError::ConsentRequired`] sin permiso.
/// - [`NsError::NetworkFailure`] si la descarga se corta: lo descargado se queda
///   para reanudar.
/// - [`NsError::IntegrityMismatch`] si el SHA-256 no coincide: lo descargado se
///   borra y no queda nada instalado.
/// - [`NsError::StorageFailure`] si no se puede escribir.
pub fn instalar(
    rutas: &Rutas,
    origen: &dyn Origen,
    e: &Entrada,
    progreso: &mut dyn FnMut(u64, u64),
) -> NsResult<()> {
    if !e.archivos.is_empty() {
        return instalar_archivos(rutas, origen, e, progreso);
    }
    let (Some(url), Some(esperado)) = (e.url, e.sha256) else {
        return Err(NsError::ComponentUnavailable);
    };
    std::fs::create_dir_all(descargas(rutas)).map_err(|_| NsError::StorageFailure)?;
    let zip = parcial(rutas, e);
    let mut tiene = std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
    if tiene < e.bytes {
        let archivo = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&zip)
            .map_err(|_| NsError::StorageFailure)?;
        let mut destino = AlArchivo(archivo);
        let base = tiene;
        let resultado = origen.descargar(url, tiene, &mut destino, &mut |n| {
            progreso(base + n, e.bytes);
        });
        destino.0.sync_all().map_err(|_| NsError::StorageFailure)?;
        resultado?;
        tiene = std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
    }
    if tiene != e.bytes || sha256_de(&zip)? != esperado {
        // Un ZIP del tamaño justo con otro contenido no se reanuda: se empieza de
        // nuevo la próxima vez.
        let _ = std::fs::remove_file(&zip);
        tracing::warn!(?e.id, "el agregado descargado no coincide con el catálogo");
        return Err(NsError::IntegrityMismatch);
    }
    extraer_e_instalar(rutas, e, &zip)?;
    let _ = std::fs::remove_file(&zip);
    tracing::info!(?e.id, "agregado instalado");
    Ok(())
}

fn carpeta_parciales(rutas: &Rutas, e: &Entrada) -> PathBuf {
    descargas(rutas).join(format!("{}-{}", e.id.carpeta(), e.version))
}

/// Un agregado de varios archivos: cada uno se descarga a su `.parcial` (que se
/// reanuda con `Range`), se verifica por su SHA-256 y, cuando están todos, se
/// mueven juntos a una carpeta temporal que se renombra a la definitiva. Igual
/// que con un ZIP, un corte o un archivo alterado no dejan nada instalado.
fn instalar_archivos(
    rutas: &Rutas,
    origen: &dyn Origen,
    e: &Entrada,
    progreso: &mut dyn FnMut(u64, u64),
) -> NsResult<()> {
    let dir = carpeta_parciales(rutas, e);
    std::fs::create_dir_all(&dir).map_err(|_| NsError::StorageFailure)?;
    let mut hechos = 0u64;
    for a in e.archivos {
        let parcial = dir.join(format!("{}.parcial", a.nombre));
        let mut tiene = std::fs::metadata(&parcial).map(|m| m.len()).unwrap_or(0);
        if tiene < a.bytes {
            let archivo = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .open(&parcial)
                .map_err(|_| NsError::StorageFailure)?;
            let mut destino = AlArchivo(archivo);
            let base = hechos + tiene;
            let resultado = origen.descargar(a.url, tiene, &mut destino, &mut |n| {
                progreso(base + n, e.bytes);
            });
            destino.0.sync_all().map_err(|_| NsError::StorageFailure)?;
            resultado?;
            tiene = std::fs::metadata(&parcial).map(|m| m.len()).unwrap_or(0);
        }
        if tiene != a.bytes || sha256_de(&parcial)? != a.sha256 {
            let _ = std::fs::remove_file(&parcial);
            tracing::warn!(?e.id, "un archivo del agregado no coincide con el catálogo");
            return Err(NsError::IntegrityMismatch);
        }
        hechos += a.bytes;
        progreso(hechos, e.bytes);
    }
    let destino = carpeta(rutas, e.id);
    let temporal = rutas
        .agregados()
        .join(format!(".instalando-{}", e.id.carpeta()));
    let _ = std::fs::remove_dir_all(&temporal);
    std::fs::create_dir_all(&temporal).map_err(|_| NsError::StorageFailure)?;
    let resultado = (|| -> NsResult<()> {
        for a in e.archivos {
            std::fs::rename(
                dir.join(format!("{}.parcial", a.nombre)),
                temporal.join(a.nombre),
            )
            .map_err(|_| NsError::StorageFailure)?;
        }
        poner_en_su_sitio(rutas, e, &temporal, &destino)
    })();
    if resultado.is_err() {
        let _ = std::fs::remove_dir_all(&temporal);
    } else {
        let _ = std::fs::remove_dir_all(&dir);
        tracing::info!(?e.id, "agregado instalado");
    }
    resultado
}

/// Escribe la marca en `temporal` y lo cambia por la carpeta definitiva.
fn poner_en_su_sitio(rutas: &Rutas, e: &Entrada, temporal: &Path, destino: &Path) -> NsResult<()> {
    let marca = serde_json::to_string(&Marca {
        version: e.version.to_owned(),
    })
    .map_err(|_| NsError::Internal)?;
    std::fs::write(temporal.join(MARCA), marca).map_err(|_| NsError::StorageFailure)?;
    // La versión vieja se aparta antes de poner la nueva, y se borra después:
    // en ningún momento hay una carpeta a medio escribir con el nombre bueno.
    let viejo = rutas.agregados().join(format!(".viejo-{}", e.id.carpeta()));
    let _ = std::fs::remove_dir_all(&viejo);
    if destino.exists() {
        std::fs::rename(destino, &viejo).map_err(|_| NsError::StorageFailure)?;
    }
    std::fs::rename(temporal, destino).map_err(|_| NsError::StorageFailure)?;
    let _ = std::fs::remove_dir_all(&viejo);
    Ok(())
}

fn extraer_e_instalar(rutas: &Rutas, e: &Entrada, zip: &Path) -> NsResult<()> {
    let destino = carpeta(rutas, e.id);
    let temporal = rutas
        .agregados()
        .join(format!(".instalando-{}", e.id.carpeta()));
    let _ = std::fs::remove_dir_all(&temporal);
    std::fs::create_dir_all(&temporal).map_err(|_| NsError::StorageFailure)?;
    let resultado = (|| -> NsResult<()> {
        let f = File::open(zip).map_err(|_| NsError::StorageFailure)?;
        let mut z = zip::ZipArchive::new(f).map_err(|_| NsError::IntegrityMismatch)?;
        for i in 0..z.len() {
            let mut entrada = z.by_index(i).map_err(|_| NsError::IntegrityMismatch)?;
            if entrada.is_dir() {
                continue;
            }
            // Nunca al nombre tal cual: una entrada con `..` no sale de su carpeta.
            let relativa = entrada.enclosed_name().ok_or(NsError::IntegrityMismatch)?;
            let salida = temporal.join(relativa);
            if let Some(dir) = salida.parent() {
                std::fs::create_dir_all(dir).map_err(|_| NsError::StorageFailure)?;
            }
            let mut f = File::create(&salida).map_err(|_| NsError::StorageFailure)?;
            std::io::copy(&mut entrada, &mut f).map_err(|_| NsError::StorageFailure)?;
        }
        poner_en_su_sitio(rutas, e, &temporal, &destino)
    })();
    if resultado.is_err() {
        let _ = std::fs::remove_dir_all(&temporal);
    }
    resultado
}

/// Quita un agregado y libera su espacio en el acto. No falla si no estaba.
///
/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede apartar su carpeta.
pub fn quitar(rutas: &Rutas, id: IdAgregado) -> NsResult<()> {
    let dir = carpeta(rutas, id);
    if !dir.exists() {
        return Ok(());
    }
    // Primero se aparta (instantáneo y atómico): deja de estar instalado aunque
    // borrar cientos de MB tarde o se corte.
    let apartado = rutas
        .agregados()
        .join(format!(".quitando-{}", id.carpeta()));
    let _ = std::fs::remove_dir_all(&apartado);
    std::fs::rename(&dir, &apartado).map_err(|_| NsError::StorageFailure)?;
    let _ = std::fs::remove_dir_all(&apartado);
    for e in CATALOGO.iter().filter(|e| e.id == id) {
        let _ = std::fs::remove_file(parcial(rutas, e));
        let _ = std::fs::remove_dir_all(carpeta_parciales(rutas, e));
    }
    Ok(())
}

// --- El gestor: estado y progreso para Ajustes -----------------------------

/// Lo que muestra la tarjeta de un agregado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoAgregado {
    pub id: IdAgregado,
    /// Lo que ocupa la descarga.
    #[ts(type = "number")]
    pub bytes: u64,
    /// Si hay archivo publicado que instalar.
    pub publicado: bool,
    pub instalado: bool,
    /// Hay una versión más nueva en el catálogo que la instalada.
    pub actualizable: bool,
    /// De 0 a 1 mientras se descarga.
    pub progreso: Option<f64>,
    /// El código del último fallo (`NETWORK_FAILURE`, `INTEGRITY_MISMATCH`…).
    pub error: Option<String>,
}

#[derive(Default)]
struct EnCurso {
    progreso: std::collections::HashMap<IdAgregado, f64>,
    errores: std::collections::HashMap<IdAgregado, String>,
}

/// Lleva las instalaciones en curso. Clonable: el hilo de cada descarga y los
/// comandos comparten el estado.
#[derive(Clone, Default)]
pub struct Gestor {
    en_curso: std::sync::Arc<std::sync::Mutex<EnCurso>>,
}

impl Gestor {
    fn con<T>(&self, f: impl FnOnce(&mut EnCurso) -> T) -> T {
        let mut g = self
            .en_curso
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut g)
    }

    /// El estado de todos, en el orden del catálogo.
    #[must_use]
    pub fn estado(&self, rutas: &Rutas) -> Vec<EstadoAgregado> {
        self.con(|c| {
            CATALOGO
                .iter()
                .map(|e| {
                    let version = instalado(rutas, e.id);
                    EstadoAgregado {
                        id: e.id,
                        bytes: e.bytes,
                        publicado: e.publicada(),
                        instalado: version.is_some(),
                        actualizable: e.publicada()
                            && version.as_deref().is_some_and(|v| v != e.version),
                        progreso: c.progreso.get(&e.id).copied(),
                        error: c.errores.get(&e.id).cloned(),
                    }
                })
                .collect()
        })
    }

    /// Lanza la instalación en su hilo. `avisar` se llama con cada cambio que la
    /// interfaz deba ver (progreso cada 1 %, fin o fallo). No hace nada si ya se
    /// está instalando.
    ///
    /// # Errors
    ///
    /// [`NsError::InvalidInput`] si el id no está en el catálogo;
    /// [`NsError::ComponentUnavailable`] si no está publicado.
    pub fn instalar(
        &self,
        rutas: Rutas,
        red: std::sync::Arc<Red>,
        id: IdAgregado,
        avisar: impl Fn() + Send + 'static,
    ) -> NsResult<()> {
        let e = entrada(id)?;
        if !e.publicada() {
            return Err(NsError::ComponentUnavailable);
        }
        let empezar = self.con(|c| {
            if c.progreso.contains_key(&id) {
                return false;
            }
            c.errores.remove(&id);
            c.progreso.insert(id, 0.0);
            true
        });
        if !empezar {
            return Ok(());
        }
        avisar();
        let gestor = self.clone();
        let lanzado = std::thread::Builder::new()
            .name(format!("agregado-{}", id.carpeta()))
            .spawn(move || {
                let mut ultimo = 0.0;
                let r = instalar(&rutas, red.as_ref(), &e, &mut |n, total| {
                    let p = (n as f64 / total.max(1) as f64).min(1.0);
                    if p - ultimo >= 0.01 {
                        ultimo = p;
                        gestor.con(|c| {
                            c.progreso.insert(id, p);
                        });
                        avisar();
                    }
                });
                gestor.con(|c| {
                    c.progreso.remove(&id);
                    if let Err(error) = r {
                        c.errores.insert(id, error.code().to_owned());
                    }
                });
                avisar();
            });
        if lanzado.is_err() {
            self.con(|c| {
                c.progreso.remove(&id);
            });
            return Err(NsError::Internal);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// Un servidor de mentira: sirve `datos`, respeta el `Range` o no, y se puede
    /// cortar tras unos bytes la primera vez.
    struct Falso {
        datos: Vec<u8>,
        respeta_range: bool,
        cortar_tras: Cell<Option<usize>>,
    }

    impl Origen for Falso {
        fn descargar(
            &self,
            _url: &str,
            desde: u64,
            destino: &mut dyn Destino,
            progreso: &mut dyn FnMut(u64),
        ) -> NsResult<()> {
            let continuada = self.respeta_range && desde > 0;
            destino.empezar(continuada).unwrap();
            let inicio = if continuada { desde as usize } else { 0 };
            let resto = &self.datos[inicio..];
            let corte = self.cortar_tras.take();
            let mut enviados = 0;
            for trozo in resto.chunks(1000) {
                if corte.is_some_and(|c| enviados >= c) {
                    return Err(NsError::NetworkFailure);
                }
                destino.escribir(trozo).unwrap();
                enviados += trozo.len();
                progreso(enviados as u64);
            }
            Ok(())
        }
    }

    fn zip_con(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (nombre, datos) in archivos {
            // Sin comprimir: el tamaño del ZIP es el de los datos y se puede cortar
            // por la mitad.
            w.start_file(
                *nombre,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
            w.write_all(datos).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    fn hex(datos: &[u8]) -> &'static str {
        let h = Sha256::digest(datos)
            .iter()
            .fold(String::new(), |mut s, b| {
                use std::fmt::Write as _;
                let _ = write!(s, "{b:02x}");
                s
            });
        Box::leak(h.into_boxed_str())
    }

    fn rutas(nombre: &str) -> (PathBuf, Rutas) {
        let d = std::env::temp_dir().join(format!("ns-agregados-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let r = Rutas::bajo(&d).unwrap();
        (d, r)
    }

    fn entrada_de(datos: &[u8]) -> Entrada {
        Entrada {
            id: IdAgregado::Karaoke,
            version: "1",
            url: Some("https://github.com/x"),
            bytes: datos.len() as u64,
            sha256: Some(hex(datos)),
            archivos: &[],
        }
    }

    /// Un servidor que sirve un archivo distinto por URL.
    struct VariosFalsos {
        archivos: Vec<(&'static str, Vec<u8>)>,
        cortar_una_vez: Cell<bool>,
    }

    impl Origen for VariosFalsos {
        fn descargar(
            &self,
            url: &str,
            desde: u64,
            destino: &mut dyn Destino,
            progreso: &mut dyn FnMut(u64),
        ) -> NsResult<()> {
            let datos = &self.archivos.iter().find(|(u, _)| *u == url).unwrap().1;
            destino.empezar(desde > 0).unwrap();
            let resto = &datos[desde as usize..];
            let mut enviados = 0;
            for trozo in resto.chunks(7) {
                if self.cortar_una_vez.get() && enviados >= 7 {
                    self.cortar_una_vez.set(false);
                    return Err(NsError::NetworkFailure);
                }
                destino.escribir(trozo).unwrap();
                enviados += trozo.len();
                progreso(enviados as u64);
            }
            Ok(())
        }
    }

    fn remoto(nombre: &'static str, url: &'static str, datos: &[u8]) -> ArchivoRemoto {
        ArchivoRemoto {
            nombre,
            url,
            bytes: datos.len() as u64,
            sha256: hex(datos),
        }
    }

    #[test]
    fn un_agregado_de_varios_archivos_se_reanuda_verifica_e_instala_entero() {
        let (d, r) = rutas("varios");
        let (a, b) = (b"codificador de prueba".to_vec(), b"tokenizador".to_vec());
        let archivos: &'static [ArchivoRemoto] = Box::leak(Box::new([
            remoto("encoder_model.onnx", "https://huggingface.co/a", &a),
            remoto("tokenizer.json", "https://huggingface.co/b", &b),
        ]));
        let e = whisper(IdAgregado::WhisperTiny, archivos);
        assert_eq!(e.bytes, (a.len() + b.len()) as u64);
        let origen = VariosFalsos {
            archivos: vec![
                ("https://huggingface.co/a", a.clone()),
                ("https://huggingface.co/b", b.clone()),
            ],
            cortar_una_vez: Cell::new(true),
        };
        assert_eq!(
            instalar(&r, &origen, &e, &mut |_, _| {}),
            Err(NsError::NetworkFailure)
        );
        assert_eq!(instalado(&r, e.id), None, "a medias no está instalado");
        instalar(&r, &origen, &e, &mut |_, _| {}).unwrap();
        let dir = carpeta(&r, e.id);
        assert_eq!(std::fs::read(dir.join("encoder_model.onnx")).unwrap(), a);
        assert_eq!(std::fs::read(dir.join("tokenizer.json")).unwrap(), b);
        assert_eq!(instalado(&r, e.id).as_deref(), Some("1"));
        assert!(!carpeta_parciales(&r, &e).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_archivo_alterado_no_deja_el_agregado_instalado() {
        let (d, r) = rutas("varios-alterado");
        let archivos: &'static [ArchivoRemoto] = Box::leak(Box::new([remoto(
            "config.json",
            "https://huggingface.co/c",
            b"lo esperado",
        )]));
        let e = whisper(IdAgregado::WhisperBase, archivos);
        let origen = VariosFalsos {
            archivos: vec![("https://huggingface.co/c", b"otra cosa!!".to_vec())],
            cortar_una_vez: Cell::new(false),
        };
        assert_eq!(
            instalar(&r, &origen, &e, &mut |_, _| {}),
            Err(NsError::IntegrityMismatch)
        );
        assert_eq!(instalado(&r, e.id), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn los_modelos_de_whisper_vienen_de_una_revision_fija_con_su_huella() {
        for id in [
            IdAgregado::WhisperTiny,
            IdAgregado::WhisperBase,
            IdAgregado::WhisperSmall,
            IdAgregado::WhisperMedium,
            IdAgregado::WhisperLargeV3Turbo,
        ] {
            let e = entrada(id).unwrap();
            assert!(e.publicada());
            assert!(e.archivos.len() >= 5);
            for a in e.archivos {
                assert!(
                    a.url.starts_with("https://huggingface.co/onnx-community/"),
                    "{}",
                    a.url
                );
                // Una revisión de 40 hexadecimales, nunca `main`.
                let rev = a
                    .url
                    .split("/resolve/")
                    .nth(1)
                    .unwrap()
                    .split('/')
                    .next()
                    .unwrap();
                assert_eq!(rev.len(), 40, "{}", a.url);
                assert_eq!(a.sha256.len(), 64);
                assert!(a.bytes > 0);
            }
            assert_eq!(e.bytes, e.archivos.iter().map(|a| a.bytes).sum::<u64>());
        }
    }

    #[test]
    fn una_descarga_cortada_se_reanuda_y_da_el_archivo_correcto() {
        let (d, r) = rutas("reanudar");
        let modelo = vec![7u8; 20_000];
        let datos = zip_con(&[("htdemucs.onnx", &modelo)]);
        let e = entrada_de(&datos);
        let origen = Falso {
            datos: datos.clone(),
            respeta_range: true,
            cortar_tras: Cell::new(Some(datos.len() / 2)),
        };
        assert_eq!(
            instalar(&r, &origen, &e, &mut |_, _| {}),
            Err(NsError::NetworkFailure)
        );
        assert!(
            instalado(&r, IdAgregado::Karaoke).is_none(),
            "nada a medias"
        );
        let a_medias = std::fs::metadata(parcial(&r, &e)).unwrap().len();
        assert!(a_medias > 0 && a_medias < datos.len() as u64);

        let mut visto = 0;
        instalar(&r, &origen, &e, &mut |n, _| visto = n).unwrap();
        assert_eq!(
            visto,
            datos.len() as u64,
            "el progreso cuenta lo que ya había"
        );
        assert_eq!(instalado(&r, IdAgregado::Karaoke).as_deref(), Some("1"));
        assert_eq!(
            std::fs::read(carpeta(&r, IdAgregado::Karaoke).join("htdemucs.onnx")).unwrap(),
            modelo
        );
        assert!(!parcial(&r, &e).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn si_el_servidor_ignora_el_range_se_empieza_de_cero_sin_corromper() {
        let (d, r) = rutas("sin-range");
        let datos = zip_con(&[("m.onnx", &[1u8; 5_000])]);
        let e = entrada_de(&datos);
        std::fs::create_dir_all(descargas(&r)).unwrap();
        std::fs::write(parcial(&r, &e), &datos[..1000]).unwrap();
        let origen = Falso {
            datos,
            respeta_range: false,
            cortar_tras: Cell::new(None),
        };
        instalar(&r, &origen, &e, &mut |_, _| {}).unwrap();
        assert!(instalado(&r, IdAgregado::Karaoke).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_hash_alterado_se_rechaza_y_no_deja_nada_instalado() {
        let (d, r) = rutas("hash");
        let datos = zip_con(&[("m.onnx", &[1u8; 5_000])]);
        let mut e = entrada_de(&datos);
        e.sha256 = Some(hex(b"otra cosa"));
        let origen = Falso {
            datos,
            respeta_range: true,
            cortar_tras: Cell::new(None),
        };
        assert_eq!(
            instalar(&r, &origen, &e, &mut |_, _| {}),
            Err(NsError::IntegrityMismatch)
        );
        assert!(instalado(&r, IdAgregado::Karaoke).is_none());
        assert!(!carpeta(&r, IdAgregado::Karaoke).exists());
        assert!(!parcial(&r, &e).exists(), "lo malo no se reanuda");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_zip_con_ruta_trampa_no_escribe_fuera_ni_queda_instalado() {
        let (d, r) = rutas("trampa");
        let datos = zip_con(&[("../../fuera.txt", b"x")]);
        let e = entrada_de(&datos);
        let origen = Falso {
            datos,
            respeta_range: true,
            cortar_tras: Cell::new(None),
        };
        assert_eq!(
            instalar(&r, &origen, &e, &mut |_, _| {}),
            Err(NsError::IntegrityMismatch)
        );
        assert!(!d.join("fuera.txt").exists() && !r.datos.join("fuera.txt").exists());
        assert!(instalado(&r, IdAgregado::Karaoke).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn quitar_libera_el_espacio_y_reinstalar_vuelve_a_funcionar() {
        let (d, r) = rutas("quitar");
        let datos = zip_con(&[("m.onnx", &[3u8; 2_000])]);
        let e = entrada_de(&datos);
        let origen = Falso {
            datos,
            respeta_range: true,
            cortar_tras: Cell::new(None),
        };
        instalar(&r, &origen, &e, &mut |_, _| {}).unwrap();
        quitar(&r, IdAgregado::Karaoke).unwrap();
        assert!(instalado(&r, IdAgregado::Karaoke).is_none());
        assert!(!carpeta(&r, IdAgregado::Karaoke).exists());
        quitar(&r, IdAgregado::Karaoke).unwrap();
        instalar(&r, &origen, &e, &mut |_, _| {}).unwrap();
        assert!(instalado(&r, IdAgregado::Karaoke).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lo_que_no_esta_publicado_no_se_puede_instalar() {
        let (d, r) = rutas("sin-publicar");
        let origen = Falso {
            datos: Vec::new(),
            respeta_range: true,
            cortar_tras: Cell::new(None),
        };
        for e in &CATALOGO {
            if !e.publicada() {
                assert_eq!(
                    instalar(&r, &origen, e, &mut |_, _| {}),
                    Err(NsError::ComponentUnavailable)
                );
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn el_catalogo_tiene_cada_agregado_una_vez_y_solo_urls_de_las_releases() {
        for id in IdAgregado::TODOS {
            assert_eq!(CATALOGO.iter().filter(|e| e.id == id).count(), 1, "{id:?}");
        }
        for e in &CATALOGO {
            if let Some(u) = e.url {
                assert!(
                    u.starts_with("https://github.com/nb-digital-hq/nb-sound/releases/download/"),
                    "{u}"
                );
                assert_eq!(e.sha256.map(str::len), Some(64));
            }
        }
    }

    #[test]
    fn el_gestor_lista_el_catalogo_y_no_lanza_lo_que_no_esta_publicado() {
        let (d, r) = rutas("gestor");
        let g = Gestor::default();
        let estado = g.estado(&r);
        assert_eq!(estado.len(), CATALOGO.len());
        assert!(estado.iter().all(|e| !e.instalado && e.progreso.is_none()));
        let red = std::sync::Arc::new(Red::new(crate::net::PoliticaDeRed::default()));
        if let Some(e) = CATALOGO.iter().find(|e| !e.publicada()) {
            assert_eq!(
                g.instalar(r.clone(), red, e.id, || {}),
                Err(NsError::ComponentUnavailable)
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
