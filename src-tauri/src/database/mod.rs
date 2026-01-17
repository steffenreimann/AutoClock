pub mod schema;
pub mod queries;

use rusqlite::{Connection, Result};
use std::path::PathBuf;
use parking_lot::Mutex;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(&db_path)?;
        
        // Enable WAL mode for better concurrency (allows concurrent reads)
        conn.pragma_update(None, "journal_mode", "WAL")?;
        // Set busy timeout to 5 seconds to handle lock contention
        conn.pragma_update(None, "busy_timeout", 5000)?;
        
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    fn initialize(&self) -> Result<()> {
        let conn = self.conn.lock();
        
        // Activity logs table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS activity_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                app_name TEXT NOT NULL,
                window_title TEXT,
                exe_path TEXT,
                is_foreground INTEGER NOT NULL DEFAULT 0,
                is_visible INTEGER NOT NULL DEFAULT 0,
                duration_seconds INTEGER DEFAULT 0,
                domain TEXT,
                page_title TEXT,
                media_title TEXT,
                media_artist TEXT,
                is_playing INTEGER DEFAULT 0,
                category TEXT DEFAULT 'uncategorized'
            )",
            [],
        )?;

        // Daily stats table for aggregated data
        conn.execute(
            "CREATE TABLE IF NOT EXISTS daily_stats (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                date TEXT NOT NULL,
                app_name TEXT NOT NULL,
                category TEXT,
                total_seconds INTEGER DEFAULT 0,
                foreground_seconds INTEGER DEFAULT 0,
                UNIQUE(date, app_name)
            )",
            [],
        )?;

        // Categories table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                color TEXT NOT NULL,
                icon TEXT
            )",
            [],
        )?;

        // App category mappings
        conn.execute(
            "CREATE TABLE IF NOT EXISTS app_categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                exe_name TEXT NOT NULL UNIQUE,
                category TEXT NOT NULL
            )",
            [],
        )?;

        // Insert default categories
        conn.execute(
            "INSERT OR IGNORE INTO categories (name, color, icon) VALUES
                ('development', '#10b981', 'code'),
                ('browser', '#3b82f6', 'globe'),
                ('communication', '#8b5cf6', 'message'),
                ('entertainment', '#f59e0b', 'play'),
                ('productivity', '#06b6d4', 'briefcase'),
                ('gaming', '#ef4444', 'gamepad'),
                ('design', '#ec4899', 'palette'),
                ('finance', '#14b8a6', 'dollar'),
                ('system', '#64748b', 'settings'),
                ('uncategorized', '#6b7280', 'help')",
            [],
        )?;

        // Insert default app->category mappings
        conn.execute(
            "INSERT OR IGNORE INTO app_categories (exe_name, category) VALUES
                -- Development
                ('Code.exe', 'development'),
                ('code.exe', 'development'),
                ('devenv.exe', 'development'),
                ('idea64.exe', 'development'),
                ('idea.exe', 'development'),
                ('pycharm64.exe', 'development'),
                ('pycharm.exe', 'development'),
                ('webstorm64.exe', 'development'),
                ('rider64.exe', 'development'),
                ('goland64.exe', 'development'),
                ('clion64.exe', 'development'),
                ('datagrip64.exe', 'development'),
                ('WindowsTerminal.exe', 'development'),
                ('cmd.exe', 'development'),
                ('powershell.exe', 'development'),
                ('pwsh.exe', 'development'),
                ('wt.exe', 'development'),
                ('mintty.exe', 'development'),
                ('ConEmu64.exe', 'development'),
                ('Hyper.exe', 'development'),
                ('sublime_text.exe', 'development'),
                ('atom.exe', 'development'),
                ('notepad++.exe', 'development'),
                ('GitHubDesktop.exe', 'development'),
                ('SourceTree.exe', 'development'),
                ('gitkraken.exe', 'development'),
                ('Postman.exe', 'development'),
                ('Insomnia.exe', 'development'),
                ('Docker Desktop.exe', 'development'),
                ('AndroidStudio64.exe', 'development'),
                ('Xcode.exe', 'development'),
                ('Unity.exe', 'development'),
                ('UE4Editor.exe', 'development'),
                
                -- Browsers
                ('chrome.exe', 'browser'),
                ('msedge.exe', 'browser'),
                ('firefox.exe', 'browser'),
                ('opera.exe', 'browser'),
                ('brave.exe', 'browser'),
                ('vivaldi.exe', 'browser'),
                ('safari.exe', 'browser'),
                ('iexplore.exe', 'browser'),
                ('arc.exe', 'browser'),
                
                -- Communication
                ('Teams.exe', 'communication'),
                ('ms-teams.exe', 'communication'),
                ('Slack.exe', 'communication'),
                ('Discord.exe', 'communication'),
                ('Zoom.exe', 'communication'),
                ('Skype.exe', 'communication'),
                ('Telegram.exe', 'communication'),
                ('WhatsApp.exe', 'communication'),
                ('Signal.exe', 'communication'),
                ('OUTLOOK.EXE', 'communication'),
                ('Thunderbird.exe', 'communication'),
                ('Mailspring.exe', 'communication'),
                ('eM Client.exe', 'communication'),
                
                -- Entertainment / Media
                ('spotify.exe', 'entertainment'),
                ('vlc.exe', 'entertainment'),
                ('wmplayer.exe', 'entertainment'),
                ('groove.exe', 'entertainment'),
                ('itunes.exe', 'entertainment'),
                ('musicbee.exe', 'entertainment'),
                ('foobar2000.exe', 'entertainment'),
                ('aimp.exe', 'entertainment'),
                ('Netflix.exe', 'entertainment'),
                ('Plex.exe', 'entertainment'),
                ('mpc-hc.exe', 'entertainment'),
                ('mpc-hc64.exe', 'entertainment'),
                ('mpc-be.exe', 'entertainment'),
                ('PotPlayer.exe', 'entertainment'),
                ('mpv.exe', 'entertainment'),
                
                -- Productivity / Office
                ('WINWORD.EXE', 'productivity'),
                ('EXCEL.EXE', 'productivity'),
                ('POWERPNT.EXE', 'productivity'),
                ('ONENOTE.EXE', 'productivity'),
                ('Notion.exe', 'productivity'),
                ('Obsidian.exe', 'productivity'),
                ('Evernote.exe', 'productivity'),
                ('Todoist.exe', 'productivity'),
                ('TickTick.exe', 'productivity'),
                ('Trello.exe', 'productivity'),
                ('Asana.exe', 'productivity'),
                ('Jira.exe', 'productivity'),
                ('VISIO.EXE', 'productivity'),
                ('MSPUB.EXE', 'productivity'),
                ('Acrobat.exe', 'productivity'),
                ('AcroRd32.exe', 'productivity'),
                ('SumatraPDF.exe', 'productivity'),
                ('calibre.exe', 'productivity'),
                
                -- Design
                ('Photoshop.exe', 'design'),
                ('Illustrator.exe', 'design'),
                ('InDesign.exe', 'design'),
                ('AfterFX.exe', 'design'),
                ('Premiere.exe', 'design'),
                ('figma.exe', 'design'),
                ('Figma.exe', 'design'),
                ('Sketch.exe', 'design'),
                ('XD.exe', 'design'),
                ('GIMP.exe', 'design'),
                ('gimp-2.10.exe', 'design'),
                ('Inkscape.exe', 'design'),
                ('Blender.exe', 'design'),
                ('Cinema 4D.exe', 'design'),
                ('Maya.exe', 'design'),
                ('3dsmax.exe', 'design'),
                ('DaVinci Resolve.exe', 'design'),
                ('obs64.exe', 'design'),
                ('Canva.exe', 'design'),
                
                -- Gaming
                ('Steam.exe', 'gaming'),
                ('steamwebhelper.exe', 'gaming'),
                ('EpicGamesLauncher.exe', 'gaming'),
                ('Origin.exe', 'gaming'),
                ('Uplay.exe', 'gaming'),
                ('Battle.net.exe', 'gaming'),
                ('GOG Galaxy.exe', 'gaming'),
                ('GeForceExperience.exe', 'gaming'),
                ('Minecraft.exe', 'gaming'),
                ('javaw.exe', 'gaming'),
                
                -- Finance
                ('Quicken.exe', 'finance'),
                ('GnuCash.exe', 'finance'),
                
                -- System
                ('explorer.exe', 'system'),
                ('taskmgr.exe', 'system'),
                ('mmc.exe', 'system'),
                ('regedit.exe', 'system'),
                ('control.exe', 'system'),
                ('SystemSettings.exe', 'system'),
                ('msiexec.exe', 'system')",
            [],
        )?;

        // Create indices for performance
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_activity_timestamp ON activity_logs(timestamp)",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_activity_app ON activity_logs(app_name)",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_daily_date ON daily_stats(date)",
            [],
        )?;

        // Migration: Add url column if it doesn't exist
        let has_url_column: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('activity_logs') WHERE name='url'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0) > 0;
        
        if !has_url_column {
            conn.execute("ALTER TABLE activity_logs ADD COLUMN url TEXT", [])?;
        }

        // Migration: Add media_app column if it doesn't exist
        let has_media_app_column: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('activity_logs') WHERE name='media_app'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0) > 0;
        
        if !has_media_app_column {
            conn.execute("ALTER TABLE activity_logs ADD COLUMN media_app TEXT", [])?;
        }

        Ok(())
    }
}
