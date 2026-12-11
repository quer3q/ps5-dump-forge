//! In-app self-updater for macOS `.app` bundles: downloads the release `.dmg` over HTTPS,
//! verifies it against `SHA256SUMS`, mounts it read-only, verifies the `.app` inside, swaps the
//! running bundle atomically, and relaunches once this process exits.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::AppHandle;

use crate::{AppState, release_asset};

const BUNDLE_ID: &str = "io.github.quer3q.ps5-dump-forge";
const APP_NAME: &str = "PS5 Dump Forge.app";
static NEXT_WORK_ID: AtomicU64 = AtomicU64::new(1);

/// `true` when running inside a macOS `*.app/Contents/MacOS/<exe>` bundle.
pub(crate) fn is_bundled_app() -> bool {
    current_app_bundle().is_some()
}

fn current_app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = fs::canonicalize(exe).ok()?;
    app_bundle_from_exe(&exe)
}

fn app_bundle_from_exe(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    if macos.file_name() != Some(OsStr::new("MacOS")) {
        return None;
    }
    let contents = macos.parent()?;
    if contents.file_name() != Some(OsStr::new("Contents")) {
        return None;
    }
    let bundle = contents.parent()?;
    (bundle.extension() == Some(OsStr::new("app"))).then(|| bundle.to_path_buf())
}

fn is_translocated(bundle: &Path) -> bool {
    bundle
        .components()
        .any(|c| c.as_os_str() == "AppTranslocation")
}

fn ensure_writable(bundle: &Path) -> Result<PathBuf, String> {
    if is_translocated(bundle) {
        return Err(
            "Move PS5 Dump Forge.app to Applications first, then open it again to update."
                .to_string(),
        );
    }
    let meta = fs::symlink_metadata(bundle)
        .map_err(|e| format!("couldn't inspect {}: {e}", bundle.display()))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("{} is not an app bundle", bundle.display()));
    }
    let parent = bundle
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("{} has no parent folder", bundle.display()))?;
    let seq = NEXT_WORK_ID.fetch_add(1, Ordering::Relaxed);
    let probe = parent.join(format!(
        ".ps5-dump-forge.write-probe-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_file(&probe);
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            Ok(parent.to_path_buf())
        }
        Err(e) if e.kind() == ErrorKind::ReadOnlyFilesystem => Err(
            "Move PS5 Dump Forge.app to Applications first, then open it again to update."
                .to_string(),
        ),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Err(format!(
            "PS5 Dump Forge doesn't have permission to update itself in {}.",
            parent.display()
        )),
        Err(e) => Err(format!("couldn't write to {}: {e}", parent.display())),
    }
}

struct UpdatingFlag<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for UpdatingFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

struct WorkGuard {
    work_dir: PathBuf,
    mount_dir: Option<PathBuf>,
    staged_app: Option<PathBuf>,
}

impl WorkGuard {
    fn detach(&mut self) {
        if let Some(mnt) = self.mount_dir.take() {
            detach_dmg(&mnt);
        }
    }

    fn disarm_staged(&mut self) {
        self.staged_app = None;
    }
}

impl Drop for WorkGuard {
    fn drop(&mut self) {
        self.detach();
        if let Some(staged) = self.staged_app.take() {
            let _ = fs::remove_dir_all(staged);
        }
        let _ = fs::remove_dir_all(&self.work_dir);
    }
}

