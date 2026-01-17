use super::Database;
use super::schema::*;
use rusqlite::{params, Result};
use chrono::Local;

impl Database {
    pub fn insert_activity(&self, activity: &ActivityLog) -> Result<i64> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO activity_logs 
             (timestamp, app_name, window_title, exe_path, is_foreground, is_visible, 
              duration_seconds, domain, url, page_title, media_title, media_artist, media_app, is_playing, category)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                activity.timestamp,
                activity.app_name,
                activity.window_title,
                activity.exe_path,
                activity.is_foreground,
                activity.is_visible,
                activity.duration_seconds,
                activity.domain,
                activity.url,
                activity.page_title,
                activity.media_title,
                activity.media_artist,
                activity.media_app,
                activity.is_playing,
                activity.category,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_activity_duration(&self, id: i64, duration: i32) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE activity_logs SET duration_seconds = ?1 WHERE id = ?2",
            params![duration, id],
        )?;
        Ok(())
    }

    pub fn get_today_activities(&self) -> Result<Vec<ActivityLog>> {
        let conn = self.conn.lock();
        let today = Local::now().format("%Y-%m-%d").to_string();
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, app_name, window_title, exe_path, is_foreground, is_visible,
                    duration_seconds, domain, url, page_title, media_title, media_artist, media_app, is_playing, category
             FROM activity_logs 
             WHERE date(timestamp) = ?1
             ORDER BY timestamp DESC"
        )?;
        
        let activities = stmt.query_map([&today], |row| {
            Ok(ActivityLog {
                id: Some(row.get(0)?),
                timestamp: row.get(1)?,
                app_name: row.get(2)?,
                window_title: row.get(3)?,
                exe_path: row.get(4)?,
                is_foreground: row.get(5)?,
                is_visible: row.get(6)?,
                duration_seconds: row.get(7)?,
                domain: row.get(8)?,
                url: row.get(9)?,
                page_title: row.get(10)?,
                media_title: row.get(11)?,
                media_artist: row.get(12)?,
                media_app: row.get(13)?,
                is_playing: row.get(14)?,
                category: row.get(15)?,
            })
        })?;
        
        activities.collect()
    }

    pub fn get_activities_by_date(&self, date: &str) -> Result<Vec<TimelineEntry>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, app_name, window_title, category, domain, duration_seconds, is_foreground, is_visible
             FROM activity_logs 
             WHERE date(timestamp) = ?1
             ORDER BY timestamp DESC"
        )?;
        
        let entries = stmt.query_map([date], |row| {
            Ok(TimelineEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                app_name: row.get(2)?,
                window_title: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                category: row.get(4)?,
                domain: row.get(5)?,
                duration_seconds: row.get(6)?,
                is_foreground: row.get(7)?,
                is_visible: row.get(8)?,
            })
        })?;
        
        entries.collect()
    }

    pub fn increment_activity_duration(&self, id: i64, increment: i32) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE activity_logs SET duration_seconds = duration_seconds + ?1 WHERE id = ?2",
            params![increment, id],
        )?;
        Ok(())
    }

    pub fn get_today_stats(&self) -> Result<DailyOverview> {
        let conn = self.conn.lock();
        let today = Local::now().format("%Y-%m-%d").to_string();
        
        // Get active time (foreground only)
        let active_seconds: i32 = conn.query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM activity_logs 
             WHERE date(timestamp) = ?1 AND is_foreground = 1",
            [&today],
            |row| row.get(0),
        )?;

        // Get visible time (visible but not foreground)
        let visible_seconds: i32 = conn.query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM activity_logs 
             WHERE date(timestamp) = ?1 AND is_foreground = 0 AND is_visible = 1",
            [&today],
            |row| row.get(0),
        )?;

        let total_seconds = active_seconds + visible_seconds;

        // Get top apps with active/visible split
        let mut stmt = conn.prepare(
            "SELECT app_name, category, 
                    SUM(duration_seconds) as total,
                    SUM(CASE WHEN is_foreground = 1 THEN duration_seconds ELSE 0 END) as active,
                    SUM(CASE WHEN is_foreground = 0 AND is_visible = 1 THEN duration_seconds ELSE 0 END) as visible
             FROM activity_logs 
             WHERE date(timestamp) = ?1
             GROUP BY app_name
             ORDER BY active DESC, total DESC
             LIMIT 10"
        )?;
        
        let top_apps: Vec<AppUsageStat> = stmt.query_map([&today], |row| {
            let seconds: i32 = row.get(2)?;
            let active: i32 = row.get(3)?;
            let visible: i32 = row.get(4)?;
            Ok(AppUsageStat {
                app_name: row.get(0)?,
                category: row.get(1)?,
                total_seconds: seconds,
                active_seconds: active,
                visible_seconds: visible,
                percentage: if active_seconds > 0 { (active as f32 / active_seconds as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        // Get category stats with active/visible split
        let mut stmt = conn.prepare(
            "SELECT al.category, COALESCE(c.color, '#6b7280'), 
                    SUM(al.duration_seconds) as total,
                    SUM(CASE WHEN al.is_foreground = 1 THEN al.duration_seconds ELSE 0 END) as active,
                    SUM(CASE WHEN al.is_foreground = 0 AND al.is_visible = 1 THEN al.duration_seconds ELSE 0 END) as visible
             FROM activity_logs al
             LEFT JOIN categories c ON al.category = c.name
             WHERE date(al.timestamp) = ?1
             GROUP BY al.category
             ORDER BY active DESC, total DESC"
        )?;
        
        let categories: Vec<CategoryStat> = stmt.query_map([&today], |row| {
            let seconds: i32 = row.get(2)?;
            let active: i32 = row.get(3)?;
            let visible: i32 = row.get(4)?;
            Ok(CategoryStat {
                category: row.get(0)?,
                color: row.get(1)?,
                total_seconds: seconds,
                active_seconds: active,
                visible_seconds: visible,
                percentage: if active_seconds > 0 { (active as f32 / active_seconds as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        Ok(DailyOverview {
            date: today,
            total_seconds,
            active_seconds,
            visible_seconds,
            top_apps,
            categories,
        })
    }

    pub fn get_stats_for_period(&self, start_date: &str, end_date: &str) -> Result<Vec<DailyStat>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT date(timestamp) as date, app_name, category,
                    SUM(duration_seconds) as total,
                    SUM(CASE WHEN is_foreground = 1 THEN duration_seconds ELSE 0 END) as active,
                    SUM(CASE WHEN is_foreground = 0 AND is_visible = 1 THEN duration_seconds ELSE 0 END) as visible
             FROM activity_logs 
             WHERE date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY date, app_name
             ORDER BY date DESC, active DESC, total DESC"
        )?;
        
        let stats = stmt.query_map([start_date, end_date], |row| {
            Ok(DailyStat {
                id: None,
                date: row.get(0)?,
                app_name: row.get(1)?,
                category: row.get(2)?,
                total_seconds: row.get(3)?,
                active_seconds: row.get(4)?,
                visible_seconds: row.get(5)?,
            })
        })?;
        
        stats.collect()
    }

    pub fn get_category_for_app(&self, exe_name: &str) -> Result<String> {
        let conn = self.conn.lock();
        let result = conn.query_row(
            "SELECT category FROM app_categories WHERE exe_name = ?1",
            [exe_name],
            |row| row.get(0),
        );
        
        match result {
            Ok(category) => Ok(category),
            Err(_) => Ok("uncategorized".to_string()),
        }
    }

    pub fn set_app_category(&self, exe_name: &str, category: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR REPLACE INTO app_categories (exe_name, category) VALUES (?1, ?2)",
            params![exe_name, category],
        )?;
        Ok(())
    }

    pub fn get_all_categories(&self) -> Result<Vec<Category>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare("SELECT id, name, color, icon FROM categories")?;
        
        let categories = stmt.query_map([], |row| {
            Ok(Category {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                color: row.get(2)?,
                icon: row.get(3)?,
            })
        })?;
        
        categories.collect()
    }

    pub fn get_browser_history(&self, start_date: &str, end_date: &str) -> Result<Vec<BrowserHistoryEntry>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, app_name, domain, url, page_title, duration_seconds
             FROM activity_logs 
             WHERE domain IS NOT NULL 
               AND domain != ''
               AND date(timestamp) BETWEEN ?1 AND ?2
             ORDER BY timestamp DESC"
        )?;
        
        let entries = stmt.query_map([start_date, end_date], |row| {
            Ok(BrowserHistoryEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                browser: row.get(2)?,
                domain: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                url: row.get(4)?,
                page_title: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                duration_seconds: row.get(6)?,
            })
        })?;
        
        entries.collect()
    }

    pub fn get_browser_stats(&self, start_date: &str, end_date: &str) -> Result<BrowserStats> {
        let conn = self.conn.lock();
        
        // Total browser time
        let total_time: i32 = conn.query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM activity_logs 
             WHERE domain IS NOT NULL AND domain != '' AND date(timestamp) BETWEEN ?1 AND ?2",
            [start_date, end_date],
            |row| row.get(0),
        )?;

        // Total visits
        let total_visits: i32 = conn.query_row(
            "SELECT COUNT(*) FROM activity_logs 
             WHERE domain IS NOT NULL AND domain != '' AND date(timestamp) BETWEEN ?1 AND ?2",
            [start_date, end_date],
            |row| row.get(0),
        )?;

        // Top domains
        let mut stmt = conn.prepare(
            "SELECT domain, SUM(duration_seconds) as total, COUNT(*) as visits
             FROM activity_logs 
             WHERE domain IS NOT NULL AND domain != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY domain
             ORDER BY total DESC
             LIMIT 20"
        )?;
        
        let top_domains: Vec<DomainStat> = stmt.query_map([start_date, end_date], |row| {
            let seconds: i32 = row.get(1)?;
            Ok(DomainStat {
                domain: row.get(0)?,
                total_seconds: seconds,
                visit_count: row.get(2)?,
                percentage: if total_time > 0 { (seconds as f32 / total_time as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        // Browser breakdown
        let mut stmt = conn.prepare(
            "SELECT app_name, SUM(duration_seconds) as total
             FROM activity_logs 
             WHERE domain IS NOT NULL AND domain != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY app_name
             ORDER BY total DESC"
        )?;
        
        let browsers: Vec<BrowserStat> = stmt.query_map([start_date, end_date], |row| {
            let seconds: i32 = row.get(1)?;
            Ok(BrowserStat {
                browser: row.get(0)?,
                total_seconds: seconds,
                percentage: if total_time > 0 { (seconds as f32 / total_time as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        // Hourly usage (24 hours)
        let mut hourly_usage = vec![0i32; 24];
        let mut stmt = conn.prepare(
            "SELECT CAST(strftime('%H', timestamp) AS INTEGER) as hour, SUM(duration_seconds)
             FROM activity_logs 
             WHERE domain IS NOT NULL AND domain != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY hour"
        )?;
        
        let hourly: Vec<(i32, i32)> = stmt.query_map([start_date, end_date], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?.filter_map(|r| r.ok()).collect();
        
        for (hour, seconds) in hourly {
            if hour >= 0 && hour < 24 {
                hourly_usage[hour as usize] = seconds;
            }
        }

        Ok(BrowserStats {
            total_time,
            total_visits,
            top_domains,
            browsers,
            hourly_usage,
        })
    }

    pub fn get_media_history(&self, start_date: &str, end_date: &str) -> Result<Vec<MediaHistoryEntry>> {
        let conn = self.conn.lock();
        // Use media_app if available, fallback to app_name for older entries
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, COALESCE(media_app, app_name) as source_app, media_title, media_artist, duration_seconds
             FROM activity_logs 
             WHERE media_title IS NOT NULL 
               AND media_title != ''
               AND date(timestamp) BETWEEN ?1 AND ?2
             ORDER BY timestamp DESC"
        )?;
        
        let entries = stmt.query_map([start_date, end_date], |row| {
            Ok(MediaHistoryEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                app_name: row.get(2)?,
                media_title: row.get(3)?,
                media_artist: row.get(4)?,
                duration_seconds: row.get(5)?,
            })
        })?;
        
        entries.collect()
    }

    pub fn get_media_stats(&self, start_date: &str, end_date: &str) -> Result<MediaStats> {
        let conn = self.conn.lock();
        
        // Total media time
        let total_time: i32 = conn.query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM activity_logs 
             WHERE media_title IS NOT NULL AND media_title != '' AND date(timestamp) BETWEEN ?1 AND ?2",
            [start_date, end_date],
            |row| row.get(0),
        )?;

        // Total tracks (unique media titles)
        let total_tracks: i32 = conn.query_row(
            "SELECT COUNT(DISTINCT media_title) FROM activity_logs 
             WHERE media_title IS NOT NULL AND media_title != '' AND date(timestamp) BETWEEN ?1 AND ?2",
            [start_date, end_date],
            |row| row.get(0),
        )?;

        // Top artists
        let mut stmt = conn.prepare(
            "SELECT COALESCE(media_artist, 'Unknown'), SUM(duration_seconds) as total, COUNT(DISTINCT media_title) as tracks
             FROM activity_logs 
             WHERE media_title IS NOT NULL AND media_title != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY media_artist
             ORDER BY total DESC
             LIMIT 10"
        )?;
        
        let top_artists: Vec<ArtistStat> = stmt.query_map([start_date, end_date], |row| {
            let seconds: i32 = row.get(1)?;
            Ok(ArtistStat {
                artist: row.get(0)?,
                total_seconds: seconds,
                track_count: row.get(2)?,
                percentage: if total_time > 0 { (seconds as f32 / total_time as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        // Top apps (media sources) - use media_app with fallback to app_name
        let mut stmt = conn.prepare(
            "SELECT COALESCE(media_app, app_name) as source_app, SUM(duration_seconds) as total
             FROM activity_logs 
             WHERE media_title IS NOT NULL AND media_title != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY source_app
             ORDER BY total DESC"
        )?;
        
        let top_apps: Vec<MediaAppStat> = stmt.query_map([start_date, end_date], |row| {
            let seconds: i32 = row.get(1)?;
            Ok(MediaAppStat {
                app_name: row.get(0)?,
                total_seconds: seconds,
                percentage: if total_time > 0 { (seconds as f32 / total_time as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        // Hourly usage (24 hours)
        let mut hourly_usage = vec![0i32; 24];
        let mut stmt = conn.prepare(
            "SELECT CAST(strftime('%H', timestamp) AS INTEGER) as hour, SUM(duration_seconds)
             FROM activity_logs 
             WHERE media_title IS NOT NULL AND media_title != '' AND date(timestamp) BETWEEN ?1 AND ?2
             GROUP BY hour"
        )?;
        
        let hourly: Vec<(i32, i32)> = stmt.query_map([start_date, end_date], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?.filter_map(|r| r.ok()).collect();
        
        for (hour, seconds) in hourly {
            if hour >= 0 && hour < 24 {
                hourly_usage[hour as usize] = seconds;
            }
        }

        Ok(MediaStats {
            total_time,
            total_tracks,
            top_artists,
            top_apps,
            hourly_usage,
        })
    }

    pub fn get_app_detail_stats(&self, app_name: &str, start_date: &str, end_date: &str) -> Result<AppDetailStats> {
        let conn = self.conn.lock();
        
        // Get category
        let category: String = conn.query_row(
            "SELECT COALESCE(category, 'uncategorized') FROM activity_logs 
             WHERE app_name = ?1 LIMIT 1",
            [app_name],
            |row| row.get(0),
        ).unwrap_or_else(|_| "uncategorized".to_string());

        // Total time (active + visible)
        let (total_time, active_time, visible_time): (i32, i32, i32) = conn.query_row(
            "SELECT 
                COALESCE(SUM(duration_seconds), 0),
                COALESCE(SUM(CASE WHEN is_foreground = 1 THEN duration_seconds ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN is_foreground = 0 AND is_visible = 1 THEN duration_seconds ELSE 0 END), 0)
             FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3",
            params![app_name, start_date, end_date],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

        // Session count
        let session_count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3",
            params![app_name, start_date, end_date],
            |row| row.get(0),
        )?;

        // Average session duration
        let avg_session_duration = if session_count > 0 { total_time / session_count } else { 0 };

        // First and last used
        let first_used: String = conn.query_row(
            "SELECT MIN(timestamp) FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3",
            params![app_name, start_date, end_date],
            |row| row.get(0),
        ).unwrap_or_else(|_| start_date.to_string());

        let last_used: String = conn.query_row(
            "SELECT MAX(timestamp) FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3",
            params![app_name, start_date, end_date],
            |row| row.get(0),
        ).unwrap_or_else(|_| end_date.to_string());

        // Daily usage
        let mut stmt = conn.prepare(
            "SELECT date(timestamp) as date,
                    SUM(CASE WHEN is_foreground = 1 THEN duration_seconds ELSE 0 END) as active,
                    SUM(CASE WHEN is_foreground = 0 AND is_visible = 1 THEN duration_seconds ELSE 0 END) as visible
             FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3
             GROUP BY date
             ORDER BY date"
        )?;
        
        let daily_usage: Vec<AppDailyUsage> = stmt.query_map(params![app_name, start_date, end_date], |row| {
            Ok(AppDailyUsage {
                date: row.get(0)?,
                active_seconds: row.get(1)?,
                visible_seconds: row.get(2)?,
            })
        })?.filter_map(|r| r.ok()).collect();

        // Hourly usage
        let mut hourly_usage = vec![0i32; 24];
        let mut stmt = conn.prepare(
            "SELECT CAST(strftime('%H', timestamp) AS INTEGER) as hour, SUM(duration_seconds)
             FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3
             GROUP BY hour"
        )?;
        
        let hourly: Vec<(i32, i32)> = stmt.query_map(params![app_name, start_date, end_date], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?.filter_map(|r| r.ok()).collect();
        
        for (hour, seconds) in hourly {
            if hour >= 0 && hour < 24 {
                hourly_usage[hour as usize] = seconds;
            }
        }

        // Top windows
        let mut stmt = conn.prepare(
            "SELECT window_title, SUM(duration_seconds) as total
             FROM activity_logs 
             WHERE app_name = ?1 AND date(timestamp) BETWEEN ?2 AND ?3
               AND window_title IS NOT NULL AND window_title != ''
             GROUP BY window_title
             ORDER BY total DESC
             LIMIT 10"
        )?;
        
        let top_windows: Vec<WindowStat> = stmt.query_map(params![app_name, start_date, end_date], |row| {
            let seconds: i32 = row.get(1)?;
            Ok(WindowStat {
                window_title: row.get(0)?,
                total_seconds: seconds,
                percentage: if total_time > 0 { (seconds as f32 / total_time as f32) * 100.0 } else { 0.0 },
            })
        })?.filter_map(|r| r.ok()).collect();

        Ok(AppDetailStats {
            app_name: app_name.to_string(),
            category,
            total_time,
            active_time,
            visible_time,
            session_count,
            avg_session_duration,
            first_used,
            last_used,
            daily_usage,
            hourly_usage,
            top_windows,
        })
    }
}
