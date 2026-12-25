# IRONVALE AEGIS
Offline endpoint USB control. **Developed by Deepak Nemade**, DevOps Engineer.

## Run
Needs Node 20+, Rust and the Tauri v2 prerequisites.

    npm install
    npm run tauri icon path/to/logo.png   # square PNG, needed once
    npm run tauri dev

Build installers with `npm run tauri build`. Run elevated to enforce policy.

## IT procedure
1. IT completes first-run setup on each laptop before handover.
2. Give staff standard (non-admin) accounts, or they can bypass the block.
3. For an exception, IT reads the current code for that laptop over the phone.

## Clean uninstall
1. Run the app as administrator.
2. Under **Prepare for clean uninstall**, enter the admin password and a current code.
3. Close the app, then remove it through your OS.
4. Delete the app data folder `com.deepaknemade.ironvaleaegis` to erase the database and audit log.

This restores the OS default (USB allowed), even if USB was blocked before installation.

## Release and download page
1. Set `REPO` in `web/index.html` to `owner/repo`.
2. In GitHub, set Pages source to **GitHub Actions**.
3. Push a tag such as `v0.1.0`, then publish the draft release.

## Status
Included: admin password, TOTP exception, USB block (Windows, Linux), port blocks (Windows, Linux nftables), folder keyword alerts, CSV/JSON export, uninstall rollback, download page, workflows.
Pending: USB whitelist and read-only, macOS USB and firewall enforcement, regex and copy-to-USB detection, system tray, recovery codes, About and splash screens, multi-page UI.

## Limits
Installers are unsigned. Reconnect drives after changing policy. Phones in MTP mode are not blocked. The TOTP secret is stored unencrypted. Blocking SMB stops file shares.

📘 [How to block and unblock websites and applications](docs/BLOCKING.md)
