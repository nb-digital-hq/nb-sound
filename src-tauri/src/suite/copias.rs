//! Copias automáticas `.nbbackup` cifradas con la Llave Soberana (feature `suite-copias`,
//! sobre `nb_suite::nb_backup`; contrato `respaldos.md` de NB Hub).
//!
//! La copia de siempre es un ZIP `.nbsound-backup` legible por NB Sound. Con este módulo y
//! la llave puesta, las copias **automáticas** se cifran: la misma exportación ZIP entra en
//! un contenedor `.nbbackup` (XChaCha20-Poly1305) con nombre
//! `nb.sound-AAAAMMDDTHHMMSSZ.nbbackup` en la carpeta elegida, con la frecuencia de Ajustes
//! y rotación de [`CONSERVAR`]. Restaurar acepta también un `.nbbackup`: se descifra en la
//! caché, se comprueba como cualquier copia y el temporal se borra.
//!
//! Dos llaves posibles, por orden de preferencia:
//! 1. La **clave de app** que NB Hub sirve con `backup_app_key {app: "nb.sound"}` por el canal
//!    local de apps (`HKDF` de la Llave Soberana con el id de la app; contrato
//!    «Llave Soberana para las apps»). NB Sound no ve ni pide la frase: guarda la clave con
//!    `ClaveApp::guardar` (servicio de llavero `NB Backup App v1`, cuenta `nb.sound`) y la
//!    recupera sin NB Hub. Ver [`aceptar_de_hub`] y [`pedir_a_hub`].
//! 2. La frase escrita a mano en Ajustes (respaldo manual), custodiada en el llavero (cuenta
//!    `nb.sound`).
//!
//! Nunca se guarda nada en la base, en ajustes ni en registros. Sin llavero falla de forma
//! explícita: jamás se guarda en claro. Restaurar prueba la clave de app y luego la frase.

use std::path::{Path, PathBuf};

use nb_suite::nb_backup::{self, automatico, ClaveApp, SovereignKey};

use super::APP;
use crate::db::BaseDeDatos;
use crate::error::{NsError, NsResult};
use crate::paths::Rutas;

/// Copias automáticas cifradas que se conservan (cada una lleva todas las portadas).
pub const CONSERVAR: u16 = 3;

fn error(e: &nb_backup::Error) -> NsError {
    match e {
        nb_backup::Error::Mnemonic => NsError::InvalidInput,
        nb_backup::Error::Authentication | nb_backup::Error::Format => NsError::FormatUnsupported,
        nb_backup::Error::Keyring => NsError::ComponentUnavailable,
        nb_backup::Error::Cancelled => NsError::Cancelled,
        _ => NsError::StorageFailure,
    }
}

/// Comprueba la frase, la guarda en el llavero y activa el cifrado.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la frase no es BIP-39 válida;
/// [`NsError::ComponentUnavailable`] si no hay llavero.
pub fn poner(rutas: &Rutas, frase: &str) -> NsResult<()> {
    let llave = SovereignKey::parse(frase).map_err(|e| error(&e))?;
    SovereignKey::forget(APP).map_err(|e| error(&e))?;
    llave.store(APP).map_err(|e| error(&e))?;
    let mut a = super::leer_ajustes(rutas);
    a.cifrar_copias = true;
    super::guardar_ajustes(rutas, &a)
}

/// Olvida la custodia y vuelve a las copias `.nbsound-backup`.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si no hay llavero.
pub fn quitar(rutas: &Rutas) -> NsResult<()> {
    SovereignKey::forget(APP).map_err(|e| error(&e))?;
    ClaveApp::olvidar(APP).map_err(|e| error(&e))?;
    let mut a = super::leer_ajustes(rutas);
    a.cifrar_copias = false;
    super::guardar_ajustes(rutas, &a)
}

/// Resultado de pedir la clave de copias a NB Hub.
#[derive(Debug, PartialEq, Eq)]
pub enum DeHub {
    /// Clave recibida, custodiada y cifrado activado.
    Guardada,
    /// La Llave Soberana está bloqueada o no existe en NB Hub: reintentar más tarde.
    NoDisponible,
}

/// Convierte la respuesta de `backup_app_key` en una [`ClaveApp`] de NB Sound.
///
/// # Errors
///
/// [`NsError::InvalidInput`] si la clave es de otra app o no son 32 bytes en hexadecimal;
/// [`NsError::FormatUnsupported`] ante una respuesta que no es de esta operación.
pub fn aceptar_de_hub(respuesta: &nb_protocol::ResultData) -> NsResult<Option<ClaveApp>> {
    match respuesta {
        nb_protocol::ResultData::BackupAppKey { app, key } => {
            if app != APP {
                return Err(NsError::InvalidInput);
            }
            ClaveApp::from_hex(APP, key.0.as_str())
                .map(Some)
                .map_err(|e| error(&e))
        }
        nb_protocol::ResultData::BackupKeyUnavailable => Ok(None),
        _ => Err(NsError::FormatUnsupported),
    }
}

