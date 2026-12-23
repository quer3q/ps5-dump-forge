//! Android's entry: the app of `main.rs`, as the library its activity loads. Empty on every other
//! platform, where `main.rs` is the program.

#[cfg(target_os = "android")]
#[path = "main.rs"]
mod app;

#[cfg(target_os = "android")]
#[tauri::mobile_entry_point]
fn run() {
    app::run_app();
}
