use crate::ai;
use crate::db::models::{log_activity, now_iso, Application, Job};
use crate::db::queries;
use crate::hh::{self, api::SearchParams};
use crate::prefs;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn hh_search_now(state: State<'_, AppState>) -> Result<Vec<Job>, String> {
    let prefs = prefs::load(&state.db).await.map_err(|e| e.to_string())?;
    let token = hh::ensure_valid_access_token(&state.http).await.map_err(|e| e.to_string())?;

    let params = SearchParams {
        text: prefs.keywords.clone(),
        area: prefs.hh_area.clone(),
        salary: prefs.hh_salary_floor,
        experience: prefs.hh_experience.clone(),
        employment: prefs.hh_employment.clone(),
        schedule: prefs.hh_schedule.clone(),
        per_page: 50,
        page: 0,
    };

    let result = hh::api::search_vacancies(&state.http, &token, &params)
        .await
        .map_err(|e| e.to_string())?;

    let mut saved = Vec::new();
    for v in result.items {
        let description = v
            .snippet
            .as_ref()
            .map(|s| {
                format!(
                    "{}\n{}",
                    s.requirement.clone().unwrap_or_default(),
                    s.responsibility.clone().unwrap_or_default()
                )
            })
            .unwrap_or_default();

        if prefs.text_is_blacklisted(&v.name) || prefs.text_is_blacklisted(&description) {
            continue;
        }

        let job = Job {
            id: format!("hh:{}", v.id),
            source: "hh".to_string(),
            external_id: v.id.clone(),
            title: v.name.clone(),
            company: v.employer.and_then(|e| e.name),
            url: v.alternate_url.clone(),
            description: Some(description),
            salary: v.salary.map(|s| s.to_string()),
            scraped_at: now_iso(),
        };
        queries::upsert_job(&state.db, &job).await.map_err(|e| e.to_string())?;
        saved.push(job);
    }

    log_activity(&state.db, "info", &format!("hh.ru search: {} vacancies found", saved.len()))
        .await
        .map_err(|e| e.to_string())?;

    Ok(saved)
}

#[tauri::command]
pub async fn list_jobs(state: State<'_, AppState>, source: Option<String>) -> Result<Vec<Job>, String> {
    queries::list_jobs(&state.db, source.as_deref()).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_cover_letter_for_job(
    state: State<'_, AppState>,
    job_id: String,
) -> Result<ai::prompts::GeneratedLetter, String> {
    let job = queries::get_job(&state.db, &job_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "job not found".to_string())?;
    let resume_text = crate::db::models::get_setting(&state.db, "resume_text")
        .await
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    if resume_text.trim().is_empty() {
        return Err("Resume text is empty — fill it in on the Resume page first".to_string());
    }

    let config = ai::build_active_config(&state.db).await.map_err(|e| e.to_string())?;
    config
        .generate_cover_letter(
            &state.http,
            &resume_text,
            &job.title,
            job.company.as_deref().unwrap_or(""),
            job.description.as_deref().unwrap_or(""),
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn apply_to_job_hh(
    state: State<'_, AppState>,
    job_id: String,
    cover_letter: String,
    match_score: Option<i64>,
) -> Result<Application, String> {
    let job = queries::get_job(&state.db, &job_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "job not found".to_string())?;

    let token = hh::ensure_valid_access_token(&state.http).await.map_err(|e| e.to_string())?;
    let resumes = hh::api::get_my_resumes(&state.http, &token).await.map_err(|e| e.to_string())?;
    let resume_id = resumes
        .items
        .first()
        .map(|r| r.id.clone())
        .ok_or_else(|| "No resume found on your hh.ru account to apply with".to_string())?;

    let mut app = queries::new_application(&job.id, "applied");
    app.cover_letter = Some(cover_letter.clone());
    app.match_score = match_score;

    match hh::api::apply_to_vacancy(&state.http, &token, &job.external_id, &resume_id, &cover_letter).await {
        Ok(()) => {
            app.applied_at = Some(now_iso());
        }
        Err(e) => {
            app.status = "failed".to_string();
            app.error = Some(e.to_string());
        }
    }

    queries::insert_application(&state.db, &app).await.map_err(|e| e.to_string())?;
    log_activity(&state.db, "info", &format!("Applied to hh.ru vacancy {}: {}", job.title, app.status))
        .await
        .map_err(|e| e.to_string())?;

    Ok(app)
}
