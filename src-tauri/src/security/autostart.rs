use super::usb::{command, elevated};

/// Windows: starts the app, elevated, when the account that set it up signs in.
pub fn set(on: bool) -> Result<(), String> {
    if !cfg!(windows) || cfg!(debug_assertions) || !elevated() {
        return Ok(());
    }
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .display()
        .to_string()
        .replace('\'', "''");
    let script = if on {
        format!("$ErrorActionPreference='Stop'; $u=[Security.Principal.WindowsIdentity]::GetCurrent().Name; Register-ScheduledTask -TaskName IronvaleAegis -Force -Action (New-ScheduledTaskAction -Execute '{exe}') -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $u) -Principal (New-ScheduledTaskPrincipal -UserId $u -RunLevel Highest) -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0)")
    } else {
        "Unregister-ScheduledTask -TaskName IronvaleAegis -Confirm:$false -ErrorAction SilentlyContinue; exit 0".into()
    };
    let ok = command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err("Could not update the startup task".into())
    }
}
