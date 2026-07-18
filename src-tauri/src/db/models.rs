use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Job {
    pub id: String,
    pub source: String, // "hh" | "habr"
    pub external_id: String,
    pub title: String,
    pub company: Option<String>,
    pub url: String,
    pub description: Option<String>,
    pub salary: Option<String>,
    pub scraped_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Application {
    pub id: String,
    pub job_id: String,
    pub status: String, // "applied" | "skipped_low_score" | "failed" | "needs_manual_review"
    pub cover_letter: Option<String>,
    pub match_score: Option<i64>,
    pub applied_at: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApplicationWithJob {
    pub id: String,
    pub job_id: String,
    pub status: String,
    pub cover_letter: Option<String>,
    pub match_score: Option<i64>,
    pub applied_at: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
    pub title: String,
    pub company: Option<String>,
    pub url: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ActivityLogEntry {
    pub id: String,
    pub ts: String,
    pub level: String,
    pub message: String,
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub async fn get_setting(db: &SqlitePool, key: &str) -> anyhow::Result<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(db)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn set_setting(db: &SqlitePool, key: &str, value: &str) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?, ?)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn log_activity(db: &SqlitePool, level: &str, message: &str) -> anyhow::Result<()> {
    sqlx::query("INSERT INTO activity_log (id, ts, level, message) VALUES (?, ?, ?, ?)")
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(now_iso())
        .bind(level)
        .bind(message)
        .execute(db)
        .await?;
    Ok(())
}
