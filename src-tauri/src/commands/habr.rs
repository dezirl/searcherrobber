use crate::db::models::{log_activity, now_iso, Application, Job};
use crate::db::queries;
use crate::habr;
use crate::prefs;
use crate::state::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn habr_open_login(app: AppHandle) -> Result<(), String> {
    habr::open_login_window(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn habr_get_status(app: AppHandle) -> Result<bool, String> {
    habr::is_logged_in(&app).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn habr_search_now(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<Job>, String> {
    let prefs = prefs::load(&state.db).await.map_err(|e| e.to_string())?;
    let listing = habr::scrape_listing(&app, &prefs.keywords).await.map_err(|e| e.to_string())?;

    let mut saved = Vec::new();
    for v in listing {
        if prefs.text_is_blacklisted(&v.title) {
            continue;
        }

        // Only fetch full description for genuinely new postings — visiting
        // every vacancy detail page on every poll would be slow and noisy.
        let existing = queries::get_job_by_source_external_id(&state.db, "habr", &v.id)
            .await
            .map_err(|e| e.to_string())?;
        let description = if existing.is_none() {
            habr::scrape_description(&app, &v.url).await.ok()
        } else {
            existing.as_ref().and_then(|j| j.description.clone())
        };

        if let Some(desc) = &description {
            if prefs.text_is_blacklisted(desc) {
                continue;
            }
        }

        let job = Job {
            id: format!("habr:{}", v.id),
            source: "habr".to_string(),
            external_id: v.id.clone(),
            title: v.title.clone(),
            company: v.company.clone(),
            url: v.url.clone(),
            description,
            salary: v.salary.clone(),
            scraped_at: now_iso(),
        };
        queries::upsert_job(&state.db, &job).await.map_err(|e| e.to_string())?;
        saved.push(job);
    }

    habr::webview::hide_window(&app).await.ok();

    log_activity(&state.db, "info", &format!("Habr search: {} vacancies found", saved.len()))
        .await
        .map_err(|e| e.to_string())?;

    Ok(saved)
}

#[tauri::command]
pub async fn apply_to_job_habr(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: String,
    cover_letter: String,
    match_score: Option<i64>,
) -> Result<Application, String> {
    let job = queries::get_job(&state.db, &job_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "job not found".to_string())?;

    let result = habr::apply_to_vacancy(&app, &job.url, &cover_letter).await;
    habr::webview::hide_window(&app).await.ok();

    let mut application = queries::new_application(&job.id, "applied");
    application.cover_letter = Some(cover_letter);
    application.match_score = match_score;

    match result {
        Ok(r) if r.success => {
            application.applied_at = Some(now_iso());
        }
        Ok(r) => {
            application.status = "needs_manual_review".to_string();
            application.error = Some(r.message);
        }
        Err(e) => {
            application.status = "failed".to_string();
            application.error = Some(e.to_string());
        }
    }

    queries::insert_application(&state.db, &application).await.map_err(|e| e.to_string())?;
    log_activity(
        &state.db,
        "info",
        &format!("Applied to Habr vacancy {}: {}", job.title, application.status),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(application)
}
