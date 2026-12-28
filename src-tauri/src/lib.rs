mod auth;
mod db;
mod guard;
mod policy;
mod schedule;
mod security;
use rusqlite::Connection;
use security::{autostart, cleanup, control, dlp, firewall, usb};
use std::{
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, State,
};
use tauri_plugin_notification::NotificationExt;

/// Idle time before the admin session locks.
const SESSION: u64 = 600;

struct App {
    db: Connection,
    fails: u32,
    locked_until: u64,
    last_code: String,
    released: bool,
    session_until: u64,
    watcher: Option<notify::RecommendedWatcher>,
}
type S<'a> = State<'a, Mutex<App>>;
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl App {
    fn num(&self, k: &str) -> u64 {
        db::get(&self.db, k)
            .ok()
            .flatten()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }
    fn blocking(&self) -> bool {
        self.num("block") == 1 && self.num("until") <= now()
    }
    fn guard(&mut self, good: bool) -> Result<(), String> {
        if good {
            self.fails = 0;
            db::set(&self.db, "fails", "0")?;
            return Ok(());
        }
        self.fails += 1;
        if self.fails >= 5 {
            self.locked_until = now() + 60;
            self.fails = 0;
        }
        db::set(&self.db, "fails", &self.fails.to_string())?;
        db::set(&self.db, "locked", &self.locked_until.to_string())?;
        db::log(&self.db, "Failed authentication")?;
        Err("Incorrect credentials".into())
    }
    fn list(&self, k: &str) -> Vec<String> {
        db::get(&self.db, k)
            .ok()
            .flatten()
            .unwrap_or_default()
            .split(',')
            .filter(|v| !v.is_empty())
            .map(String::from)
            .collect()
    }
    fn in_hours(&self) -> bool {
        use chrono::Timelike;
        let t = chrono::Local::now();
        let minute = t.hour() * 60 + t.minute();
        schedule::active(
            minute,
            self.num("sched_start") as u32,
            self.num("sched_end") as u32,
        )
    }
    fn apply_sites(&self) -> Result<(), String> {
        let list = if self.in_hours() {
            self.list("sites")
        } else {
            Vec::new()
        };
        security::control::sites(&list)
    }
    fn rules(&self) -> Vec<String> {
        db::get(&self.db, "rules")
            .ok()
            .flatten()
            .unwrap_or_default()
            .split(',')
            .filter(|r| !r.is_empty())
            .map(String::from)
            .collect()
    }
    fn admin(&mut self, password: &str) -> Result<(), String> {
        // An empty password means "use the signed-in session".
        if password.is_empty() {
            if now() >= self.session_until {
                return Err("Session locked. Sign in again.".into());
            }
            self.session_until = now() + SESSION;
            self.released = false;
            return Ok(());
        }
        self.ready()?;
        let good = db::get(&self.db, "password")?
            .map(|h| auth::verify(password, &h))
            .unwrap_or(false);
        self.guard(good)?;
        self.released = false;
        Ok(())
    }
    fn ready(&self) -> Result<(), String> {
        if now() < self.locked_until {
            Err("Too many attempts. Wait 60 seconds.".into())
        } else {
            Ok(())
        }
    }
}

#[derive(serde::Serialize)]
struct Status {
    unlocked: bool,
    setup: bool,
    block: bool,
    seconds_left: u64,
    elevated: bool,
    logs: Vec<String>,
    rules: Vec<String>,
    folder: String,
    sites: Vec<String>,
    apps: Vec<String>,
}

