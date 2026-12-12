//! El icono de la bandeja del sistema: reproducir o pausar, anterior,
//! siguiente, volver a la ventana y salir, sin tener que buscarla.
//!
//! Cerrar la ventana cierra la aplicación salvo que el usuario active en
//! Ajustes «Seguir en la bandeja al cerrar»: entonces la ventana se esconde y la
//! música sigue, con la bandeja como el sitio desde el que volver o salir. Sin
//! bandeja montada, cerrar siempre cierra: nunca queda sonando sin forma de pararla.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::idioma::t;
use crate::reproductor::{Buzon, Orden};

const ID: &str = "nb-sound";

/// La preferencia en memoria: el cierre de la ventana no consulta la base desde el
/// hilo de la ventana.
static SEGUIR: AtomicBool = AtomicBool::new(false);

pub fn fijar_seguir(activo: bool) {
    SEGUIR.store(activo, Ordering::Release);
}

/// Si cerrar la ventana debe esconderla en vez de salir.
pub fn esconder_al_cerrar(app: &AppHandle) -> bool {
    debe_esconder(SEGUIR.load(Ordering::Acquire), app.tray_by_id(ID).is_some())
}

fn debe_esconder(preferencia: bool, bandeja_montada: bool) -> bool {
    preferencia && bandeja_montada
}

/// Devuelve la ventana principal al frente, también si estaba escondida.
pub fn mostrar_ventana(app: &AppHandle) {
    if let Some(v) = app.get_webview_window("main") {
        let _ = v.show();
        let _ = v.unminimize();
        let _ = v.set_focus();
    }
}

/// El menú en el idioma en uso.
fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(
                app,
                "pausar",
                t("Reproducir o pausar", "Play or pause", "Tocar ou pausar"),
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(
                app,
                "anterior",
                t("Anterior", "Previous", "Anterior"),
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(
                app,
                "siguiente",
                t("Siguiente", "Next", "Próxima"),
                true,
                None::<&str>,
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "mostrar",
                t("Mostrar NB Sound", "Show NB Sound", "Mostrar o NB Sound"),
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(app, "salir", t("Salir", "Quit", "Sair"), true, None::<&str>)?,
        ],
    )
}

/// Vuelve a escribir el menú tras un cambio de idioma. Sin bandeja, nada.
pub fn actualizar(app: &AppHandle) {
    let Some(icono) = app.tray_by_id(ID) else {
        return;
    };
    if let Err(error) = menu(app).and_then(|m| icono.set_menu(Some(m))) {
        tracing::info!(error = %error, "no se pudo traducir el menú de la bandeja");
    }
}

/// Pone el icono. Si el escritorio no tiene bandeja, no pasa nada.
pub fn poner(app: &AppHandle, buzon: Buzon) {
    let resultado = (|| -> tauri::Result<()> {
        let menu = menu(app)?;
        let mut constructor = TrayIconBuilder::with_id(ID)
            .tooltip("NB Sound")
            .show_menu_on_left_click(false)
            .on_tray_icon_event(|icono, evento| {
                // Un clic en el icono devuelve la ventana; el menú, con el otro botón.
                if let tauri::tray::TrayIconEvent::Click {
                    button: tauri::tray::MouseButton::Left,
                    button_state: tauri::tray::MouseButtonState::Up,
                    ..
                } = evento
                {
                    mostrar_ventana(icono.app_handle());
                }
            })
            .menu(&menu)
            .on_menu_event(move |app, evento| match evento.id().as_ref() {
                "pausar" => buzon.enviar(Orden::PausarReanudar),
                "anterior" => buzon.enviar(Orden::Anterior),
                "siguiente" => buzon.enviar(Orden::Siguiente),
                "mostrar" => mostrar_ventana(app),
                "salir" => app.exit(0),
                _ => {}
            });
        if let Some(icono) = app.default_window_icon() {
            constructor = constructor.icon(icono.clone());
        }
        constructor.build(app)?;
        Ok(())
    })();
    if let Err(error) = resultado {
        tracing::info!(error = %error, "sin icono en la bandeja");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_esconde_con_la_preferencia_y_una_bandeja_montada() {
        assert!(debe_esconder(true, true));
        assert!(!debe_esconder(true, false));
        assert!(!debe_esconder(false, true));
        assert!(!debe_esconder(false, false));
    }
}