fn detach_dmg(mnt: &Path) {
    let ok = Command::new("/usr/bin/hdiutil")
        .arg("detach")
        .arg(mnt)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        let _ = Command::new("/usr/bin/hdiutil")
            .args(["detach", "-force"])
            .arg(mnt)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn run_checked(cmd: &mut Command, what: &str) -> Result<String, String> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{what} couldn't start: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let detail = [stderr.trim(), stdout.trim()]
            .into_iter()
            .find(|s| !s.is_empty())
            .unwrap_or("command failed");
        return Err(format!("{what}: {detail}"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn plist_value(plist: &Path, key: &str) -> Result<String, String> {
    let expr = format!("Print :{key}");
    let mut cmd = Command::new("/usr/libexec/PlistBuddy");
    cmd.args(["-c", &expr]).arg(plist);
    run_checked(&mut cmd, &format!("reading {key}"))
}

fn expected_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x86_64"
    }
}

fn verify_app_bundle(app: &Path, expected_version: &str) -> Result<(), String> {
    if !app.is_dir() {
        return Err(format!("{} is missing from the update", app.display()));
    }
    let plist = app.join("Contents/Info.plist");
    if !plist.is_file() {
        return Err("the downloaded app has no Contents/Info.plist".to_string());
    }
    let id = plist_value(&plist, "CFBundleIdentifier")?;
    if id != BUNDLE_ID {
        return Err(format!("unexpected app identifier {id:?}"));
    }
    let ver = plist_value(&plist, "CFBundleShortVersionString")?;
    if ver != expected_version {
        return Err(format!(
            "the downloaded app is version {ver}, expected {expected_version}"
        ));
    }
    let exe = plist_value(&plist, "CFBundleExecutable")?;
    if exe.is_empty() || exe == "." || exe == ".." || exe.contains('/') {
        return Err(format!("invalid CFBundleExecutable {exe:?}"));
    }
    let exe_path = app.join("Contents/MacOS").join(&exe);
    if !exe_path.is_file() {
        return Err(format!("missing app executable {}", exe_path.display()));
    }
    let mut lipo = Command::new("/usr/bin/lipo");
    lipo.arg("-archs").arg(&exe_path);
    let archs = run_checked(&mut lipo, "checking app architecture")?;
    if !archs.split_whitespace().any(|a| a == expected_arch()) {
        return Err(format!(
            "downloaded app architecture [{archs}] does not match {}",
            expected_arch()
        ));
    }
    let mut sign = Command::new("/usr/bin/codesign");
    sign.args(["--verify", "--deep", "--strict"]).arg(app);
    run_checked(&mut sign, "verifying downloaded app signature")?;
    Ok(())
}

fn find_dmg_app(mnt: &Path) -> Result<PathBuf, String> {
    let preferred = mnt.join(APP_NAME);
    if preferred.is_dir() {
        return Ok(preferred);
    }
    let mut found = Vec::new();
    let entries =
        fs::read_dir(mnt).map_err(|e| format!("couldn't read mounted update image: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension() == Some(OsStr::new("app")) && path.is_dir() {
            found.push(path);
        }
    }
    match found.as_slice() {
        [only] => Ok(only.clone()),
        [] => Err("no .app bundle found inside the downloaded .dmg".to_string()),
        _ => Err("multiple .app bundles found inside the downloaded .dmg".to_string()),
    }
}

fn stage_update(
    base: Option<&str>,
    version: &str,
    asset: &str,
    target_app: &Path,
    target_parent: &Path,
) -> Result<(WorkGuard, PathBuf), String> {
    let seq = NEXT_WORK_ID.fetch_add(1, Ordering::Relaxed);
    let work_dir = std::env::temp_dir().join(format!(
        "ps5-dump-forge-update-{}-{seq}-{version}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&work_dir);
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&work_dir)
        .map_err(|e| format!("couldn't create temporary folder: {e}"))?;
    let mut guard = WorkGuard {
        work_dir: work_dir.clone(),
        mount_dir: None,
        staged_app: None,
    };

    let dmg = work_dir.join("update.dmg");
    match base {
        Some(b) => ps5_dump_forge_updater::download_asset_to_file_from(b, version, asset, &dmg),
        None => ps5_dump_forge_updater::download_asset_to_file(version, asset, &dmg),
    }
    .map_err(|e| e.to_string())?;

    let mnt = work_dir.join("mnt");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&mnt)
        .map_err(|e| format!("couldn't create mount folder: {e}"))?;
    let mut attach = Command::new("/usr/bin/hdiutil");
    attach
        .args([
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mnt)
        .arg(&dmg);
    run_checked(&mut attach, "opening update disk image")?;
    guard.mount_dir = Some(mnt.clone());

    let new_app = find_dmg_app(&mnt)?;
    verify_app_bundle(&new_app, version)?;

    let target_name = target_app
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(APP_NAME);
    let staged = target_parent.join(format!(
        ".{target_name}.update-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&staged);
    guard.staged_app = Some(staged.clone());

    let mut copy = Command::new("/usr/bin/ditto");
    copy.arg(&new_app).arg(&staged);
    run_checked(&mut copy, "copying new app bundle")?;
    verify_app_bundle(&staged, version)?;

    guard.detach();
    let _ = fs::remove_file(&dmg);
    Ok((guard, staged))
}

fn swap_bundle(target_app: &Path, staged: &Path, guard: &mut WorkGuard) -> Result<(), String> {
    let parent = target_app
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("{} has no parent folder", target_app.display()))?;
    let name = target_app
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(APP_NAME);
    let seq = NEXT_WORK_ID.fetch_add(1, Ordering::Relaxed);
    let backup = parent.join(format!(".{name}.backup-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&backup);

    fs::rename(target_app, &backup)
        .map_err(|e| format!("couldn't replace {}: {e}", target_app.display()))?;
    if let Err(e) = fs::rename(staged, target_app) {
        let _ = fs::rename(&backup, target_app);
        return Err(format!(
            "couldn't place new app at {}: {e}",
            target_app.display()
        ));
    }
    guard.disarm_staged();
    let _ = fs::remove_dir_all(&backup);
    let _ = fs::File::open(parent).and_then(|d| d.sync_all());
    Ok(())
}

fn spawn_relaunch(target_app: &Path) -> Result<(), String> {
    let pid = std::process::id().to_string();
    Command::new("/bin/sh")
        .args([
            "-c",
            "i=0; while kill -0 \"$1\" 2>/dev/null && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; sleep 0.2; exec /usr/bin/open \"$2\"",
            "_",
            &pid,
        ])
        .arg(target_app)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("updated, but couldn't restart PS5 Dump Forge: {e}"))
}

pub(crate) fn install(app: &AppHandle, state: &AppState, version: &str) -> Result<(), String> {
    let current = env!("CARGO_PKG_VERSION");
    if !ps5_dump_forge_updater::plain_version(version)
        || !ps5_dump_forge_updater::is_newer(version, current)
    {
        return Err(format!("version must be X.Y.Z, newer than {current}"));
    }
    if state.updating.swap(true, Ordering::SeqCst) {
        return Err("an update is already in progress".to_string());
    }
    let _updating = UpdatingFlag(&state.updating);

    let target_app = current_app_bundle().ok_or_else(|| {
        "PS5 Dump Forge can only update itself when run from its .app bundle.".to_string()
    })?;
    let target_parent = ensure_writable(&target_app)?;

    if (state.peers_active)() || state.running.load(Ordering::SeqCst) > 0 || *state.quitting() {
        return Err(
            "Can't update while jobs are running or a paired device is connected.".to_string(),
        );
    }

    let (mut guard, staged) =
        stage_update(None, version, release_asset(), &target_app, &target_parent)?;

    // Re-check idleness and lock out new jobs / peer writes right before swapping.
    {
        let mut quitting = state.quitting();
        if *quitting || (state.peers_active)() || state.running.load(Ordering::SeqCst) > 0 {
            return Err(
                "Can't update while jobs are running or a paired device is connected.".to_string(),
            );
        }
        *quitting = true;
    }

    if let Err(e) = swap_bundle(&target_app, &staged, &mut guard) {
        *state.quitting() = false;
        return Err(e);
    }
    drop(guard);

    if let Err(e) = spawn_relaunch(&target_app) {
        *state.quitting() = false;
        return Err(e);
    }
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn bundle_path_is_resolved_only_inside_an_app_bundle() {
        assert_eq!(
            app_bundle_from_exe(Path::new(
                "/Applications/PS5 Dump Forge.app/Contents/MacOS/PS5 Dump Forge"
            )),
            Some(PathBuf::from("/Applications/PS5 Dump Forge.app"))
        );
        assert_eq!(
            app_bundle_from_exe(Path::new("/Users/dev/target/release/Forge")),
            None
        );
        assert!(is_translocated(Path::new(
            "/private/var/folders/xx/yy/T/AppTranslocation/1234/d/PS5 Dump Forge.app"
        )));
        assert!(!is_translocated(Path::new(
            "/Applications/PS5 Dump Forge.app"
        )));
    }

    fn make_bundle(dir: &Path, bundle_id: &str, version: &str) -> PathBuf {
        let app = dir.join(APP_NAME);
        let macos = app.join("Contents/MacOS");
        fs::create_dir_all(&macos).unwrap();
        let exe = macos.join("PS5 Dump Forge");
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict>\n\
             <key>CFBundleIdentifier</key><string>{bundle_id}</string>\n\
             <key>CFBundleExecutable</key><string>PS5 Dump Forge</string>\n\
             <key>CFBundleShortVersionString</key><string>{version}</string>\n\
             </dict></plist>\n"
        );
        fs::write(app.join("Contents/Info.plist"), plist).unwrap();
        let out = Command::new("/usr/bin/codesign")
            .args(["--force", "--deep", "-s", "-"])
            .arg(&app)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "codesign failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        app
    }

    fn make_dmg(src_app: &Path, dmg: &Path) {
        let dmg_src = dmg.parent().unwrap().join("dmg-src");
        fs::create_dir_all(&dmg_src).unwrap();
        let status = Command::new("/usr/bin/ditto")
            .arg(src_app)
            .arg(dmg_src.join(APP_NAME))
            .status()
            .unwrap();
        assert!(status.success());
        let out = Command::new("/usr/bin/hdiutil")
            .args([
                "create",
                "-format",
                "ULMO",
                "-fs",
                "APFS",
                "-volname",
                "PS5 Dump Forge",
                "-srcfolder",
            ])
            .arg(&dmg_src)
            .args(["-ov"])
            .arg(dmg)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "hdiutil create failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn sha256_hex(path: &Path) -> String {
        let out = Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .unwrap()
            .to_string()
    }

    fn serve_files(files: Vec<(String, Vec<u8>)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/releases", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for s in listener.incoming() {
                let mut s = s.unwrap();
                let (mut req, mut buf) = (Vec::new(), [0u8; 1024]);
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => req.extend_from_slice(&buf[..n]),
                    }
                }
                let text = String::from_utf8_lossy(&req);
                let path = text.split(' ').nth(1).unwrap_or("");
                let resp = match files.iter().find(|(p, _)| p == path) {
                    Some((_, body)) => {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        [head.as_bytes(), body].concat()
                    }
                    None => {
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_vec()
                    }
                };
                let _ = s.write_all(&resp);
            }
        });
        base
    }

    #[test]
    fn dmg_update_stages_verifies_and_replaces_installed_bundle() {
        let root = std::env::temp_dir().join(format!("forge-mac-upd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let install_dir = root.join("Applications");
        let build_dir = root.join("build");
        fs::create_dir_all(&install_dir).unwrap();
        fs::create_dir_all(&build_dir).unwrap();

        let installed = make_bundle(&install_dir, BUNDLE_ID, "0.6.3");
        let built_new = make_bundle(&build_dir, BUNDLE_ID, "99.0.0");
        let dmg = root.join("new.dmg");
        make_dmg(&built_new, &dmg);

        let asset = release_asset();
        let asset_name = asset.replace("{v}", "99.0.0");
        let dmg_bytes = fs::read(&dmg).unwrap();
        let sums = format!("{}  {asset_name}\n", sha256_hex(&dmg));
        let base = serve_files(vec![
            ("/releases/v99.0.0/SHA256SUMS".into(), sums.into_bytes()),
            (format!("/releases/v99.0.0/{asset_name}"), dmg_bytes),
        ]);

        let parent = ensure_writable(&installed).unwrap();
        let (mut guard, staged) =
            stage_update(Some(&base), "99.0.0", asset, &installed, &parent).unwrap();
        swap_bundle(&installed, &staged, &mut guard).unwrap();
        drop(guard);

        assert_eq!(
            plist_value(
                &installed.join("Contents/Info.plist"),
                "CFBundleShortVersionString"
            )
            .unwrap(),
            "99.0.0"
        );
        verify_app_bundle(&installed, "99.0.0").unwrap();
        // No staging or backup folders left behind next to the installed bundle.
        let leftovers: Vec<_> = fs::read_dir(&install_dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name()))
            .collect();
        assert_eq!(leftovers, [OsStr::new(APP_NAME)]);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn wrong_bundle_id_in_dmg_is_rejected_without_touching_installed_bundle() {
        let root = std::env::temp_dir().join(format!("forge-mac-badid-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let install_dir = root.join("Applications");
        let build_dir = root.join("build");
        fs::create_dir_all(&install_dir).unwrap();
        fs::create_dir_all(&build_dir).unwrap();

        let installed = make_bundle(&install_dir, BUNDLE_ID, "0.6.3");
        let built_bad = make_bundle(&build_dir, "com.example.wrong", "99.0.0");
        let dmg = root.join("bad.dmg");
        make_dmg(&built_bad, &dmg);

        let asset = release_asset();
        let asset_name = asset.replace("{v}", "99.0.0");
        let dmg_bytes = fs::read(&dmg).unwrap();
        let sums = format!("{}  {asset_name}\n", sha256_hex(&dmg));
        let base = serve_files(vec![
            ("/releases/v99.0.0/SHA256SUMS".into(), sums.into_bytes()),
            (format!("/releases/v99.0.0/{asset_name}"), dmg_bytes),
        ]);

        let parent = ensure_writable(&installed).unwrap();
        let err = match stage_update(Some(&base), "99.0.0", asset, &installed, &parent) {
            Ok(_) => panic!("expected wrong bundle id to fail"),
            Err(e) => e,
        };
        assert!(err.contains("unexpected app identifier"), "{err}");
        assert_eq!(
            plist_value(
                &installed.join("Contents/Info.plist"),
                "CFBundleShortVersionString"
            )
            .unwrap(),
            "0.6.3"
        );
        let leftovers: Vec<_> = fs::read_dir(&install_dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name()))
            .collect();
        assert_eq!(leftovers, [OsStr::new(APP_NAME)]);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn failed_swap_rolls_back_the_original_bundle() {
        let root = std::env::temp_dir().join(format!(
            "forge-mac-rollback-{}-{}",
            std::process::id(),
            NEXT_WORK_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        let install_dir = root.join("Applications");
        fs::create_dir_all(&install_dir).unwrap();

        let installed = make_bundle(&install_dir, BUNDLE_ID, "0.6.3");
        let missing_staged = install_dir.join(".missing-staged.app");
        let mut guard = WorkGuard {
            work_dir: root.join("work"),
            mount_dir: None,
            staged_app: Some(missing_staged.clone()),
        };

        let err = swap_bundle(&installed, &missing_staged, &mut guard).unwrap_err();
        assert!(err.contains("couldn't place new app"), "{err}");
        assert_eq!(
            plist_value(
                &installed.join("Contents/Info.plist"),
                "CFBundleShortVersionString"
            )
            .unwrap(),
            "0.6.3"
        );
        verify_app_bundle(&installed, "0.6.3").unwrap();
        let leftovers: Vec<_> = fs::read_dir(&install_dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name()))
            .collect();
        assert_eq!(leftovers, [OsStr::new(APP_NAME)]);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn bundle_verification_rejects_wrong_version_and_tampered_signature() {
        let root = std::env::temp_dir().join(format!(
            "forge-mac-verify-{}-{}",
            std::process::id(),
            NEXT_WORK_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let app = make_bundle(&root, BUNDLE_ID, "0.6.4");
        assert!(verify_app_bundle(&app, "0.6.4").is_ok());

        let err = verify_app_bundle(&app, "0.6.5").unwrap_err();
        assert!(err.contains("version 0.6.4, expected 0.6.5"), "{err}");

        // Tamper with a signed resource/file inside the bundle without re-signing.
        fs::write(app.join("Contents/MacOS/extra"), b"tamper").unwrap();
        let err = verify_app_bundle(&app, "0.6.4").unwrap_err();
        assert!(err.contains("verifying downloaded app signature"), "{err}");

        fs::remove_dir_all(&root).unwrap();
    }
}
