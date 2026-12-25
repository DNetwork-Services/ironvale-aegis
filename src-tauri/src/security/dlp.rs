use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;

fn hit(p: &Path, words: &[regex::Regex]) -> bool {
    let small = p
        .metadata()
        .map(|m| m.is_file() && m.len() < 1_000_000)
        .unwrap_or(false);
    let body = if small {
        std::fs::read_to_string(p).unwrap_or_default()
    } else {
        String::new()
    };
    let text = format!("{} {body}", p.display());
    words.iter().any(|w| w.is_match(&text))
}
pub fn watch(
    dir: &str,
    words: &str,
    alert: impl Fn(String) + Send + 'static,
) -> Result<RecommendedWatcher, String> {
    // Plain keywords are literal; "re:" marks a regular expression. Case is ignored.
    let words = words
        .split(',')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map(|w| {
            let pattern = w
                .strip_prefix("re:")
                .map(String::from)
                .unwrap_or_else(|| regex::escape(w));
            regex::RegexBuilder::new(&pattern)
                .case_insensitive(true)
                .build()
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut last = String::new();
    let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
        let Ok(e) = e else { return };
        if !(e.kind.is_create() || e.kind.is_modify()) {
            return;
        }
        for p in e.paths {
            let name = p.display().to_string();
            if name != last && hit(&p, &words) {
                last = name.clone();
                alert(name);
            }
        }
    })
    .map_err(|e| e.to_string())?;
    w.watch(Path::new(dir), RecursiveMode::Recursive)
        .map_err(|e| e.to_string())?;
    Ok(w)
}