#[tauri::command(async)]
fn status(s: S) -> Result<Status, String> {
    let a = s.lock().map_err(|e| e.to_string())?;
    Ok(Status {
        unlocked: now() < a.session_until,
        setup: db::get(&a.db, "password")?.is_some(),
        block: a.num("block") == 1,
        seconds_left: a.num("until").saturating_sub(now()),
        elevated: usb::elevated(),
        logs: db::recent(&a.db)?,
        rules: a.rules(),
        folder: db::get(&a.db, "folder")?.unwrap_or_default(),
        sites: a.list("sites"),
        apps: a.list("apps"),
    })
}
/// Returns (QR PNG as base64, manual-entry secret). Works only once.
#[tauri::command(async)]
fn setup(s: S, password: String) -> Result<(String, String), String> {
    let a = s.lock().map_err(|e| e.to_string())?;
    if db::get(&a.db, "password")?.is_some() {
        return Err("Already set up".into());
    }
    if password.len() < 10 {
        return Err("Use at least 10 characters".into());
    }
    let secret = auth::new_secret()?;
    let qr = auth::totp(&secret)?.get_qr_base64()?;
    db::set(&a.db, "totp", &security::secret::seal(&secret)?)?;
    db::set(&a.db, "password", &auth::hash(&password)?)?;
    db::log(&a.db, "Admin setup completed")?;
    Ok((qr, secret))
}
#[tauri::command(async)]
fn set_block(s: S, password: String, block: bool) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    usb::apply(block)?;
    db::set(&a.db, "block", if block { "1" } else { "0" })?;
    db::set(&a.db, "until", "0")?;
    db::log(
        &a.db,
        if block {
            "USB storage blocked"
        } else {
            "USB storage allowed"
        },
    )
}
/// A phone-issued TOTP code grants USB only; it never unlocks admin settings.
#[tauri::command(async)]
fn exception(s: S, code: String) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.ready()?;
    let secret = db::get(&a.db, "totp")?.ok_or("Run setup first")?;
    let good = code != a.last_code
        && auth::totp(&security::secret::open(&secret)?)?
            .check_current(&code)
            .map_err(|e| e.to_string())?;
    a.guard(good)?;
    a.last_code = code;
    usb::apply(false)?;
    db::set(&a.db, "until", &(now() + 3600).to_string())?;
    db::log(&a.db, "1-hour USB exception granted")
}

/// Needs password AND a fresh TOTP code. Restores OS defaults before uninstall.
#[tauri::command(async)]
fn decommission(s: S, password: String, code: String) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.ready()?;
    let hash = db::get(&a.db, "password")?.ok_or("Run setup first")?;
    let secret = db::get(&a.db, "totp")?.ok_or("Run setup first")?;
    let good = auth::verify(&password, &hash)
        && code != a.last_code
        && auth::totp(&security::secret::open(&secret)?)?
            .check_current(&code)
            .map_err(|e| e.to_string())?;
    a.guard(good)?;
    a.last_code = code;
    autostart::set(false)?;
    cleanup::restore()?;
    a.watcher = None;
    db::set(&a.db, "rules", "")?;
    db::set(&a.db, "approved", "")?;
    usb::set_approved(&[]);
    db::set(&a.db, "auto_folder", "")?;
    db::set(&a.db, "sites", "")?;
    db::set(&a.db, "apps", "")?;
    db::set(&a.db, "folder", "")?;
    db::set(&a.db, "block", "0")?;
    db::set(&a.db, "until", "0")?;
    a.released = true;
    db::log(&a.db, "Policies rolled back for uninstall")
}

