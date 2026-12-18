//! Self-update of the Windows `.exe` and the Linux `.AppImage`: the one file is downloaded beside
//! itself, checked against SHA256SUMS, swapped in place (so `data/` stays) and started again.
// Built under `test` on any unix too, so its tests run on a Mac.
#![cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]

use std::fs;
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::{AppState, release_asset, self_update};

/// The file an update replaces: the running `.AppImage` (Linux), this exe (Windows, release builds).
/// `None` for a dev run or a distro package: the browser download stays.
pub(crate) fn target() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    #[cfg(target_os = "linux")]
    {
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        ps5_dump_forge_core::running_appimage(&exe).and_then(|f| fs::canonicalize(f).ok())
    }
    #[cfg(not(target_os = "linux"))]
    {
        (!cfg!(debug_assertions)).then_some(exe)
    }
}

/// False where an update would be refused (Program Files): the browser download stays.
pub(crate) fn can_update() -> bool {
    target().is_some_and(|t| self_update::writable_parent(&t).is_ok())
}

/// Removes the downloads an update that never finished left beside the app.
pub(crate) fn sweep() {
    let Some(target) = target() else { return };
    let (Some(dir), Some(name)) = (target.parent(), target.file_name()) else {
        return;
    };
    let prefix = format!(".{}.update-", name.to_string_lossy());
    // A running download writes at least every minute (the stall timeout): an hour-old one is dead.
    let stale = |e: &fs::DirEntry| {
        (e.metadata().and_then(|m| m.modified()).ok())
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age.as_secs() > 3600)
    };
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let found = entry.file_name();
        let found = found.to_string_lossy();
        if found.starts_with(&prefix) && found.ends_with(".tmp") && stale(&entry) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

pub(crate) fn install(app: &AppHandle, state: &AppState, version: &str) -> Result<(), String> {
    let _updating = self_update::begin(state, version)?;
    let target = target().ok_or_else(|| {
        "PS5 Dump Forge can only update itself from its Windows app or Linux AppImage.".to_string()
    })?;
    let dir = self_update::writable_parent(&target)?;
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let tmp = dir.join(format!(".{name}.update-{}.tmp", std::process::id()));
    let _ = fs::remove_file(&tmp);

    self_update::emit_downloading(app, 0, None);
    // Removes `tmp` itself when the download or its check fails.
    ps5_dump_forge_updater::download_asset_to_file_with_progress(
        version,
        release_asset(),
        &tmp,
        |done, total| self_update::emit_downloading(app, done, total),
    )
    .map_err(|e| e.to_string())?;
    self_update::emit_installing(app);
    let staged =
        make_runnable(&tmp, &target).map_err(|e| format!("couldn't prepare the update: {e}"));
    let mut swapping = match staged.and_then(|()| self_update::lock_for_swap(state)) {
        Ok(guard) => guard,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
    };
    if let Err(e) = ps5_dump_forge_updater::put_in_place(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        *swapping = false;
        return Err(format!("couldn't replace {}: {e}", target.display()));
    }
    #[cfg(unix)]
    let _ = fs::File::open(&dir).and_then(|d| d.sync_all());
    if let Err(e) = relaunch(&target) {
        *swapping = false;
        return Err(format!("updated, but couldn't restart PS5 Dump Forge: {e}"));
    }
    drop(swapping);
    app.exit(0);
    Ok(())
}

/// The download is created 0600: it takes the mode of the AppImage it replaces.
fn make_runnable(file: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(file, fs::metadata(target)?.permissions())?;
    #[cfg(not(unix))]
    let _ = (file, target);
    Ok(())
}

/// Starts `target` once this process has exited.
#[cfg(not(windows))]
fn relaunch(target: &Path) -> std::io::Result<()> {
    let appdir = std::env::var_os("APPDIR").map(PathBuf::from);
    let mut cmd = self_update::after_exit("exec \"$2\"");
    cmd.arg(target);
    for (name, value) in env_changes(std::env::vars_os(), appdir.as_deref()) {
        match value {
            Some(v) => cmd.env(name, v),
            None => cmd.env_remove(name),
        };
    }
    cmd.spawn().map(|_| ())
}

#[cfg(windows)]
fn relaunch(target: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // Absolute: a bare name is looked up in the app's own folder first.
    let powershell = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .ok_or_else(|| std::io::Error::other("SystemRoot is not set"))?
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    // The path goes through the environment, never into the script text.
    Command::new(powershell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "Wait-Process -Id {} -Timeout 10 -ErrorAction SilentlyContinue; Start-Process -FilePath $env:FORGE_RELAUNCH",
                std::process::id()
            ),
        ])
        .env("FORGE_RELAUNCH", target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn()
        .map(|_| ())
}

/// What the old AppImage's runtime set for its own mount, undone for the new one: a name with
/// `None` is removed, with `Some` set to what is left of its `:` list outside `appdir`.
#[cfg(unix)]
fn env_changes(
    vars: impl Iterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
    appdir: Option<&Path>,
) -> Vec<(std::ffi::OsString, Option<std::ffi::OsString>)> {
    vars.filter_map(|(name, value)| {
        if ["APPIMAGE", "APPDIR", "ARGV0", "OWD"]
            .iter()
            .any(|n| name == *n)
        {
            return Some((name, None));
        }
        let dir = appdir?;
        let all: Vec<PathBuf> = std::env::split_paths(&value).collect();
        let kept: Vec<PathBuf> = all
            .iter()
            .filter(|p| !p.starts_with(dir))
            .cloned()
            .collect();
        if kept.len() == all.len() {
            return None;
        }
        Some((
            name,
            std::env::join_paths(kept).ok().filter(|v| !v.is_empty()),
        ))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn env_drops_the_old_mount_and_keeps_the_rest() {
        use super::*;
        let var = |k: &str, v: &str| (k.into(), v.into());
        let vars = vec![
            var("APPIMAGE", "/h/A.AppImage"),
            var("APPDIR", "/tmp/.mount_x"),
            var("PATH", "/tmp/.mount_x/usr/bin:/usr/bin:/tmp/.mount_x/bin"),
            var("QT_PLUGIN_PATH", "/tmp/.mount_x/usr/plugins"),
            var("HOME", "/home/u"),
            var("XDG_DATA_DIRS", "/tmp/.mount_xy/share:/usr/share"),
        ];
        let got = env_changes(vars.into_iter(), Some(Path::new("/tmp/.mount_x")));
        let got: Vec<_> = got
            .iter()
            .map(|(k, v)| (k.to_str().unwrap(), v.as_ref().and_then(|v| v.to_str())))
            .collect();
        assert_eq!(
            got,
            [
                ("APPIMAGE", None),
                ("APPDIR", None),
                ("PATH", Some("/usr/bin")),
                ("QT_PLUGIN_PATH", None),
            ]
        );
    }
}
