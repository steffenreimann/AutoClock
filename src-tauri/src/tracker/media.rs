use crate::database::schema::MediaInfo;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use std::process::{Command, Stdio};
use std::path::PathBuf;

/// Active media session with control capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveMediaSession {
    pub id: String,
    pub app_name: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub is_playing: bool,
}

/// Media event types sent from the media service
#[derive(Debug, Clone)]
pub enum MediaEvent {
    /// Initial state when service starts
    InitialState(Option<MediaInfo>),
    /// Media started playing
    Started(MediaInfo),
    /// Media paused
    Paused(MediaInfo),
    /// Media resumed
    Resumed(MediaInfo),
    /// Track changed
    TrackChanged(MediaInfo),
    /// Media stopped (no session)
    Stopped,
}

/// Media event receiver (async-safe)
pub struct MediaEventReceiver {
    pub receiver: mpsc::Receiver<MediaEvent>,
}

impl MediaEventReceiver {
    /// Try to receive a media event (non-blocking)
    pub fn try_recv(&mut self) -> Option<MediaEvent> {
        self.receiver.try_recv().ok()
    }
}

/// JSON response from media-helper
#[derive(Debug, Deserialize)]
struct HelperResponse {
    #[serde(rename = "type")]
    response_type: String,
    data: Option<HelperMediaData>,
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct HelperMediaData {
    title: String,
    artist: Option<String>,
    album: Option<String>,
    app_name: String,
    is_playing: bool,
}

/// Find the media-helper executable path
fn find_helper_path() -> Option<PathBuf> {
    // Try relative to current exe first
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let helper_path = exe_dir.join("media-helper.exe");
            if helper_path.exists() {
                return Some(helper_path);
            }
        }
    }
    
    // Try current directory
    let current_dir = PathBuf::from("media-helper.exe");
    if current_dir.exists() {
        return Some(current_dir);
    }
    
    None
}

/// Query media info using the helper process
fn query_media_via_helper() -> Option<MediaInfo> {
    let helper_path = find_helper_path()?;
    
    log::debug!("♫ Helper » Running: {:?}", helper_path);
    
    let output = Command::new(&helper_path)
        .arg("get_current")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .ok()?;
    
    if !output.status.success() {
        log::warn!("♫ Helper » Helper exited with status: {}", output.status);
        return None;
    }
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    log::debug!("♫ Helper » Response: {}", stdout.trim());
    
    let response: HelperResponse = serde_json::from_str(&stdout).ok()?;
    
    if response.response_type == "error" {
        log::warn!("♫ Helper » Error: {:?}", response.message);
        return None;
    }
    
    let data = response.data?;
    
    Some(MediaInfo {
        title: data.title,
        artist: data.artist,
        album: data.album,
        app_name: data.app_name,
        is_playing: data.is_playing,
    })
}

/// Initialize media - now just a no-op since we use helper process
/// Kept for API compatibility with main.rs
pub fn init_media_early() -> bool {
    // Check if helper exists (silent check for clean startup output)
    find_helper_path().is_some()
}

/// Start the media service and return the event receiver
/// Uses a helper process to query media info periodically
pub fn start_media_service() -> Option<MediaEventReceiver> {
    let (tx, rx) = mpsc::channel(100);
    
    // Check if helper is available
    if find_helper_path().is_none() {
        log::warn!("♫ Service » media-helper.exe not found, media tracking disabled");
        return Some(MediaEventReceiver { receiver: rx });
    }
    
    log::info!("♫ Service » Starting with helper process...");
    
    // Spawn thread that periodically queries the helper
    std::thread::Builder::new()
        .name("media-service".to_string())
        .spawn(move || {
            run_media_service_with_helper(tx);
        })
        .ok()?;
    
    Some(MediaEventReceiver { receiver: rx })
}

