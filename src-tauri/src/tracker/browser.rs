use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserTab {
    pub browser: String,
    pub domain: String,
    pub page_title: String,
    pub full_url: Option<String>,
}

/// Browser-Konfiguration für bekannte Browser
struct BrowserConfig {
    name: &'static str,
    suffixes: &'static [&'static str],
}

const KNOWN_BROWSERS: &[BrowserConfig] = &[
    BrowserConfig {
        name: "Google Chrome",
        suffixes: &[" - Google Chrome", " - Chrome"],
    },
    BrowserConfig {
        name: "Microsoft Edge",
        suffixes: &[" - Microsoft Edge", " - Edge", " - Microsoft​ Edge"], // includes zero-width space variant
    },
    BrowserConfig {
        name: "Mozilla Firefox",
        suffixes: &[" - Mozilla Firefox", " - Firefox", " — Mozilla Firefox"],
    },
    BrowserConfig {
        name: "Brave",
        suffixes: &[" - Brave", " - Brave Browser"],
    },
    BrowserConfig {
        name: "Opera",
        suffixes: &[" - Opera", " - Opera GX", " - Opera Browser"],
    },
    BrowserConfig {
        name: "Vivaldi",
        suffixes: &[" - Vivaldi", " - Vivaldi Browser"],
    },
    BrowserConfig {
        name: "Arc",
        suffixes: &[" - Arc", " — Arc"],
    },
    BrowserConfig {
        name: "Safari",
        suffixes: &[" - Safari", " — Safari"],
    },
    BrowserConfig {
        name: "Waterfox",
        suffixes: &[" - Waterfox", " — Waterfox"],
    },
    BrowserConfig {
        name: "Tor Browser",
        suffixes: &[" - Tor Browser"],
    },
    BrowserConfig {
        name: "Chromium",
        suffixes: &[" - Chromium"],
    },
    BrowserConfig {
        name: "LibreWolf",
        suffixes: &[" - LibreWolf", " — LibreWolf"],
    },
    BrowserConfig {
        name: "Zen Browser",
        suffixes: &[" - Zen Browser", " - Zen"],
    },
    BrowserConfig {
        name: "Floorp",
        suffixes: &[" - Floorp", " — Floorp"],
    },
];

