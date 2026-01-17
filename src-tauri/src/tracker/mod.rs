pub mod window;
pub mod browser;
pub mod media;

use crate::database::Database;
use crate::database::schema::*;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use chrono::Local;

/// State for tracking currently playing media
#[derive(Clone, Debug)]
pub struct MediaState {
    pub title: String,
    pub artist: Option<String>,
    pub app_name: String,
    pub is_playing: bool,
    pub db_id: Option<i64>,
    pub duration_seconds: i32,
}

impl MediaState {
    /// Check if this represents the same media (same song/video)
    pub fn is_same_media(&self, other_title: &str, other_artist: &Option<String>, other_app: &str) -> bool {
        self.title == other_title && 
        self.artist == *other_artist && 
        self.app_name == other_app
    }
}

pub struct TrackerState {
    pub current_activity: RwLock<Option<CurrentActivity>>,
    pub visible_activities: RwLock<Vec<VisibleActivity>>,
    pub last_activity_id: RwLock<Option<i64>>,
    pub visible_activity_ids: RwLock<HashMap<String, i64>>,
    pub is_tracking: RwLock<bool>,
    pub current_media: RwLock<Option<MediaState>>,
}

impl TrackerState {
    pub fn new() -> Self {
        TrackerState {
            current_activity: RwLock::new(None),
            visible_activities: RwLock::new(Vec::new()),
            last_activity_id: RwLock::new(None),
            visible_activity_ids: RwLock::new(HashMap::new()),
            is_tracking: RwLock::new(true),
            current_media: RwLock::new(None),
        }
    }
}

pub async fn start_tracking_loop(db: Arc<Database>, state: Arc<TrackerState>) {
    use tokio::time::{interval, Duration};
    
    log::info!("▸ Tracker » Starting tracking loop");
    
    // Start media service (event-based)
    let mut media_receiver = media::start_media_service();
    if media_receiver.is_some() {
        log::info!("▸ Tracker » Media service started");
    } else {
        log::warn!("▸ Tracker » Media service not available");
    }
    
    let mut ticker = interval(Duration::from_secs(1));
    let mut tick_count: u64 = 0;
    
    loop {
        ticker.tick().await;
        tick_count += 1;
        
        log::debug!("▸ Tracker » Tick #{} start", tick_count);
        
        let is_tracking = *state.is_tracking.read().await;
        if !is_tracking {
            log::debug!("▸ Tracker » Tracking paused, skipping");
            continue;
        }
        
        // Get foreground window (the active one)
        let foreground = window::get_foreground_window();
        let foreground_hwnd = foreground.as_ref().map(|w| w.hwnd);
        
        if let Some(ref w) = foreground {
            log::debug!("▸ Tracker » Foreground: {} - {}", w.app_name, &w.window_title[..w.window_title.len().min(50)]);
        }
        
        // Track foreground window as "aktiv"
        if let Some(window_info) = foreground {
            track_foreground_window(&db, &state, window_info).await;
        }
        log::debug!("▸ Tracker » Tick #{} - foreground done", tick_count);
        
        // Get all truly visible windows (not occluded) and track background ones as "sichtbar"
        let visible_windows = window::get_all_visible_windows();
        log::debug!("▸ Tracker » Tick #{} - got {} visible windows", tick_count, visible_windows.len());
        track_visible_windows(&db, &state, visible_windows, foreground_hwnd).await;
        log::debug!("▸ Tracker » Tick #{} - visible done", tick_count);
        
        // Process media events (event-based instead of polling)
        if let Some(ref mut receiver) = media_receiver {
            process_media_events(receiver, &db, &state).await;
        }
        
        // Increment duration for currently playing media
        increment_media_duration(&db, &state).await;
        
        log::debug!("▸ Tracker » Tick #{} complete", tick_count);
    }
}

