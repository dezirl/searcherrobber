use super::models::{now_iso, ActivityLogEntry, Application, ApplicationWithJob, Job};
use sqlx::SqlitePool;

pub async fn upsert_job(db: &SqlitePool, job: &Job) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO jobs (id, source, external_id, title, company, url, description, salary, scraped_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(source, external_id) DO UPDATE SET
            title = excluded.title,
            company = excluded.company,
            url = excluded.url,
            description = excluded.description,
            salary = excluded.salary,
            scraped_at = excluded.scraped_at",
    )
    .bind(&job.id)
    .bind(&job.source)
    .bind(&job.external_id)
    .bind(&job.title)
    .bind(&job.company)
    .bind(&job.url)
    .bind(&job.description)
    .bind(&job.salary)
    .bind(&job.scraped_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_job_by_source_external_id(
    db: &SqlitePool,
    source: &str,
    external_id: &str,
) -> anyhow::Result<Option<Job>> {
    let job = sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE source = ? AND external_id = ?")
        .bind(source)
        .bind(external_id)
        .fetch_optional(db)
        .await?;
    Ok(job)
}

pub async fn get_job(db: &SqlitePool, id: &str) -> anyhow::Result<Option<Job>> {
    let job = sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?;
    Ok(job)
}

pub async fn list_jobs(db: &SqlitePool, source: Option<&str>) -> anyhow::Result<Vec<Job>> {
    let jobs = match source {
        Some(s) => {
            sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE source = ? ORDER BY scraped_at DESC LIMIT 500")
                .bind(s)
                .fetch_all(db)
                .await?
        }
        None => {
            sqlx::query_as::<_, Job>("SELECT * FROM jobs ORDER BY scraped_at DESC LIMIT 500")
                .fetch_all(db)
                .await?
        }
    };
    Ok(jobs)
}

pub async fn has_application_for_job(db: &SqlitePool, job_id: &str) -> anyhow::Result<bool> {
    let row: Option<(i64,)> = sqlx::query_as("SELECT 1 FROM applications WHERE job_id = ? LIMIT 1")
        .bind(job_id)
        .fetch_optional(db)
        .await?;
    Ok(row.is_some())
}

pub async fn count_applications_since(db: &SqlitePool, since_iso: &str) -> anyhow::Result<i64> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM applications WHERE status = 'applied' AND created_at >= ?",
    )
    .bind(since_iso)
    .fetch_one(db)
    .await?;
    Ok(row.0)
}

pub async fn insert_application(db: &SqlitePool, app: &Application) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO applications (id, job_id, status, cover_letter, match_score, applied_at, error, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&app.id)
    .bind(&app.job_id)
    .bind(&app.status)
    .bind(&app.cover_letter)
    .bind(app.match_score)
    .bind(&app.applied_at)
    .bind(&app.error)
    .bind(&app.created_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn list_applications_with_jobs(db: &SqlitePool) -> anyhow::Result<Vec<ApplicationWithJob>> {
    let rows = sqlx::query_as::<_, ApplicationWithJob>(
        "SELECT a.id, a.job_id, a.status, a.cover_letter, a.match_score, a.applied_at, a.error, a.created_at,
                j.title, j.company, j.url, j.source
         FROM applications a
         JOIN jobs j ON j.id = a.job_id
         ORDER BY a.created_at DESC
         LIMIT 500",
    )
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn list_activity_log(db: &SqlitePool, limit: i64) -> anyhow::Result<Vec<ActivityLogEntry>> {
    let rows = sqlx::query_as::<_, ActivityLogEntry>(
        "SELECT * FROM activity_log ORDER BY ts DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub fn new_application(job_id: &str, status: &str) -> Application {
    Application {
        id: uuid::Uuid::new_v4().to_string(),
        job_id: job_id.to_string(),
        status: status.to_string(),
        cover_letter: None,
        match_score: None,
        applied_at: None,
        error: None,
        created_at: now_iso(),
    }
}
