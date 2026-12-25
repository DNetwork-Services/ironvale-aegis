//! Counts likely PAN, Aadhaar and card numbers in text files. Values are never stored.
use regex::Regex;
use std::{fs, path::PathBuf};

fn luhn(s: &str) -> bool {
    let d: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    d.len() >= 13
        && d.iter()
            .rev()
            .enumerate()
            .map(|(i, &n)| {
                if i % 2 == 1 {
                    if n > 4 {
                        n * 2 - 9
                    } else {
                        n * 2
                    }
                } else {
                    n
                }
            })
            .sum::<u32>()
            % 10
            == 0
}
pub fn scan(root: &str) -> Result<Vec<String>, String> {
    let re = |p: &str| Regex::new(p).map_err(|e| e.to_string());
    let pan = re(r"\b[A-Z]{5}[0-9]{4}[A-Z]\b")?;
    let aadhaar = re(r"\b[2-9]\d{3}[ -]?\d{4}[ -]?\d{4}\b")?;
    let card = re(r"\b\d(?:[ -]?\d){12,18}\b")?;
    let mut dirs = vec![PathBuf::from(root)];
    if !dirs[0].is_dir() {
        return Err("Folder not found".into());
    }
    let (mut found, mut seen) = (Vec::new(), 0);
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                dirs.push(e.path());
                continue;
            }
            seen += 1;
            if seen > 50_000 {
                return Err("Over 50,000 files. Choose a smaller folder.".into());
            }
            if !m.is_file() || m.len() > 2_000_000 {
                continue;
            }
            let Ok(text) = fs::read_to_string(e.path()) else {
                continue;
            };
            let p = pan.find_iter(&text).count();
            let a = aadhaar.find_iter(&text).count();
            let c = card.find_iter(&text).filter(|x| luhn(x.as_str())).count();
            if p + a + c > 0 {
                found.push(format!(
                    "{}  (PAN {p}, Aadhaar-like {a}, card {c})",
                    e.path().display()
                ));
            }
        }
    }
    Ok(found)
}