/// Known domain mappings from title patterns to actual domains
const KNOWN_DOMAINS: &[(&str, &str)] = &[
    // Video & Streaming
    ("YouTube", "youtube.com"),
    ("Twitch", "twitch.tv"),
    ("Netflix", "netflix.com"),
    ("Prime Video", "primevideo.com"),
    ("Disney+", "disneyplus.com"),
    ("Hulu", "hulu.com"),
    ("HBO Max", "max.com"),
    ("Crunchyroll", "crunchyroll.com"),
    ("Vimeo", "vimeo.com"),
    ("Dailymotion", "dailymotion.com"),
    
    // Social Media
    ("Twitter", "twitter.com"),
    ("X ", "x.com"),
    (" / X", "x.com"),
    ("Facebook", "facebook.com"),
    ("Instagram", "instagram.com"),
    ("LinkedIn", "linkedin.com"),
    ("Reddit", "reddit.com"),
    ("TikTok", "tiktok.com"),
    ("Pinterest", "pinterest.com"),
    ("Tumblr", "tumblr.com"),
    ("Mastodon", "mastodon.social"),
    ("Bluesky", "bsky.app"),
    ("Threads", "threads.net"),
    
    // Development
    ("GitHub", "github.com"),
    ("GitLab", "gitlab.com"),
    ("Bitbucket", "bitbucket.org"),
    ("Stack Overflow", "stackoverflow.com"),
    ("Stack Exchange", "stackexchange.com"),
    ("Dev.to", "dev.to"),
    ("CodePen", "codepen.io"),
    ("JSFiddle", "jsfiddle.net"),
    ("Replit", "replit.com"),
    ("HackerNews", "news.ycombinator.com"),
    ("Hacker News", "news.ycombinator.com"),
    ("Crates.io", "crates.io"),
    ("npm", "npmjs.com"),
    ("PyPI", "pypi.org"),
    ("Docker Hub", "hub.docker.com"),
    ("Vercel", "vercel.com"),
    ("Netlify", "netlify.com"),
    ("Heroku", "heroku.com"),
    ("DigitalOcean", "digitalocean.com"),
    ("AWS Console", "console.aws.amazon.com"),
    ("Azure Portal", "portal.azure.com"),
    ("Google Cloud", "console.cloud.google.com"),
    
    // Documentation & Learning
    ("MDN", "developer.mozilla.org"),
    ("W3Schools", "w3schools.com"),
    ("freeCodeCamp", "freecodecamp.org"),
    ("Coursera", "coursera.org"),
    ("Udemy", "udemy.com"),
    ("Khan Academy", "khanacademy.org"),
    ("edX", "edx.org"),
    ("Codecademy", "codecademy.com"),
    ("LeetCode", "leetcode.com"),
    ("HackerRank", "hackerrank.com"),
    ("Exercism", "exercism.org"),
    
    // AI & Tools
    ("ChatGPT", "chat.openai.com"),
    ("Claude", "claude.ai"),
    ("Anthropic", "anthropic.com"),
    ("Perplexity", "perplexity.ai"),
    ("Midjourney", "midjourney.com"),
    ("Hugging Face", "huggingface.co"),
    ("Replicate", "replicate.com"),
    ("Notion AI", "notion.so"),
    ("Copilot", "github.com/features/copilot"),
    
    // Productivity & Office
    ("Google Docs", "docs.google.com"),
    ("Google Sheets", "sheets.google.com"),
    ("Google Slides", "slides.google.com"),
    ("Google Drive", "drive.google.com"),
    ("Google Calendar", "calendar.google.com"),
    ("Google Meet", "meet.google.com"),
    ("Gmail", "mail.google.com"),
    ("Outlook", "outlook.com"),
    ("Outlook.com", "outlook.live.com"),
    ("OneDrive", "onedrive.live.com"),
    ("Office 365", "office.com"),
    ("Microsoft 365", "microsoft365.com"),
    ("Notion", "notion.so"),
    ("Trello", "trello.com"),
    ("Asana", "asana.com"),
    ("Jira", "atlassian.net"),
    ("Confluence", "atlassian.net"),
    ("Monday.com", "monday.com"),
    ("Airtable", "airtable.com"),
    ("Figma", "figma.com"),
    ("Canva", "canva.com"),
    ("Miro", "miro.com"),
    
    // Communication
    ("Discord", "discord.com"),
    ("Slack", "slack.com"),
    ("Teams", "teams.microsoft.com"),
    ("Zoom", "zoom.us"),
    ("WhatsApp", "web.whatsapp.com"),
    ("Telegram", "web.telegram.org"),
    ("Messenger", "messenger.com"),
    ("Signal", "signal.org"),
    
    // Shopping & Services
    ("Amazon", "amazon.com"),
    ("eBay", "ebay.com"),
    ("Etsy", "etsy.com"),
    ("AliExpress", "aliexpress.com"),
    ("Walmart", "walmart.com"),
    ("Target", "target.com"),
    ("Best Buy", "bestbuy.com"),
    
    // Search & Reference
    ("Google", "google.com"),
    ("Google Search", "google.com"),
    ("Bing", "bing.com"),
    ("DuckDuckGo", "duckduckgo.com"),
    ("Wikipedia", "wikipedia.org"),
    ("Wolfram|Alpha", "wolframalpha.com"),
    
    // News & Media
    ("The New York Times", "nytimes.com"),
    ("BBC", "bbc.com"),
    ("CNN", "cnn.com"),
    ("The Guardian", "theguardian.com"),
    ("Reuters", "reuters.com"),
    ("Medium", "medium.com"),
    ("Substack", "substack.com"),
    
    // Music
    ("Spotify", "open.spotify.com"),
    ("SoundCloud", "soundcloud.com"),
    ("Apple Music", "music.apple.com"),
    ("YouTube Music", "music.youtube.com"),
    ("Bandcamp", "bandcamp.com"),
    ("Deezer", "deezer.com"),
    
    // Finance
    ("PayPal", "paypal.com"),
    ("Stripe", "stripe.com"),
    ("Coinbase", "coinbase.com"),
    ("Binance", "binance.com"),
    ("Robinhood", "robinhood.com"),
    
    // Gaming
    ("Steam", "store.steampowered.com"),
    ("Epic Games", "epicgames.com"),
    ("GOG", "gog.com"),
    ("itch.io", "itch.io"),
    ("Roblox", "roblox.com"),
];

