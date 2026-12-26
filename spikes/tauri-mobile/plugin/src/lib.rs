//! TASK-005 spike: sends the device position to a receiver every `intervalSeconds`, while the
//! app is in the foreground, in the background or behind a locked screen. The work happens in
//! native code (`android/`, `ios/`), so it keeps going when the webview is suspended. These
//! commands only pass their arguments through.

use serde_json::Value;
#[cfg(mobile)]
use tauri::Manager;
use tauri::{
    Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_tracker);

#[cfg(mobile)]
struct Tracker<R: Runtime>(tauri::plugin::PluginHandle<R>);

#[cfg(mobile)]
fn call<R: Runtime>(app: &tauri::AppHandle<R>, command: &str, args: Value) -> Result<Value, String> {
    app.state::<Tracker<R>>()
        .0
        .run_mobile_plugin::<Value>(command, args)
        .map_err(|e| e.to_string())
}

#[cfg(not(mobile))]
fn call<R: Runtime>(_app: &tauri::AppHandle<R>, _command: &str, _args: Value) -> Result<Value, String> {
    Err("the tracker runs on Android and iOS only".into())
}

/// Starts tracking: `{ url, device, intervalSeconds }`.
#[tauri::command]
fn start<R: Runtime>(app: tauri::AppHandle<R>, args: Value) -> Result<Value, String> {
    call(&app, "start", args)
}

/// Stops tracking.
#[tauri::command]
fn stop<R: Runtime>(app: tauri::AppHandle<R>) -> Result<Value, String> {
    call(&app, "stop", serde_json::json!({}))
}

/// `{ running, sent, failed, lastError, lastSentAt }`.
#[tauri::command]
fn status<R: Runtime>(app: tauri::AppHandle<R>) -> Result<Value, String> {
    call(&app, "status", serde_json::json!({}))
}

/// Asks for location (and, on Android 13+, notification) permission.
#[tauri::command]
fn request_permissions<R: Runtime>(app: tauri::AppHandle<R>) -> Result<Value, String> {
    call(&app, "requestPermissions", serde_json::json!({}))
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("tracker")
        .invoke_handler(tauri::generate_handler![start, stop, status, request_permissions])
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            _app.manage(Tracker(
                _api.register_android_plugin("com.raveconnect.spike.tracker", "TrackerPlugin")?,
            ));
            #[cfg(target_os = "ios")]
            _app.manage(Tracker(_api.register_ios_plugin(init_plugin_tracker)?));
            Ok(())
        })
        .build()
}