/// Process media events from the media service
async fn process_media_events(
    receiver: &mut media::MediaEventReceiver, 
    db: &Arc<Database>, 
    state: &Arc<TrackerState>
) {
    // Process all pending events
    while let Some(event) = receiver.try_recv() {
        match event {
            media::MediaEvent::InitialState(Some(info)) => {
                log::info!("♫ Media » Initial: {} - {:?} (playing: {})", 
                    info.title, info.artist, info.is_playing);
                if info.is_playing {
                    start_media_tracking(db, state, info).await;
                }
            }
            media::MediaEvent::InitialState(None) => {
                log::debug!("♫ Media » Initial: No media playing");
            }
            media::MediaEvent::Started(info) => {
                log::info!("♫ Media » Started: {} - {:?}", info.title, info.artist);
                start_media_tracking(db, state, info).await;
            }
            media::MediaEvent::Paused(info) => {
                log::info!("♫ Media » Paused: {} - {:?}", info.title, info.artist);
                pause_media_tracking(db, state).await;
            }
            media::MediaEvent::Resumed(info) => {
                log::info!("♫ Media » Resumed: {} - {:?}", info.title, info.artist);
                resume_media_tracking(state).await;
            }
            media::MediaEvent::TrackChanged(info) => {
                log::info!("♫ Media » Track changed: {} - {:?}", info.title, info.artist);
                change_media_track(db, state, info).await;
            }
            media::MediaEvent::Stopped => {
                log::info!("♫ Media » Stopped");
                stop_media_tracking(db, state).await;
            }
        }
    }
}

/// Start tracking a new media item
async fn start_media_tracking(db: &Arc<Database>, state: &Arc<TrackerState>, info: MediaInfo) {
    // Save any previous media first
    {
        let current = state.current_media.read().await;
        if let Some(ref media_state) = *current {
            if let Some(db_id) = media_state.db_id {
                let _ = db.update_activity_duration(db_id, media_state.duration_seconds);
            }
        }
    }
    
    // Create new entry
    let id = create_media_entry(db, &info).await;
    
    let mut current_media = state.current_media.write().await;
    *current_media = Some(MediaState {
        title: info.title,
        artist: info.artist,
        app_name: info.app_name,
        is_playing: true,
        db_id: id,
        duration_seconds: 0,
    });
}

/// Pause current media tracking
async fn pause_media_tracking(db: &Arc<Database>, state: &Arc<TrackerState>) {
    let mut current_media = state.current_media.write().await;
    if let Some(ref mut media_state) = *current_media {
        media_state.is_playing = false;
        // Save duration on pause
        if let Some(db_id) = media_state.db_id {
            let _ = db.update_activity_duration(db_id, media_state.duration_seconds);
        }
    }
}

/// Resume current media tracking
async fn resume_media_tracking(state: &Arc<TrackerState>) {
    let mut current_media = state.current_media.write().await;
    if let Some(ref mut media_state) = *current_media {
        media_state.is_playing = true;
    }
}

/// Change to a new track
async fn change_media_track(db: &Arc<Database>, state: &Arc<TrackerState>, info: MediaInfo) {
    // Check if it's actually a different track
    let is_same = {
        let current = state.current_media.read().await;
        current.as_ref().map_or(false, |m| 
            m.title == info.title && m.artist == info.artist && m.app_name == info.app_name
        )
    };
    
    if !is_same {
        // Start tracking the new track
        start_media_tracking(db, state, info).await;
    }
}

/// Stop media tracking
async fn stop_media_tracking(db: &Arc<Database>, state: &Arc<TrackerState>) {
    let mut current_media = state.current_media.write().await;
    if let Some(ref media_state) = *current_media {
        if let Some(db_id) = media_state.db_id {
            let _ = db.update_activity_duration(db_id, media_state.duration_seconds);
        }
    }
    *current_media = None;
}

