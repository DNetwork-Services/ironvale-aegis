<div align="center">
<img src="app-icon.svg" width="120" alt="IRONVALE AEGIS">

# IRONVALE AEGIS
**Offline endpoint protection for computers without a central server**

![Version](https://img.shields.io/badge/version-0.8.0-06B6D4) 
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-111827) 
![License](https://img.shields.io/badge/license-MIT-10B981) 
![Status](https://img.shields.io/badge/status-beta-F59E0B)

Developed by **Deepak Nemade**

[Download](https://dnetwork-services.github.io/ironvale-aegis/) · 
[Releases](https://github.com/DNetwork-Services/ironvale-aegis/releases)
</div>

> [!WARNING]
> Beta software. Test on a spare computer first. It works alongside antivirus and does not replace it.

## ✨ Features
- USB storage blocking, with a one-hour pass by authenticator code
- Port, website and application blocking
- Folder alerts by keyword or regex
- Hash-chained audit log with CSV and JSON export
- Admin password, recovery codes and password-protected quit

## 📥 Install
**Windows**
1. Download `x64-setup.exe` from Releases.
2. Compare `Get-FileHash <file>` with the SHA-256 on the release.
3. The installer is unsigned. If the values match, choose **More info → Run anyway**.
4. Open the app and approve the administrator prompt.

**Linux (Ubuntu 24.04)**
```bash
sha256sum *amd64.deb
sudo apt install ./*amd64.deb nftables
sudo -E ironvale-aegis
```

## 🚀 First-time setup
1. Create an admin password (10 characters or more).
2. Scan the QR code with an authenticator app.
3. Open **Settings**, create recovery codes and store them offline.
4. Apply your USB, port and blocking rules.
5. Give staff standard accounts.

## 📖 Daily use
| Task | Steps |
|---|---|
| Block or allow USB | **USB** → admin password → block or allow |
| One-hour pass | **USB** → code read out by IT → **Unlock for 1 hour** |
| Block a port | **Network and files** → password → preset, or type `udp/69` |
| Watch a folder | **Network and files** → password → full path and keywords → **Watch folder** |
| Block a site or program | **Blocking** tab, see the [guide](docs/BLOCKING.md) |
| Export a report | **Network and files** → password → **Export audit report** (saved to Downloads) |
| Quit | **Settings** → password → **Quit** |

## 🧹 Uninstall
1. **Settings → Prepare for clean uninstall**: enter the password and authenticator code.
2. **Settings → Quit**, then uninstall through your system.
3. To erase logs, delete the `com.deepaknemade.ironvaleaegis` data folder.

## 🔑 Lost authenticator or password

### I still have the admin password
1. Open **Settings → Recovery codes**.
2. Enter the password and select **Create new codes** (skip if you saved codes earlier).
3. Under **Lost the authenticator?**, enter the password and one code.
4. Select **Reset authenticator** and scan the new QR code.
5. Create new recovery codes and store them offline.

You can now uninstall in the normal way.

### I lost the password too (IT administrators only)
This needs administrator or root rights. Export the audit log first if possible.

**Windows:** end the app in Task Manager, then in PowerShell as administrator:
```powershell
Unregister-ScheduledTask -TaskName IronvaleAegis -Confirm:$false
reg add HKLM\SYSTEM\CurrentControlSet\Services\USBSTOR /v Start /t REG_DWORD /d 3 /f
reg add HKLM\SYSTEM\CurrentControlSet\Services\UASPStor /v Start /t REG_DWORD /d 3 /f
netsh advfirewall firewall delete rule name=IronvaleAegis
notepad C:\Windows\System32\drivers\etc\hosts
```
Delete the block from `# IRONVALE AEGIS start` to `# IRONVALE AEGIS end`, save, uninstall the app, delete 
`%APPDATA%\com.deepaknemade.ironvaleaegis` and restart.

**Linux:** close the app, then:
```bash
sudo rm -f /etc/udev/rules.d/99-ironvale-aegis-usb.rules
sudo udevadm control --reload-rules
sudo nft delete table inet ironvale_aegis
sudo sed -i '/# IRONVALE AEGIS start/,/# IRONVALE AEGIS end/d' /etc/hosts
sudo apt remove ironvale-aegis
rm -rf ~/.local/share/com.deepaknemade.ironvaleaegis
```
A "not found" message means that item was never created.

## 🛠️ Build from source
1. Install Git, Node.js 20+ and Rust 1.92+.
2. Windows: add Microsoft C++ Build Tools and WebView2. Linux:
   `sudo apt install build-essential libwebkit2gtk-4.1-dev librsvg2-dev patchelf libayatana-appindicator3-dev`
3. Run:
   ```bash
   git clone https://github.com/DNetwork-Services/ironvale-aegis
   cd ironvale-aegis
   npm install
   npm run tauri dev
   ```
4. `npm run tauri build` creates installers in `src-tauri/target/release/bundle/`.

## 📦 Release
Raise the version in `package.json`, `Cargo.toml` and `tauri.conf.json`, push, then run **Actions → release**.

## 🗂️ Layout
`src/` interface, `src-tauri/` Rust backend, `docs/` website and guides.

## ⚠️ Known limits
- No USB whitelist or read-only mode, and no macOS enforcement.
- Phones in MTP mode are not blocked. Copies to USB are not tracked.
- Administrators can bypass protection. On Linux, closing the window quits without a password.
- The authenticator secret is stored unencrypted.

## 📄 License
[MIT](LICENSE), without warranty. See [SECURITY.md](SECURITY.md) and [CHANGELOG.md](CHANGELOG.md).
