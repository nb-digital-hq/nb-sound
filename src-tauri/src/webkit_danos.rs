//! Composición de fotogramas completos en WebKitGTK.
//!
//! Desde WebKitGTK 2.50, WebKit compone y entrega al compositor del sistema solo
//! las regiones que han cambiado («damage propagation»). Si un fotograma parte de
//! un búfer que no conserva el anterior (al mostrar o redimensionar la ventana, al
//! cambiar de monitor o al volver de estar tapada), lo que no cambió no se vuelve
//! a pintar: quedan la barra lateral o la cabecera vacías y solo se ve lo que se
//! mueve (la onda de la barra, la vista recién abierta). Es una familia de fallos
//! conocida de ese mecanismo en WebKit (casillas sin pintar, regiones residuales).
//!
//! Aquí se desactiva ese seguimiento en cada vista web: WebKit vuelve a componer el
//! fotograma entero, como antes de 2.50. No cambia nada de lo que se ve; cuesta algo
//! más de GPU al componer, que en una interfaz como esta es despreciable.
//!
//! La API de funciones de WebKit (`webkit_settings_get_all_features`) existe desde
//! 2.42; se resuelve al arrancar y, con un WebKit más antiguo (que no tiene este
//! mecanismo), no se hace nada.

use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::OnceLock;

/// Las tres funciones de WebKit que forman el seguimiento de daños.
const FUNCIONES: [&str; 3] = [
    "PropagateDamagingInformation",
    "UseDamagingInformationForCompositing",
    "UnifyDamagedRegions",
];

type TodasFn = unsafe extern "C" fn() -> *mut c_void;
type LargoFn = unsafe extern "C" fn(*mut c_void) -> usize;
type ElementoFn = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
type IdFn = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type FijarFn = unsafe extern "C" fn(*mut c_void, *mut c_void, c_int);
type SoltarFn = unsafe extern "C" fn(*mut c_void);

struct Api {
    todas: TodasFn,
    largo: LargoFn,
    elemento: ElementoFn,
    id: IdFn,
    fijar: FijarFn,
    soltar: SoltarFn,
}

fn simbolo(nombre: &CStr) -> Option<*mut c_void> {
    // SAFETY: `dlsym` con RTLD_DEFAULT busca en las bibliotecas ya cargadas;
    // `nombre` es una cadena C válida terminada en nulo.
    let p = unsafe { libc::dlsym(libc::RTLD_DEFAULT, nombre.as_ptr()) };
    (!p.is_null()).then_some(p)
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        // SAFETY: cada símbolo se convierte a la firma que documenta WebKitGTK
        // para esa función (webkit/WebKitSettings.h y WebKitFeature.h, 2.42+).
        unsafe {
            Some(Api {
                todas: std::mem::transmute::<*mut c_void, TodasFn>(simbolo(
                    c"webkit_settings_get_all_features",
                )?),
                largo: std::mem::transmute::<*mut c_void, LargoFn>(simbolo(
                    c"webkit_feature_list_get_length",
                )?),
                elemento: std::mem::transmute::<*mut c_void, ElementoFn>(simbolo(
                    c"webkit_feature_list_get",
                )?),
                id: std::mem::transmute::<*mut c_void, IdFn>(simbolo(
                    c"webkit_feature_get_identifier",
                )?),
                fijar: std::mem::transmute::<*mut c_void, FijarFn>(simbolo(
                    c"webkit_settings_set_feature_enabled",
                )?),
                soltar: std::mem::transmute::<*mut c_void, SoltarFn>(simbolo(
                    c"webkit_feature_list_unref",
                )?),
            })
        }
    })
    .as_ref()
}

/// Desactiva el seguimiento de daños en los ajustes de una vista web. Devuelve
/// cuántas de las funciones encontró (0 si este WebKit no las tiene).
fn desactivar_en(ajustes: *mut c_void) -> usize {
    let Some(api) = api() else { return 0 };
    if ajustes.is_null() {
        return 0;
    }
    let mut hechas = 0;
    // SAFETY: la lista es propia (transfer full) y se suelta al final; cada
    // elemento es de la lista (transfer none) y vive mientras ella; `ajustes` es
    // el WebKitSettings vivo de la vista, y todo ocurre en el hilo de GTK.
    unsafe {
        let lista = (api.todas)();
        if lista.is_null() {
            return 0;
        }
        for i in 0..(api.largo)(lista) {
            let funcion = (api.elemento)(lista, i);
            if funcion.is_null() {
                continue;
            }
            let id = (api.id)(funcion);
            if id.is_null() {
                continue;
            }
            let id = CStr::from_ptr(id).to_bytes();
            if FUNCIONES.iter().any(|f| f.as_bytes() == id) {
                (api.fijar)(ajustes, funcion, 0);
                hechas += 1;
            }
        }
        (api.soltar)(lista);
    }
    hechas
}

/// Aplica la composición de fotogramas completos a la vista web de una ventana.
/// Se llama al crear cada ventana, antes de mostrarla.
pub fn componer_entero(ventana: &tauri::WebviewWindow) {
    let etiqueta = ventana.label().to_owned();
    let resultado = ventana.with_webview(move |vista| {
        use webkit2gtk::glib::translate::ToGlibPtr;
        use webkit2gtk::WebViewExt;
        let Some(ajustes) = vista.inner().settings() else {
            return;
        };
        let puntero: *mut webkit2gtk::ffi::WebKitSettings = ajustes.to_glib_none().0;
        let hechas = desactivar_en(puntero.cast());
        tracing::info!(ventana = %etiqueta, funciones = hechas, "composición de fotogramas completos");
    });
    if resultado.is_err() {
        tracing::warn!("no se pudo ajustar la composición de la vista web");
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_ajustes_no_hace_nada() {
        assert_eq!(desactivar_en(std::ptr::null_mut()), 0);
    }
}
