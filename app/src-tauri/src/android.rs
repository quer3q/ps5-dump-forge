//! What the app needs from Android itself, through `ForgePlugin.kt`: the storage volumes, opening links
//! and folders, and a foreground service while a job runs.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::Deserialize;
use tauri::Wry;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};

const PACKAGE: &str = "io.github.sarbazipsdel.ps5dumpforge";

/// How long the service outlives the last job, so the next one in the queue finds it running.
const LINGER: Duration = Duration::from_secs(3);

static PLUGIN: OnceLock<PluginHandle<Wry>> = OnceLock::new();
static TURNS: OnceLock<Mutex<Sender<bool>>> = OnceLock::new();

#[derive(Clone, Debug, Deserialize)]
pub struct Volume {
    pub path: PathBuf,
    /// Android's own name for it, in the system's language.
    pub name: String,
}

#[derive(Deserialize)]
struct Volumes {
    volumes: Vec<Volume>,
}

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("forge")
        .setup(|_, api| {
            let plugin = api.register_android_plugin(PACKAGE, "ForgePlugin")?;
            let _ = PLUGIN.set(plugin);
            let (turns, heard) = channel();
            let _ = TURNS.set(Mutex::new(turns));
            std::thread::Builder::new()
                .name("forge-keep-awake".into())
                .spawn(move || {
                    while let Ok(mut on) = heard.recv() {
                        // Off only once nothing starts within `LINGER`.
                        while !on {
                            match heard.recv_timeout(LINGER) {
                                Ok(next) => on = next,
                                Err(RecvTimeoutError::Timeout) => break,
                                Err(RecvTimeoutError::Disconnected) => return,
                            }
                        }
                        if let Err(e) = call::<()>("keepAwake", serde_json::json!({ "on": on })) {
                            eprintln!("PS5 Dump Forge: keepAwake: {e}");
                        }
                    }
                })?;
            ps5_dump_forge_core::set_awake_hook(|on| {
                if let Some(turns) = TURNS.get() {
                    let _ = turns.lock().unwrap_or_else(|e| e.into_inner()).send(on);
                }
            });
            Ok(())
        })
        .build()
}

/// Waits for the activity's main thread, so never call it from there.
fn call<T: serde::de::DeserializeOwned>(
    command: &str,
    args: serde_json::Value,
) -> Result<T, String> {
    let plugin = PLUGIN.get().ok_or("the Android side hasn't started")?;
    plugin
        .run_mobile_plugin(command, args)
        .map_err(|e| e.to_string())
}

/// Shared storage first, then the SD cards and USB drives mounted now.
pub fn volumes() -> Vec<Volume> {
    match call::<Volumes>("volumes", serde_json::json!({})) {
        Ok(v) => v.volumes,
        Err(e) => {
            eprintln!("PS5 Dump Forge: volumes: {e}");
            // `HOME` is the shared storage (MainActivity.kt).
            std::env::home_dir()
                .into_iter()
                .map(|path| Volume {
                    name: path.display().to_string(),
                    path,
                })
                .collect()
        }
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    call("openUrl", serde_json::json!({ "url": url }))
}

pub fn open_folder(path: &Path) -> Result<(), String> {
    call("openFolder", serde_json::json!({ "path": path }))
}
