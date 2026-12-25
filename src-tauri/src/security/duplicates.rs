//! Read-only duplicate finder: groups files by size, then confirms by SHA-256.
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::PathBuf};

const LIMIT: usize = 50_000;

fn hash(path: &PathBuf) -> Option<Vec<u8>> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut fs::File::open(path).ok()?, &mut hasher).ok()?;
    Some(hasher.finalize().to_vec())
}

pub fn find(root: &str) -> Result<Vec<Vec<String>>, String> {
    let mut dirs = vec![PathBuf::from(root)];
    if !dirs[0].is_dir() {
        return Err("Folder not found".into());
    }
    let mut sizes: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut count = 0;
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            // Links are skipped, so the scan cannot loop.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                dirs.push(entry.path());
            } else if meta.is_file() && meta.len() > 0 {
                count += 1;
                if count > LIMIT {
                    return Err("Over 50,000 files. Choose a smaller folder.".into());
                }
                sizes.entry(meta.len()).or_default().push(entry.path());
            }
        }
    }
    let mut groups = Vec::new();
    for same_size in sizes.into_values().filter(|v| v.len() > 1) {
        let mut hashes: HashMap<Vec<u8>, Vec<String>> = HashMap::new();
        for path in same_size {
            if let Some(h) = hash(&path) {
                hashes
                    .entry(h)
                    .or_default()
                    .push(path.display().to_string());
            }
        }
        groups.extend(hashes.into_values().filter(|g| g.len() > 1));
    }
    Ok(groups)
}