fn start_dlp(
    h: &tauri::AppHandle,
    dir: &str,
    words: &str,
) -> Result<notify::RecommendedWatcher, String> {
    let h = h.clone();
    let alert_handle = h.clone();
    dlp::watch(dir, words, move |path| {
        if let Ok(a) = h.state::<Mutex<App>>().lock() {
            let _ = db::log(&a.db, &format!("DLP alert: {path}"));
            notify_user(&alert_handle, "A sensitive file alert was recorded");
        }
    })
}
#[tauri::command(async)]
fn set_rules(s: S, password: String, rules: Vec<String>) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    if rules.iter().any(|r| firewall::parse(r).is_none()) {
        return Err("Rules look like tcp/445 or udp/69".into());
    }
    firewall::apply(&rules)?;
    db::set(&a.db, "rules", &rules.join(","))?;
    db::log(&a.db, &format!("Port rules set: {}", rules.join(" ")))
}
#[tauri::command(async)]
fn set_dlp(
    h: tauri::AppHandle,
    s: S,
    password: String,
    folder: String,
    words: String,
) -> Result<(), String> {
    s.lock().map_err(|e| e.to_string())?.admin(&password)?;
    let w = start_dlp(&h, &folder, &words)?;
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.watcher = Some(w);
    db::set(&a.db, "folder", &folder)?;
    db::set(&a.db, "words", &words)?;
    db::log(&a.db, &format!("DLP watching {folder}"))
}
/// Writes JSON and CSV to Downloads and returns that folder.
#[tauri::command(async)]
fn export(h: tauri::AppHandle, s: S, password: String) -> Result<String, String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let rows = db::all(&a.db)?;
    let dir = h.path().download_dir().map_err(|e| e.to_string())?;
    let title = "IRONVALE AEGIS — Developed by Deepak Nemade";
    let csv: String = rows
        .iter()
        .map(|r| format!("\"{}\"\n", r.replace('"', "\"\"")))
        .collect();
    let json = serde_json::json!({ "report": title, "events": rows }).to_string();
    std::fs::write(
        dir.join("ironvale-audit.csv"),
        format!("\"{title}\"\n{csv}"),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(dir.join("ironvale-audit.json"), json).map_err(|e| e.to_string())?;
    Ok(dir.display().to_string())
}

