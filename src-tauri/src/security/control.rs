//! Website blocking (hosts file) and application blocking (process termination).
use super::usb::{command, elevated};

const START: &str = "# IRONVALE AEGIS start";
const END: &str = "# IRONVALE AEGIS end";
const PROTECTED: [&str; 12] = [
    "explorer.exe",
    "winlogon.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "dwm.exe",
    "systemd",
    "gnome-shell",
    "xorg",
    "ironvale-aegis",
];

pub fn valid_site(s: &str) -> bool {
    s.contains('.')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}
pub fn valid_app(a: &str) -> bool {
    let n = a.to_lowercase();
    !n.is_empty()
        && !n.starts_with("ironvale")
        && !PROTECTED.contains(&n.as_str())
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || " ._-".contains(c))
}
/// Rewrites only this app's marked block. An empty list removes it.
pub fn sites(list: &[String]) -> Result<(), String> {
    if !elevated() {
        return Ok(());
    }
    let path = if cfg!(windows) {
        r"C:\Windows\System32\drivers\etc\hosts"
    } else {
        "/etc/hosts"
    };
    let old = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut inside = false;
    let mut out = String::new();
    for line in old.lines() {
        if line == START {
            inside = true;
        }
        if !inside {
            out.push_str(line);
            out.push('\n');
        }
        if line == END {
            inside = false;
        }
    }
    if !list.is_empty() {
        out.push_str(&format!("{START}\n"));
        for s in list {
            out.push_str(&format!("0.0.0.0 {s}\n0.0.0.0 www.{s}\n"));
        }
        out.push_str(&format!("{END}\n"));
    }
    std::fs::write(path, out).map_err(|e| e.to_string())
}
pub fn kill(apps: &[String]) {
    if !elevated() {
        return;
    }
    for a in apps {
        let _ = if cfg!(windows) {
            command("taskkill").args(["/F", "/IM", a]).output()
        } else {
            // Linux keeps only the first 15 characters of a process name.
            command("pkill")
                .args(["-x", &a.chars().take(15).collect::<String>()])
                .output()
        };
    }
}
