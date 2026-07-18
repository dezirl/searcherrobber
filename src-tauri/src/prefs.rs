use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::db::models::{get_setting, set_setting};

const SETTINGS_KEY: &str = "search_prefs";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchPrefs {
    pub keywords: String,
    pub exclude_keywords: String,
    pub hh_area: Option<String>,
    pub hh_salary_floor: Option<i64>,
    pub hh_experience: Option<String>,
    pub hh_employment: Option<String>,
    pub hh_schedule: Option<String>,
    pub hh_enabled: bool,
    pub habr_enabled: bool,
    pub max_applications_per_day: u32,
    pub match_threshold: u8,
    pub poll_interval_minutes: u32,
}

impl Default for SearchPrefs {
    fn default() -> Self {
        Self {
            keywords: String::new(),
            exclude_keywords: String::new(),
            hh_area: None,
            hh_salary_floor: None,
            hh_experience: None,
            hh_employment: None,
            hh_schedule: None,
            hh_enabled: true,
            habr_enabled: false,
            max_applications_per_day: 20,
            match_threshold: 50,
            poll_interval_minutes: 30,
        }
    }
}

impl SearchPrefs {
    pub fn excluded_keyword_list(&self) -> Vec<String> {
        self.exclude_keywords
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn text_is_blacklisted(&self, haystack: &str) -> bool {
        let haystack = haystack.to_lowercase();
        self.excluded_keyword_list().iter().any(|kw| haystack.contains(kw.as_str()))
    }
}

pub async fn load(db: &SqlitePool) -> anyhow::Result<SearchPrefs> {
    match get_setting(db, SETTINGS_KEY).await? {
        Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
        None => Ok(SearchPrefs::default()),
    }
}

pub async fn save(db: &SqlitePool, prefs: &SearchPrefs) -> anyhow::Result<()> {
    let raw = serde_json::to_string(prefs)?;
    set_setting(db, SETTINGS_KEY, &raw).await
}