/// Run media service using the helper process
fn run_media_service_with_helper(tx: mpsc::Sender<MediaEvent>) {
    use std::time::Duration;
    
    log::info!("♫ Service » Starting helper-based media service");
    
    // Get initial state
    let initial = query_media_via_helper();
    if let Some(ref info) = initial {
        log::info!("♫ Service » Initial: {} - {:?} (playing: {})", 
            info.title, info.artist, info.is_playing);
    } else {
        log::info!("♫ Service » Initial: No media playing");
    }
    let _ = tx.blocking_send(MediaEvent::InitialState(initial.clone()));
    
    // Track last known state for change detection
    let mut last_state: Option<MediaInfo> = initial;
    
    // Poll every 2 seconds for changes
    loop {
        std::thread::sleep(Duration::from_secs(2));
        
        let current = query_media_via_helper();
        
        // Detect changes
        match (&last_state, &current) {
            (None, Some(info)) => {
                // Started playing
                log::info!("♫ Service » Started: {} - {:?}", info.title, info.artist);
                let _ = tx.blocking_send(MediaEvent::Started(info.clone()));
            }
            (Some(_), None) => {
                // Stopped
                log::info!("♫ Service » Stopped");
                let _ = tx.blocking_send(MediaEvent::Stopped);
            }
            (Some(old), Some(new)) => {
                // Check what changed
                if old.title != new.title || old.artist != new.artist {
                    // Track changed
                    log::info!("♫ Service » Track changed: {} - {:?}", new.title, new.artist);
                    let _ = tx.blocking_send(MediaEvent::TrackChanged(new.clone()));
                } else if old.is_playing != new.is_playing {
                    // Play state changed
                    if new.is_playing {
                        log::debug!("♫ Service » Resumed");
                        let _ = tx.blocking_send(MediaEvent::Resumed(new.clone()));
                    } else {
                        log::debug!("♫ Service » Paused");
                        let _ = tx.blocking_send(MediaEvent::Paused(new.clone()));
                    }
                }
            }
            (None, None) => {
                // Still nothing playing
            }
        }
        
        last_state = current;
    }
}

// Old Windows-specific functions removed - now using helper process approach

/// Normalize Windows app names to readable format
fn normalize_app_name(raw_name: &str) -> String {
    let lower = raw_name.to_lowercase();
    
    if lower.contains("spotify") { return "Spotify".to_string(); }
    if lower.contains("chrome") { return "Chrome".to_string(); }
    if lower.contains("firefox") { return "Firefox".to_string(); }
    if lower.contains("msedge") || lower.contains("edge") { return "Edge".to_string(); }
    if lower.contains("vlc") { return "VLC".to_string(); }
    if lower.contains("musicbee") { return "MusicBee".to_string(); }
    if lower.contains("foobar") { return "foobar2000".to_string(); }
    if lower.contains("itunes") { return "iTunes".to_string(); }
    if lower.contains("winamp") { return "Winamp".to_string(); }
    if lower.contains("youtube") && lower.contains("music") { return "YouTube Music".to_string(); }
    if lower.contains("netflix") { return "Netflix".to_string(); }
    if lower.contains("amazon") && lower.contains("music") { return "Amazon Music".to_string(); }
    
    // For UWP apps, extract the app name
    if let Some(idx) = raw_name.find('!') {
        let after_bang = &raw_name[idx + 1..];
        if !after_bang.is_empty() {
            return after_bang.to_string();
        }
    }
    
    // Remove .exe extension
    let name = raw_name.trim_end_matches(".exe").trim_end_matches(".EXE");
    let mut chars = name.chars();
    match chars.next() {
        None => raw_name.to_string(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

// Legacy functions for compatibility

/// Get currently playing media (uses helper process)
#[allow(dead_code)]
pub fn get_playing_media() -> Option<MediaInfo> {
    query_media_via_helper()
}

/// Get all active media sessions (legacy)
pub fn get_all_media_sessions() -> Vec<ActiveMediaSession> {
    Vec::new() // TODO: Implement if needed
}

/// Control media playback (legacy)
pub fn control_media(_session_id: &str, _action: &str) -> Result<(), String> {
    Err("Not implemented in event-based mode".to_string())
}

/// Check if a specific app is playing media
#[allow(dead_code)]
pub fn is_media_app(exe_name: &str) -> bool {
    let exe_lower = exe_name.to_lowercase();
    let media_apps = [
        "spotify.exe", "spotify", "vlc.exe", "vlc", "musicbee.exe",
        "foobar2000.exe", "itunes.exe", "winamp.exe", "aimp.exe",
        "wmplayer.exe", "groove.exe", "amazon music.exe",
    ];
    media_apps.iter().any(|&app| exe_lower.contains(app))
}
