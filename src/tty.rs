//! Detección de entorno: ¿hay sesión gráfica?
//!
//! Nébula TTY vive donde no hay servidor gráfico —la consola de Linux,
//! un SSH sin X, un contenedor—. Sin `DISPLAY` ni `WAYLAND_DISPLAY` no
//! hay ventana donde abrir mpv ni ratón que capturar: el resto del
//! programa funciona igual, pero adaptado.
//!
//! `NEBULA_TTY=1` fuerza el modo TTY (para probarlo desde un escritorio)
//! y `NEBULA_TTY=0` lo apaga aunque no haya gráficas.

use std::sync::OnceLock;

/// ¿Hay sesión gráfica (X11 o Wayland) disponible?
pub fn graphical() -> bool {
    static G: OnceLock<bool> = OnceLock::new();
    *G.get_or_init(|| nonempty("DISPLAY") || nonempty("WAYLAND_DISPLAY"))
}

/// ¿Vale la pena comportarse como si fuéramos TTY?
pub fn active() -> bool {
    static A: OnceLock<bool> = OnceLock::new();
    *A.get_or_init(|| match std::env::var("NEBULA_TTY").as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => !graphical(),
    })
}

/// ¿La variable existe y no está vacía? (un `DISPLAY=""` no es sesión.)
fn nonempty(var: &str) -> bool {
    std::env::var(var).is_ok_and(|v| !v.is_empty())
}
