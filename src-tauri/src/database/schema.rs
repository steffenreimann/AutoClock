use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLog {
    pub id: Option<i64>,
    pub timestamp: String,
    pub app_name: String,
    pub window_title: Option<String>,
    pub exe_path: Option<String>,
    pub is_foreground: bool,
    pub is_visible: bool,
    pub duration_seconds: i32,
    pub domain: Option<String>,
    pub url: Option<String>,
    pub page_title: Option<String>,
    pub media_title: Option<String>,
    pub media_artist: Option<String>,
    pub media_app: Option<String>,
    pub is_playing: bool,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStat {
    pub id: Option<i64>,
    pub date: String,
    pub app_name: String,
    pub category: Option<String>,
    pub total_seconds: i32,
    pub active_seconds: i32,
    pub visible_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Option<i64>,
    pub name: String,
    pub color: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppCategory {
    pub id: Option<i64>,
    pub exe_name: String,
    pub category: String,
}

// DTOs for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentActivity {
    pub app_name: String,
    pub window_title: String,
    pub exe_path: String,
    pub domain: Option<String>,
    pub page_title: Option<String>,
    pub category: String,
    pub started_at: String,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisibleActivity {
    pub app_name: String,
    pub window_title: String,
    pub domain: Option<String>,
    pub is_foreground: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppUsageStat {
    pub app_name: String,
    pub category: String,
    pub total_seconds: i32,
    pub active_seconds: i32,
    pub visible_seconds: i32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryStat {
    pub category: String,
    pub color: String,
    pub total_seconds: i32,
    pub active_seconds: i32,
    pub visible_seconds: i32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub id: i64,
    pub timestamp: String,
    pub app_name: String,
    pub window_title: String,
    pub category: String,
    pub domain: Option<String>,
    pub duration_seconds: i32,
    pub is_foreground: bool,
    pub is_visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyOverview {
    pub date: String,
    pub total_seconds: i32,
    pub active_seconds: i32,
    pub visible_seconds: i32,
    pub top_apps: Vec<AppUsageStat>,
    pub categories: Vec<CategoryStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub is_playing: bool,
    pub app_name: String,
}

// Media History types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaHistoryEntry {
    pub id: i64,
    pub timestamp: String,
    pub app_name: String,
    pub media_title: String,
    pub media_artist: Option<String>,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaStats {
    pub total_time: i32,
    pub total_tracks: i32,
    pub top_artists: Vec<ArtistStat>,
    pub top_apps: Vec<MediaAppStat>,
    pub hourly_usage: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistStat {
    pub artist: String,
    pub total_seconds: i32,
    pub track_count: i32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAppStat {
    pub app_name: String,
    pub total_seconds: i32,
    pub percentage: f32,
}

// Browser History types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserHistoryEntry {
    pub id: i64,
    pub timestamp: String,
    pub browser: String,
    pub domain: String,
    pub url: Option<String>,
    pub page_title: String,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainStat {
    pub domain: String,
    pub total_seconds: i32,
    pub visit_count: i32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserStat {
    pub browser: String,
    pub total_seconds: i32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserStats {
    pub total_time: i32,
    pub total_visits: i32,
    pub top_domains: Vec<DomainStat>,
    pub browsers: Vec<BrowserStat>,
    pub hourly_usage: Vec<i32>,
}

// App Detail types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDetailStats {
    pub app_name: String,
    pub category: String,
    pub total_time: i32,
    pub active_time: i32,
    pub visible_time: i32,
    pub session_count: i32,
    pub avg_session_duration: i32,
    pub first_used: String,
    pub last_used: String,
    pub daily_usage: Vec<AppDailyUsage>,
    pub hourly_usage: Vec<i32>,
    pub top_windows: Vec<WindowStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDailyUsage {
    pub date: String,
    pub active_seconds: i32,
    pub visible_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowStat {
    pub window_title: String,
    pub total_seconds: i32,
    pub percentage: f32,
}
