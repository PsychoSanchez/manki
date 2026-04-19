use chrono::{DateTime, Duration, Utc};
use rusqlite::Row;
use tauri::State;

use crate::db::{lemma_key, DbState, InstanceId};
use crate::dictionary;
use crate::models::{DictionaryEntry, Settings, Word};

#[tauri::command]
pub async fn lookup_word(
    word: String,
    instance_id: State<'_, InstanceId>,
) -> Result<DictionaryEntry, String> {
    let word2 = word.clone();
    let iid = instance_id.0.clone();

    // DE lookup must run on a blocking thread — DictionaryServices requires the macOS main thread.
    // spawn_blocking starts immediately, so it runs concurrently with the Wiktionary fetch below.
    let de_handle = tauri::async_runtime::spawn_blocking(move || {
        dictionary::run_lookup_de(&word2)
            .ok_or_else(|| format!("No definition found for '{word2}'"))
            .map(dictionary::parse_entry)
    });

    // Wiktionary fetch is purely async and runs on the tokio executor — no thread blocking.
    let translation = dictionary::fetch_wiktionary_translation(&word, &iid).await;

    let mut entry = de_handle.await.map_err(|e| e.to_string())??;
    entry.translation = translation;
    Ok(entry)
}

#[tauri::command]
pub fn save_word(
    word: String,
    translation: String,
    state: State<'_, DbState>,
) -> Result<Word, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();
    let display = word.trim().to_string();
    let key = lemma_key(&word);

    let blocked: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM blocked_words WHERE lemma_key = ?1",
            rusqlite::params![key],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if blocked > 0 {
        return Err("This word is blocked.".to_string());
    }

    let updated = conn
        .execute(
            "UPDATE words SET translation = ?1, created_at = ?2, original = ?3, next_review_at = ?2
             WHERE lower(trim(original)) = ?4",
            rusqlite::params![translation, now, display, key],
        )
        .map_err(|e| e.to_string())?;

    if updated == 0 {
        conn.execute(
            "INSERT INTO words (original, translation, language, created_at, next_review_at)
             VALUES (?1, ?2, 'de', ?3, ?3)",
            rusqlite::params![display, translation, now],
        )
        .map_err(|e| e.to_string())?;
    }

    let w = conn
        .query_row(
            "SELECT id, original, translation, language, created_at, next_review_at
             FROM words WHERE lower(trim(original)) = ?1",
            rusqlite::params![key],
            row_to_word,
        )
        .map_err(|e| e.to_string())?;
    Ok(w)
}

#[tauri::command]
pub fn get_history(state: State<'_, DbState>) -> Result<Vec<Word>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, original, translation, language, created_at, next_review_at
             FROM words ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let words = stmt
        .query_map([], row_to_word)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(words)
}

fn load_settings(conn: &rusqlite::Connection) -> Settings {
    conn.query_row(
        "SELECT animations_enabled, repetition_scheduling_enabled, difficult_word_frequency
         FROM settings WHERE id = 1",
        [],
        |row| {
            Ok(Settings {
                animations_enabled: row.get::<_, i64>(0)? != 0,
                repetition_scheduling_enabled: row.get::<_, i64>(1)? != 0,
                difficult_word_frequency: row.get::<_, i64>(2)?,
            })
        },
    )
    .unwrap_or(Settings {
        animations_enabled: true,
        repetition_scheduling_enabled: true,
        difficult_word_frequency: 3,
    })
}

#[tauri::command]
pub fn get_settings(state: State<'_, DbState>) -> Result<Settings, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    Ok(load_settings(&conn))
}

