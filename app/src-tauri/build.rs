use tauri_build::{AppManifest, Attributes};

/// The app's own commands; each gets an `allow-<command>` permission that
/// `capabilities/default.json` grants. Anything not listed is denied.
const COMMANDS: &[&str] = &[
    "inspect",
    "host_tree",
    "pack_estimate",
    "edit_check",
    "languages",
    "existing_targets",
    "default_output",
    "generated_output",
    "start_job",
    "cancel_job",
    "queue_hold",
    "queue_held",
    "stale_parts",
    "delete_path",
    "move_path",
    "list_dir",
    "free_space",
    "home_folder",
    "root_names",
    "bundled_ng_version",
    "local_roots",
    "reveal",
    "open_repo",
    "update_target",
    "open_update",
    "install_update",
    "quit_app",
    "connect_state",
    "connect_pair",
    "connect_probe",
    "connect_pair_cancel",
    "connect_approve",
    "connect_forget",
    "connect_discover_start",
    "connect_discover_stop",
    "connect_nas_save",
    "connect_nas_forget",
    "connect_cancel_job",
    "connect_install",
    "connect_payload_install",
    "connect_payload_send",
    "connect_speed_test",
    "connect_speed_test_cancel",
];

/// What the Android library needs from the linker: 16 KB pages (arm64 devices since Android 15), libc++
/// inside it (UnRAR is C++, and nothing else ships the shared one), and an empty libpthread, which
/// unrar_sys asks for and bionic has inside libc.
fn android_link() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") {
        return;
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(format!("{out}/libpthread.a"), "!<arch>\n").expect("write libpthread.a");
    println!("cargo:rustc-link-search=native={out}");
    for arg in [
        "-Wl,-z,max-page-size=16384",
        "-lc++_static",
        "-lc++abi",
    ] {
        println!("cargo:rustc-link-arg={arg}");
    }
}

fn main() {
    android_link();
    tauri_build::try_build(Attributes::new().app_manifest(AppManifest::new().commands(COMMANDS)))
        .expect("tauri build script failed");
}
