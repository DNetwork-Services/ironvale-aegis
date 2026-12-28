use super::usb::{command, elevated};

/// Windows: a SYSTEM task enforces policy from boot, and the app opens at sign-in.
pub fn set(on: bool) -> Result<(), String> {
    if !cfg!(windows) || cfg!(debug_assertions) || !elevated() {
        return Ok(());
    }
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .display()
        .to_string()
        .replace('\'', "''");
    let data = std::env::var("APPDATA")
        .map_err(|e| e.to_string())?
        .replace('\'', "''");
    let script = if on {
        // The SYSTEM task is only registered for an install that normal users cannot modify.
        format!("$ErrorActionPreference='Stop'; $u=[Security.Principal.WindowsIdentity]::GetCurrent().Name; $s=New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0 -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1); Register-ScheduledTask -TaskName IronvaleAegis -Force -Action (New-ScheduledTaskAction -Execute '{exe}') -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $u) -Principal (New-ScheduledTaskPrincipal -UserId $u -RunLevel Highest) -Settings $s; if ('{exe}'.StartsWith($env:ProgramFiles)) {{ Register-ScheduledTask -TaskName IronvaleGuard -Force -User SYSTEM -RunLevel Highest -Settings $s -Trigger (New-ScheduledTaskTrigger -AtStartup) -Action (New-ScheduledTaskAction -Execute '{exe}' -Argument '--guard \"{data}\\com.deepaknemade.ironvaleaegis\\aegis.db\"'); Start-ScheduledTask -TaskName IronvaleGuard }}")
    } else {
        "Stop-ScheduledTask -TaskName IronvaleGuard -ErrorAction SilentlyContinue; foreach ($n in 'IronvaleGuard','IronvaleAegis') { Unregister-ScheduledTask -TaskName $n -Confirm:$false -ErrorAction SilentlyContinue }; exit 0".into()
    };
    let ok = command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err("Could not update the startup tasks".into())
    }
}
