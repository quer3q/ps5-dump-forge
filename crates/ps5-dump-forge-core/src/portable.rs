//! The app dir: WebView data stays next to the app.

use std::path::{Path, PathBuf};

/// The folder holding the exe, or the one holding `X.app` / the running `.AppImage`
/// (`APPIMAGE` the file, `APPDIR` its mount). Never the working directory.
pub(crate) fn app_dir(exe: &Path) -> PathBuf {
    app_dir_in(exe, appimage_env())
}

/// The `.AppImage` file when `exe` runs from its mount.
pub fn running_appimage(exe: &Path) -> Option<PathBuf> {
    running_in(exe, appimage_env())
}

fn appimage_env() -> Option<(PathBuf, PathBuf)> {
    let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
    // The runtime builds APPDIR from TMPDIR unresolved, while `exe` is canonical: compare resolved.
    let mount = var("APPDIR").map(|m| std::fs::canonicalize(&m).unwrap_or(m));
    var("APPIMAGE").zip(mount)
}

fn running_in(exe: &Path, appimage: Option<(PathBuf, PathBuf)>) -> Option<PathBuf> {
    let dir = exe.parent().unwrap_or(Path::new(""));
    appimage
        .filter(|(_, mount)| dir.starts_with(mount))
        .map(|(file, _)| file)
}

fn app_dir_in(exe: &Path, appimage: Option<(PathBuf, PathBuf)>) -> PathBuf {
    let dir = exe.parent().unwrap_or(Path::new(""));
    if let Some(parent) = running_in(exe, appimage).as_deref().and_then(Path::parent) {
        return parent.to_path_buf();
    }
    let bundle = dir
        .parent()
        .filter(|_| dir.file_name().is_some_and(|n| n == "MacOS"))
        .filter(|contents| contents.file_name().is_some_and(|n| n == "Contents"))
        .and_then(Path::parent)
        .filter(|app| {
            app.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("app"))
        });
    match bundle.and_then(Path::parent) {
        Some(parent) => parent.to_path_buf(),
        None => dir.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appimage_only_when_exe_is_under_its_mount() {
        let img = || Some((PathBuf::from("/h/A.AppImage"), PathBuf::from("/tmp/.mnt_x")));
        let inside = Path::new("/tmp/.mnt_x/usr/bin/forge");
        assert_eq!(
            running_in(inside, img()),
            Some(PathBuf::from("/h/A.AppImage"))
        );
        assert_eq!(app_dir_in(inside, img()), PathBuf::from("/h"));
        let outside = Path::new("/usr/bin/forge");
        assert_eq!(running_in(outside, img()), None);
        assert_eq!(app_dir_in(outside, img()), PathBuf::from("/usr/bin"));
    }
}
