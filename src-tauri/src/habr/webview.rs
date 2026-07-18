use super::bridge::eval_and_collect;
use super::scripts;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const WINDOW_LABEL: &str = "habr";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabrVacancy {
    pub id: String,
    pub title: String,
    pub url: String,
    pub company: Option<String>,
    pub salary: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyResult {
    pub success: bool,
    #[serde(rename = "needsReview")]
    pub needs_review: bool,
    pub message: String,
}

/// Gets the shared Habr webview window, creating it (hidden) if it doesn't
/// exist yet. Every window in this app shares the same WebView2 user-data
/// folder, so a session established here persists across app restarts and is
/// visible to any other window we create later.
fn get_or_create_window(app: &AppHandle) -> anyhow::Result<WebviewWindow> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        return Ok(window);
    }
    let window = WebviewWindowBuilder::new(
        app,
        WINDOW_LABEL,
        WebviewUrl::External("https://career.habr.com/".parse()?),
    )
    .title("Habr Career — вход")
    .visible(false)
    .inner_size(900.0, 800.0)
    .build()?;
    Ok(window)
}

async fn navigate_and_wait(window: &WebviewWindow, url: &str) -> anyhow::Result<()> {
    window.navigate(url.parse()?)?;
    // No reliable Rust-side "page load complete" hook for arbitrary external
    // navigation, so we give the SPA a moment to hydrate before scripting it.
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    Ok(())
}

pub fn open_login_window(app: &AppHandle) -> anyhow::Result<()> {
    let window = get_or_create_window(app)?;
    window.navigate("https://career.habr.com/users/auth/tmid".parse()?)?;
    window.show()?;
    window.set_focus()?;
    Ok(())
}

pub async fn is_logged_in(app: &AppHandle) -> anyhow::Result<bool> {
    let window = get_or_create_window(app)?;
    navigate_and_wait(&window, "https://career.habr.com/vacancies").await?;
    let value = eval_and_collect(&window, scripts::IS_LOGGED_IN).await?;
    Ok(value.as_bool().unwrap_or(false))
}

pub async fn hide_window(app: &AppHandle) -> anyhow::Result<()> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        window.hide()?;
    }
    Ok(())
}

pub async fn scrape_listing(app: &AppHandle, keywords: &str) -> anyhow::Result<Vec<HabrVacancy>> {
    let window = get_or_create_window(app)?;
    let url = format!(
        "https://career.habr.com/vacancies?q={}&type=all",
        urlencoding_query(keywords)
    );
    navigate_and_wait(&window, &url).await?;
    let value = eval_and_collect(&window, scripts::SCRAPE_LISTING).await?;
    let vacancies: Vec<HabrVacancy> = serde_json::from_value(value)?;
    Ok(vacancies)
}

pub async fn scrape_description(app: &AppHandle, vacancy_url: &str) -> anyhow::Result<String> {
    let window = get_or_create_window(app)?;
    navigate_and_wait(&window, vacancy_url).await?;
    let value = eval_and_collect(&window, scripts::SCRAPE_DESCRIPTION).await?;
    Ok(value.as_str().unwrap_or_default().to_string())
}

pub async fn apply_to_vacancy(app: &AppHandle, vacancy_url: &str, cover_letter: &str) -> anyhow::Result<ApplyResult> {
    let window = get_or_create_window(app)?;
    navigate_and_wait(&window, vacancy_url).await?;

    let cover_letter_json = serde_json::to_string(cover_letter)?;
    let script = scripts::APPLY_TO_VACANCY.replace("%%COVER_LETTER%%", &cover_letter_json);

    let value = eval_and_collect(&window, &script).await?;
    let result: ApplyResult = serde_json::from_value(value)?;
    Ok(result)
}

fn urlencoding_query(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