#[tauri::command]
pub fn save_settings(settings: Settings, state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE settings SET animations_enabled = ?1, repetition_scheduling_enabled = ?2,
         difficult_word_frequency = ?3 WHERE id = 1",
        rusqlite::params![
            settings.animations_enabled as i64,
            settings.repetition_scheduling_enabled as i64,
            settings.difficult_word_frequency,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_cards_for_review(state: State<'_, DbState>) -> Result<Vec<Word>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let settings = load_settings(&conn);
    let now = Utc::now().to_rfc3339();

    let mut due_words: Vec<Word> = if settings.repetition_scheduling_enabled {
        let mut stmt = conn
            .prepare(
                "SELECT id, original, translation, language, created_at, next_review_at
                 FROM words WHERE next_review_at <= ?1 ORDER BY next_review_at ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(rusqlite::params![now], row_to_word)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        rows
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, original, translation, language, created_at, next_review_at
                 FROM words ORDER BY next_review_at ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], row_to_word)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        rows
    };

    // When scheduling is on, inject extra hard words (last review was "forgot") based on frequency.
    // freq=1 → 0 extra, freq=2 → 25%, freq=3 → 50%, freq=4 → 75%, freq=5 → 100% of due count.
    if settings.repetition_scheduling_enabled && settings.difficult_word_frequency > 1 {
        let extra_count =
            (due_words.len() as i64 * (settings.difficult_word_frequency - 1) / 4) as usize;
        if extra_count > 0 {
            let due_ids: std::collections::HashSet<i64> =
                due_words.iter().map(|w| w.id).collect();
            let mut stmt = conn
                .prepare(
                    "SELECT w.id, w.original, w.translation, w.language, w.created_at, w.next_review_at
                     FROM words w
                     WHERE EXISTS (
                         SELECT 1 FROM review_sessions rs
                         WHERE rs.word_id = w.id
                           AND rs.id = (SELECT MAX(rs2.id) FROM review_sessions rs2 WHERE rs2.word_id = w.id)
                           AND rs.remembered = 0
                     )",
                )
                .map_err(|e| e.to_string())?;
            let hard_words: Vec<Word> = stmt
                .query_map([], row_to_word)
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
                .into_iter()
                .filter(|w| !due_ids.contains(&w.id))
                .take(extra_count)
                .collect();
            // Prepend hard words so they appear first in the review session.
            let mut combined = hard_words;
            combined.append(&mut due_words);
            return Ok(combined);
        }
    }

    Ok(due_words)
}

#[tauri::command]
pub fn mark_review(
    word_id: i64,
    remembered: bool,
    state: State<'_, DbState>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now();

    conn.execute(
        "INSERT INTO review_sessions (word_id, reviewed_at, remembered) VALUES (?1, ?2, ?3)",
        rusqlite::params![word_id, now.to_rfc3339(), remembered as i64],
    )
    .map_err(|e| e.to_string())?;

    let streak: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM review_sessions WHERE word_id = ?1 AND remembered = 1",
            rusqlite::params![word_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let days = if remembered {
        2_i64.pow((streak - 1).max(0) as u32).min(30)
    } else {
        1
    };

    let next_review = now + Duration::days(days);
    conn.execute(
        "UPDATE words SET next_review_at = ?1 WHERE id = ?2",
        rusqlite::params![next_review.to_rfc3339(), word_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn remove_from_review_and_block(word_id: i64, state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let original: String = conn
        .query_row(
            "SELECT original FROM words WHERE id = ?1",
            rusqlite::params![word_id],
            |row| row.get(0),
        )
        .map_err(|_| format!("Word id {word_id} not found"))?;

    let key = lemma_key(&original);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO blocked_words (lemma_key, created_at) VALUES (?1, ?2)",
        rusqlite::params![key, now],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "DELETE FROM words WHERE id = ?1",
        rusqlite::params![word_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn row_to_word(row: &Row<'_>) -> rusqlite::Result<Word> {
    let created_at: String = row.get(4)?;
    let next_review_at: String = row.get(5)?;
    Ok(Word {
        id: row.get(0)?,
        original: row.get(1)?,
        translation: row.get(2)?,
        language: row.get(3)?,
        created_at: DateTime::parse_from_rfc3339(&created_at)
            .unwrap_or_default()
            .with_timezone(&Utc),
        next_review_at: DateTime::parse_from_rfc3339(&next_review_at)
            .unwrap_or_default()
            .with_timezone(&Utc),
    })
}
