//! TASK-005 spike: background location (tauri-plugin-tracker) and push
//! (tauri-plugin-notifications with FCM and APNs).

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_tracker::init())
        .plugin(tauri_plugin_notifications::init())
        .run(tauri::generate_context!())
        .expect("error while running the spike");
}
