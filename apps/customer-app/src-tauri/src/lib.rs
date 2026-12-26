//! customer-app's Tauri shell (ADR-005). The UI is the Vue app in `../src`; it calls api over
//! HTTP itself, so the shell has no commands or plugins yet. Capabilities: `capabilities/`.

/// Starts the app: the desktop `main` and the mobile entry point both call this.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running customer-app");
}
