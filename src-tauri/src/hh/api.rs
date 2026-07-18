use super::API_BASE;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhVacancy {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub employer: Option<HhEmployer>,
    pub alternate_url: String,
    #[serde(default)]
    pub snippet: Option<HhSnippet>,
    #[serde(default)]
    pub salary: Option<serde_json::Value>,
    #[serde(default)]
    pub has_test: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhEmployer {
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhSnippet {
    #[serde(default)]
    pub requirement: Option<String>,
    #[serde(default)]
    pub responsibility: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhVacancySearchResponse {
    #[serde(default)]
    pub items: Vec<HhVacancy>,
    #[serde(default)]
    pub found: i64,
    #[serde(default)]
    pub pages: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhResume {
    pub id: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhResumeListResponse {
    #[serde(default)]
    pub items: Vec<HhResume>,
}

#[derive(Debug, Clone, Default)]
pub struct SearchParams {
    pub text: String,
    pub area: Option<String>,
    pub salary: Option<i64>,
    pub experience: Option<String>,
    pub employment: Option<String>,
    pub schedule: Option<String>,
    pub per_page: u32,
    pub page: u32,
}

pub async fn search_vacancies(
    http: &reqwest::Client,
    access_token: &str,
    params: &SearchParams,
) -> anyhow::Result<HhVacancySearchResponse> {
    let mut query: Vec<(&str, String)> = vec![
        ("text", params.text.clone()),
        ("per_page", params.per_page.to_string()),
        ("page", params.page.to_string()),
    ];
    if let Some(area) = &params.area {
        query.push(("area", area.clone()));
    }
    if let Some(salary) = params.salary {
        query.push(("salary", salary.to_string()));
    }
    if let Some(experience) = &params.experience {
        query.push(("experience", experience.clone()));
    }
    if let Some(employment) = &params.employment {
        query.push(("employment", employment.clone()));
    }
    if let Some(schedule) = &params.schedule {
        query.push(("schedule", schedule.clone()));
    }

    let resp = http
        .get(format!("{API_BASE}/vacancies"))
        .bearer_auth(access_token)
        .query(&query)
        .send()
        .await?;

    handle_response(resp).await
}

pub async fn get_my_resumes(http: &reqwest::Client, access_token: &str) -> anyhow::Result<HhResumeListResponse> {
    let resp = http
        .get(format!("{API_BASE}/resumes/mine"))
        .bearer_auth(access_token)
        .send()
        .await?;
    handle_response(resp).await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhMe {
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
}

pub async fn get_me(http: &reqwest::Client, access_token: &str) -> anyhow::Result<HhMe> {
    let resp = http
        .get(format!("{API_BASE}/me"))
        .bearer_auth(access_token)
        .send()
        .await?;
    handle_response(resp).await
}

/// Откликнуться на вакансию: POST /negotiations (multipart/form-data).
/// This write endpoint isn't listed in hh.ru's public OpenAPI schema (only
/// referenced from their prose docs), so treat any non-2xx response as a hard
/// stop rather than retrying blindly — hh.ru actively rate-limits/blocks
/// automated responses.
pub async fn apply_to_vacancy(
    http: &reqwest::Client,
    access_token: &str,
    vacancy_id: &str,
    resume_id: &str,
    message: &str,
) -> anyhow::Result<()> {
    let form = reqwest::multipart::Form::new()
        .text("vacancy_id", vacancy_id.to_string())
        .text("resume_id", resume_id.to_string())
        .text("message", message.to_string());

    let resp = http
        .post(format!("{API_BASE}/negotiations"))
        .bearer_auth(access_token)
        .multipart(form)
        .send()
        .await?;

    let status = resp.status();
    if status.is_success() {
        return Ok(());
    }
    let text = resp.text().await.unwrap_or_default();
    anyhow::bail!("hh.ru apply failed ({status}): {text}");
}

/// Fetches a resume's full detail and flattens the useful text fields into a
/// plain-text block suitable as a starting point for the AI prompt / cover
/// letter generation (the full hh.ru resume schema is large and mostly
/// irrelevant for that purpose).
pub async fn get_resume_as_text(http: &reqwest::Client, access_token: &str, resume_id: &str) -> anyhow::Result<String> {
    let resp = http
        .get(format!("{API_BASE}/resumes/{resume_id}"))
        .bearer_auth(access_token)
        .send()
        .await?;
    let value: serde_json::Value = handle_response(resp).await?;

    let mut out = String::new();
    let push_str = |out: &mut String, label: &str, v: &serde_json::Value| {
        if let Some(s) = v.as_str() {
            if !s.trim().is_empty() {
                out.push_str(&format!("{label}: {s}\n"));
            }
        }
    };

    push_str(&mut out, "Должность", &value["title"]);
    push_str(&mut out, "О себе", &value["skills"]);

    if let Some(salary) = value.get("salary").and_then(|s| s.get("amount")).and_then(|a| a.as_i64()) {
        out.push_str(&format!("Ожидаемая зарплата: {salary}\n"));
    }

    if let Some(skill_set) = value.get("skill_set").and_then(|v| v.as_array()) {
        let skills: Vec<String> = skill_set.iter().filter_map(|s| s.as_str().map(String::from)).collect();
        if !skills.is_empty() {
            out.push_str(&format!("Навыки: {}\n", skills.join(", ")));
        }
    }

    if let Some(experience) = value.get("experience").and_then(|v| v.as_array()) {
        out.push_str("\nОпыт работы:\n");
        for job in experience {
            let company = job.get("company").and_then(|v| v.as_str()).unwrap_or("");
            let position = job.get("position").and_then(|v| v.as_str()).unwrap_or("");
            let description = job.get("description").and_then(|v| v.as_str()).unwrap_or("");
            out.push_str(&format!("- {position} @ {company}: {description}\n"));
        }
    }

    Ok(out)
}

async fn handle_response<T: serde::de::DeserializeOwned>(resp: reqwest::Response) -> anyhow::Result<T> {
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        anyhow::bail!("hh.ru API returned {status}: {text}");
    }
    serde_json::from_str(&text).map_err(|e| anyhow::anyhow!("failed to parse hh.ru response: {e}. raw: {text}"))
}
