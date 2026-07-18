use crate::hh::{self, HhStatusView};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn hh_get_status(state: State<'_, AppState>) -> Result<HhStatusView, String> {
    Ok(hh::status(&state.http).await)
}

#[tauri::command]
pub async fn hh_save_client_credentials(client_id: String, client_secret: String) -> Result<(), String> {
    hh::save_client_credentials(&client_id, &client_secret).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn hh_connect(state: State<'_, AppState>) -> Result<HhStatusView, String> {
    let (client_id, client_secret) = hh::load_client_credentials()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "hh.ru client id/secret not set yet".to_string())?;

    hh::connect(&state.http, &client_id, &client_secret)
        .await
        .map_err(|e| e.to_string())?;

    Ok(hh::status(&state.http).await)
}

#[tauri::command]
pub async fn hh_disconnect() -> Result<(), String> {
    hh::disconnect().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn hh_import_first_resume(state: State<'_, AppState>) -> Result<String, String> {
    let token = hh::ensure_valid_access_token(&state.http).await.map_err(|e| e.to_string())?;
    let resumes = hh::api::get_my_resumes(&state.http, &token).await.map_err(|e| e.to_string())?;
    let first = resumes
        .items
        .first()
        .ok_or_else(|| "No resumes found on your hh.ru account".to_string())?;
    hh::api::get_resume_as_text(&state.http, &token, &first.id)
        .await
        .map_err(|e| e.to_string())
}