/// Pide la clave de copias a NB Hub por un cliente ya autenticado del canal local de apps,
/// la guarda en el llavero y activa el cifrado. La frase manual queda como respaldo.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si el canal falla o no hay llavero; los de
/// [`aceptar_de_hub`].
pub async fn pedir_a_hub<R, W>(
    rutas: &Rutas,
    cliente: &mut nb_protocol::client::Client<R, W>,
) -> NsResult<DeHub>
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let r = cliente
        .call(nb_protocol::Operation::BackupAppKey {
            app: APP.to_owned(),
        })
        .await
        .map_err(|_| NsError::ComponentUnavailable)?;
    let Some(clave) = aceptar_de_hub(&r)? else {
        return Ok(DeHub::NoDisponible);
    };
    clave.guardar(APP).map_err(|e| error(&e))?;
    let mut a = super::leer_ajustes(rutas);
    a.cifrar_copias = true;
    super::guardar_ajustes(rutas, &a)?;
    Ok(DeHub::Guardada)
}

/// Pide la clave a NB Hub con el acceso que NB Hub dejó en el llavero
/// (`nb_suite::acceso::conectar`, servicio `NB Hub App Access v1`).
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] si NB Hub no vinculó NB Sound o su host no responde
/// (se reintenta en la siguiente copia); los de [`pedir_a_hub`].
pub async fn obtener_de_hub(rutas: &Rutas) -> NsResult<DeHub> {
    let mut sesion = nb_suite::acceso::conectar(APP)
        .await
        .map_err(|_| NsError::ComponentUnavailable)?;
    pedir_a_hub(rutas, &mut sesion).await
}

/// Si aún no hay clave de app, la pide a NB Hub (sin bloquear si NB Hub no está).
/// Devuelve `true` si queda una clave de app guardada.
pub fn obtener_de_hub_si_falta(rutas: &Rutas) -> bool {
    if ClaveApp::cargar(APP).is_ok_and(|c| c.app() == APP) {
        return true;
    }
    // Un perfil de pruebas aislado nunca toma la clave real de NB Hub.
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some_and(|v| !v.is_empty()) {
        return false;
    }
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return false;
    };
    match rt.block_on(obtener_de_hub(rutas)) {
        Ok(DeHub::Guardada) => true,
        Ok(DeHub::NoDisponible) => false,
        Err(e) => {
            tracing::debug!(codigo = e.code(), "clave de copias de NB Hub no disponible");
            false
        }
    }
}

/// Llaves disponibles, la clave de app primero.
fn llaves() -> Vec<SovereignKey> {
    let mut v = Vec::new();
    if let Ok(c) =
        ClaveApp::cargar(APP).map_err(|_| ()).and_then(
            |c| {
                if c.app() == APP {
                    Ok(c)
                } else {
                    Err(())
                }
            },
        )
    {
        v.push(c.llave());
    }
    if let Ok(k) = SovereignKey::load(APP) {
        v.push(k);
    }
    v
}

fn llave() -> NsResult<SovereignKey> {
    llaves()
        .into_iter()
        .next()
        .ok_or(NsError::ComponentUnavailable)
}

