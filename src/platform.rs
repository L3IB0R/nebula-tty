//! Detección de la plataforma donde vive Nébula TTY.
//!
//! En una consola de servidor no hay una distro "de escritorio" detrás:
//! hay que saber quién es PID 1 (systemd, sysvinit, OpenRC), qué gestor
//! de red hay instalado y qué consola tenemos delante. Todo cacheado: se
//! consulta muchas veces por frame y no debe costar nada.

use std::sync::OnceLock;

/// Quién manda en el arranque del sistema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Init {
    Systemd,
    Sysvinit,
    OpenRc,
    Unknown,
}

impl Init {
    pub fn label(self) -> &'static str {
        match self {
            Init::Systemd => "systemd",
            Init::Sysvinit => "sysvinit",
            Init::OpenRc => "openrc",
            Init::Unknown => "init desconocido",
        }
    }
}

/// Qué herramienta hay para gestionar la red.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetManager {
    NetworkManager,
    Connman,
    Wicd,
    Unknown,
}

impl NetManager {
    pub fn label(self) -> &'static str {
        match self {
            NetManager::NetworkManager => "NetworkManager",
            NetManager::Connman => "connman",
            NetManager::Wicd => "wicd",
            NetManager::Unknown => "sin gestor",
        }
    }
}

fn os_release() -> &'static str {
    static S: OnceLock<String> = OnceLock::new();
    S.get_or_init(|| std::fs::read_to_string("/etc/os-release").unwrap_or_default())
}

fn field(key: &str) -> Option<String> {
    for line in os_release().lines() {
        let line = line.trim();
        if let Some((k, v)) = line.split_once('=') {
            if k == key {
                return Some(v.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

/// `ID` de /etc/os-release en minúsculas ("antix", "ubuntu", "arch"…).
pub fn distro_id() -> &'static str {
    static V: OnceLock<String> = OnceLock::new();
    V.get_or_init(|| field("ID").unwrap_or_default().to_lowercase())
}

/// Nombre legible de la distro ("antiX 23", "Ubuntu 24.04 LTS"…).
pub fn distro_name() -> &'static str {
    static V: OnceLock<String> = OnceLock::new();
    V.get_or_init(|| {
        field("PRETTY_NAME")
            .or_else(|| field("NAME"))
            .unwrap_or_else(|| "Linux".into())
    })
}

pub fn is_antix() -> bool {
    distro_id().contains("antix")
}

pub fn is_ubuntu() -> bool {
    matches!(distro_id(), "ubuntu" | "linuxmint" | "pop" | "zorin")
}

pub fn is_arch() -> bool {
    distro_id().starts_with("arch") || distro_id() == "manjaro"
}

/// ¿Está `cmd` en el PATH y es ejecutable?
pub fn which(cmd: &str) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(cmd);
        if let Ok(meta) = std::fs::metadata(&p) {
            if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
                return Some(p);
            }
        }
    }
    None
}

pub fn has(cmd: &str) -> bool {
    which(cmd).is_some()
}

/// Quién es PID 1. En antiX es sysvinit; en Ubuntu, systemd.
pub fn init() -> Init {
    static I: OnceLock<Init> = OnceLock::new();
    *I.get_or_init(|| {
        let comm = std::fs::read_to_string("/proc/1/comm").unwrap_or_default();
        let comm = comm.trim();
        // systemd presente de verdad (no sólo el binario instalado).
        let systemd_running = std::path::Path::new("/run/systemd/system").exists();
        match comm {
            "systemd" => Init::Systemd,
            "openrc-init" | "openrc" => Init::OpenRc,
            "runit" | "runit-init" => Init::Sysvinit,
            "init" => {
                if systemd_running {
                    Init::Systemd
                } else if has("rc-service") {
                    Init::OpenRc
                } else {
                    Init::Sysvinit
                }
            }
            _ => {
                if systemd_running {
                    Init::Systemd
                } else if has("rc-service") {
                    Init::OpenRc
                } else if has("service") {
                    Init::Sysvinit
                } else {
                    Init::Unknown
                }
            }
        }
    })
}

pub fn net_manager() -> NetManager {
    static N: OnceLock<NetManager> = OnceLock::new();
    *N.get_or_init(|| {
        if has("nmcli") {
            NetManager::NetworkManager
        } else if has("connmanctl") {
            NetManager::Connman
        } else if has("wicd-cli") || has("wicd-client") {
            NetManager::Wicd
        } else {
            NetManager::Unknown
        }
    })
}

/// ¿Estamos en la consola de texto del kernel (`TERM=linux`)?
pub fn linux_console() -> bool {
    std::env::var("TERM").is_ok_and(|t| t == "linux")
}

/// Gestor de paquetes esperable en esta distro.
pub fn package_manager() -> &'static str {
    if is_arch() {
        "pacman"
    } else if is_ubuntu() || is_antix() || has("apt") {
        "apt"
    } else if has("dnf") {
        "dnf"
    } else if has("pacman") {
        "pacman"
    } else {
        "desconocido"
    }
}

/// Resumen corto para la pantalla de arranque y el diagnóstico.
pub fn summary() -> String {
    format!(
        "{} · {} · {} · {}",
        distro_name(),
        init().label(),
        net_manager().label(),
        package_manager()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_tiene_id() {
        // En cualquier Linux de pruebas /etc/os-release existe; si no,
        // la función devuelve cadena vacía sin entrar en pánico.
        let _ = distro_id();
        let _ = distro_name();
        let _ = init();
        let _ = net_manager();
    }

    #[test]
    fn which_encuentra_sh() {
        assert!(which("sh").is_some());
    }
}
