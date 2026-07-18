use crate::db::models::{get_setting, set_setting};
use crate::state::AppState;
use tauri::State;

const RESUME_TEXT_KEY: &str = "resume_text";

#[tauri::command]
pub async fn get_resume_text(state: State<'_, AppState>) -> Result<String, String> {
    get_setting(&state.db, RESUME_TEXT_KEY)
        .await
        .map_err(|e| e.to_string())
        .map(|v| v.unwrap_or_default())
}

#[tauri::command]
pub async fn save_resume_text(state: State<'_, AppState>, text: String) -> Result<(), String> {
    set_setting(&state.db, RESUME_TEXT_KEY, &text).await.map_err(|e| e.to_string())
}
