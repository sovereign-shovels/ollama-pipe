use rusqlite::{Connection, Result as SqliteResult};
use sha2::{Digest, Sha256};
use std::env;
use std::path::PathBuf;

pub struct Cache {
    conn: Connection,
}

impl Cache {
    pub fn open() -> SqliteResult<Self> {
        let path = Self::db_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(&path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS cache (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                created_at INTEGER DEFAULT (strftime('%s', 'now'))
            )",
            [],
        )?;
        Ok(Self { conn })
    }

    pub fn get(&self, key: &str) -> SqliteResult<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM cache WHERE key = ?1")?;
        let mut rows = stmt.query([key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set(&self, key: &str, value: &str) -> SqliteResult<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO cache (key, value) VALUES (?1, ?2)",
            [key, value],
        )?;
        Ok(())
    }

    pub fn cache_key(model: &str, system_prompt: &str, user_content: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(model.as_bytes());
        hasher.update(b"\0");
        hasher.update(system_prompt.as_bytes());
        hasher.update(b"\0");
        hasher.update(user_content.as_bytes());
        hex::encode(hasher.finalize())
    }

    fn db_path() -> PathBuf {
        env::var("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|_| env::var("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(|_| PathBuf::from(".cache"))
            .join("ollama-pipe")
            .join("cache.db")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_key_deterministic() {
        let k1 = Cache::cache_key("m", "s", "u");
        let k2 = Cache::cache_key("m", "s", "u");
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_cache_key_unique() {
        let k1 = Cache::cache_key("m1", "s", "u");
        let k2 = Cache::cache_key("m2", "s", "u");
        assert_ne!(k1, k2);
    }

    #[test]
    fn test_cache_roundtrip() {
        let cache = Cache::open().unwrap();
        let key = Cache::cache_key("model", "sys", "user");
        cache.set(&key, "hello world").unwrap();
        let val = cache.get(&key).unwrap();
        assert_eq!(val, Some("hello world".to_string()));
    }
}
