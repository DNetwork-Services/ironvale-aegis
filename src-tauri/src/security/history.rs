//! Lists connected USB storage devices, including ones that are blocked.
#[cfg(windows)]
pub fn connected() -> Option<Vec<String>> {
    let script = "Get-CimInstance Win32_PnPEntity -ErrorAction Stop | Where-Object { $_.PNPDeviceID -like 'USB\\VID*' -and ($_.CompatibleID -match 'Class_08') } | ForEach-Object { \"$($_.Caption) [$($_.PNPDeviceID)]\" }";
    let out = super::usb::command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .ok()?;
    // None on failure, so a failed query is not logged as everything being removed.
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect()
    })
}

#[cfg(not(windows))]
pub fn connected() -> Option<Vec<String>> {
    let root = std::path::Path::new("/sys/bus/usb/devices");
    let read = |dev: &str, file: &str| {
        std::fs::read_to_string(root.join(dev).join(file))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let mut found: Vec<String> = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            // Interfaces are named like 1-2:1.0; class 08 is mass storage.
            let (device, _) = name.split_once(':')?;
            (read(&name, "bInterfaceClass") == "08").then(|| {
                format!(
                    "{} [{}:{} {}]",
                    read(device, "product"),
                    read(device, "idVendor"),
                    read(device, "idProduct"),
                    read(device, "serial")
                )
            })
        })
        .collect();
    found.sort();
    found.dedup();
    Some(found)
}
