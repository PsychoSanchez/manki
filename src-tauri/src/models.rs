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

#[derive(Debug, Serialize, Deserialize)]
pub struct ReviewSession {
    pub id: i64,
    pub word_id: i64,
    pub reviewed_at: DateTime<Utc>,
    pub remembered: bool,
}