/// Replaces all recovery codes. Only their hashes are stored.
#[tauri::command(async)]
fn new_codes(s: S, password: String) -> Result<Vec<String>, String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let codes: Vec<String> = (0..8).map(|_| auth::recovery_code()).collect();
    let hashes: Vec<String> = codes.iter().map(|c| auth::digest(c)).collect();
    db::set(&a.db, "recovery", &hashes.join(","))?;
    db::log(&a.db, "Recovery codes replaced")?;
    Ok(codes)
}
/// Lost phone: password plus one unused recovery code issues a new authenticator.
#[tauri::command(async)]
fn reset_totp(s: S, password: String, recovery: String) -> Result<(String, String), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.ready()?;
    let mut hashes: Vec<String> = db::get(&a.db, "recovery")?
        .unwrap_or_default()
        .split(',')
        .map(String::from)
        .collect();
    let found = hashes.iter().position(|h| *h == auth::digest(&recovery));
    let pass = db::get(&a.db, "password")?
        .map(|h| auth::verify(&password, &h))
        .unwrap_or(false);
    a.guard(pass && found.is_some())?;
    if let Some(i) = found {
        hashes.remove(i);
    }
    let secret = auth::new_secret()?;
    let qr = auth::totp(&secret)?.get_qr_base64()?;
    db::set(&a.db, "totp", &security::secret::seal(&secret)?)?;
    db::set(&a.db, "recovery", &hashes.join(","))?;
    db::log(&a.db, "Authenticator reset with a recovery code")?;
    Ok((qr, secret))
}
#[tauri::command(async)]
fn set_controls(
    s: S,
    password: String,
    sites: Vec<String>,
    apps: Vec<String>,
) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    if !sites.iter().all(|v| control::valid_site(v)) {
        return Err("Enter sites like example.com".into());
    }
    if !apps.iter().all(|v| control::valid_app(v)) {
        return Err("Invalid or protected application name".into());
    }
    db::set(&a.db, "sites", &sites.join(","))?;
    db::set(&a.db, "apps", &apps.join(","))?;
    a.apply_sites()?;
    db::log(
        &a.db,
        &format!(
            "Blocked sites: {} | Blocked apps: {}",
            sites.join(" "),
            apps.join(" ")
        ),
    )
}
#[tauri::command(async)]
fn quit(h: tauri::AppHandle, s: S, password: String) -> Result<(), String> {
    {
        let mut a = s.lock().map_err(|e| e.to_string())?;
        a.admin(&password)?;
        db::log(&a.db, "Application closed by admin")?;
    }
    h.exit(0);
    Ok(())
}
/// Runs off the main thread; the lock is released before scanning.
#[tauri::command(async)]
fn find_duplicates(s: S, password: String, folder: String) -> Result<Vec<Vec<String>>, String> {
    s.lock().map_err(|e| e.to_string())?.admin(&password)?;
    security::duplicates::find(&folder)
}
#[derive(serde::Serialize)]
struct AutoScan {
    folder: String,
    minutes: u64,
    last: u64,
    groups: Vec<Vec<String>>,
}
#[tauri::command(async)]
fn set_auto_scan(s: S, password: String, folder: String, minutes: u64) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let folder = folder.trim();
    if !folder.is_empty() && !std::path::Path::new(folder).is_dir() {
        return Err("Folder not found".into());
    }
    db::set(&a.db, "auto_folder", folder)?;
    db::set(&a.db, "auto_minutes", &minutes.max(15).to_string())?;
    db::set(&a.db, "auto_last", "0")?;
    db::set(&a.db, "auto_groups", "[]")?;
    db::log(&a.db, &format!("Automatic duplicate scan set: {folder}"))
}
#[tauri::command(async)]
fn auto_scan_result(s: S, password: String) -> Result<AutoScan, String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let groups = db::get(&a.db, "auto_groups")?.unwrap_or_default();
    Ok(AutoScan {
        folder: db::get(&a.db, "auto_folder")?.unwrap_or_default(),
        minutes: a.num("auto_minutes"),
        last: a.num("auto_last"),
        groups: serde_json::from_str(&groups).unwrap_or_default(),
    })
}
/// Runs a scan when due. The lock is not held while files are read.
fn scan_if_due(h: &tauri::AppHandle) -> Result<(), String> {
    let state = h.state::<Mutex<App>>();
    let folder = {
        let a = state.lock().map_err(|e| e.to_string())?;
        let folder = db::get(&a.db, "auto_folder")?.unwrap_or_default();
        if folder.is_empty() || now() < a.num("auto_last") + a.num("auto_minutes") * 60 {
            return Ok(());
        }
        folder
    };
    let found = security::duplicates::find(&folder);
    let a = state.lock().map_err(|e| e.to_string())?;
    // The schedule may have changed during the scan.
    if db::get(&a.db, "auto_folder")?.unwrap_or_default() != folder {
        return Ok(());
    }
    db::set(&a.db, "auto_last", &now().to_string())?;
    let groups = match found {
        Ok(g) => g,
        Err(e) => return db::log(&a.db, &format!("Duplicate scan failed: {e}")),
    };
    let old: Vec<Vec<String>> =
        serde_json::from_str(&db::get(&a.db, "auto_groups")?.unwrap_or_default())
            .unwrap_or_default();
    if old.len() != groups.len() {
        db::log(
            &a.db,
            &format!("Duplicate scan: {} sets in {folder}", groups.len()),
        )?;
        notify_user(h, "Duplicate files changed. See the Files tab.");
    }
    db::set(
        &a.db,
        "auto_groups",
        &serde_json::to_string(&groups).map_err(|e| e.to_string())?,
    )
}
fn notify_user(h: &tauri::AppHandle, body: &str) {
    let _ = h
        .notification()
        .builder()
        .title("IRONVALE AEGIS")
        .body(body)
        .show();
}
#[tauri::command(async)]
fn discover(s: S, password: String, folder: String) -> Result<Vec<String>, String> {
    s.lock().map_err(|e| e.to_string())?.admin(&password)?;
    security::discovery::scan(&folder)
}
#[tauri::command(async)]
fn inventory(s: S, password: String) -> Result<Vec<String>, String> {
    s.lock().map_err(|e| e.to_string())?.admin(&password)?;
    security::inventory::collect()
}
#[tauri::command(async)]
fn set_approved(s: S, password: String, ids: Vec<String>) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    if !ids.iter().all(|i| usb::valid_id(i)) {
        return Err("Use IDs such as 0781:5567".into());
    }
    db::set(&a.db, "approved", &ids.join(","))?;
    usb::set_approved(&ids);
    usb::apply(a.blocking())?;
    db::log(&a.db, &format!("Approved USB list: {}", ids.join(" ")))
}
#[tauri::command(async)]
fn export_policy(h: tauri::AppHandle, s: S, password: String) -> Result<String, String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let p = policy::Policy {
        block_usb: a.num("block") == 1,
        rules: a.rules(),
        sites: a.list("sites"),
        apps: a.list("apps"),
        keywords: db::get(&a.db, "words")?.unwrap_or_default(),
        approved_usb: a.list("approved"),
    };
    let path = h
        .path()
        .download_dir()
        .map_err(|e| e.to_string())?
        .join("ironvale-policy.json");
    let json = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}