/// Increment duration for currently playing media (called every tick)
async fn increment_media_duration(db: &Arc<Database>, state: &Arc<TrackerState>) {
    let mut current_media = state.current_media.write().await;
    if let Some(ref mut media_state) = *current_media {
        if media_state.is_playing {
            media_state.duration_seconds += 1;
            // Save to DB every 5 seconds
            if media_state.duration_seconds % 5 == 0 {
                if let Some(db_id) = media_state.db_id {
                    let _ = db.update_activity_duration(db_id, media_state.duration_seconds);
                }
            }
        }
    }
}

async fn track_foreground_window(
    db: &Arc<Database>,
    state: &Arc<TrackerState>,
    window_info: window::WindowInfo,
) {
    // STEP 1: Quick check if same activity (minimal lock time)
    let (is_same, _current_duration, prev_id, prev_duration) = {
        let current = state.current_activity.read().await;
        let last_id = state.last_activity_id.read().await;
        
        let is_same = current.as_ref().map_or(false, |c| {
            c.app_name == window_info.app_name && 
            c.window_title == window_info.window_title
        });
        
        let duration = current.as_ref().map(|c| c.duration_seconds).unwrap_or(0);
        let prev_id = *last_id;
        let prev_dur = current.as_ref().map(|c| c.duration_seconds).unwrap_or(0);
        
        (is_same, duration, prev_id, prev_dur)
    }; // Locks released here
    
    if is_same {
        // STEP 2a: Same activity - update duration
        let new_duration = {
            let mut current = state.current_activity.write().await;
            if let Some(ref mut activity) = *current {
                activity.duration_seconds += 1;
                activity.duration_seconds
            } else {
                0
            }
        }; // Lock released
        
        // Update DB outside of lock (every 5 seconds)
        if new_duration % 5 == 0 {
            if let Some(id) = prev_id {
                if let Err(e) = db.update_activity_duration(id, new_duration) {
                    log::error!("▸ Tracker » Failed to update duration for id={}: {}", id, e);
                }
            }
        }
    } else {
        // STEP 2b: New activity
        log::debug!("▸ Tracker » New activity: {}", window_info.app_name);
        
        // Save previous activity duration (outside lock)
        if let Some(id) = prev_id {
            if let Err(e) = db.update_activity_duration(id, prev_duration) {
                log::error!("▸ Tracker » Failed to save previous duration: {}", e);
            }
        }
        
        // Get browser info OUTSIDE of lock (can be slow due to UIAutomation)
        let (domain, url, page_title) = if window_info.is_browser {
            log::debug!("▸ Tracker » Browser detected: {} (hwnd: {})", window_info.app_name, window_info.hwnd);
            let browser_info = browser::get_browser_url(&window_info.window_title);
            let (dom, title) = browser_info
                .as_ref()
                .map(|info| (Some(info.domain.clone()), Some(info.page_title.clone())))
                .unwrap_or((None, None));
            
            // Try to get the actual URL via UI Automation
            // IMPORTANT: This uses blocking COM calls, so run in spawn_blocking with timeout
            let browser_name = browser_info.as_ref().map(|i| i.browser.clone()).unwrap_or_default();
            let hwnd = window_info.hwnd;
            
            use tokio::time::{timeout, Duration};
            let url_future = tokio::task::spawn_blocking(move || {
                browser::get_browser_url_via_uiautomation(hwnd, &browser_name)
            });
            
            // Give URL extraction max 500ms
            let actual_url = match timeout(Duration::from_millis(500), url_future).await {
                Ok(Ok(result)) => result,
                Ok(Err(e)) => {
                    log::debug!("▸ Tracker » URL extraction spawn_blocking failed: {}", e);
                    None
                }
                Err(_) => {
                    log::debug!("▸ Tracker » URL extraction timeout");
                    None
                }
            };
            
            (dom, actual_url, title)
        } else {
            (None, None, None)
        };
        
        // Get category OUTSIDE of lock
        let category = db.get_category_for_app(&window_info.exe_name)
            .unwrap_or_else(|_| "uncategorized".to_string());
        
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        // Create activity entry OUTSIDE of lock
        let new_activity = ActivityLog {
            id: None,
            timestamp: now.clone(),
            app_name: window_info.app_name.clone(),
            window_title: Some(window_info.window_title.clone()),
            exe_path: Some(window_info.exe_path.clone()),
            is_foreground: true,
            is_visible: true,
            duration_seconds: 1,
            domain: domain.clone(),
            url: url.clone(),
            page_title: page_title.clone(),
            media_title: None,
            media_artist: None,
            media_app: None,
            is_playing: false,
            category: category.clone(),
        };
        
        // Insert to DB OUTSIDE of lock
        let new_id = match db.insert_activity(&new_activity) {
            Ok(id) => {
                log::debug!("▸ Tracker » Inserted activity id={} for {}", id, window_info.app_name);
                Some(id)
            }
            Err(e) => {
                log::error!("▸ Tracker » Failed to insert activity: {}", e);
                None
            }
        };
        
        // STEP 3: Update state with minimal lock time
        {
            let mut current = state.current_activity.write().await;
            let mut last_id = state.last_activity_id.write().await;
            
            *last_id = new_id;
            *current = Some(CurrentActivity {
                app_name: window_info.app_name,
                window_title: window_info.window_title,
                exe_path: window_info.exe_path,
                domain,
                page_title: None,
                category,
                started_at: now,
                duration_seconds: 1,
            });
        } // Locks released
    }
}

