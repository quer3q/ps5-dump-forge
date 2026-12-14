//! What the macOS and the file (Windows, Linux) self-updates share: the version check, the busy
//! checks and the lock-out right before the swap.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter};

use crate::AppState;

const PROGRESS_EVENT: &str = "update://progress";

pub(crate) fn emit_downloading(app: &AppHandle, done: u64, total: Option<u64>) {
    let _ = app.emit(
        PROGRESS_EVENT,
        serde_json::json!({
            "stage": "downloading",
            "done": done,
            "total": total,
        }),
    );
}

pub(crate) fn emit_installing(app: &AppHandle) {
    let _ = app.emit(
        PROGRESS_EVENT,
        serde_json::json!({
            "stage": "installing",
            "done": serde_json::Value::Null,
            "total": serde_json::Value::Null,
        }),
    );
}

pub(crate) struct UpdatingFlag<'a>(&'a AtomicBool);

impl Drop for UpdatingFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

const BUSY: &str = "Can't update while jobs are running or a paired device is connected.";

fn busy(state: &AppState) -> bool {
    (state.peers_active)() || state.running.load(Ordering::SeqCst) > 0
}

/// Checks `version`, marks an update as running (cleared when the flag drops) and refuses when busy.
pub(crate) fn begin<'a>(state: &'a AppState, version: &str) -> Result<UpdatingFlag<'a>, String> {
    let current = env!("CARGO_PKG_VERSION");
    if !ps5_dump_forge_updater::plain_version(version)
        || !ps5_dump_forge_updater::is_newer(version, current)
    {
        return Err(format!("version must be X.Y.Z, newer than {current}"));
    }
    if state.updating.swap(true, Ordering::SeqCst) {
        return Err("an update is already in progress".to_string());
    }
    let flag = UpdatingFlag(&state.updating);
    if busy(state) || *state.quitting() {
        return Err(BUSY.to_string());
    }
    Ok(flag)
}

/// Re-checks idleness and locks out new jobs right before the swap. A peer op admitted after this
/// is cut by Connect's shutdown at exit (its unrenamed files removed), as with a plain Quit.
pub(crate) fn lock_for_swap(state: &AppState) -> Result<(), String> {
    let mut quitting = state.quitting();
    if *quitting || busy(state) {
        return Err(BUSY.to_string());
    }
    *quitting = true;
    Ok(())
}

/// After a failed swap or relaunch the app is usable again.
pub(crate) fn unlock(state: &AppState) {
    *state.quitting() = false;
}
