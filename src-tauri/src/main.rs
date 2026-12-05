// Impide que se abra una consola además de la ventana en Windows en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    pintar_con_cpu_en_wayland();
    nb_sound_lib::run();
}

/// En Linux con Wayland, WebKitGTK pinta la página en hilos de la GPU. Cuando la
/// GPU está ocupada (aceleración de Whisper o de la separación del karaoke), un
/// trozo puede mostrarse antes de repintarse y deja restos de la vista anterior.
/// Pintar con la CPU y seguir componiendo con la GPU lo evita y mantiene la
/// fluidez; apagar el renderizador DMA-BUF entero también lo evitaba, pero dejaba
/// la interfaz a menos de 40 fotogramas por segundo. Se respeta cualquier
/// preferencia del entorno y se aplica antes de abrir hilos.
fn pintar_con_cpu_en_wayland() {
    #[cfg(target_os = "linux")]
    {
        let en_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let sin_preferencia = std::env::var_os("WEBKIT_SKIA_ENABLE_CPU_RENDERING").is_none()
            && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none();
        if en_wayland && sin_preferencia {
            std::env::set_var("WEBKIT_SKIA_ENABLE_CPU_RENDERING", "1");
        }
    }
}
