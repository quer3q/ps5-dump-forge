//! What the macOS and the file (Windows, Linux) self-updates share: the version check, the busy
//! checks and the lock-out right before the swap.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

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
/// The caller holds the guard through the swap, so `quit_app` can't exit between its renames,
/// and sets it `false` when the swap or the relaunch fails.
pub(crate) fn lock_for_swap(state: &AppState) -> Result<MutexGuard<'_, bool>, String> {
    let mut quitting = state.quitting();
    if *quitting || busy(state) {
        return Err(BUSY.to_string());
    }
    *quitting = true;
    Ok(quitting)
}

pub(crate) const MOVE_FIRST: &str =
    "Move PS5 Dump Forge.app to Applications first, then open it again to update.";

/// The folder `target` is swapped in; refused when it can't be written.
pub(crate) fn writable_parent(target: &Path) -> Result<PathBuf, String> {
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("{} has no parent folder", target.display()))?;
    // Numbered: the update check and an install may probe at once.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let probe = parent.join(format!(
        ".ps5-dump-forge.write-probe-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_file(&probe);
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            Ok(parent.to_path_buf())
        }
        // A mounted `.dmg`.
        Err(e) if cfg!(target_os = "macos") && e.kind() == ErrorKind::ReadOnlyFilesystem => {
            Err(MOVE_FIRST.to_string())
        }
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Err(format!(
            "PS5 Dump Forge doesn't have permission to update itself in {}.",
            parent.display()
        )),
        Err(e) => Err(format!("couldn't write to {}: {e}", parent.display())),
    }
}

/// A detached `sh` that runs `then` once this process has exited (10 s at most): it holds
/// Connect's ports 9883 and 8094. `$2` is the caller's first `arg`.
#[cfg(unix)]
pub(crate) fn after_exit(then: &str) -> std::process::Command {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.arg("-c")
        .arg(format!(
            "i=0; while kill -0 \"$1\" 2>/dev/null && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; {then}"
        ))
        .arg("_")
        .arg(std::process::id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    cmd
}
