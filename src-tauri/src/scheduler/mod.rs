use crate::ai;
use crate::db::models::{get_setting, log_activity, now_iso, Job};
use crate::db::queries;
use crate::habr;
use crate::hh;
use crate::prefs::{self, SearchPrefs};
use crate::state::AppState;
use chrono::{Duration as ChronoDuration, Utc};
use rand::Rng;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub async fn start(app: AppHandle) {
    let state = app.state::<AppState>();
    if state.autopilot_running.swap(true, Ordering::SeqCst) {
        return; // already running
    }

    let app_for_task = app.clone();
    let handle = tokio::spawn(async move {
        run_loop(app_for_task).await;
    });

    *state.scheduler_handle.lock().await = Some(handle);
    let _ = app.emit("autopilot:status", true);
}

pub async fn stop(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.autopilot_running.store(false, Ordering::SeqCst);
    if let Some(handle) = state.scheduler_handle.lock().await.take() {
        handle.abort();
    }
    let _ = app.emit("autopilot:status", false);
}

async fn run_loop(app: AppHandle) {
    let state = app.state::<AppState>();
    loop {
        if !state.autopilot_running.load(Ordering::SeqCst) {
            return;
        }

        if let Err(e) = run_cycle(&app).await {
            let _ = log_activity(&state.db, "error", &format!("Autopilot cycle failed: {e}")).await;
            let _ = app.emit("autopilot:activity", format!("Ошибка цикла автопилота: {e}"));
        }

        let prefs = prefs::load(&state.db).await.unwrap_or_default();
        let interval = Duration::from_secs((prefs.poll_interval_minutes.max(1) as u64) * 60);

        // Sleep in small increments so stop() takes effect promptly instead of
        // waiting out a possibly long poll interval.
        let mut waited = Duration::ZERO;
        while waited < interval {
            if !state.autopilot_running.load(Ordering::SeqCst) {
                return;
            }
            let step = Duration::from_secs(5).min(interval - waited);
            tokio::time::sleep(step).await;
            waited += step;
        }
    }
}

async fn run_cycle(app: &AppHandle) -> anyhow::Result<()> {
    let state = app.state::<AppState>();
    let prefs = prefs::load(&state.db).await?;

    let since = (Utc::now() - ChronoDuration::hours(24)).to_rfc3339();
    let applied_today = queries::count_applications_since(&state.db, &since).await?;
    if applied_today >= prefs.max_applications_per_day as i64 {
        let _ = app.emit("autopilot:activity", "Достигнут дневной лимит откликов — пропускаю цикл".to_string());
        return Ok(());
    }
    let mut budget = prefs.max_applications_per_day as i64 - applied_today;

    let resume_text = get_setting(&state.db, "resume_text").await?.unwrap_or_default();
    if resume_text.trim().is_empty() {
        let _ = app.emit(
            "autopilot:activity",
            "Резюме не заполнено — заполните его на странице Resume".to_string(),
        );
        return Ok(());
    }

    if prefs.hh_enabled {
        match hh::ensure_valid_access_token(&state.http).await {
            Ok(token) => {
                budget = process_hh(app, &state, &prefs, &resume_text, &token, budget).await?;
            }
            Err(_) => {
                let _ = app.emit("autopilot:activity", "hh.ru не подключён — пропускаю".to_string());
            }
        }
    }

    if prefs.habr_enabled && budget > 0 {
        match habr::is_logged_in(app).await {
            Ok(true) => {
                process_habr(app, &state, &prefs, &resume_text, budget).await?;
            }
            _ => {
                let _ = app.emit("autopilot:activity", "Habr не авторизован — пропускаю".to_string());
            }
        }
    }

    Ok(())
}

