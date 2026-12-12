// Impide que se abra una consola además de la ventana en Windows en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    configurar_compositor_en_wayland();
    nb_sound_lib::run();
}

/// En Wayland, el compositor Skia de WebKitGTK 2.54 puede dejar regiones del
/// fotograma anterior al desmontar capas con CollectDamage. Pintar con Skia en
/// CPU conserva ese seguimiento de daños. TextureMapper compone con OpenGL y
/// conserva DMA-BUF. El ajuste se aplica antes de iniciar los hilos del runtime.
fn configurar_compositor_en_wayland() {
    #[cfg(target_os = "linux")]
    {
        let en_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let sin_preferencia = std::env::var_os("WEBKIT_USE_SKIA_FOR_COMPOSITION").is_none()
            && std::env::var_os("WEBKIT_SKIA_ENABLE_CPU_RENDERING").is_none()
            && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none();
        if en_wayland && sin_preferencia {
            std::env::set_var("WEBKIT_USE_SKIA_FOR_COMPOSITION", "0");
        }
    }
}
