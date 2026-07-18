use crate::ai::{self, prompts::GeneratedLetter, AiSettingsInput, AiSettingsView};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_ai_settings(state: State<'_, AppState>) -> Result<AiSettingsView, String> {
    ai::load_settings_view(&state.db).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_ai_settings(state: State<'_, AppState>, input: AiSettingsInput) -> Result<(), String> {
    ai::save_settings(&state.db, &input).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_ai_generation(
    state: State<'_, AppState>,
    resume_text: String,
    vacancy_title: String,
    company: String,
    vacancy_text: String,
) -> Result<GeneratedLetter, String> {
    let config = ai::build_active_config(&state.db).await.map_err(|e| e.to_string())?;
    config
        .generate_cover_letter(&state.http, &resume_text, &vacancy_title, &company, &vacancy_text)
        .await
        .map_err(|e| e.to_string())
}