async fn process_hh(
    app: &AppHandle,
    state: &tauri::State<'_, AppState>,
    prefs: &SearchPrefs,
    resume_text: &str,
    token: &str,
    mut budget: i64,
) -> anyhow::Result<i64> {
    let params = hh::api::SearchParams {
        text: prefs.keywords.clone(),
        area: prefs.hh_area.clone(),
        salary: prefs.hh_salary_floor,
        experience: prefs.hh_experience.clone(),
        employment: prefs.hh_employment.clone(),
        schedule: prefs.hh_schedule.clone(),
        per_page: 50,
        page: 0,
    };
    let result = hh::api::search_vacancies(&state.http, token, &params).await?;

    let resumes = hh::api::get_my_resumes(&state.http, token).await?;
    let resume_id = match resumes.items.first() {
        Some(r) => r.id.clone(),
        None => {
            let _ = app.emit("autopilot:activity", "На hh.ru нет резюме для отклика".to_string());
            return Ok(budget);
        }
    };

    let ai_config = ai::build_active_config(&state.db).await?;

    for v in result.items {
        if budget <= 0 {
            break;
        }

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
            company: v.employer.clone().and_then(|e| e.name),
            url: v.alternate_url.clone(),
            description: Some(description.clone()),
            salary: v.salary.clone().map(|s| s.to_string()),
            scraped_at: now_iso(),
        };
        queries::upsert_job(&state.db, &job).await?;

        if queries::has_application_for_job(&state.db, &job.id).await? {
            continue;
        }

        let letter = match ai_config
            .generate_cover_letter(&state.http, resume_text, &job.title, job.company.as_deref().unwrap_or(""), &description)
            .await
        {
            Ok(l) => l,
            Err(e) => {
                let _ = app.emit("autopilot:activity", format!("Ошибка генерации письма для {}: {e}", job.title));
                continue;
            }
        };

        if letter.match_score < prefs.match_threshold {
            let mut skipped = queries::new_application(&job.id, "skipped_low_score");
            skipped.match_score = Some(letter.match_score as i64);
            queries::insert_application(&state.db, &skipped).await?;
            let _ = app.emit("autopilot:activity", format!("Пропущено (score {}): {}", letter.match_score, job.title));
            continue;
        }

        let mut application = queries::new_application(&job.id, "applied");
        application.cover_letter = Some(letter.cover_letter.clone());
        application.match_score = Some(letter.match_score as i64);

        match hh::api::apply_to_vacancy(&state.http, token, &job.external_id, &resume_id, &letter.cover_letter).await {
            Ok(()) => {
                application.applied_at = Some(now_iso());
                budget -= 1;
                let _ = app.emit(
                    "autopilot:activity",
                    format!("Отклик отправлен (hh.ru, score {}): {}", letter.match_score, job.title),
                );
            }
            Err(e) => {
                application.status = "failed".to_string();
                application.error = Some(e.to_string());
                let _ = app.emit("autopilot:activity", format!("Не удалось откликнуться (hh.ru): {} — {e}", job.title));
            }
        }

        queries::insert_application(&state.db, &application).await?;
        log_activity(&state.db, "info", &format!("hh.ru {}: {}", job.title, application.status)).await?;

        sleep_random_delay().await;
    }

    Ok(budget)
}

async fn process_habr(
    app: &AppHandle,
    state: &tauri::State<'_, AppState>,
    prefs: &SearchPrefs,
    resume_text: &str,
    mut budget: i64,
) -> anyhow::Result<i64> {
    let listing = habr::scrape_listing(app, &prefs.keywords).await?;
    let ai_config = ai::build_active_config(&state.db).await?;

    for v in listing {
        if budget <= 0 {
            break;
        }
        if prefs.text_is_blacklisted(&v.title) {
            continue;
        }

        let job_id = format!("habr:{}", v.id);
        let existing = queries::get_job_by_source_external_id(&state.db, "habr", &v.id).await?;

        if let Some(existing_job) = &existing {
            if queries::has_application_for_job(&state.db, &existing_job.id).await? {
                continue;
            }
        }

        let description = match &existing {
            Some(j) => j.description.clone().unwrap_or_default(),
            None => habr::scrape_description(app, &v.url).await.unwrap_or_default(),
        };
        if prefs.text_is_blacklisted(&description) {
            continue;
        }

        let job = Job {
            id: job_id.clone(),
            source: "habr".to_string(),
            external_id: v.id.clone(),
            title: v.title.clone(),
            company: v.company.clone(),
            url: v.url.clone(),
            description: Some(description.clone()),
            salary: v.salary.clone(),
            scraped_at: now_iso(),
        };
        queries::upsert_job(&state.db, &job).await?;

        let letter = match ai_config
            .generate_cover_letter(&state.http, resume_text, &job.title, job.company.as_deref().unwrap_or(""), &description)
            .await
        {
            Ok(l) => l,
            Err(e) => {
                let _ = app.emit("autopilot:activity", format!("Ошибка генерации письма для {}: {e}", job.title));
                continue;
            }
        };

        if letter.match_score < prefs.match_threshold {
            let mut skipped = queries::new_application(&job.id, "skipped_low_score");
            skipped.match_score = Some(letter.match_score as i64);
            queries::insert_application(&state.db, &skipped).await?;
            let _ = app.emit("autopilot:activity", format!("Пропущено (score {}): {}", letter.match_score, job.title));
            continue;
        }

        let mut application = queries::new_application(&job.id, "applied");
        application.cover_letter = Some(letter.cover_letter.clone());
        application.match_score = Some(letter.match_score as i64);

        match habr::apply_to_vacancy(app, &job.url, &letter.cover_letter).await {
            Ok(r) if r.success => {
                application.applied_at = Some(now_iso());
                budget -= 1;
                let _ = app.emit(
                    "autopilot:activity",
                    format!("Отклик отправлен (Habr, score {}): {}", letter.match_score, job.title),
                );
            }
            Ok(r) => {
                application.status = "needs_manual_review".to_string();
                application.error = Some(r.message);
                let _ = app.emit("autopilot:activity", format!("Требует проверки вручную (Habr): {}", job.title));
            }
            Err(e) => {
                application.status = "failed".to_string();
                application.error = Some(e.to_string());
                let _ = app.emit("autopilot:activity", format!("Не удалось откликнуться (Habr): {} — {e}", job.title));
            }
        }

        queries::insert_application(&state.db, &application).await?;
        log_activity(&state.db, "info", &format!("Habr {}: {}", job.title, application.status)).await?;

        sleep_random_delay().await;
    }

    habr::webview::hide_window(app).await.ok();
    Ok(budget)
}

async fn sleep_random_delay() {
    let secs = rand::thread_rng().gen_range(20..60);
    tokio::time::sleep(Duration::from_secs(secs)).await;
}
