#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod gauge;
mod model;
mod palette;
mod providers;
mod settings;
#[cfg(windows)]
mod win32_ui;

use crate::palette::APP_VERSION;
use crate::providers::http::default_client;
use crate::settings::SettingsStore;

#[cfg(windows)]
fn attach_parent_console_if_interactive() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_OUTPUT_HANDLE};
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if out.is_null() {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    #[cfg(windows)]
    if !args.is_empty() {
        attach_parent_console_if_interactive();
    }

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("AI Usage Barometer {APP_VERSION}");
        return;
    }

    if args.iter().any(|a| a == "--quit") {
        #[cfg(windows)]
        {
            std::process::exit(win32_ui::quit_existing_instance());
        }
        #[cfg(not(windows))]
        {
            return;
        }
    }

    if args.iter().any(|a| a == "--json") {
        let force = args.iter().any(|a| a == "--force");
        let store = SettingsStore::default_store();
        let client = default_client();
        let usage = providers::fetch_all(&store, client.as_ref(), force, true);
        if let Ok(json) = serde_json::to_string(&usage) {
            println!("{json}");
        }
        return;
    }

    #[cfg(windows)]
    {
        std::process::exit(win32_ui::run_gui());
    }

    #[cfg(not(windows))]
    {
        eprintln!("AI Usage Barometer {APP_VERSION} GUI runs on Windows 10 (1903+) / Windows 11. Use --json or --version for headless checks.");
    }
}