async fn track_visible_windows(
    db: &Arc<Database>,
    state: &Arc<TrackerState>,
    visible_windows: Vec<window::WindowInfo>,
    foreground_hwnd: Option<isize>,
) {
    // STEP 1: Filter windows (no lock needed)
    let background_windows: Vec<_> = visible_windows
        .into_iter()
        .filter(|w| Some(w.hwnd) != foreground_hwnd)
        .filter(|w| !w.window_title.is_empty())
        .filter(|w| !is_system_window(&w.app_name))
        .filter(|w| !is_system_window_title(&w.window_title))
        .collect();
    
    // STEP 2: Get current visible IDs (quick read)
    let existing_ids: HashMap<String, i64> = {
        let visible_ids = state.visible_activity_ids.read().await;
        visible_ids.clone()
    };
    
    // STEP 3: Process windows OUTSIDE of lock
    let current_keys: std::collections::HashSet<String> = background_windows
        .iter()
        .map(|w| format!("{}:{}", w.exe_path, w.window_title))
        .collect();
    
    // Increment duration for existing windows
    for window in &background_windows {
        let key = format!("{}:{}", window.exe_path, window.window_title);
        if let Some(activity_id) = existing_ids.get(&key) {
            let _ = db.increment_activity_duration(*activity_id, 1);
        }
    }
    
    // Create new entries for new windows (OUTSIDE lock, can be slow)
    let mut new_entries: Vec<(String, i64)> = Vec::new();
    for window in &background_windows {
        let key = format!("{}:{}", window.exe_path, window.window_title);
        if !existing_ids.contains_key(&key) {
            // New visible window - get info and create entry
            // NOTE: Skip slow UIAutomation URL extraction for background windows to keep loop fast
            // Only parse domain/title from window title (fast)
            let (domain, url, page_title) = if window.is_browser {
                let browser_info = browser::get_browser_url(&window.window_title);
                let (dom, title) = browser_info
                    .as_ref()
                    .map(|info| (Some(info.domain.clone()), Some(info.page_title.clone())))
                    .unwrap_or((None, None));
                // Skip get_browser_url_via_uiautomation for background windows - too slow
                (dom, None, title)
            } else {
                (None, None, None)
            };
            
            let category = db.get_category_for_app(&window.exe_name)
                .unwrap_or_else(|_| "uncategorized".to_string());
            
            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            
            let new_activity = ActivityLog {
                id: None,
                timestamp: now,
                app_name: window.app_name.clone(),
                window_title: Some(window.window_title.clone()),
                exe_path: Some(window.exe_path.clone()),
                is_foreground: false,
                is_visible: true,
                duration_seconds: 1,
                domain,
                url,
                page_title,
                media_title: None,
                media_artist: None,
                media_app: None,
                is_playing: false,
                category,
            };
            
            if let Ok(id) = db.insert_activity(&new_activity) {
                new_entries.push((key, id));
            }
        }
    }
    
    // STEP 4: Update state with minimal lock time
    {
        let mut visible_ids = state.visible_activity_ids.write().await;
        
        // Add new entries
        for (key, id) in new_entries {
            visible_ids.insert(key, id);
        }
        
        // Remove old entries
        visible_ids.retain(|k, _| current_keys.contains(k));
    }
    
    // STEP 5: Update frontend state
    let new_visible: Vec<VisibleActivity> = background_windows
        .iter()
        .map(|w| {
            let domain = if w.is_browser {
                browser::get_browser_url(&w.window_title).map(|info| info.domain)
            } else {
                None
            };
            VisibleActivity {
                app_name: w.app_name.clone(),
                window_title: w.window_title.clone(),
                domain,
                is_foreground: false,
            }
        })
        .collect();
    
    {
        let mut visible_activities = state.visible_activities.write().await;
        *visible_activities = new_visible;
    }
}