#[tauri::command(async)]
fn import_policy(s: S, password: String, json: String) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    let p: policy::Policy = serde_json::from_str(&json).map_err(|_| "Not a valid policy file")?;
    p.validate()?;
    usb::set_approved(&p.approved_usb);
    usb::apply(p.block_usb)?;
    firewall::apply(&p.rules)?;
    for (key, value) in [
        ("block", String::from(if p.block_usb { "1" } else { "0" })),
        ("until", "0".into()),
        ("rules", p.rules.join(",")),
        ("sites", p.sites.join(",")),
        ("apps", p.apps.join(",")),
        ("words", p.keywords),
        ("approved", p.approved_usb.join(",")),
    ] {
        db::set(&a.db, key, &value)?;
    }
    a.apply_sites()?;
    db::log(&a.db, "Policy imported")
}
#[tauri::command(async)]
fn set_schedule(s: S, password: String, start: u32, end: u32) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    if start >= 1440 || end >= 1440 {
        return Err("Invalid time".into());
    }
    db::set(&a.db, "sched_start", &start.to_string())?;
    db::set(&a.db, "sched_end", &end.to_string())?;
    a.apply_sites()?;
    db::log(
        &a.db,
        &format!("Blocking hours set: {start} to {end} minutes"),
    )
}
#[tauri::command(async)]
fn login(s: S, password: String) -> Result<(), String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    if password.is_empty() {
        return Err("Enter the admin password".into());
    }
    a.admin(&password)?;
    a.session_until = now() + SESSION;
    db::log(&a.db, "Admin signed in")
}
#[tauri::command(async)]
fn logout(s: S) -> Result<(), String> {
    s.lock().map_err(|e| e.to_string())?.session_until = 0;
    Ok(())
}
#[tauri::command(async)]
fn usb_history(s: S, password: String) -> Result<Vec<String>, String> {
    let mut a = s.lock().map_err(|e| e.to_string())?;
    a.admin(&password)?;
    db::usb_events(&a.db)
}
/// Logs drives that appeared or disappeared since the last check.
fn watch_usb(h: tauri::AppHandle) {
    let user = std::env::var("SUDO_USER")
        .or_else(|_| std::env::var("USERNAME"))
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "unknown".into());
    let mut known: Vec<String> = Vec::new();
    loop {
        // Queried without holding the lock.
        if let Some(present) = security::history::connected() {
            if let Ok(a) = h.state::<Mutex<App>>().lock() {
                for d in present.iter().filter(|d| !known.contains(d)) {
                    let _ = db::log(&a.db, &format!("USB device connected: {d} (user {user})"));
                }
                for d in known.iter().filter(|d| !present.contains(d)) {
                    let _ = db::log(&a.db, &format!("USB device removed: {d} (user {user})"));
                }
                known = present;
            }
        }
        std::thread::sleep(Duration::from_secs(30));
    }
}
fn show(h: &tauri::AppHandle) {
    if let Some(w) = h.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Entry point for `--guard <database>`.
pub fn run_guard(path: &str) -> Result<(), String> {
    guard::run(std::path::Path::new(path))
}

pub fn run() {
    let mut builder = tauri::Builder::default();
    if cfg!(windows) {
        // A second launch brings the running window forward.
        builder = builder.plugin(tauri_plugin_single_instance::init(|h, _, _| show(h)));
    }
    builder
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let state = App {
                db: db::open(&dir.join("aegis.db"))?,
                fails: 0,
                locked_until: 0,
                last_code: String::new(),
                released: false,
                session_until: 0,
                watcher: None,
            };
            let mut state = state;
            state.fails = state.num("fails") as u32;
            state.locked_until = state.num("locked");
            usb::set_approved(&state.list("approved"));
            app.manage(Mutex::new(state));
            let open = MenuItem::with_id(app, "open", "Open IRONVALE AEGIS", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().ok_or("Missing icon")?.clone())
                .tooltip("IRONVALE AEGIS")
                .menu(&menu)
                .on_menu_event(|h, _| show(h))
                .build(app)?;
            let scanner = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(20));
                let _ = scan_if_due(&scanner);
            });
            {
                let s = app.state::<Mutex<App>>();
                let a = s.lock().map_err(|e| e.to_string())?;
                if let Some(v) = db::get(&a.db, "totp")?.filter(|v| !v.starts_with("dp:")) {
                    db::set(&a.db, "totp", &security::secret::seal(&v)?)?;
                }
            }
            let usb_watcher = app.handle().clone();
            std::thread::spawn(move || watch_usb(usb_watcher));
            let h = app.handle().clone();
            {
                let s = app.state::<Mutex<App>>();
                let mut a = s.lock().map_err(|e| e.to_string())?;
                if db::get(&a.db, "password")?.is_some() {
                    // Registered in the background, so the window opens without waiting.
                    std::thread::spawn(|| {
                        let _ = autostart::set(true);
                    });
                }
                if let Err(e) = a.apply_sites() {
                    db::log(&a.db, &e)?;
                }
                if let Err(e) = firewall::apply(&a.rules()) {
                    db::log(&a.db, &e)?;
                }
                if let Some(dir) = db::get(&a.db, "folder")?.filter(|d| !d.is_empty()) {
                    match start_dlp(&h, &dir, &db::get(&a.db, "words")?.unwrap_or_default()) {
                        Ok(w) => a.watcher = Some(w),
                        Err(e) => db::log(&a.db, &e)?,
                    }
                }
            }
            // Reapplies policy at startup and re-locks when an exception expires.
            std::thread::spawn(move || {
                let mut applied = None;
                let mut was_in_hours = None;
                loop {
                    let mut to_close = Vec::new();
                    if let Ok(a) = h.state::<Mutex<App>>().lock() {
                        let hours = a.in_hours();
                        if hours {
                            to_close = a.list("apps");
                        }
                        if was_in_hours != Some(hours) {
                            match a.apply_sites() {
                                Ok(()) => was_in_hours = Some(hours),
                                Err(e) => {
                                    let _ = db::log(&a.db, &e);
                                }
                            }
                        }
                        let want = a.blocking();
                        if applied != Some(want) {
                            match usb::apply(want) {
                                Ok(_) => applied = Some(want),
                                Err(e) => {
                                    let _ = db::log(&a.db, &e);
                                }
                            }
                        }
                    }
                    // The lock is already released, so the interface is not held up.
                    control::kill(&to_close);
                    std::thread::sleep(Duration::from_secs(5));
                }
            });
            Ok(())
        })
        .on_window_event(|w, event| {
            // Windows: closing hides to the tray, unless setup is pending or removal was authorised.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let keep = w
                    .state::<Mutex<App>>()
                    .lock()
                    .map(|a| !a.released && db::get(&a.db, "password").ok().flatten().is_some())
                    .unwrap_or(false);
                if cfg!(windows) && keep {
                    api.prevent_close();
                    if let Ok(mut a) = w.state::<Mutex<App>>().lock() {
                        a.session_until = 0;
                    }
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            usb_history,
            login,
            logout,
            set_schedule,
            set_approved,
            export_policy,
            import_policy,
            discover,
            inventory,
            set_auto_scan,
            auto_scan_result,
            find_duplicates,
            status,
            setup,
            set_block,
            exception,
            decommission,
            set_rules,
            set_dlp,
            export,
            new_codes,
            reset_totp,
            set_controls,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("failed to start IRONVALE AEGIS");
}
