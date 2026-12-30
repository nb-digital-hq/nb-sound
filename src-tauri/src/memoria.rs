//! Cuánta memoria tiene el equipo, para no cargar varios modelos grandes a la vez donde
//! no caben (ADR-002).

use std::sync::OnceLock;

/// Por debajo de esto las colas pesadas se turnan. Un equipo de 16 GB declara algo menos
/// de los suyos; uno de 8 GB queda claramente por debajo.
const HOLGADA: u64 = 12 * 1024 * 1024 * 1024;

/// Si el equipo tiene poca memoria. Sin saberlo, no.
#[must_use]
pub fn poca() -> bool {
    static POCA: OnceLock<bool> = OnceLock::new();
    *POCA.get_or_init(|| total().is_some_and(|t| t < HOLGADA))
}

/// La memoria instalada, en bytes.
#[cfg(target_os = "linux")]
fn total() -> Option<u64> {
    de_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(any(target_os = "linux", test))]
fn de_meminfo(texto: &str) -> Option<u64> {
    let kib = texto.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
    let kib: u64 = kib.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kib.checked_mul(1024)
}

#[cfg(target_os = "windows")]
fn total() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX {
        dwLength: u32::try_from(std::mem::size_of::<MEMORYSTATUSEX>()).ok()?,
        ..Default::default()
    };
    // SAFETY: `m` es una estructura propia con su tamaño puesto, que es lo que pide la
    // función para escribir en ella.
    let bien = unsafe { GlobalMemoryStatusEx(&raw mut m) };
    (bien != 0).then_some(m.ullTotalPhys)
}

#[cfg(target_os = "macos")]
fn total() -> Option<u64> {
    let mut bytes = 0_u64;
    let mut largo = std::mem::size_of::<u64>();
    // SAFETY: el nombre acaba en nulo, y `bytes` y `largo` son propios y del tamaño que
    // `hw.memsize` escribe.
    let r = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut bytes).cast(),
            &raw mut largo,
            std::ptr::null_mut(),
            0,
        )
    };
    (r == 0).then_some(bytes)
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn total() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn lee_la_memoria_del_equipo() {
        let texto = "MemTotal:        8010208 kB\nMemFree:          300000 kB\n";
        assert_eq!(super::de_meminfo(texto), Some(8_010_208 * 1024));
        assert_eq!(super::de_meminfo("MemFree: 1 kB"), None);
        assert!(super::total().is_none_or(|t| t > 1 << 28));
    }
}
