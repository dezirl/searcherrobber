use crate::prefs::{self, SearchPrefs};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_search_prefs(state: State<'_, AppState>) -> Result<SearchPrefs, String> {
    prefs::load(&state.db).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_search_prefs(state: State<'_, AppState>, prefs: SearchPrefs) -> Result<(), String> {
    prefs::save(&state.db, &prefs).await.map_err(|e| e.to_string())
}
