# AutoClock

Windows desktop application for automatic time tracking. Tracks active applications, browser URLs, and media playback.

## Tech Stack

- **Frontend**: Preact + TypeScript + Vite
- **Backend**: Rust + Tauri 2.x
- **Database**: SQLite (via rusqlite)
- **Platform**: Windows only (uses Win32 APIs)

## Prerequisites

```bash
# Required
- Node.js >= 18
- Rust >= 1.77.2
- Windows 10/11

# Rust toolchain
rustup default stable
rustup target add x86_64-pc-windows-msvc
```

## Project Structure

```
AutoClock/
├── src/                    # Frontend (Preact)
│   ├── components/         # UI components
│   ├── pages/              # Page components
│   ├── app.tsx             # Main app
│   └── main.tsx            # Entry point
├── src-tauri/              # Backend (Rust)
│   ├── src/
│   │   ├── bin/
│   │   │   └── media-helper.rs   # Standalone media query helper
│   │   ├── database/
│   │   │   ├── mod.rs            # Database operations
│   │   │   ├── schema.rs         # Data structures
│   │   │   └── queries.rs        # SQL queries
│   │   ├── tracker/
│   │   │   ├── mod.rs            # Main tracking loop
│   │   │   ├── window.rs         # Window detection (Win32)
│   │   │   ├── browser.rs        # URL extraction (UIAutomation)
│   │   │   └── media.rs          # Media tracking service
│   │   ├── lib.rs                # Tauri app setup
│   │   └── main.rs               # Entry point
│   ├── icons/                    # App icons
│   ├── Cargo.toml                # Rust dependencies
│   └── tauri.conf.json           # Tauri configuration
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## Installation

```bash
# 1. Clone repository
git clone <repo-url>
cd AutoClock

# 2. Install Node dependencies
npm install

# 3. Rust dependencies are installed automatically on first build
```

## Development

```bash
# Start development server (frontend + backend hot reload)
npm run tauri:dev

# Or separately:
npm run dev          # Frontend only (localhost:5173)
cd src-tauri && cargo run   # Backend only
```

## Building

### Debug Build

```bash
cd src-tauri

# Build everything
cargo build

# Build only main app
cargo build --bin autoclock

# Build only media helper
cargo build --bin media-helper

# Run debug build
./target/debug/autoclock.exe
```

### Release Build

```bash
cd src-tauri
cargo build --release

# Executables at:
# - target/release/autoclock.exe
# - target/release/media-helper.exe
```

## Packaging (Installer)

```bash
# Create NSIS installer
npm run tauri:build

# Output: src-tauri/target/release/bundle/nsis/AutoClock_0.1.0_x64-setup.exe
```

The installer includes:
- `autoclock.exe` - Main application
- `media-helper.exe` - Media tracking helper (bundled via resources)
- WebView2 runtime

## Configuration

### tauri.conf.json

Key settings:
```json
{
  "bundle": {
    "resources": {
      "target/release/media-helper.exe": "./"  // Bundle media helper
    }
  }
}
```

### Cargo.toml

Two binaries are defined:
```toml
[package]
default-run = "autoclock"  # Required for Tauri to find main binary

[[bin]]
name = "media-helper"
path = "src/bin/media-helper.rs"
```

## Architecture Notes

### Media Tracking (Important)

The Windows Media Session API (`GlobalSystemMediaTransportControlsSessionManager`) does NOT work when called from within the Tauri process due to COM/WinRT conflicts with WebView2.

**Solution**: Separate `media-helper.exe` process that:
1. Runs independently with its own COM context
2. Queries media info via Windows Media Session API
3. Returns JSON to stdout
4. Is spawned by main app every 2 seconds

```
Main App (autoclock.exe)          Media Helper (media-helper.exe)
         │                                    │
         │── spawn process ──────────────────>│
         │                                    │── COM init
         │                                    │── Query MediaSession
         │<── JSON response ──────────────────│
         │                                    │── exit
```

### Window Tracking

Uses Win32 APIs:
- `GetForegroundWindow()` - Active window
- `EnumWindows()` - All visible windows
- `GetWindowThreadProcessId()` - Process info
- `QueryFullProcessImageName()` - Executable path

### Browser URL Extraction

Uses Windows UIAutomation to read browser address bars:
- Finds Edit controls in browser window
- Matches by AutomationId, Name, or ClassName
- Extracts URL via ValuePattern

Supported browsers: Chrome, Edge, Firefox, Brave, Opera, Vivaldi, Arc, etc.

## Database

SQLite database at: `%LOCALAPPDATA%/com.autoclock.desktop/autoclock.db`

Main table: `activity_log`
```sql
- id, timestamp, app_name, window_title
- exe_path, is_foreground, is_visible
- duration_seconds, domain, url, page_title
- media_title, media_artist, media_app, is_playing
- category
```

## Logs

Log file at: `%LOCALAPPDATA%/com.autoclock.desktop/logs/autoclock.log`

## Troubleshooting

### Media tracking not working
- Ensure `media-helper.exe` is in same directory as `autoclock.exe`
- Check if media app exposes SMTC (System Media Transport Controls)
- Some apps (VLC, foobar2000) need SMTC enabled in settings

### Browser URL not detected
- UIAutomation requires the browser window to be accessible
- Some private/incognito modes may block automation
- Minimized windows may not expose URL

### Build fails with "no such command: tauri"
```bash
# Install Tauri CLI locally (already in devDependencies)
npm install

# Or globally
cargo install tauri-cli
```

## Commands Reference

| Command | Description |
|---------|-------------|
| `npm install` | Install Node dependencies |
| `npm run dev` | Start Vite dev server |
| `npm run build` | Build frontend |
| `npm run tauri:dev` | Development with hot reload |
| `npm run tauri:build` | Create release installer |
| `cargo build` | Debug build (Rust) |
| `cargo build --release` | Release build (Rust) |
| `cargo run` | Run debug build |
| `cargo run --bin media-helper` | Run media helper only |
