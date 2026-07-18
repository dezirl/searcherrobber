mod ai;
mod commands;
mod db;
mod habr;
mod hh;
mod prefs;
mod scheduler;
mod secrets;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            // The app also owns a hidden "habr" webview window (used to script
            // career.habr.com), so closing just the main window wouldn't be
            // "the last window" and the process would linger in the
            // background. Force a full process exit when the main window closes.
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    window.app_handle().exit(0);
                }
            }
        })
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("app data dir");
            let db = tauri::async_runtime::block_on(db::init_pool(&app_data_dir))
                .expect("failed to initialize local database");
            app.manage(AppState::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_search_prefs,
            commands::settings::save_search_prefs,
            commands::ai::get_ai_settings,
            commands::ai::save_ai_settings,
            commands::ai::test_ai_generation,
            commands::hh::hh_get_status,
            commands::hh::hh_save_client_credentials,
            commands::hh::hh_connect,
            commands::hh::hh_disconnect,
            commands::hh::hh_import_first_resume,
            commands::habr::habr_open_login,
            commands::habr::habr_get_status,
            commands::habr::habr_search_now,
            commands::habr::apply_to_job_habr,
            commands::jobs::hh_search_now,
            commands::jobs::list_jobs,
            commands::jobs::generate_cover_letter_for_job,
            commands::jobs::apply_to_job_hh,
            commands::resume::get_resume_text,
            commands::resume::save_resume_text,
            commands::applications::list_applications,
            commands::applications::list_activity_log,
            commands::scheduler::start_autopilot,
            commands::scheduler::stop_autopilot,
            commands::scheduler::get_autopilot_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