/// Valid TLDs for domain detection
const VALID_TLDS: &[&str] = &[
    "com", "org", "net", "io", "ai", "dev", "co", "tv", "gg", "app",
    "edu", "gov", "mil", "me", "info", "biz", "xyz", "online", "site",
    "tech", "cloud", "sh", "so", "to", "fm", "ly", "cc", "us", "uk",
    "de", "fr", "es", "it", "nl", "pl", "ru", "cn", "jp", "kr", "in",
    "au", "ca", "br", "mx", "za", "nz", "at", "ch", "be", "se", "no",
    "dk", "fi", "ie", "pt", "cz", "hu", "ro", "bg", "hr", "sk", "si",
];

/// Extract domain and title from browser window title
/// Format is usually: "Page Title - Browser Name" or "Page Title - Domain - Browser"
pub fn get_browser_url(window_title: &str) -> Option<BrowserTab> {
    if window_title.is_empty() {
        return None;
    }

    let (title, browser) = extract_browser_and_title(window_title);
    let domain = extract_domain_from_title(&title);

    Some(BrowserTab {
        browser,
        domain,
        page_title: title,
        full_url: None, // UIAutomation would be needed for actual URL
    })
}

/// Extracts browser name and page title from window title
fn extract_browser_and_title(window_title: &str) -> (String, String) {
    let mut title = window_title.to_string();
    
    for browser_config in KNOWN_BROWSERS {
        for suffix in browser_config.suffixes {
            if title.ends_with(suffix) {
                title = title.strip_suffix(suffix).unwrap_or(&title).to_string();
                return (title, browser_config.name.to_string());
            }
        }
    }
    
    // Fallback: Try to detect browser from common patterns
    // Some browsers might use em-dash (—) or en-dash (–) instead of hyphen
    let dash_patterns = [" - ", " — ", " – "];
    for dash in dash_patterns {
        if let Some(last_dash_pos) = title.rfind(dash) {
            let potential_browser = &title[last_dash_pos + dash.len()..];
            let browser_lower = potential_browser.to_lowercase();
            
            // Check if it looks like a browser name
            let browser_keywords = ["chrome", "firefox", "edge", "safari", "opera", "brave", "vivaldi", "arc", "browser"];
            if browser_keywords.iter().any(|kw| browser_lower.contains(kw)) {
                let page_title = title[..last_dash_pos].to_string();
                return (page_title, potential_browser.trim().to_string());
            }
        }
    }
    
    (title, "Unknown".to_string())
}

fn extract_domain_from_title(title: &str) -> String {
    // 1. Check known domain mappings first (most reliable)
    for (name, domain) in KNOWN_DOMAINS {
        if title.contains(name) {
            return domain.to_string();
        }
    }

    // 2. Check for full URL pattern (https://domain.com/...)
    if let Some(domain) = extract_domain_from_url_pattern(title) {
        return domain;
    }

    // 3. Try to find domain-like pattern in title parts
    if let Some(domain) = extract_domain_pattern(title) {
        return domain;
    }

    // 4. Look for domain at the end of title (common pattern: "Page Title | domain.com")
    if let Some(domain) = extract_domain_from_end(title) {
        return domain;
    }

    // 5. Default: use first part of title as identifier
    extract_fallback_identifier(title)
}

/// Extract domain from URL pattern (e.g., "https://example.com/path")
fn extract_domain_from_url_pattern(title: &str) -> Option<String> {
    // Look for protocol patterns
    for protocol in &["https://", "http://", "://"] {
        if let Some(start) = title.find(protocol) {
            let after_protocol = &title[start + protocol.len()..];
            
            // Find the end of domain (first / or space or end of string)
            let end_pos = after_protocol
                .find(|c: char| c == '/' || c == ' ' || c == '?' || c == '#')
                .unwrap_or(after_protocol.len());
            
            let domain = &after_protocol[..end_pos];
            
            // Validate it looks like a domain
            if is_valid_domain(domain) {
                return Some(normalize_domain(domain));
            }
        }
    }
    None
}

