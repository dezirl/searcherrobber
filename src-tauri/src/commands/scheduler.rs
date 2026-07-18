use crate::scheduler;
use crate::state::AppState;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn start_autopilot(app: AppHandle) -> Result<(), String> {
    scheduler::start(app).await;
    Ok(())
}

#[tauri::command]
pub async fn stop_autopilot(app: AppHandle) -> Result<(), String> {
    scheduler::stop(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn get_autopilot_status(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.autopilot_running.load(Ordering::SeqCst))
}
