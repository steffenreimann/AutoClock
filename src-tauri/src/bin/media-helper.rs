//! Standalone media helper process
//! 
//! This is a separate executable that queries the Windows Media Session API
//! in a completely isolated process, avoiding any COM/WinRT conflicts with Tauri.
//!
//! Usage: media-helper.exe [command]
//! Commands:
//!   get_current - Get current playing media (default)
//!   subscribe   - Subscribe to media events (outputs JSON lines)

use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("get_current");
    
    match command {
        "get_current" => get_current_media(),
        "subscribe" => subscribe_to_events(),
        _ => {
            eprintln!("Unknown command: {}", command);
            std::process::exit(1);
        }
    }
}

#[cfg(windows)]
fn get_current_media() {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
    use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, TranslateMessage, DispatchMessageW, MSG, PM_REMOVE, PM_NOREMOVE};
    use windows::Foundation::AsyncStatus;
    use std::time::{Duration, Instant};
    
    // Initialize WinRT
    unsafe { 
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    
    // Create message queue
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
    }
    
    // Get session manager
    let op = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync() {
        Ok(op) => op,
        Err(e) => {
            output_error(&format!("RequestAsync failed: {:?}", e));
            return;
        }
    };
    
    // Poll for completion with message pump
    let start = Instant::now();
    let timeout = Duration::from_secs(5);
    
    let manager = loop {
        // Pump messages
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        
        match op.Status() {
            Ok(AsyncStatus::Completed) => {
                match op.GetResults() {
                    Ok(m) => break m,
                    Err(e) => {
                        output_error(&format!("GetResults failed: {:?}", e));
                        return;
                    }
                }
            }
            Ok(AsyncStatus::Error) => {
                output_error("Async operation error");
                return;
            }
            Ok(AsyncStatus::Canceled) => {
                output_error("Async operation canceled");
                return;
            }
            Ok(AsyncStatus::Started) | Ok(_) => {
                if start.elapsed() > timeout {
                    output_error("Timeout waiting for session manager");
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                output_error(&format!("Status check failed: {:?}", e));
                return;
            }
        }
    };
    
    // Get current session
    let session = match manager.GetCurrentSession() {
        Ok(s) => s,
        Err(_) => {
            output_json(&serde_json::json!({
                "type": "current",
                "data": null
            }));
            return;
        }
    };
    
    // Get media properties
    let props_op = match session.TryGetMediaPropertiesAsync() {
        Ok(op) => op,
        Err(_) => {
            output_json(&serde_json::json!({
                "type": "current",
                "data": null
            }));
            return;
        }
    };
    
    // Poll for properties
    let start = Instant::now();
    let properties = loop {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        
        match props_op.Status() {
            Ok(AsyncStatus::Completed) => {
                match props_op.GetResults() {
                    Ok(p) => break p,
                    Err(_) => {
                        output_json(&serde_json::json!({
                            "type": "current",
                            "data": null
                        }));
                        return;
                    }
                }
            }
            Ok(AsyncStatus::Started) | Ok(_) => {
                if start.elapsed() > Duration::from_secs(2) {
                    output_json(&serde_json::json!({
                        "type": "current",
                        "data": null
                    }));
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                output_json(&serde_json::json!({
                    "type": "current",
                    "data": null
                }));
                return;
            }
        }
    };
    
    // Get playback status
    let is_playing = session.GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);
    
    // Extract info
    let title = properties.Title().ok().map(|s| s.to_string_lossy()).filter(|s| !s.is_empty());
    let artist = properties.Artist().ok().map(|s| s.to_string_lossy()).filter(|s| !s.is_empty());
    let album = properties.AlbumTitle().ok().map(|s| s.to_string_lossy()).filter(|s| !s.is_empty());
    let app_name = session.SourceAppUserModelId().ok()
        .map(|s| normalize_app_name(&s.to_string_lossy()))
        .unwrap_or_else(|| "Unknown".to_string());
    
    if let Some(title) = title {
        output_json(&serde_json::json!({
            "type": "current",
            "data": {
                "title": title,
                "artist": artist,
                "album": album,
                "app_name": app_name,
                "is_playing": is_playing
            }
        }));
    } else {
        output_json(&serde_json::json!({
            "type": "current",
            "data": null
        }));
    }
}

#[cfg(windows)]
fn subscribe_to_events() {
    // TODO: Implement event subscription with message loop
    // For now, just do a single query
    get_current_media();
}

#[cfg(not(windows))]
fn get_current_media() {
    output_json(&serde_json::json!({
        "type": "current",
        "data": null
    }));
}

#[cfg(not(windows))]
fn subscribe_to_events() {
    output_json(&serde_json::json!({
        "type": "current",
        "data": null
    }));
}

fn output_json(value: &serde_json::Value) {
    println!("{}", value);
    let _ = io::stdout().flush();
}

fn output_error(msg: &str) {
    let json = serde_json::json!({
        "type": "error",
        "message": msg
    });
    println!("{}", json);
    let _ = io::stdout().flush();
}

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
    
    // For UWP apps, extract the app name
    if let Some(idx) = raw_name.find('!') {
        let after_bang = &raw_name[idx + 1..];
        if !after_bang.is_empty() {
            return after_bang.to_string();
        }
    }
    
    raw_name.trim_end_matches(".exe").to_string()
}
