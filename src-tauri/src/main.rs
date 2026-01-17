// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Initialize media manager BEFORE Tauri starts
    // This runs before any Tauri/WebView2 COM initialization
    #[cfg(windows)]
    {
        println!();
        println!("  ╔══════════════════════════════╗");
        println!("  ║       AutoClock v0.1         ║");
        println!("  ╚══════════════════════════════╝");
        println!();
        print!("  ● Initializing media manager... ");
        let success = autoclock_lib::init_media_early();
        if success {
            println!("✓");
        } else {
            println!("✗");
        }
        println!();
    }
    
    // Now start Tauri
    autoclock_lib::run();
}