/// Extract domain-like pattern from title parts
fn extract_domain_pattern(title: &str) -> Option<String> {
    // Split by common separators
    for part in title.split(&[' ', '-', '|', ':', '—', '–', '•', '/', '(', ')'][..]) {
        let trimmed = part.trim();
        
        if is_valid_domain(trimmed) {
            return Some(normalize_domain(trimmed));
        }
    }
    None
}

/// Extract domain from the end of title (pattern: "Title | domain.com")
fn extract_domain_from_end(title: &str) -> Option<String> {
    // Check last segment after common separators
    let separators = [" | ", " - ", " — ", " – ", " · ", " • "];
    
    for sep in separators {
        if let Some(pos) = title.rfind(sep) {
            let last_part = title[pos + sep.len()..].trim();
            
            // Check if it's a domain (but not a browser name)
            if is_valid_domain(last_part) && !is_browser_name(last_part) {
                return Some(normalize_domain(last_part));
            }
        }
    }
    None
}

/// Check if a string looks like a valid domain
fn is_valid_domain(s: &str) -> bool {
    let s = s.trim().to_lowercase();
    
    // Must contain a dot
    if !s.contains('.') {
        return false;
    }
    
    // Should not contain spaces
    if s.contains(' ') {
        return false;
    }
    
    // Check if it has a valid TLD
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    
    let tld = parts.last().unwrap();
    
    // TLD should be alphabetic and in our valid list (or be short enough to be reasonable)
    if VALID_TLDS.contains(tld) {
        return true;
    }
    
    // Accept unknown TLDs if they look reasonable (2-6 alphabetic chars)
    tld.len() >= 2 && tld.len() <= 6 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

/// Normalize domain (lowercase, remove port, www)
fn normalize_domain(domain: &str) -> String {
    let mut d = domain.trim().to_lowercase();
    
    // Remove port if present
    if let Some(colon_pos) = d.find(':') {
        d = d[..colon_pos].to_string();
    }
    
    // Optionally remove www. prefix for cleaner display
    // Uncomment if desired:
    // if d.starts_with("www.") {
    //     d = d[4..].to_string();
    // }
    
    d
}

/// Check if the string is a known browser name
fn is_browser_name(s: &str) -> bool {
    let lower = s.to_lowercase();
    let browser_names = [
        "chrome", "firefox", "edge", "safari", "opera", "brave", 
        "vivaldi", "arc", "waterfox", "chromium", "tor browser",
        "librewolf", "google chrome", "microsoft edge", "mozilla firefox"
    ];
    browser_names.iter().any(|name| lower.contains(name))
}

/// Fallback: extract identifier from first part of title
fn extract_fallback_identifier(title: &str) -> String {
    // Try to get the first meaningful segment
    let separators = [" - ", " | ", " — ", " – ", ": "];
    
    for sep in separators {
        if let Some(pos) = title.find(sep) {
            let first_part = title[..pos].trim();
            if !first_part.is_empty() && first_part.len() <= 50 {
                return first_part.to_lowercase();
            }
        }
    }
    
    // Just use the whole title (truncated)
    title
        .trim()
        .to_lowercase()
        .chars()
        .take(50)
        .collect()
}

// ============================================================================
// UIAutomation Implementation (Windows only)
// ============================================================================

/// Get browser URL via UIAutomation (Windows only)
/// 
/// This function attempts to read the actual URL from the browser's address bar
/// using Windows UIAutomation APIs. This requires the Win32_System_Com and
/// additional UIAutomation features to be enabled in Cargo.toml.
/// 
/// To enable full UIAutomation support, add these features to windows dependency:
/// ```toml
/// [target.'cfg(windows)'.dependencies.windows]
/// features = [
///     "Win32_System_Com",
///     "Win32_UI_Accessibility",
///     # ... other features
/// ]
/// ```
/// 
/// Browser-specific automation IDs for address bars:
/// - Chrome/Edge: "addressEditBox" or "view_id_omnibox_edit_field"
/// - Firefox: "urlbar-input"  
/// - Brave: Similar to Chrome
/// - Opera: Similar to Chrome
#[cfg(windows)]
pub fn get_browser_url_via_uiautomation(hwnd: isize, browser_name: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoInitializeEx, CoCreateInstance, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationElement,
        TreeScope_Descendants, TreeScope_Children, TreeScope_Subtree,
        UIA_EditControlTypeId, UIA_ControlTypePropertyId,
        IUIAutomationValuePattern, UIA_ValuePatternId,
        UIA_LegacyIAccessiblePatternId, IUIAutomationLegacyIAccessiblePattern,
    };
    use windows::Win32::Foundation::HWND;
    use windows::core::Interface;
    
    log::info!("⚙ Browser » Starting URL extraction for browser: '{}', hwnd: {}", browser_name, hwnd);
    
    unsafe {
        // Initialize COM - use APARTMENTTHREADED for UI Automation (more compatible)
        let com_result = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        log::debug!("⚙ Browser » COM init result: {:?}", com_result);
        
        // Create UI Automation instance
        let automation: IUIAutomation = match CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL) {
            Ok(a) => {
                log::debug!("⚙ Browser » Created UIAutomation instance successfully");
                a
            },
            Err(e) => {
                log::error!("⚙ Browser » Failed to create UIAutomation: {:?}", e);
                return None;
            }
        };
        
        // Get element from window handle
        let hwnd_win = HWND(hwnd as *mut _);
        let element: IUIAutomationElement = match automation.ElementFromHandle(hwnd_win) {
            Ok(e) => {
                log::debug!("⚙ Browser » Got element from handle successfully");
                e
            },
            Err(e) => {
                log::error!("⚙ Browser » Failed to get element from handle: {:?}", e);
                return None;
            }
        };
        
        // Log root element info
        if let Ok(name) = element.CurrentName() {
            log::debug!("⚙ Browser » Root element name: '{}'", name);
        }
        if let Ok(class) = element.CurrentClassName() {
            log::debug!("⚙ Browser » Root element class: '{}'", class);
        }
        
        // Create condition to find Edit controls
        let edit_type_variant = windows::core::VARIANT::from(UIA_EditControlTypeId.0 as i32);
        let condition = match automation.CreatePropertyCondition(UIA_ControlTypePropertyId, &edit_type_variant) {
            Ok(c) => c,
            Err(e) => {
                log::error!("⚙ Browser » Failed to create condition: {:?}", e);
                return None;
            }
        };
        
        // Try different tree scopes
        let scopes = [
            (TreeScope_Descendants, "Descendants"),
            (TreeScope_Subtree, "Subtree"),
            (TreeScope_Children, "Children"),
        ];
        
        for (scope, scope_name) in scopes {
            log::debug!("⚙ Browser » Searching with TreeScope::{}", scope_name);
            
            let elements = match element.FindAll(scope, &condition) {
                Ok(e) => e,
                Err(e) => {
                    log::debug!("⚙ Browser » FindAll failed for {}: {:?}", scope_name, e);
                    continue;
                }
            };
            
            let count = elements.Length().unwrap_or(0);
            log::info!("⚙ Browser » Found {} Edit controls with {}", count, scope_name);
            
            if count == 0 {
                continue;
            }
            
            // Address bar automation IDs vary by browser
            let address_bar_ids: Vec<&str> = match browser_name.to_lowercase().as_str() {
                s if s.contains("chrome") || s.contains("edge") || s.contains("brave") || s.contains("opera") || s.contains("vivaldi") => {
                    vec!["edit", "addresseditbox", "view_id_omnibox_edit_field", "omnibox", "address", "url"]
                }
                s if s.contains("firefox") || s.contains("waterfox") || s.contains("librewolf") || s.contains("floorp") || s.contains("zen") => {
                    vec!["urlbar-input", "urlbar", "url", "address"]
                }
                _ => {
                    vec!["edit", "addresseditbox", "view_id_omnibox_edit_field", "urlbar-input", "urlbar", "omnibox", "address", "url"]
                }
            };
            
            // Address bar name patterns (case-insensitive)
            let address_bar_names = ["address", "url", "adresse", "location", "omnibox", "search or enter", "such", "eingeben"];
            
            for i in 0..count {
                if let Ok(elem) = elements.GetElement(i) {
                    let mut is_address_bar = false;
                    let mut debug_auto_id = String::new();
                    let mut debug_name = String::new();
                    let mut debug_class = String::new();
                    
                    // Get element info for debugging
                    if let Ok(auto_id) = elem.CurrentAutomationId() {
                        debug_auto_id = auto_id.to_string();
                    }
                    if let Ok(name) = elem.CurrentName() {
                        debug_name = name.to_string();
                    }
                    if let Ok(class) = elem.CurrentClassName() {
                        debug_class = class.to_string();
                    }
                    
                    log::debug!("⚙ Browser » Edit[{}]: AutomationId='{}', Name='{}', ClassName='{}'", 
                              i, debug_auto_id, debug_name, debug_class);
                    
                    // Check AutomationId
                    if !debug_auto_id.is_empty() {
                        let auto_id_lower = debug_auto_id.to_lowercase();
                        if address_bar_ids.iter().any(|id| auto_id_lower.contains(&id.to_lowercase())) {
                            is_address_bar = true;
                            log::info!("⚙ Browser » Matched address bar by AutomationId: '{}'", debug_auto_id);
                        }
                    }
                    
                    // Check by Name property
                    if !is_address_bar && !debug_name.is_empty() {
                        let name_lower = debug_name.to_lowercase();
                        if address_bar_names.iter().any(|n| name_lower.contains(n)) {
                            is_address_bar = true;
                            log::info!("⚙ Browser » Matched address bar by Name: '{}'", debug_name);
                        }
                    }
                    
                    // For Chrome/Edge: The address bar often has class "OmniboxViewViews" or similar
                    if !is_address_bar && !debug_class.is_empty() {
                        let class_lower = debug_class.to_lowercase();
                        if class_lower.contains("omnibox") || class_lower.contains("address") || class_lower.contains("url") {
                            is_address_bar = true;
                            log::info!("⚙ Browser » Matched address bar by ClassName: '{}'", debug_class);
                        }
                    }
                    
                    // Try to extract URL from any potential address bar
                    if is_address_bar {
                        // Method 1: ValuePattern
                        if let Ok(pattern) = elem.GetCurrentPattern(UIA_ValuePatternId) {
                            if let Ok(value_pattern) = pattern.cast::<IUIAutomationValuePattern>() {
                                if let Ok(value) = value_pattern.CurrentValue() {
                                    let url = value.to_string();
                                    log::info!("⚙ Browser » ValuePattern returned: '{}'", url);
                                    if !url.is_empty() && (url.contains("://") || url.contains(".") || url.starts_with("about:")) {
                                        log::info!("⚙ Browser » SUCCESS! Extracted URL: {}", url);
                                        return Some(url);
                                    }
                                }
                            } else {
                                log::debug!("⚙ Browser » Could not cast to IUIAutomationValuePattern");
                            }
                        } else {
                            log::debug!("⚙ Browser » GetCurrentPattern(ValuePattern) failed");
                        }
                        
                        // Method 2: LegacyIAccessiblePattern (backup)
                        if let Ok(pattern) = elem.GetCurrentPattern(UIA_LegacyIAccessiblePatternId) {
                            if let Ok(legacy_pattern) = pattern.cast::<IUIAutomationLegacyIAccessiblePattern>() {
                                if let Ok(value) = legacy_pattern.CurrentValue() {
                                    let url = value.to_string();
                                    log::info!("⚙ Browser » LegacyAccessible returned: '{}'", url);
                                    if !url.is_empty() && (url.contains("://") || url.contains(".") || url.starts_with("about:")) {
                                        log::info!("⚙ Browser » SUCCESS via Legacy! Extracted URL: {}", url);
                                        return Some(url);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            
            // If we found elements but no URL, continue to next scope
        }
        
        // Fallback: Try to find ANY Edit control with a URL-like value
        log::debug!("⚙ Browser » Fallback: checking all Edit controls for URL-like values...");
        if let Ok(elements) = element.FindAll(TreeScope_Descendants, &condition) {
            let count = elements.Length().unwrap_or(0);
            for i in 0..count {
                if let Ok(elem) = elements.GetElement(i) {
                    if let Ok(pattern) = elem.GetCurrentPattern(UIA_ValuePatternId) {
                        if let Ok(value_pattern) = pattern.cast::<IUIAutomationValuePattern>() {
                            if let Ok(value) = value_pattern.CurrentValue() {
                                let text = value.to_string();
                                // Check if it looks like a URL
                                if text.starts_with("http://") || text.starts_with("https://") || 
                                    text.starts_with("file://") || text.starts_with("about:") ||
                                    text.starts_with("chrome://") || text.starts_with("edge://") {
                                    log::info!("⚙ Browser » FALLBACK SUCCESS! Found URL: {}", text);
                                    return Some(text);
                                }
                            }
                        }
                    }
                }
            }
        }
        
        log::warn!("⚙ Browser » Could not extract URL from browser window '{}'", browser_name);
        None
    }
}

#[cfg(not(windows))]
pub fn get_browser_url_via_uiautomation(_hwnd: isize, _browser_name: &str) -> Option<String> {
    None
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chrome_title_parsing() {
        let result = get_browser_url("GitHub - octocat/Hello-World - Google Chrome").unwrap();
        assert_eq!(result.browser, "Google Chrome");
        assert_eq!(result.domain, "github.com");
    }

    #[test]
    fn test_firefox_title_parsing() {
        let result = get_browser_url("YouTube - Mozilla Firefox").unwrap();
        assert_eq!(result.browser, "Mozilla Firefox");
        assert_eq!(result.domain, "youtube.com");
    }

    #[test]
    fn test_edge_title_parsing() {
        let result = get_browser_url("Stack Overflow - Where Developers Learn - Microsoft Edge").unwrap();
        assert_eq!(result.browser, "Microsoft Edge");
        assert_eq!(result.domain, "stackoverflow.com");
    }

    #[test]
    fn test_vivaldi_title_parsing() {
        let result = get_browser_url("Reddit - Pair Programming - Vivaldi").unwrap();
        assert_eq!(result.browser, "Vivaldi");
        assert_eq!(result.domain, "reddit.com");
    }

    #[test]
    fn test_domain_from_url_pattern() {
        let result = get_browser_url("https://example.com/test - Google Chrome").unwrap();
        assert_eq!(result.domain, "example.com");
    }

    #[test]
    fn test_domain_pattern_detection() {
        let result = get_browser_url("My Page | mysite.io - Chrome").unwrap();
        assert_eq!(result.domain, "mysite.io");
    }

    #[test]
    fn test_empty_title() {
        let result = get_browser_url("");
        assert!(result.is_none());
    }

    #[test]
    fn test_unknown_browser() {
        let result = get_browser_url("Some Page Title").unwrap();
        assert_eq!(result.browser, "Unknown");
    }

    #[test]
    fn test_valid_domain_detection() {
        assert!(is_valid_domain("example.com"));
        assert!(is_valid_domain("sub.example.org"));
        assert!(is_valid_domain("my-site.io"));
        assert!(!is_valid_domain("not a domain"));
        assert!(!is_valid_domain("nodot"));
    }

    #[test]
    fn test_ai_domains() {
        let result = get_browser_url("Claude - Anthropic - Google Chrome").unwrap();
        assert_eq!(result.domain, "claude.ai");
        
        let result2 = get_browser_url("ChatGPT - Chrome").unwrap();
        assert_eq!(result2.domain, "chat.openai.com");
    }

    #[test]
    fn test_arc_browser() {
        let result = get_browser_url("Notion - My Workspace — Arc").unwrap();
        assert_eq!(result.browser, "Arc");
        assert_eq!(result.domain, "notion.so");
    }
}
