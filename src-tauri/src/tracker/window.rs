use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowInfo {
    pub app_name: String,
    pub window_title: String,
    pub exe_path: String,
    pub exe_name: String,
    pub is_browser: bool,
    pub hwnd: isize,
}

/// Cached window info with timestamp for debouncing
#[derive(Debug, Clone)]
pub struct CachedWindowInfo {
    pub info: Option<WindowInfo>,
    pub timestamp: Instant,
}

/// Idle detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdleStatus {
    pub is_idle: bool,
    pub idle_duration_ms: u64,
}

// Global cache for debouncing - stores last check timestamp
static LAST_CHECK_MS: AtomicU64 = AtomicU64::new(0);
static LAST_HWND: AtomicU64 = AtomicU64::new(0);

/// Minimum interval between window checks in milliseconds
const DEBOUNCE_INTERVAL_MS: u64 = 100;

/// Default idle threshold in milliseconds (5 minutes)
pub const DEFAULT_IDLE_THRESHOLD_MS: u64 = 300_000;

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
        IsWindowVisible, IsIconic, GetWindowRect,
    };
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
    };
    use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};

    /// Browser executables for detection
    const BROWSER_EXECUTABLES: &[&str] = &[
        "chrome.exe",
        "msedge.exe",
        "firefox.exe",
        "brave.exe",
        "opera.exe",
        "vivaldi.exe",
        "chromium.exe",
        "safari.exe",
        "waterfox.exe",
        "librewolf.exe",
    ];

    /// Extract exe info from path
    fn extract_exe_info(exe_path: &str) -> (String, String, bool) {
        let exe_name = exe_path
            .split('\\')
            .last()
            .or_else(|| exe_path.split('/').last())
            .unwrap_or("")
            .to_string();

        let app_name = exe_name
            .strip_suffix(".exe")
            .or_else(|| exe_name.strip_suffix(".EXE"))
            .unwrap_or(&exe_name)
            .to_string();

        let is_browser = BROWSER_EXECUTABLES
            .iter()
            .any(|b| exe_name.eq_ignore_ascii_case(b));

        (app_name, exe_name, is_browser)
    }

    /// Get window title safely
    fn get_window_title(hwnd: HWND) -> Option<String> {
        unsafe {
            let mut title_buffer = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, &mut title_buffer);
            if title_len > 0 {
                Some(String::from_utf16_lossy(&title_buffer[..title_len as usize]))
            } else {
                None
            }
        }
    }

    /// Get process exe path safely
    fn get_process_exe_path(process_id: u32) -> Option<String> {
        unsafe {
            let process_handle = OpenProcess(
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                false,
                process_id,
            );

            match process_handle {
                Ok(handle) => {
                    let mut path_buffer = [0u16; 512];
                    let path_len = GetModuleFileNameExW(handle, None, &mut path_buffer);
                    let _ = CloseHandle(handle);

                    if path_len > 0 {
                        Some(String::from_utf16_lossy(&path_buffer[..path_len as usize]))
                    } else {
                        None
                    }
                }
                Err(_) => None,
            }
        }
    }

    /// Get window info for a specific HWND
    fn get_window_info_for_hwnd(hwnd: HWND) -> Option<WindowInfo> {
        unsafe {
            // Get window title
            let window_title = get_window_title(hwnd).unwrap_or_default();

            // Get process ID
            let mut process_id: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut process_id));

            if process_id == 0 {
                return None;
            }

            // Get exe path
            let exe_path = get_process_exe_path(process_id).unwrap_or_default();

            // Extract exe info
            let (app_name, exe_name, is_browser) = extract_exe_info(&exe_path);

            Some(WindowInfo {
                app_name,
                window_title,
                exe_path,
                exe_name,
                is_browser,
                hwnd: hwnd.0 as isize,
            })
        }
    }

    /// Get the current foreground window info
    pub fn get_foreground_window() -> Option<WindowInfo> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }
            get_window_info_for_hwnd(hwnd)
        }
    }

    /// Get foreground window with debouncing to reduce CPU usage
    /// Returns cached result if called within DEBOUNCE_INTERVAL_MS
    pub fn get_foreground_window_debounced() -> Option<WindowInfo> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }

            let current_hwnd = hwnd.0 as u64;
            let last_hwnd = LAST_HWND.load(Ordering::Relaxed);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let last_check = LAST_CHECK_MS.load(Ordering::Relaxed);

            // If same window and within debounce interval, skip detailed info gathering
            if current_hwnd == last_hwnd && now.saturating_sub(last_check) < DEBOUNCE_INTERVAL_MS {
                // Return minimal info - the caller can use cached data
                return None;
            }

            // Update cache
            LAST_HWND.store(current_hwnd, Ordering::Relaxed);
            LAST_CHECK_MS.store(now, Ordering::Relaxed);

            get_window_info_for_hwnd(hwnd)
        }
    }

    /// Check if the system is idle (no mouse/keyboard activity)
    pub fn get_idle_status() -> IdleStatus {
        unsafe {
            let mut last_input_info = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };

            if GetLastInputInfo(&mut last_input_info).as_bool() {
                let current_tick = GetTickCount();
                let idle_ms = current_tick.saturating_sub(last_input_info.dwTime) as u64;

                IdleStatus {
                    is_idle: idle_ms >= DEFAULT_IDLE_THRESHOLD_MS,
                    idle_duration_ms: idle_ms,
                }
            } else {
                // Failed to get input info, assume not idle
                IdleStatus {
                    is_idle: false,
                    idle_duration_ms: 0,
                }
            }
        }
    }

    /// Check if idle with custom threshold
    pub fn is_idle_with_threshold(threshold_ms: u64) -> bool {
        let status = get_idle_status();
        status.idle_duration_ms >= threshold_ms
    }

    /// Window with its rectangle for occlusion checking
    #[derive(Clone)]
    struct WindowWithRect {
        info: WindowInfo,
        rect: RECT,
    }

    /// Check if a window passes basic visibility checks (not minimized, has size)
    fn is_window_candidate(hwnd: HWND) -> Option<RECT> {
        unsafe {
            // Must be visible
            if !IsWindowVisible(hwnd).as_bool() {
                return None;
            }
            
            // Must not be minimized
            if IsIconic(hwnd).as_bool() {
                return None;
            }
            
            // Must have actual size on screen
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_err() {
                return None;
            }
            
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            
            // Filter out windows that are too small (less than 100x50 pixels)
            if width < 100 || height < 50 {
                return None;
            }
            
            // NOTE: Removed WS_EX_TOOLWINDOW and WS_EX_NOACTIVATE filters
            // because they incorrectly filter out valid apps like Task Manager
            
            Some(rect)
        }
    }

    /// Minimum percentage of window area that must be visible to count as "visible"
    /// 25% = window must have at least 25% of its area not covered by other windows
    const MIN_VISIBLE_PERCENTAGE: f64 = 25.0;

    /// Calculate the area of a rectangle
    fn rect_area(rect: &RECT) -> i64 {
        let width = (rect.right - rect.left) as i64;
        let height = (rect.bottom - rect.top) as i64;
        width * height
    }

    /// Calculate the intersection area between two rectangles
    fn rect_intersection_area(a: &RECT, b: &RECT) -> i64 {
        let left = a.left.max(b.left);
        let top = a.top.max(b.top);
        let right = a.right.min(b.right);
        let bottom = a.bottom.min(b.bottom);
        
        if left < right && top < bottom {
            let width = (right - left) as i64;
            let height = (bottom - top) as i64;
            width * height
        } else {
            0 // No intersection
        }
    }

    /// Calculate what percentage of a window is covered by windows in front of it
    /// Returns true if the window is too occluded (less than MIN_VISIBLE_PERCENTAGE visible)
    fn is_window_occluded(window_rect: &RECT, windows_in_front: &[RECT]) -> bool {
        let total_area = rect_area(window_rect);
        if total_area == 0 {
            return true;
        }

        // Calculate total covered area (simplified - doesn't handle overlapping covers perfectly)
        // For a more accurate calculation we'd need to compute the union of intersections
        // But this approximation works well enough for our use case
        let mut max_single_cover: i64 = 0;
        let mut total_covered: i64 = 0;
        
        for front_rect in windows_in_front {
            let intersection = rect_intersection_area(window_rect, front_rect);
            if intersection > 0 {
                total_covered += intersection;
                max_single_cover = max_single_cover.max(intersection);
            }
        }

        // Use the larger of: single biggest cover, or total (capped at 100%)
        // This handles both "one big window covers it" and "multiple windows together cover it"
        let effective_covered = max_single_cover.max(total_covered.min(total_area));
        let covered_percentage = (effective_covered as f64 / total_area as f64) * 100.0;
        let visible_percentage = 100.0 - covered_percentage;

        // Window is occluded if less than MIN_VISIBLE_PERCENTAGE is visible
        visible_percentage < MIN_VISIBLE_PERCENTAGE
    }

    /// Get all visible windows that are actually visible (not occluded by other windows)
    /// EnumWindows returns windows in Z-order (front to back), so we can check occlusion
    pub fn get_all_visible_windows() -> Vec<WindowInfo> {
        use std::cell::RefCell;

        // Thread-local storage for collecting windows with their rectangles
        thread_local! {
            static WINDOW_COLLECTOR: RefCell<Vec<WindowWithRect>> = RefCell::new(Vec::with_capacity(64));
        }

        unsafe extern "system" fn enum_callback(hwnd: HWND, _: LPARAM) -> BOOL {
            // Check if window is a candidate (visible, not minimized, has size)
            if let Some(rect) = is_window_candidate(hwnd) {
                if let Some(title) = get_window_title(hwnd) {
                    if !title.is_empty() {
                        let mut process_id: u32 = 0;
                        GetWindowThreadProcessId(hwnd, Some(&mut process_id));

                        if process_id != 0 {
                            if let Some(exe_path) = get_process_exe_path(process_id) {
                                if !exe_path.is_empty() {
                                    let (app_name, exe_name, is_browser) =
                                        extract_exe_info(&exe_path);

                                    let info = WindowInfo {
                                        app_name,
                                        window_title: title,
                                        exe_path,
                                        exe_name,
                                        is_browser,
                                        hwnd: hwnd.0 as isize,
                                    };

                                    let window_with_rect = WindowWithRect { info, rect };

                                    // Use thread-local storage
                                    WINDOW_COLLECTOR.with(|collector| {
                                        if let Ok(mut windows) = collector.try_borrow_mut() {
                                            windows.push(window_with_rect);
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
            }
            BOOL(1) // Continue enumeration
        }

        // Clear and collect
        WINDOW_COLLECTOR.with(|collector| {
            if let Ok(mut windows) = collector.try_borrow_mut() {
                windows.clear();
            }
        });

        unsafe {
            let _ = EnumWindows(Some(enum_callback), LPARAM(0));
        }

        // Extract and filter windows - only keep non-occluded ones
        // EnumWindows gives us windows in Z-order (front to back)
        WINDOW_COLLECTOR.with(|collector| {
            let windows = collector.try_borrow().map(|w| w.clone()).unwrap_or_default();
            
            let mut visible_windows: Vec<WindowInfo> = Vec::new();
            let mut rects_in_front: Vec<RECT> = Vec::new();
            
            for window in windows {
                // Check if this window is completely occluded by windows in front
                if !is_window_occluded(&window.rect, &rects_in_front) {
                    visible_windows.push(window.info);
                    rects_in_front.push(window.rect);
                }
            }
            
            visible_windows
        })
    }

    /// Get visible windows with filter
    pub fn get_visible_windows_filtered<F>(filter: F) -> Vec<WindowInfo>
    where
        F: Fn(&WindowInfo) -> bool,
    {
        get_all_visible_windows()
            .into_iter()
            .filter(filter)
            .collect()
    }
}

#[cfg(windows)]
pub use windows_impl::*;

#[cfg(not(windows))]
pub fn get_foreground_window() -> Option<WindowInfo> {
    None
}

#[cfg(not(windows))]
pub fn get_foreground_window_debounced() -> Option<WindowInfo> {
    None
}

#[cfg(not(windows))]
pub fn get_idle_status() -> IdleStatus {
    IdleStatus {
        is_idle: false,
        idle_duration_ms: 0,
    }
}

#[cfg(not(windows))]
pub fn is_idle_with_threshold(_threshold_ms: u64) -> bool {
    false
}

#[cfg(not(windows))]
pub fn get_all_visible_windows() -> Vec<WindowInfo> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn get_visible_windows_filtered<F>(_filter: F) -> Vec<WindowInfo>
where
    F: Fn(&WindowInfo) -> bool,
{
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_info_equality() {
        let w1 = WindowInfo {
            app_name: "test".to_string(),
            window_title: "Test Window".to_string(),
            exe_path: "C:\\test.exe".to_string(),
            exe_name: "test.exe".to_string(),
            is_browser: false,
            hwnd: 123,
        };

        let w2 = w1.clone();
        assert_eq!(w1, w2);
    }

    #[test]
    fn test_idle_status_default() {
        let status = IdleStatus {
            is_idle: false,
            idle_duration_ms: 0,
        };
        assert!(!status.is_idle);
        assert_eq!(status.idle_duration_ms, 0);
    }
}
