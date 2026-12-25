use std::process::Command;

/// A Command that never flashes a console window on Windows.
pub fn command(cmd: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(cmd);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}
fn ok(cmd: &str, args: &[&str]) -> bool {
    command(cmd)
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
pub fn elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(check_elevated)
}
fn check_elevated() -> bool {
    if cfg!(windows) {
        ok("net", &["session"])
    } else {
        command("id")
            .arg("-u")
            .output()
            .map(|o| o.stdout.starts_with(b"0\n"))
            .unwrap_or(false)
    }
}
/// Ok(true) = enforced, Ok(false) = simulation only.
pub fn apply(block: bool) -> Result<bool, String> {
    if !elevated() {
        return Ok(false);
    }
    #[cfg(windows)]
    {
        let v = if block { "4" } else { "3" };
        // USBSTOR covers classic drives; UASPStor covers faster UASP drives.
        for service in ["USBSTOR", "UASPStor"] {
            let key = format!(r"HKLM\SYSTEM\CurrentControlSet\Services\{service}");
            if !ok(
                "reg",
                &["add", &key, "/v", "Start", "/t", "REG_DWORD", "/d", v, "/f"],
            ) {
                return Err(format!("Could not update {service}"));
            }
        }
        return Ok(true);
    }
    #[cfg(target_os = "linux")]
    {
        let p = "/etc/udev/rules.d/99-ironvale-aegis-usb.rules";
        if block {
            // Deauthorise mass-storage interfaces only; HID stays usable.
            std::fs::write(p, "ACTION==\"add\", SUBSYSTEM==\"usb\", ATTR{bInterfaceClass}==\"08\", ATTR{authorized}=\"0\"\n").map_err(|e| e.to_string())?;
        } else if std::path::Path::new(p).exists() {
            std::fs::remove_file(p).map_err(|e| e.to_string())?;
        }
        if !ok("udevadm", &["control", "--reload-rules"]) {
            return Err("udev reload failed".into());
        }
        return Ok(true);
    }
    #[allow(unreachable_code)]
    {
        let _ = block;
        Ok(false)
    } // macOS enforcement not yet included
}
