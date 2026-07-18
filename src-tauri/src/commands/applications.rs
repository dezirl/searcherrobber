use crate::db::models::ActivityLogEntry;
use crate::db::models::ApplicationWithJob;
use crate::db::queries;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_applications(state: State<'_, AppState>) -> Result<Vec<ApplicationWithJob>, String> {
    queries::list_applications_with_jobs(&state.db).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_activity_log(state: State<'_, AppState>, limit: Option<i64>) -> Result<Vec<ActivityLogEntry>, String> {
    queries::list_activity_log(&state.db, limit.unwrap_or(200))
        .await
        .map_err(|e| e.to_string())
}
