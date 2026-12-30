//! The system's own open dialog, for `Picker.tsx`.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use rfd::{AsyncFileDialog, FileHandle};
use tauri::{Manager, WebviewWindow};

type Picked = Pin<Box<dyn Future<Output = Option<Vec<PathBuf>>> + Send>>;

fn one(f: impl Future<Output = Option<FileHandle>> + Send + 'static) -> Picked {
    Box::pin(async move { f.await.map(|h| vec![h.path().to_path_buf()]) })
}

/// `kind`: `file`, `files`, `folder` or `either` (a file or a folder, macOS only). `None`: cancelled.
#[tauri::command]
pub async fn pick_system(
    window: WebviewWindow,
    kind: String,
    title: String,
    extensions: Option<Vec<String>>,
    start: Option<PathBuf>,
) -> Result<Option<Vec<PathBuf>>, String> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<Picked, String>>();
    let app = window.app_handle().clone();
    // The dialog is made on the main thread and awaited off it.
    let picked = tauri::async_runtime::spawn_blocking(move || {
        // A folder that is gone would keep the dialog from opening on Windows.
        let start = start.filter(|p| p.is_dir());
        app.run_on_main_thread(move || {
            let mut dialog = AsyncFileDialog::new().set_title(&title).set_parent(&window);
            if let Some(start) = start {
                dialog = dialog.set_directory(start);
            }
            if let Some(mut ext) = extensions {
                // GTK matches a filter's case.
                if cfg!(target_os = "linux") {
                    ext.extend(ext.clone().iter().map(|e| e.to_uppercase()));
                }
                dialog = dialog.add_filter(&title, &ext);
            }
            let _ = tx.send(match kind.as_str() {
                "file" => Ok(one(dialog.pick_file())),
                "folder" => Ok(one(dialog.pick_folder())),
                "files" => {
                    let f = dialog.pick_files();
                    Ok(Box::pin(async move {
                        let all = f.await?;
                        Some(all.iter().map(|h| h.path().to_path_buf()).collect())
                    }))
                }
                #[cfg(target_os = "macos")]
                "either" => Ok(one(dialog.pick_file_or_folder())),
                _ => Err(format!("no system dialog for {kind}")),
            });
        })
        .map_err(|e| e.to_string())?;
        let dialog = rx.recv().map_err(|e| e.to_string())??;
        Ok::<_, String>(tauri::async_runtime::block_on(dialog))
    });
    picked.await.map_err(|e| format!("internal error: {e}"))?
}
