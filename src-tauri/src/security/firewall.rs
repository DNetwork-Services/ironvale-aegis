use super::usb::{command, elevated};
use std::{io::Write, process::Stdio};

pub fn parse(rule: &str) -> Option<(&str, u16)> {
    let (proto, port) = rule.split_once('/')?;
    let port: u16 = port.parse().ok()?;
    (matches!(proto, "tcp" | "udp") && port > 0).then_some((proto, port))
}
/// Replaces all of this app's rules. An empty list removes them.
pub fn apply(rules: &[String]) -> Result<bool, String> {
    if !elevated() {
        return Ok(false);
    }
    let list: Vec<(&str, u16)> = rules.iter().filter_map(|r| parse(r)).collect();
    if cfg!(windows) {
        let netsh = |a: &[&str]| {
            command("netsh")
                .args(["advfirewall", "firewall"])
                .args(a)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        };
        netsh(&["delete", "rule", "name=IronvaleAegis"]); // fails harmlessly if none exist
        for (proto, port) in list {
            for (dir, side) in [("in", "localport"), ("out", "remoteport")] {
                if !netsh(&[
                    "add",
                    "rule",
                    "name=IronvaleAegis",
                    &format!("dir={dir}"),
                    "action=block",
                    &format!("protocol={proto}"),
                    &format!("{side}={port}"),
                ]) {
                    return Err("Firewall rule failed".into());
                }
            }
        }
        Ok(true)
    } else if cfg!(target_os = "linux") {
        let drops: String = list
            .iter()
            .map(|(p, n)| format!("{p} dport {n} drop\n"))
            .collect();
        let script = format!("table inet ironvale_aegis\ndelete table inet ironvale_aegis\ntable inet ironvale_aegis {{\nchain inbound {{\ntype filter hook input priority 0;\n{drops}}}\nchain outbound {{\ntype filter hook output priority 0;\n{drops}}}\n}}\n");
        let mut c = command("nft")
            .args(["-f", "-"])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        c.stdin
            .take()
            .ok_or("No stdin")?
            .write_all(script.as_bytes())
            .map_err(|e| e.to_string())?;
        if c.wait().map_err(|e| e.to_string())?.success() {
            Ok(true)
        } else {
            Err("nft failed".into())
        }
    } else {
        Ok(false)
    }
}
