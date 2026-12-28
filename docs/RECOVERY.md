# Manual removal (IT administrators only)
Use this only if the admin password is lost. Run as administrator or root. Export the audit log first if possible.

## Windows (PowerShell)
```powershell
Stop-ScheduledTask IronvaleGuard
Unregister-ScheduledTask IronvaleGuard, IronvaleAegis -Confirm:$false
Stop-Process -Name ironvale-aegis -Force
reg add HKLM\SYSTEM\CurrentControlSet\Services\USBSTOR /v Start /t REG_DWORD /d 3 /f
reg add HKLM\SYSTEM\CurrentControlSet\Services\UASPStor /v Start /t REG_DWORD /d 3 /f
netsh advfirewall firewall delete rule name=IronvaleAegis
notepad C:\Windows\System32\drivers\etc\hosts
```
Delete the IRONVALE AEGIS block in the hosts file, uninstall the app and delete `%APPDATA%\com.deepaknemade.ironvaleaegis`.

## Linux
```bash
sudo systemctl disable --now ironvale-guard
sudo pkill -f ironvale-aegis
sudo rm -f /etc/udev/rules.d/99-ironvale-aegis-usb.rules && sudo udevadm control --reload-rules
sudo nft delete table inet ironvale_aegis
sudo sed -i '/# IRONVALE AEGIS start/,/# IRONVALE AEGIS end/d' /etc/hosts
sudo apt remove ironvale-aegis
rm -rf ~/.local/share/com.deepaknemade.ironvaleaegis
```