/// La marca de una copia sale de su nombre (`nb.sound-AAAAMMDDTHHMMSSZ.nbbackup`): así una
/// carpeta copiada o restaurada conserva su orden.
#[must_use]
pub fn marca(ruta: &Path) -> Option<u64> {
    let n = ruta.file_name()?.to_str()?;
    let sello = n
        .strip_prefix(&format!("{APP}-"))?
        .strip_suffix(".nbbackup")?;
    let b = sello.as_bytes();
    if b.len() != 16 || b[8] != b'T' || b[15] != b'Z' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> { sello.get(r)?.parse().ok() };
    let (y, mo, d) = (num(0..4)?, num(4..6)?, num(6..8)?);
    let (h, mi, s) = (num(9..11)?, num(11..13)?, num(13..15)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    // Días civiles (algoritmo de Howard Hinnant), el inverso del de `nb_backup::automatico`.
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146_097 + doe - 719_468;
    u64::try_from(dias * 86_400 + h * 3600 + mi * 60 + s).ok()
}

fn politica(dias: u32, destino: PathBuf) -> automatico::Politica {
    automatico::Politica {
        app: APP.to_owned(),
        frecuencia: match dias {
            0 => automatico::Frecuencia::Desactivada,
            1 => automatico::Frecuencia::Diaria,
            30 => automatico::Frecuencia::Mensual,
            _ => automatico::Frecuencia::Semanal,
        },
        destino,
        conservar: CONSERVAR,
    }
}

/// Copia automática cifrada con una llave dada (las pruebas no tocan el llavero).
///
/// # Errors
///
/// [`NsError::StorageFailure`] si no se puede exportar o cifrar.
pub fn automatica_con(
    db: &BaseDeDatos,
    rutas: &Rutas,
    clave: &SovereignKey,
    dias: u32,
    destino: &Path,
    ahora: u64,
) -> NsResult<Option<PathBuf>> {
    let ultima = automatico::existentes(destino, APP)
        .last()
        .and_then(|p| marca(p));
    let p = politica(dias, destino.to_path_buf());
    if !automatico::toca(&p, ultima, ahora) {
        return Ok(None);
    }
    let temporal = Temporal::nueva(rutas)?;
    let zip = temporal.0.join("nb-sound");
    crate::copia_seguridad::crear(db, rutas, &zip)?;
    let zip = crate::copia_seguridad::con_extension(&zip);
    let hecho = automatico::ejecutar(clave, &p, &zip, ahora, ultima).map_err(|e| error(&e))?;
    Ok(hecho.map(|(ruta, _)| ruta))
}

/// La copia automática cifrada, si está activa y toca. `None` si no aplica (y entonces
/// la copia de siempre sigue su curso).
pub fn automatica_si_toca(db: &BaseDeDatos, rutas: &Rutas) -> Option<NsResult<bool>> {
    // La clave de NB Hub se pide aquí (hilo de copias, nunca el de la ventana).
    let de_hub = obtener_de_hub_si_falta(rutas);
    if !de_hub && !super::leer_ajustes(rutas).cifrar_copias {
        return None;
    }
    let dias = crate::copia_seguridad::estado(db, rutas).ok()?.cada_dias;
    let carpeta = crate::copia_seguridad::carpeta_elegida(db)?;
    Some(llave().and_then(|k| {
        automatica_con(db, rutas, &k, dias, &carpeta, super::ahora()).map(|r| r.is_some())
    }))
}

/// La última copia cifrada de la carpeta elegida (segundos UNIX), para el widget de copias.
#[must_use]
pub fn ultima(carpeta: &Path) -> Option<u64> {
    automatico::existentes(carpeta, APP)
        .last()
        .and_then(|p| marca(p))
}

/// Descifra un `.nbbackup` de NB Sound en la caché y devuelve el ZIP resultante.
///
/// # Errors
///
/// [`NsError::ComponentUnavailable`] sin llave; [`NsError::FormatUnsupported`] si no
/// autentica o no es de NB Sound.
pub fn descifrar(rutas: &Rutas, origen: &Path) -> NsResult<PathBuf> {
    let mut ultimo = NsError::ComponentUnavailable;
    for k in llaves() {
        match descifrar_con(rutas, origen, &k) {
            Ok(p) => return Ok(p),
            Err(e) => ultimo = e,
        }
    }
    Err(ultimo)
}

/// Igual que [`descifrar`] con una llave dada.
///
/// # Errors
///
/// Los de [`descifrar`].
pub fn descifrar_con(rutas: &Rutas, origen: &Path, clave: &SovereignKey) -> NsResult<PathBuf> {
    let manifiesto = nb_backup::verify(clave, origen).map_err(|e| error(&e))?;
    if manifiesto.app != APP {
        return Err(NsError::FormatUnsupported);
    }
    std::fs::create_dir_all(&rutas.cache).map_err(|_| NsError::StorageFailure)?;
    let salida = rutas.cache.join(format!(
        "descifrada-{}-{}.{}",
        std::process::id(),
        super::ahora(),
        crate::copia_seguridad::EXTENSION
    ));
    nb_backup::restore(clave, origen, &salida).map_err(|e| error(&e))?;
    Ok(salida)
}

/// Exportación temporal que se borra sola.
struct Temporal(PathBuf);

impl Temporal {
    fn nueva(rutas: &Rutas) -> NsResult<Self> {
        let d = rutas.cache.join(format!(
            "nbbackup-{}-{}",
            std::process::id(),
            super::ahora()
        ));
        std::fs::create_dir_all(&d).map_err(|_| NsError::StorageFailure)?;
        Ok(Self(d))
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_marca_sale_del_nombre_y_rechaza_lo_ajeno() {
        let n = automatico::nombre(APP, 1_797_773_400);
        assert_eq!(marca(Path::new(&n)), Some(1_797_773_400));
        assert_eq!(
            marca(Path::new("nb.capital-20261221T153000Z.nbbackup")),
            None
        );
        assert_eq!(marca(Path::new("nb.sound-2026122XT153000Z.nbbackup")), None);
    }

    #[test]
    fn la_copia_cifrada_va_rota_y_vuelve() {
        let dir = std::env::temp_dir().join(format!("ns-nbbackup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let clave = SovereignKey::generate(12).unwrap();
        let destino = dir.join("copias");
        let hecha = automatica_con(&db, &rutas, &clave, 7, &destino, 1_797_773_400)
            .unwrap()
            .unwrap();
        assert!(marca(&hecha).is_some());
        // Dentro de la semana no toca otra.
        assert!(
            automatica_con(&db, &rutas, &clave, 7, &destino, 1_797_773_400 + 3600)
                .unwrap()
                .is_none()
        );
        let zip = descifrar_con(&rutas, &hecha, &clave).unwrap();
        crate::copia_seguridad::preparar_restauracion(&rutas, &zip).unwrap();
        assert!(crate::copia_seguridad::restauracion_pendiente(&rutas));
        // Otra llave no abre la copia.
        let otra = SovereignKey::generate(12).unwrap();
        assert!(descifrar_con(&rutas, &hecha, &otra).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_clave_de_hub_se_acepta_solo_si_es_de_nb_sound() {
        use nb_protocol::{infrastructure::Secret, ResultData};
        let frase = SovereignKey::generate(12).unwrap();
        let derivada = frase.derivar_app(APP).unwrap();
        let ok = ResultData::BackupAppKey {
            app: APP.into(),
            key: Secret(derivada.to_hex()),
        };
        let c = aceptar_de_hub(&ok).unwrap().unwrap();
        assert_eq!(c.app(), APP);
        let ajena = ResultData::BackupAppKey {
            app: "nb.books".into(),
            key: Secret(frase.derivar_app("nb.books").unwrap().to_hex()),
        };
        assert_eq!(aceptar_de_hub(&ajena).unwrap_err(), NsError::InvalidInput);
        assert!(aceptar_de_hub(&ResultData::BackupKeyUnavailable)
            .unwrap()
            .is_none());
        assert!(aceptar_de_hub(&ResultData::Pong).is_err());
    }

    #[test]
    fn la_copia_con_clave_de_app_la_abre_la_frase_en_nb_hub() {
        let dir = std::env::temp_dir().join(format!("ns-nbbackup-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        let frase = SovereignKey::generate(12).unwrap();
        let clave = frase.derivar_app(APP).unwrap().llave();
        let destino = dir.join("copias");
        let hecha = automatica_con(&db, &rutas, &clave, 1, &destino, 1_797_773_400)
            .unwrap()
            .unwrap();
        // NB Sound la abre con su clave; NB Hub, con la frase completa.
        assert!(descifrar_con(&rutas, &hecha, &clave).is_ok());
        assert_eq!(nb_backup::verify(&frase, &hecha).unwrap().app, APP);
        // La clave de otra app no la abre.
        let otra = frase.derivar_app("nb.books").unwrap().llave();
        assert!(descifrar_con(&rutas, &hecha, &otra).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn pedir_a_hub_con_la_llave_bloqueada_no_activa_nada() {
        use nb_protocol::{
            frame::{read_frame, write_frame},
            Operation, Outcome, Request, Response, ResultData, PROTOCOL_VERSION,
        };
        let dir = std::env::temp_dir().join(format!("ns-nbbackup-hub-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rutas = Rutas::bajo(&dir).unwrap();
        let (cli, srv) = tokio::io::duplex(4096);
        let (cr, cw) = tokio::io::split(cli);
        let (mut sr, mut sw) = tokio::io::split(srv);
        let hub = tokio::spawn(async move {
            let mut pedidas = Vec::new();
            while let Ok(Some(req)) = read_frame::<_, Request>(&mut sr).await {
                let data = match &req.operation {
                    Operation::Hello { .. } => ResultData::Hello {
                        protocol_version: PROTOCOL_VERSION,
                    },
                    Operation::BackupAppKey { app } => {
                        pedidas.push(app.clone());
                        ResultData::BackupKeyUnavailable
                    }
                    _ => break,
                };
                let r = Response {
                    id: req.id,
                    outcome: Outcome::Ok(data),
                };
                write_frame(&mut sw, &r).await.unwrap();
            }
            pedidas
        });
        let mut cliente = nb_protocol::client::Client::connect(cr, cw).await.unwrap();
        assert_eq!(
            pedir_a_hub(&rutas, &mut cliente).await.unwrap(),
            DeHub::NoDisponible
        );
        drop(cliente);
        assert_eq!(hub.await.unwrap(), vec![APP.to_owned()]);
        assert!(!super::super::leer_ajustes(&rutas).cifrar_copias);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
