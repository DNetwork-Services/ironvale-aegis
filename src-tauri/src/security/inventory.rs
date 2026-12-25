use super::usb::command;

pub fn collect() -> Result<Vec<String>, String> {
    let out = if cfg!(windows) {
        command("powershell").args(["-NoProfile", "-NonInteractive", "-Command",
            "$o=Get-CimInstance Win32_OperatingSystem; $c=Get-CimInstance Win32_ComputerSystem; $b=Get-CimInstance Win32_BIOS; \"Computer: $($c.Name)\"; \"Model: $($c.Manufacturer) $($c.Model)\"; \"Serial: $($b.SerialNumber)\"; \"OS: $($o.Caption) $($o.Version)\"; \"RAM GB: $([math]::Round($c.TotalPhysicalMemory/1GB))\"; 'Installed software:'; Get-ItemProperty 'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' -ErrorAction SilentlyContinue | Where-Object DisplayName | Sort-Object DisplayName -Unique | ForEach-Object { \"$($_.DisplayName) $($_.DisplayVersion)\" }"]).output()
    } else {
        command("sh").args(["-c", "echo \"Computer: $(uname -n)\"; . /etc/os-release; echo \"OS: $PRETTY_NAME, kernel $(uname -r)\"; grep MemTotal /proc/meminfo; echo 'Installed software:'; dpkg-query -W -f='${Package} ${Version}\\n'"]).output()
    }.map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("Could not read the inventory".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}
