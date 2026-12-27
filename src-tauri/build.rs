fn main() {
    // La carpeta temporal de las pruebas (ver `.cargo/config.toml`).
    if let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR") {
        let _ = std::fs::create_dir_all(std::path::Path::new(&dir).join("target").join("tmp"));
    }
    tauri_build::build();
}
