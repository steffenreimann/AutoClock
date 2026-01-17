mod database;
pub mod tracker;

// Re-export init_media_early for use in main.rs
pub use tracker::media::init_media_early;

use database::Database;
use database::schema::*;
use tracker::TrackerState;
use std::sync::Arc;
use tauri::{Manager, State};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_autostart::ManagerExt;
use tokio::task::spawn_blocking;


// App state
pub struct AppState {
    pub db: Arc<Database>,
    pub tracker: Arc<TrackerState>,
}

// Tauri Commands
#[tauri::command]
async fn get_current_activity(state: State<'_, AppState>) -> Result<Option<CurrentActivity>, String> {
    log::trace!("[Command] get_current_activity called");
    let activity = state.tracker.current_activity.read().await;
    Ok(activity.clone())
}

#[tauri::command]
async fn get_today_stats(state: State<'_, AppState>) -> Result<DailyOverview, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_today_stats().map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_timeline(state: State<'_, AppState>, date: String) -> Result<Vec<TimelineEntry>, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_activities_by_date(&date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_categories(state: State<'_, AppState>) -> Result<Vec<Category>, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_all_categories().map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn set_app_category(state: State<'_, AppState>, exe_name: String, category: String) -> Result<(), String> {
    let db = state.db.clone();
    spawn_blocking(move || db.set_app_category(&exe_name, &category).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn toggle_tracking(state: State<'_, AppState>) -> Result<bool, String> {
    let mut is_tracking = state.tracker.is_tracking.write().await;
    *is_tracking = !*is_tracking;
    Ok(*is_tracking)
}

#[tauri::command]
async fn get_tracking_status(state: State<'_, AppState>) -> Result<bool, String> {
    let is_tracking = state.tracker.is_tracking.read().await;
    Ok(*is_tracking)
}

#[tauri::command]
async fn get_stats_for_period(state: State<'_, AppState>, start_date: String, end_date: String) -> Result<Vec<DailyStat>, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_stats_for_period(&start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_browser_history(state: State<'_, AppState>, start_date: String, end_date: String) -> Result<Vec<BrowserHistoryEntry>, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_browser_history(&start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_browser_stats(state: State<'_, AppState>, start_date: String, end_date: String) -> Result<BrowserStats, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_browser_stats(&start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_media_history(state: State<'_, AppState>, start_date: String, end_date: String) -> Result<Vec<MediaHistoryEntry>, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_media_history(&start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_media_stats(state: State<'_, AppState>, start_date: String, end_date: String) -> Result<MediaStats, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_media_stats(&start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_visible_activities(state: State<'_, AppState>) -> Result<Vec<VisibleActivity>, String> {
    let activities = state.tracker.visible_activities.read().await;
    Ok(activities.clone())
}

#[tauri::command]
async fn get_active_media_sessions() -> Result<Vec<tracker::media::ActiveMediaSession>, String> {
    spawn_blocking(|| tracker::media::get_all_media_sessions())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn control_media_session(session_id: String, action: String) -> Result<(), String> {
    spawn_blocking(move || tracker::media::control_media(&session_id, &action))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_app_detail_stats(state: State<'_, AppState>, app_name: String, start_date: String, end_date: String) -> Result<database::schema::AppDetailStats, String> {
    let db = state.db.clone();
    spawn_blocking(move || db.get_app_detail_stats(&app_name, &start_date, &end_date).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

// Autostart commands
#[tauri::command]
async fn enable_autostart(app: tauri::AppHandle) -> Result<(), String> {
    let autostart_manager = app.autolaunch();
    autostart_manager.enable().map_err(|e| e.to_string())
}

#[tauri::command]
async fn disable_autostart(app: tauri::AppHandle) -> Result<(), String> {
    let autostart_manager = app.autolaunch();
    autostart_manager.disable().map_err(|e| e.to_string())
}

#[tauri::command]
async fn is_autostart_enabled(app: tauri::AppHandle) -> Result<bool, String> {
    let autostart_manager = app.autolaunch();
    autostart_manager.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
async fn open_url(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_shell::ShellExt;
    app.shell().open(&url, None).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .setup(|app| {
            // Setup logging - always enable in debug builds with file target
            if cfg!(debug_assertions) {
                use tauri_plugin_log::{Target, TargetKind};
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Debug)
                        .targets([
                            Target::new(TargetKind::Stdout),
                            Target::new(TargetKind::LogDir { file_name: Some("autoclock.log".to_string()) }),
                        ])
                        .build(),
                )?;
            }

            // Initialize database
            let app_data_dir = app.path().app_data_dir().expect("Failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data dir");
            let db_path = app_data_dir.join("autoclock.db");
            
            let db = Arc::new(
                Database::new(db_path).expect("Failed to initialize database")
            );
            
            let tracker_state = Arc::new(TrackerState::new());
            
            // Store state
            let state = AppState {
                db: db.clone(),
                tracker: tracker_state.clone(),
            };
            app.manage(state);

            // Start tracking loop in background
            let db_clone = db.clone();
            let tracker_clone = tracker_state.clone();
            tauri::async_runtime::spawn(async move {
                tracker::start_tracking_loop(db_clone, tracker_clone).await;
            });

            // Setup system tray
            #[cfg(desktop)]
            {
                use tauri::tray::{TrayIconBuilder, MouseButton, MouseButtonState};
                use tauri::menu::{Menu, MenuItem};
                
                let show = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
                let pause = MenuItem::with_id(app, "pause", "Pause Tracking", true, None::<&str>)?;
                let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
                
                let menu = Menu::with_items(app, &[&show, &pause, &quit])?;
                
                let _tray = TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_menu_event(|app, event| {
                        match event.id.as_ref() {
                            "show" => {
                                if let Some(window) = app.get_webview_window("main") {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                }
                            }
                            "pause" => {
                                // Toggle tracking - handled via command
                            }
                            "quit" => {
                                app.exit(0);
                            }
                            _ => {}
                        }
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let tauri::tray::TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                            let app = tray.app_handle();
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            // Hide window to tray instead of closing
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().unwrap();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_current_activity,
            get_visible_activities,
            get_today_stats,
            get_timeline,
            get_categories,
            set_app_category,
            toggle_tracking,
            get_tracking_status,
            get_stats_for_period,
            get_browser_history,
            get_browser_stats,
            get_media_history,
            get_media_stats,
            get_active_media_sessions,
            control_media_session,
            get_app_detail_stats,
            enable_autostart,
            disable_autostart,
            is_autostart_enabled,
            open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
