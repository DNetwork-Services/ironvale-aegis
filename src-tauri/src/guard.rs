//! Headless enforcement: keeps the saved policy applied while the window is closed.
use crate::{
    db, schedule,
    security::{control, firewall, usb},
};
use chrono::Timelike;
use std::{
    path::Path,
    thread::sleep,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub fn run(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err("Database not found".into());
    }
    let c = db::open(path).map_err(|e| e.to_string())?;
    let mut last = None;
    let mut reported = String::new();
    loop {
        let text = |k: &str| db::get(&c, k).ok().flatten().unwrap_or_default();
        let num = |k: &str| text(k).parse::<u64>().unwrap_or(0);
        let list = |k: &str| -> Vec<String> {
            text(k)
                .split(',')
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect()
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let t = chrono::Local::now();
        let hours = schedule::active(
            t.hour() * 60 + t.minute(),
            num("sched_start") as u32,
            num("sched_end") as u32,
        );
        let block = num("block") == 1 && num("until") <= now;
        let sites = if hours { list("sites") } else { Vec::new() };
        let state = (block, list("rules"), sites, list("approved"));
        if last.as_ref() != Some(&state) {
            usb::set_approved(&state.3);
            let results = [
                usb::apply(state.0).map(|_| ()),
                firewall::apply(&state.1).map(|_| ()),
                control::sites(&state.2),
            ];
            let errors: Vec<String> = results.into_iter().filter_map(Result::err).collect();
            if errors.is_empty() {
                last = Some(state);
            } else {
                // Log a repeating failure once, not every five seconds.
                let message = errors.join("; ");
                if message != reported {
                    let _ = db::log(&c, &format!("Background protection: {message}"));
                    reported = message;
                }
            }
        }
        if hours {
            control::kill(&list("apps"));
        }
        sleep(Duration::from_secs(5));
    }
}
