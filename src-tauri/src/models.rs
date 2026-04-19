use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Word {
    pub id: i64,
    pub original: String,
    pub translation: String,
    pub language: String,
    pub created_at: DateTime<Utc>,
    pub next_review_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DictionaryEntry {
    pub raw: String,
    pub part_of_speech: Option<String>,
    pub definition: Option<String>,
    pub translation: Option<String>,
    pub synonyms: Vec<String>,
    pub typical_connections: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub animations_enabled: bool,
    pub repetition_scheduling_enabled: bool,
    pub difficult_word_frequency: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReviewSession {
    pub id: i64,
    pub word_id: i64,
    pub reviewed_at: DateTime<Utc>,
    pub remembered: bool,
}
