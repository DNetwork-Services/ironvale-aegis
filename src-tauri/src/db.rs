use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};

pub fn open(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let c = Connection::open(path)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS audit(id INTEGER PRIMARY KEY, at TEXT DEFAULT CURRENT_TIMESTAMP, event TEXT, hash TEXT);")?;
    Ok(c)
}
pub fn get(c: &Connection, k: &str) -> Result<Option<String>, String> {
    c.query_row("SELECT v FROM kv WHERE k=?1", [k], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())
}
pub fn set(c: &Connection, k: &str, v: &str) -> Result<(), String> {
    c.execute("INSERT OR REPLACE INTO kv VALUES(?1,?2)", [k, v])
        .map(|_| ())
        .map_err(|e| e.to_string())
}
/// Hash-chained entry, so edits to earlier rows can be detected.
pub fn log(c: &Connection, event: &str) -> Result<(), String> {
    let prev: String = c
        .query_row("SELECT hash FROM audit ORDER BY id DESC LIMIT 1", [], |r| {
            r.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let hash = format!("{:x}", Sha256::digest(format!("{prev}{event}")));
    c.execute(
        "INSERT INTO audit(event,hash) VALUES(?1,?2)",
        params![event, hash],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}
pub fn all(c: &Connection) -> Result<Vec<String>, String> {
    let mut s = c
        .prepare("SELECT at || '  ' || event || '  ' || hash FROM audit ORDER BY id")
        .map_err(|e| e.to_string())?;
    let rows = s.query_map([], |r| r.get(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}
pub fn recent(c: &Connection) -> Result<Vec<String>, String> {
    let mut s = c
        .prepare("SELECT at || '  ' || event FROM audit ORDER BY id DESC LIMIT 50")
        .map_err(|e| e.to_string())?;
    let rows = s.query_map([], |r| r.get(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

pub fn usb_events(c: &Connection) -> Result<Vec<String>, String> {
    let mut s = c
        .prepare("SELECT datetime(at, 'localtime') || '  ' || event FROM audit WHERE event LIKE 'USB device %' ORDER BY id DESC LIMIT 200")
        .map_err(|e| e.to_string())?;
    let rows = s.query_map([], |r| r.get(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}
