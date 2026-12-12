//! Reconexión por transporte nativo y persistencia real, sin webview ni daemon de pruebas externo.
use nb_capability::port::{self, Bootstrap, Client, Reply};
use nb_protocol::{capability::ChangeResult, frame::write_frame, local};
use nb_sound_lib::{db::BaseDeDatos, frecuencia_compartida};
use serde_json::json;
use std::path::PathBuf;
use tokio::time::{sleep, timeout, Duration};

struct CarpetaTemporal(PathBuf);
impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn reiniciar_el_puerto_reconcilia_desde_disco_sin_reproducir_cambios_obsoletos() {
    let carpeta = CarpetaTemporal(std::env::temp_dir().join(format!(
        "ns-enlace-integracion-{}",
        String::from(local::new_session().unwrap())
    )));
    std::fs::create_dir(&carpeta.0).unwrap();
    let archivo = carpeta.0.join("biblioteca.sqlite3");
    let db = BaseDeDatos::abrir(&archivo).unwrap();
    let recurso = frecuencia_compartida::nuevo(&db).unwrap();
    let anterior = recurso.read().unwrap().revision.clone();
    let sesion = local::new_session().unwrap();
    let credencial = local::new_credential().unwrap();
    let (mut padre, supervisor) = tokio::io::duplex(4096);
    write_frame(
        &mut padre,
        &Bootstrap {
            session: sesion.clone(),
            credential: credencial.clone(),
        },
    )
    .await
    .unwrap();
    let servidor = tokio::spawn(port::serve(recurso.clone(), supervisor));
    let (mut cliente, _) = timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(c) = Client::connect(&sesion, credencial.clone(), std::process::id()).await {
                break c;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert!(matches!(
        cliente.change(anterior.clone(), json!(30)).await.unwrap(),
        Reply::Change(ChangeResult::Applied(_))
    ));
    // Una caída del servicio consumidor no revierte un commit ya confirmado por Sound.
    drop(padre);
    timeout(Duration::from_secs(3), servidor)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(cliente.read().await.is_err());
    drop(cliente);
    drop(recurso);
    drop(db);
    let db = BaseDeDatos::abrir(&archivo).unwrap();
    let recuperado = frecuencia_compartida::nuevo(&db).unwrap();
    let actual = recuperado.read().unwrap();
    assert_eq!(actual.value, 30);
    assert_eq!(actual.revision.sequence.get(), 1);
    assert_ne!(actual.revision.epoch, anterior.epoch);
    assert!(matches!(
        recuperado.compare_and_set(&anterior, 7).unwrap(),
        ChangeResult::Conflict(_)
    ));
    assert_eq!(recuperado.read().unwrap().value, 30);
}