fn is_system_window(app_name: &str) -> bool {
    // Nur unsichtbare System-Shell-Prozesse filtern
    // NICHT: ApplicationFrameHost (Task Manager, Settings, etc. laufen darüber)
    // NICHT: Terminal, cmd, powershell, explorer (nutzbare Apps)
    let system_apps = [
        // Windows Shell (unsichtbare Hintergrund-Prozesse)
        "SearchHost", "ShellExperienceHost", "StartMenuExperienceHost",
        "TextInputHost", "LockApp", "SearchUI", "Cortana",
        // Echte System-Services (keine UI)
        "SecurityHealthSystray", "ctfmon", "dwm", "csrss", "winlogon", 
        "taskhostw", "sihost", "fontdrvhost", "RuntimeBroker", "dllhost",
        // Windows Widgets & Helper
        "WidgetService", "Widgets", "PhoneExperienceHost",
        // Hintergrund-Services
        "svchost", "services", "lsass", "spoolsv", "SearchIndexer",
        "MsMpEng", "NisSrv", "audiodg",
        // Diese App selbst
        "autoclock",
    ];
    system_apps.iter().any(|&s| app_name.eq_ignore_ascii_case(s))
}

fn is_system_window_title(title: &str) -> bool {
    // Nur unsichtbare System-Fenster filtern
    let system_titles = [
        "Program Manager", "Windows Input Experience", "Microsoft Text Input Application",
        "MSCTFIME UI", "Default IME", "Windows Shell Experience Host",
    ];
    system_titles.iter().any(|&s| title.eq_ignore_ascii_case(s))
}



/// Create a new media activity entry in the database
async fn create_media_entry(db: &Arc<Database>, media_info: &MediaInfo) -> Option<i64> {
    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    
    let activity = ActivityLog {
        id: None,
        timestamp: now,
        app_name: media_info.app_name.clone(),
        window_title: Some(format!("{} - {:?}", media_info.title, media_info.artist)),
        exe_path: None,
        is_foreground: false,  // Media runs in background
        is_visible: false,
        duration_seconds: 1,
        domain: None,
        url: None,
        page_title: None,
        media_title: Some(media_info.title.clone()),
        media_artist: media_info.artist.clone(),
        media_app: Some(media_info.app_name.clone()),
        is_playing: true,
        category: "media".to_string(),
    };
    
    db.insert_activity(&activity).ok()
}
