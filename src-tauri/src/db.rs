use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

/// Stable per-installation id (persisted in `app_meta`), for outbound HTTP User-Agent.
#[derive(Clone)]
pub struct InstanceId(pub String);

const SCHEMA: &str = "
    PRAGMA foreign_keys = ON;

    CREATE TABLE IF NOT EXISTS app_meta (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS words (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        original       TEXT NOT NULL UNIQUE,
        translation    TEXT NOT NULL,
        language       TEXT NOT NULL DEFAULT 'de',
        created_at     TEXT NOT NULL,
        next_review_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS review_sessions (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        word_id     INTEGER NOT NULL REFERENCES words(id) ON DELETE CASCADE,
        reviewed_at TEXT NOT NULL,
        remembered  INTEGER NOT NULL
    );
";

fn ensure_instance_id(conn: &Connection) -> Result<String> {
    match conn.query_row(
        "SELECT value FROM app_meta WHERE key = 'instance_id'",
        [],
        |row| row.get::<_, String>(0),
    ) {
        Ok(id) => Ok(id),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            let id = uuid::Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO app_meta (key, value) VALUES ('instance_id', ?1)",
                [&id],
            )?;
            Ok(id)
        }
        Err(e) => Err(e),
    }
}

pub fn init_db(db_path: PathBuf) -> Result<(Connection, String)> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(SCHEMA)?;
    let instance_id = ensure_instance_id(&conn)?;
    Ok((conn, instance_id))
}
