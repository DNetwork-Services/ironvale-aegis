<div align="center">
<img src="app-icon.svg" width="120" alt="IRONVALE AEGIS">

# IRONVALE AEGIS
**Offline endpoint protection for computers without a central server**

![Version](https://img.shields.io/badge/version-0.14.0-06B6D4) ![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-111827) ![License](https://img.shields.io/badge/license-MIT-10B981) ![Status](https://img.shields.io/badge/status-beta-F59E0B)

Developed by **Deepak Nemade**

[Download](https://dnetwork-services.github.io/ironvale-aegis/) · [Releases](https://github.com/DNetwork-Services/ironvale-aegis/releases)
</div>

## 🛡️ What the name means
| Word | Meaning |
|---|---|
| **Iron** | Strength and toughness |
| **Vale** | A valley, a sheltered place |
| **Aegis** | The protective shield of Zeus and Athena in Greek myth. “Under the aegis of” means under the protection of |

Together: **a strong shield guarding a safe place**, here your computer and the data on it.

## ✨ Features
- USB storage blocking, with a one-hour pass by authenticator code
- Port, website and application blocking, with blocking hours
- Background protection that continues when the window is closed
- Folder keyword alerts, sensitive data discovery and duplicate file detection
- USB activity history, inventory and a hash-chained audit log with export
- One sign-in per session, recovery codes, policy export and recommended settings
- Approved USB list (Linux only)

## 📥 Install
**Windows:** download `x64-setup.exe` from Releases and run it. It installs for all users. The installer is unsigned: check its SHA-256 with `Get-FileHash`, then choose **More info → Run anyway**. Uninstall any older version first.

**Linux (Ubuntu 24.04):**
```bash
sudo apt install ./*amd64.deb nftables
sudo -E ironvale-aegis
```

## 🚀 First-time setup
1. Create the admin password and confirm it.
2. Scan the QR code with an authenticator app.
3. In **Settings**, create recovery codes and store them offline.
4. Sign in and apply your rules.
5. On Windows, restart once and check that the blocks remain.
6. Give staff standard accounts.

## 🔁 Background protection
**Windows:** set up automatically when installed in Program Files. A task named `IronvaleGuard` applies USB, port, website and application rules from startup.

**Linux:** create `/etc/systemd/system/ironvale-guard.service`, replacing `YOU` with the account that ran setup:
```ini
[Unit]
Description=IRONVALE AEGIS background protection
[Service]
ExecStart=/usr/bin/ironvale-aegis --guard /home/YOU/.local/share/com.deepaknemade.ironvaleaegis/aegis.db
Restart=always
[Install]
WantedBy=multi-user.target
```
```bash
sudo systemctl enable --now ironvale-guard
```
Folder alerts, scheduled duplicate scans and USB history still need the app open.

## 🧹 Uninstall
1. **Settings → Prepare for clean uninstall**, with password and authenticator code.
2. Linux only: `sudo systemctl disable --now ironvale-guard` **before** step 1.
3. Quit the app, then uninstall it.

## 🔑 Lost access
With the password: **Settings → Recovery codes → Reset authenticator**. Without the password, an administrator must run `Stop-ScheduledTask IronvaleGuard` and `Unregister-ScheduledTask IronvaleGuard` (Windows) or disable `ironvale-guard` (Linux), then remove the USB, firewall and hosts entries. See [recovery steps](docs/RECOVERY.md).

## 🛠️ Build from source
Needs Git, Node.js 20+ and Rust 1.92+, plus C++ Build Tools on Windows.
```bash
git clone https://github.com/DNetwork-Services/ironvale-aegis
cd ironvale-aegis && npm install && npm run tauri dev
```
Release: raise the version in `package.json`, `Cargo.toml` and `tauri.conf.json`, push, then run **Actions → release**.

## ⚠️ Known limits
- Administrators can bypass protection.
- No macOS support. Phones in MTP mode and copies to USB are not blocked or tracked.
- Data discovery reads text and CSV files only.

## 📄 License
[MIT](LICENSE), without warranty. See [SECURITY.md](SECURITY.md) and the [blocking guide](docs/BLOCKING.md).
