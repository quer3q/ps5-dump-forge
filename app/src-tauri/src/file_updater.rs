//! Self-update of the Windows `.exe` and the Linux `.AppImage`: the one file is downloaded beside
//! itself, checked against SHA256SUMS, swapped in place (so `data/` stays) and started again.
// Built under `test` on any unix too, so its tests run on a Mac.
#![cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

/// The folder the update is staged and swapped in; refused when it can't be written.
fn ensure_writable(target: &Path) -> Result<PathBuf, String> {
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("{} has no parent folder", target.display()))?;
    let probe = parent.join(format!(
        ".ps5-dump-forge.write-probe-{}",
        std::process::id()
    ));
    let _ = fs::remove_file(&probe);
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            Ok(parent.to_path_buf())
        }
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Err(format!(
            "PS5 Dump Forge doesn't have permission to update itself in {}.",
            parent.display()
        )),
        Err(e) => Err(format!("couldn't write to {}: {e}", parent.display())),
    }
}

pub(crate) fn install(app: &AppHandle, state: &AppState, version: &str) -> Result<(), String> {
    let _updating = self_update::begin(state, version)?;
    let target = target().ok_or_else(|| {
        "PS5 Dump Forge can only update itself from its Windows app or Linux AppImage.".to_string()
    })?;
    let dir = ensure_writable(&target)?;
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
    let staged = make_runnable(&tmp).map_err(|e| format!("couldn't prepare the update: {e}"));
    let locked = staged.and_then(|()| self_update::lock_for_swap(state));
    if let Err(e) = locked {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = ps5_dump_forge_updater::put_in_place(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        self_update::unlock(state);
        return Err(format!("couldn't replace {}: {e}", target.display()));
    }
    #[cfg(unix)]
    let _ = fs::File::open(&dir).and_then(|d| d.sync_all());
    if let Err(e) = relaunch(&target) {
        self_update::unlock(state);
        return Err(format!("updated, but couldn't restart PS5 Dump Forge: {e}"));
    }
    app.exit(0);
    Ok(())
}

/// The download is created 0600; the AppImage must run.
fn make_runnable(file: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(file, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

/// Starts `target` once this process has exited: it holds Connect's ports 9883 and 8094.
#[cfg(not(windows))]
fn relaunch(target: &Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let appdir = std::env::var_os("APPDIR").map(PathBuf::from);
    let mut cmd = Command::new("/bin/sh");
    cmd.args([
        "-c",
        "i=0; while kill -0 \"$1\" 2>/dev/null && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; exec \"$2\"",
        "_",
        &std::process::id().to_string(),
    ])
    .arg(target);
    for (name, value) in env_changes(std::env::vars_os(), appdir.as_deref()) {
        match value {
            Some(v) => cmd.env(name, v),
            None => cmd.env_remove(name),
        };
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_| ())
}

#[cfg(windows)]
fn relaunch(target: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    // The path goes through the environment, never into the script text.
    Command::new("powershell")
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
