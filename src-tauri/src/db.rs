use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

const SCHEMA: &str = "
    PRAGMA foreign_keys = ON;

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

pub fn init_db(db_path: PathBuf) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}
