//! End-to-end checks of the public core API with the Folder target and the readers.
//! Image targets run through the real exFAT and UFS2 writers, `.pkg` through the FPKG builder.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use ps5_dump_forge_core::{
    CheckKind, CompareStatus, ConvertRequest, DeleteError, Event, Format, JobReport, Jobs,
    KrakenLevel, ScannedFolder, VerifyMode, default_output, extraction_findings, inspect,
    stale_parts,
};
use ps5upload_fpkg::source::SourceTree;

fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// A minimal game: eboot, param.json, a file spanning several copy chunks, an empty dir
/// and some junk.
fn game(root: &Path) {
    write(root, "eboot.bin", b"\x7fELF fake eboot");
    write(
        root,
        "sce_sys/param.json",
        br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST"}"#,
    );
    let big: Vec<u8> = (0..9 * 1024 * 1024 + 7).map(|i| (i % 251) as u8).collect();
    write(root, "data/big.bin", &big);
    write(root, "data/zero.bin", b"");
    std::fs::create_dir_all(root.join("data/empty")).unwrap();
    write(root, ".DS_Store", b"junk");
    write(root, "data/._big.bin", b"junk");
}

fn request(source: &Path, format: Format, output: &Path) -> ConvertRequest {
    ConvertRequest {
        source: source.to_path_buf(),
        format,
        output: output.to_path_buf(),
        compression_threads: None,
        inner: None,
        remove_backport: false,
        full_verify: false,
        kraken_level: KrakenLevel::Fast,
        ffpfsc_level: 6,
        lz4: None,
        zstd_pack: false,
        zstd_level: 5,
        zstd_unpack: false,
        lz4_level: 0,
        lz4_runtime: Default::default(),
        replace_ampr_emu: true,
        edits: Vec::new(),
        extract: Vec::new(),
        transfer: Vec::new(),
        replace: false,
        edit_rebuild: false,
        install: None,
        dlc: Vec::new(),
        recover_metadata: None,
        restore_metadata: false,
        delete_source: false,
        pack_profile: None,
        archive_password: None,
        check: false,
        compare: None,
        leave_out: Vec::new(),
        patch_base: None,
        patch_rebuild: false,
        whole_game: false,
        strip_dlc_emu: false,
        entitlement_key: None,
    }
}

/// Runs one job to completion, its stages checked ([`announced_stages`]).
fn run(req: ConvertRequest) -> (Vec<Event>, Result<JobReport, String>) {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let jobs = Jobs::new(move |e| {
        let _ = tx.lock().unwrap().send(e);
    });
    jobs.start(req);
    let mut events = Vec::new();
    loop {
        let event = rx.recv().unwrap();
        if let Event::Done { result, .. } = &event {
            let result = result.clone();
            events.push(event);
            announced_stages(&events);
            return (events, result);
        }
        events.push(event);
    }
}

/// The one `Stages` event comes first; `Progress` stages only move forward through it.
fn announced_stages(events: &[Event]) -> Vec<String> {
    let lists: Vec<&Vec<String>> = events
        .iter()
        .filter_map(|e| match e {
            Event::Stages { stages, .. } => Some(stages),
            _ => None,
        })
        .collect();
    assert_eq!(lists.len(), 1, "one Stages event: {events:?}");
    assert!(matches!(events[0], Event::Stages { .. }), "Stages first");
    let list = lists[0];
    let line = serde_json::to_string(&events[0]).unwrap();
    assert!(line.starts_with(r#"{"kind":"stages","job":"#), "{line}");
    let mut at = 0;
    for e in events {
        if let Event::Progress { stage, .. } = e {
            let i = list.iter().position(|s| s == stage);
            let i = i.unwrap_or_else(|| panic!("{stage} is not in {list:?}"));
            assert!(i >= at, "{stage} after {} in {list:?}", list[at]);
            at = i;
        }
    }
    // A job that finishes reports every stage it announced.
    if let Some(Event::Done { result: Ok(_), .. }) = events.last() {
        assert_eq!(&stages(events), list, "reported vs announced");
    }
    list.clone()
}

fn tree_bytes(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut tree = ScannedFolder::scan(root, &AtomicBool::new(false)).unwrap();
    let files = tree.files().to_vec();
    files
        .into_iter()
        .map(|f| {
            let bytes = tree.read(&f.path).unwrap();
            (f.path, bytes)
        })
        .collect()
}

/// Every entry under `root`, junk included: path, contents and modification time.
fn snapshot(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>, std::time::SystemTime)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let meta = path.symlink_metadata().unwrap();
            let bytes = meta.is_file().then(|| std::fs::read(&path).unwrap());
            if meta.is_dir() {
                stack.push(path.clone());
            }
            out.push((path, bytes, meta.modified().unwrap()));
        }
    }
    out.sort();
    out
}

#[cfg(unix)]
#[test]
fn scanner_refuses_links_and_special_files() {
    let root = dir("scan-special");
    game(&root);
    std::os::unix::fs::symlink("eboot.bin", root.join("link.bin")).unwrap();
    std::fs::hard_link(root.join("eboot.bin"), root.join("data/hard.bin")).unwrap();
    let fifo = std::ffi::CString::new(root.join("fifo").to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o644) }, 0);
    write(&root, "back\\slash", b"x");
    let err = ScannedFolder::scan(&root, &AtomicBool::new(false))
        .err()
        .unwrap()
        .to_string();
    for want in [
        "symlink (not followed): link.bin",
        "hard link (more than one name): data/hard.bin",
        "hard link (more than one name): eboot.bin",
        "special file: fifo (FIFO)",
        "name contains a backslash: back\\slash",
    ] {
        assert!(err.contains(want), "{want:?} not in:\n{err}");
    }
}

#[test]
fn scanner_catches_a_changed_file() {
    let root = dir("scan-stable");
    game(&root);
    let mut tree = ScannedFolder::scan(&root, &AtomicBool::new(false)).unwrap();
    assert_eq!(tree.read_range("eboot.bin", 0, 4).unwrap(), b"\x7fELF");
    write(&root, "eboot.bin", b"\x7fELF a different, longer eboot");
    let err = tree.read_range("eboot.bin", 0, 4).unwrap_err().to_string();
    assert!(err.contains("changed after it was scanned"), "{err}");

    // Same size, new modification time.
    let mut tree = ScannedFolder::scan(&root, &AtomicBool::new(false)).unwrap();
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("data/zero.bin"))
        .unwrap();
    file.set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();
    assert!(tree.read("data/zero.bin").is_err());

    // A file swapped for a FIFO fails at once instead of blocking for a writer.
    #[cfg(unix)]
    {
        let mut tree = ScannedFolder::scan(&root, &AtomicBool::new(false)).unwrap();
        std::fs::remove_file(root.join("eboot.bin")).unwrap();
        let fifo = std::ffi::CString::new(root.join("eboot.bin").to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o644) }, 0);
        assert!(tree.read_range("eboot.bin", 0, 4).is_err());
    }
}

#[test]
fn extraction_refuses_unsafe_names() {
    let bad = [
        "/abs",
        "../up",
        "a/../b",
        "a//b",
        "a/./b",
        "trail/",
        "nul\0byte",
        "back\\slash",
        "CON",
        "dir/aux.txt",
        "com3.bin",
        "LPT1",
        "dot.",
        "space ",
        "ads:stream",
        "C:/x",
    ];
    for name in bad {
        let found = extraction_findings(&[name.to_string()], &[], false);
        assert_eq!(found.len(), 1, "{name:?}: {found:?}");
    }
    let ok = ["eboot.bin", "sce_sys/param.json", "COM10", "con_x.txt"];
    let ok: Vec<String> = ok.iter().map(|s| s.to_string()).collect();
    assert!(extraction_findings(&ok, &["data/empty".to_string()], true).is_empty());
    // Case and normalization collisions only matter on a folding destination.
    let pair = ["Eboot.bin".to_string(), "eboot.bin".to_string()];
    assert_eq!(extraction_findings(&pair, &[], true).len(), 1);
    assert!(extraction_findings(&pair, &[], false).is_empty());
    // File versus directory.
    let clash = ["a".to_string(), "a/b".to_string()];
    assert_eq!(extraction_findings(&clash, &[], false).len(), 1);
}

#[test]
fn folder_round_trip_verifies_with_blake3() {
    let root = dir("round-trip");
    let src = root.join("src");
    game(&src);
    let out = root.join("out");
    let before = snapshot(&src);
    let (events, result) = run(request(&src, Format::Folder, &out));
    let report = result.unwrap();
    assert_eq!(
        snapshot(&src),
        before,
        "the source, junk included, is never touched"
    );
    assert_eq!(report.output, dunce::canonicalize(&out).unwrap());
    assert_eq!(report.files, 4);
    // Fast by default; files this small are all compared whole (the empty one by its size).
    let v = report.verify;
    assert_eq!(v.mode, VerifyMode::Fast);
    assert_eq!((v.samples, v.checked_bytes), (3, v.total_bytes), "{v:?}");
    assert!(v.seed < 1 << 53);
    let fast = format!(
        "blake3: 3 samples, {0} of {0} bytes in 4 files, match",
        v.total_bytes
    );
    assert!(
        report.checks.iter().any(|c| c.starts_with(&fast)),
        "{:?}",
        report.checks
    );
    let logged = |events: &[Event], want: &str| {
        events
            .iter()
            .any(|e| matches!(e, Event::Log { line, .. } if line.starts_with(want)))
    };
    assert!(logged(
        &events,
        "verify: fast, 9.0 MiB of 9.0 MiB in 3 samples (seed "
    ));
    assert!(report.checks.iter().any(|c| c == "empty dirs: 1 match"));
    assert_eq!(tree_bytes(&src), tree_bytes(&out));
    assert!(out.join("data/empty").is_dir());
    assert!(!out.join(".DS_Store").exists());
    assert!(stale_parts(&root).is_empty());
    let stages: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            Event::Progress { stage, .. } => Some(stage.as_str()),
            _ => None,
        })
        .collect();
    for stage in ["scan", "preflight", "write", "verify", "finalize"] {
        assert!(stages.contains(&stage), "no {stage} progress");
    }
    // Every event serializes the way the app forwards it.
    let line = serde_json::to_string(events.last().unwrap()).unwrap();
    assert!(line.starts_with(r#"{"kind":"done""#), "{line}");
    assert!(
        line.contains(r#""verify":{"mode":"fast","checked_bytes":"#),
        "{line}"
    );

    let out = root.join("out-full");
    let (events, result) = run(ConvertRequest {
        full_verify: true,
        kraken_level: KrakenLevel::Fast,
        ffpfsc_level: 6,
        ..request(&src, Format::Folder, &out)
    });
    let report = result.unwrap();
    assert!(
        report
            .checks
            .iter()
            .any(|c| c == "blake3: 4 files match the source")
    );
    let v = report.verify;
    assert_eq!(v.mode, VerifyMode::Full);
    assert_eq!((v.checked_bytes, v.samples, v.seed), (v.total_bytes, 0, 0));
    assert!(logged(&events, "verify: full, 9.0 MiB of 9.0 MiB"));
    assert_eq!(tree_bytes(&src), tree_bytes(&out));
}

/// Progress stages in the order they first appear.
fn stages(events: &[Event]) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for e in events {
        if let Event::Progress { stage, .. } = e
            && !out.contains(&stage.as_str())
        {
            out.push(stage);
        }
    }
    out
}

#[test]
fn an_additional_content_pkg_shows_its_entitlement_key() {
    let root = dir("ac_key");
    let src = root.join("src");
    write(
        &src,
        "sce_sys/param.json",
        br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-AAAAAAAAAAAAAAAA"}"#,
    );
    write(&src, "data/a.bin", b"dlc");
    let keyed = root.join("keyed.pkg");
    let mut req = request(&src, Format::Pkg, &keyed);
    req.entitlement_key = Some("000102030405060708090a0b0c0d0e0f".into());
    run(req).1.unwrap();
    assert_eq!(
        inspect(&keyed).unwrap().entitlement_key.as_deref(),
        Some("000102030405060708090a0b0c0d0e0f")
    );
    let plain = root.join("plain.pkg");
    run(request(&src, Format::Pkg, &plain)).1.unwrap();
    assert_eq!(inspect(&plain).unwrap().entitlement_key, None);
    // Its class flags hold the bit that marks a game's own PlayGo layout: its tables stay unlisted.
    let tree = ps5_dump_forge_fpkg::FpkgSource::open(&plain, None).unwrap();
    assert!(!tree.files().iter().any(|f| f.path.contains("playgo")));
}

/// A key and no data: a licence-only package (no image to mount, issue #142). It opens as PS5
/// additional content, and rebuilt from itself it is the same kind with the same key.
#[test]
fn a_keyed_dlc_without_data_is_a_licence_only_pkg_and_round_trips() {
    let root = dir("licence_only");
    let src = root.join("src");
    write(
        &src,
        "sce_sys/param.json",
        br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-AAAAAAAAAAAAAAAA","conceptId":"1"}"#,
    );
    write(&src, "sce_sys/icon0.png", &[0x89; 300]);
    let key = "000102030405060708090a0b0c0d0e0f";
    let first = root.join("first.pkg");
    let mut req = request(&src, Format::Pkg, &first);
    req.entitlement_key = Some(key.into());
    run(req).1.unwrap();
    let again = root.join("again.pkg");
    run(request(&first, Format::Pkg, &again)).1.unwrap();
    for pkg in [&first, &again] {
        assert!(std::fs::read(pkg).unwrap().starts_with(b"\x7FCNT"));
        let seen = inspect(pkg).unwrap();
        assert_eq!(seen.entitlement_key.as_deref(), Some(key));
        assert_eq!(
            seen.content_id.as_deref(),
            Some("UP0000-PPSA01234_00-AAAAAAAAAAAAAAAA")
        );
    }
    // Without an icon it is refused, not built in some other shape.
    std::fs::remove_file(src.join("sce_sys/icon0.png")).unwrap();
    let mut req = request(&src, Format::Pkg, &root.join("bare.pkg"));
    req.entitlement_key = Some(key.into());
    assert!(run(req).1.unwrap_err().contains("needs sce_sys/icon0.png"));
}

#[test]
fn folder_to_pkg_verifies_and_publishes() {
    let root = dir("pkg");
    let src = root.join("src");
    game(&src);
    // Artwork the package carries only as container entries, which the reader merges back.
    write(&src, "sce_sys/icon0.png", &[0x89; 300]);
    write(&src, "sce_sys/pic0.png", &[0x50; 200]);
    let pkg = root.join("PPSA01234.pkg");
    let before = snapshot(&src);
    let (events, result) = run(request(&src, Format::Pkg, &pkg));
    let report = result.unwrap();
    assert_eq!(snapshot(&src), before, "the source is never touched");
    // The builder's per-file reads move the one bar in check and plan.
    let bar = one_bar(&events);
    for stage in ["check", "plan"] {
        let done: Vec<u64> = bar
            .iter()
            .filter(|&&(s, _, _)| s == stage)
            .map(|&(_, d, _)| d)
            .collect();
        assert!(done.first() < done.last(), "{stage}: {bar:?}");
    }
    assert_eq!(report.output, dunce::canonicalize(&pkg).unwrap());
    assert_eq!(report.bytes, std::fs::metadata(&pkg).unwrap().len());
    let checks = report.checks.join("\n");
    // The builder's own read-back, through the job's handle.
    assert!(
        report
            .checks
            .iter()
            .filter(|c| c.starts_with("fpkg verify: "))
            .count()
            > 5,
        "{checks}"
    );
    assert!(checks.contains("source hashes: "), "{checks}");
    assert!(
        checks.contains("console: installing needs kstuff + fpkg-enable + ppr-patch"),
        "{checks}"
    );
    // Our own read-back through `FpkgSource`: param.json, eboot, two data files, the
    // generated keystone and the two container-only images.
    assert_eq!(report.files, 7, "{checks}");
    // Fast by default, the builder's own sweep sampled with the same seed.
    for want in [
        "in 7 files, match the source (fast, seed",
        "imagedigs entry 0 of 7 sampled failed (7 blocks, seed",
        "empty dirs: 1 match",
        "(2 as container entries)",
        "sce_sys/keystone (generated)",
    ] {
        assert!(checks.contains(want), "{want:?} not in:\n{checks}");
    }
    assert_eq!(
        stages(&events),
        [
            "scan",
            "preflight",
            "check",
            "plan",
            "compress",
            "write",
            "verify",
            "finalize"
        ]
    );
    let logs: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            Event::Log { line, .. } => Some(line.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        logs.iter().any(|l| l.starts_with("readiness [")),
        "{logs:?}"
    );
    assert!(stale_parts(&root).is_empty());
    let found = inspect(&pkg).unwrap();
    assert_eq!(found.kind, "pkg");
    assert_eq!(found.title_id.as_deref(), Some("PPSA01234"));
    assert_eq!(
        found.content_id.as_deref(),
        Some("UP0000-PPSA01234_00-TESTTESTTESTTEST")
    );
    assert_eq!(found.files.len(), 7);
    assert_eq!(found.empty_dirs, ["data/empty"]);
    assert!(found.details.iter().any(|d| d.starts_with("FIH: debug")));
    assert!(found.details.len() > 1, "{:?}", found.details);

    // And back: to a folder, and straight into an image.
    let back = root.join("back");
    run(request(&pkg, Format::Folder, &back)).1.unwrap();
    // param.json is rewritten; every other file is the source's.
    let got = tree_bytes(&back);
    let want: Vec<_> = tree_bytes(&src)
        .into_iter()
        .filter(|(p, _)| p != "sce_sys/param.json")
        .collect();
    for file in &want {
        assert!(got.contains(file), "{} differs or is missing", file.0);
    }
    assert!(got.iter().any(|(p, _)| p == "sce_sys/param.json"));
    assert!(back.join("data/empty").is_dir());
    // Straight into an image too, with no folder in between.
    let report = run(request(&pkg, Format::Exfat, &root.join("PPSA01234.exfat")))
        .1
        .unwrap();
    assert!(report.checks.iter().any(|c| c == "empty dirs: 1 match"));
    assert!(stale_parts(&root).is_empty());
}

/// Cancels the job `req` makes at the first progress of `at` (`part`: its `.part` exists by
/// then); nothing of it is left.
fn cancel_at(
    make: fn(&Path),
    req: impl FnOnce(&Path, &Path) -> ConvertRequest,
    out: &str,
    at: &'static str,
    part: bool,
) {
    let root = dir(&format!("cancel-{out}"));
    let src = root.join("src");
    make(&src);
    write(&root, "other.7-1.part", b"another job's leftover");
    let out = root.join(out);

    // The emit callback runs on the worker: holding it on the first progress of `at` lets
    // the test cancel at a known point.
    let (writing_tx, writing_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    let state = Mutex::new((Some(writing_tx), go_rx, done_tx));
    let jobs = Arc::new(Jobs::new(move |e| {
        let mut s = state.lock().unwrap();
        match e {
            Event::Progress { ref stage, .. } if stage == at => {
                if let Some(tx) = s.0.take() {
                    tx.send(()).unwrap();
                    s.1.recv().unwrap();
                }
            }
            Event::Done { result, .. } => s.2.send(result).unwrap(),
            _ => {}
        }
    }));
    let job = jobs.start(req(&src, &out));
    writing_rx.recv().unwrap();
    let parts = stale_parts(&root);
    assert_eq!(parts.len(), if part { 2 } else { 1 }, "{parts:?}");
    jobs.cancel(job);
    go_tx.send(()).unwrap();
    assert_eq!(done_rx.recv().unwrap().unwrap_err(), "cancelled");
    assert_eq!(stale_parts(&root), [root.join("other.7-1.part")]);
    assert!(!out.exists());
    jobs.cancel_all_and_wait();
    let _ = std::fs::remove_dir_all(root);
}

/// A `.ffpfs` whose flat path table is damaged after writing fails verification, leaving nothing.
#[test]
fn ffpfs_with_a_damaged_path_table_fails_verification() {
    let root = dir("ffpfs-fpt");
    let src = root.join("src");
    game(&src);
    let out = root.join("out.ffpfs");

    // Held on the first verify progress, after the image is written and synced.
    let (verify_tx, verify_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    let state = Mutex::new((Some(verify_tx), go_rx, done_tx));
    let jobs = Jobs::new(move |e| {
        let mut s = state.lock().unwrap();
        match e {
            Event::Progress { ref stage, .. } if stage == "verify" => {
                if let Some(tx) = s.0.take() {
                    tx.send(()).unwrap();
                    s.1.recv().unwrap();
                }
            }
            Event::Done { result, .. } => s.2.send(result).unwrap(),
            _ => {}
        }
    });
    jobs.start(request(&src, Format::Ffpfs, &out));
    verify_rx.recv().unwrap();
    let [part] = &stale_parts(&root)[..] else {
        panic!("one .part while verifying");
    };
    let mut img = std::fs::read(part).unwrap();
    img[0x30000] ^= 0xFF;
    std::fs::write(part, img).unwrap();
    go_tx.send(()).unwrap();
    let err = done_rx.recv().unwrap().unwrap_err();
    assert!(
        err.contains("the flat path table does not match the directory tree"),
        "{err}"
    );
    assert!(stale_parts(&root).is_empty());
    assert!(!out.exists());
    jobs.cancel_all_and_wait();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancel_ffpfsc_removes_only_this_jobs_part() {
    // Mid-stream: the inner exFAT writer is held at its first file data.
    let req = |src: &Path, out: &Path| request(src, Format::Ffpfsc, out);
    cancel_at(game, req, "out.ffpfsc", "write", true);
}

/// `src` to `format` and back to a folder, both verified, the image inspected in between.
fn image_round_trip(
    format: Format,
    inner: Option<Format>,
    ext: &str,
) -> (PathBuf, PathBuf, PathBuf) {
    let root = dir(&format!("image-{ext}-{inner:?}"));
    let src = root.join("src");
    game(&src);
    // Empty dirs the image readers must report back: a nested one, and one holding junk only.
    std::fs::create_dir_all(src.join("deep/a/b")).unwrap();
    write(&src, "only-junk/.DS_Store", b"junk");
    // Over 16 MiB, so fast verification compares it by 8 MiB slices; the last one is short.
    let large: Vec<u8> = (0..24 * 1024 * 1024 + 5)
        .map(|i| (i * 7 % 253) as u8)
        .collect();
    write(&src, "data/large.bin", &large);
    let image = root.join(format!("PPSA01234.{ext}"));
    let before = snapshot(&src);
    let report = run(ConvertRequest {
        inner,
        ..request(&src, format, &image)
    })
    .1
    .unwrap();
    assert_eq!(
        snapshot(&src),
        before,
        "the source, junk included, is never touched"
    );
    // Three small files whole, all four slices of the large one (its first, last, one
    // interior and one random).
    let v = report.verify;
    assert_eq!(v.mode, VerifyMode::Fast);
    assert_eq!((v.samples, v.checked_bytes), (7, v.total_bytes), "{v:?}");
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.starts_with("blake3: 7 samples")),
        "{:?}",
        report.checks
    );
    assert!(
        report.checks.iter().any(|c| c == "empty dirs: 3 match"),
        "{:?}",
        report.checks
    );
    if format == Format::Ffpkg {
        for want in [
            "geometry: UFS2 at byte 0",
            "last group: ",
            "root directory: mode 0777",
        ] {
            assert!(
                report.checks.iter().any(|c| c.starts_with(want)),
                "{want:?} not in {:?}",
                report.checks
            );
        }
    }
    let checks = report.checks.join("\n");
    match (format, inner) {
        (Format::Ffpfs, _) => assert!(checks.contains("geometry: PFS v2 at byte 0"), "{checks}"),
        (Format::Ffpfsc, inner) => {
            let (ext, geometry) = match inner.unwrap_or(Format::Ffpkg) {
                Format::Exfat => ("exfat", "geometry: raw volume at byte 0"),
                Format::Ffpkg => ("ffpkg", "geometry: UFS2 at byte 0"),
                _ => ("ffpfs", "geometry: PFS v2 at byte 0"),
            };
            let container = format!("container: PPSA01234.{ext}, ");
            for want in ["geometry: PFS v2 at byte 0", &container, geometry] {
                assert!(checks.contains(want), "{want:?} not in:\n{checks}");
            }
            // The 9 MiB file repeats every 251 bytes: most blocks compress.
            assert!(report.bytes < 9 * 1024 * 1024, "{checks}");
        }
        _ => {}
    }
    let found = inspect(&image).unwrap();
    assert_eq!(found.kind, ext);
    // The maker's mark: in an `.exfat`/`.ffpkg`, or the one inside a `.ffpfsc`; never PFS.
    let marked = match format {
        Format::Exfat | Format::Ffpkg => true,
        Format::Ffpfsc => inner != Some(Format::Ffpfs),
        _ => false,
    };
    let mark = marked.then_some(env!("CARGO_PKG_VERSION"));
    assert_eq!(found.forge_version.as_deref(), mark, "{format:?} {inner:?}");
    assert_eq!(found.title_id.as_deref(), Some("PPSA01234"));
    assert_eq!(found.empty_dirs, ["data/empty", "deep/a/b", "only-junk"]);
    // An `.exfat` notes its SMP geometry; nothing else is found in what we wrote.
    let notes = |f: &String| f.starts_with("already 512-byte sectors");
    assert!(found.findings.iter().all(notes), "{:?}", found.findings);
    if matches!(format, Format::Ffpfs | Format::Ffpfsc) {
        let details = found.details.join("\n");
        assert!(
            details.contains("PFS: version 2, 64 KiB blocks"),
            "{details}"
        );
        if format == Format::Ffpfsc {
            assert!(details.contains("container: PPSA01234."), "{details}");
        }
    }
    let back = root.join("back");
    let report = run(request(&image, Format::Folder, &back)).1.unwrap();
    assert!(report.checks.iter().any(|c| c == "empty dirs: 3 match"));
    assert_eq!(
        (report.verify.mode, report.verify.samples),
        (VerifyMode::Fast, 7)
    );
    assert_eq!(tree_bytes(&src), tree_bytes(&back));
    assert!(back.join("deep/a/b").is_dir() && back.join("only-junk").is_dir());
    assert!(stale_parts(&root).is_empty());
    (root, src, image)
}

#[test]
fn ffpkg_round_trip() {
    let (root, ..) = image_round_trip(Format::Ffpkg, None, "ffpkg");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn ffpfsc_round_trip_with_each_inner_image() {
    for inner in [None, Some(Format::Ffpkg), Some(Format::Ffpfs)] {
        let (root, src, image) = image_round_trip(Format::Ffpfsc, inner, "ffpfsc");
        if inner.is_none() {
            // `.ffpfsc` (exFAT inside) straight to `.exfat`.
            let exfat = root.join("again.exfat");
            let report = run(request(&image, Format::Exfat, &exfat)).1.unwrap();
            assert!(report.checks.iter().any(|c| c == "empty dirs: 3 match"));
            let back = root.join("back-exfat");
            run(request(&exfat, Format::Folder, &back)).1.unwrap();
            assert_eq!(tree_bytes(&src), tree_bytes(&back));
        }
        let _ = std::fs::remove_dir_all(root);
    }
}

/// A minimal ELF whose process param carries the PS5 SDK `sdk` (as `sdk.rs` reads it).
fn eboot(sdk: u32) -> Vec<u8> {
    let mut f = vec![0u8; 0x300];
    f[..4].copy_from_slice(b"\x7fELF");
    f[0x20..0x28].copy_from_slice(&0x40u64.to_le_bytes()); // e_phoff
    f[0x36..0x38].copy_from_slice(&0x38u16.to_le_bytes()); // e_phentsize
    f[0x38..0x3A].copy_from_slice(&1u16.to_le_bytes()); // e_phnum
    f[0x40..0x44].copy_from_slice(&0x6100_0001u32.to_le_bytes()); // PT_SCE_PROCPARAM
    f[0x48..0x50].copy_from_slice(&0x200u64.to_le_bytes());
    f[0x60..0x68].copy_from_slice(&0x40u64.to_le_bytes());
    f[0x200..0x204].copy_from_slice(&0x4942_524Fu32.to_le_bytes());
    f[0x20C..0x210].copy_from_slice(&sdk.to_le_bytes());
    f
}

#[test]
fn remove_backport_keeps_emulators_and_refuses_a_lowered_sdk() {
    let root = dir("remove-backport");
    let src = root.join("src");
    write(&src, "eboot.bin", &eboot(0x1200_0038));
    write(
        &src,
        "sce_sys/param.json",
        br#"{"titleId":"PPSA01234","sdkVersion":"0x1200000000000000"}"#,
    );
    write(&src, "fakelib/libSceAgc.sprx", b"\x7fELF a system library");
    write(
        &src,
        "fakelib/libSceAmpr.sprx",
        b"reads /app0/ampr_emu.index",
    );
    write(&src, "fakelib2/libSceGnm.sprx", b"\x7fELF another");
    write(&src, "ampr_emu.index", b"index");

    let found = inspect(&src).unwrap();
    assert_eq!(
        found.backport,
        ["fakelib/libSceAgc.sprx", "fakelib2/libSceGnm.sprx"]
    );
    assert_eq!(found.emulators.len(), 1);
    assert_eq!(found.emulators[0].name, "AMPR");
    assert_eq!(found.backport_blocked, None);

    let before = snapshot(&src);
    let out = root.join("out");
    let report = run(ConvertRequest {
        remove_backport: true,
        ..request(&src, Format::Folder, &out)
    })
    .1
    .unwrap();
    assert_eq!(snapshot(&src), before, "the source is never touched");
    let paths: Vec<String> = tree_bytes(&out).into_iter().map(|(p, _)| p).collect();
    assert_eq!(
        paths,
        [
            "ampr_emu.index",
            "eboot.bin",
            "fakelib/libSceAmpr.sprx",
            "sce_sys/param.json"
        ]
    );
    assert!(
        !out.join("fakelib2").exists(),
        "an emptied fakelib2 goes too"
    );
    assert!(report.checks.iter().any(|c| c.starts_with("blake3:")));

    // eboot.bin lowered to 9.00 under a 12.00 param: refused, nothing written.
    write(&src, "eboot.bin", &eboot(0x0900_0040));
    assert!(
        inspect(&src)
            .unwrap()
            .backport_blocked
            .unwrap()
            .contains("lower than param.json's sdkVersion 12.00")
    );
    let err = run(ConvertRequest {
        remove_backport: true,
        ..request(&src, Format::Folder, &root.join("refused"))
    })
    .1
    .unwrap_err();
    assert!(
        err.contains("eboot.bin's SDK 9.00 (0x09000040) is lower"),
        "{err}"
    );
    assert!(!root.join("refused").exists());
}

// ---- LZ4 asset packs ----------------------------------------------------------------------------

use ps5_dump_forge_core::Lz4Mode;
/// The bundled ampr-emu-ng, the one runtime a job installs.
use ps5_dump_forge_lz4::runtime::zstd as bundled;

/// Bytes that do not compress.
fn noise(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

/// [`game`] as a libSceAmpr title, with assets in a subfolder (the built-in packing strategy packs
/// those, and `data/big.bin`; root files, `sce_sys` and empty files stay loose).
fn ampr_game(root: &Path) {
    game(root);
    write(
        root,
        "eboot.bin",
        b"\x7fELF fake eboot importing libSceAmpr.sprx",
    );
    let text: Vec<u8> = (0..300_000)
        .map(|i| b"compressible text "[i % 18])
        .collect();
    write(root, "data/assets/level1.bin", &text);
    write(root, "data/assets/noise.bin", &noise(200_000, 1));
    write(root, "readme.txt", b"stays loose at the root");
}

fn lz4_request(
    source: &Path,
    format: Format,
    output: &Path,
    mode: Option<Lz4Mode>,
) -> ConvertRequest {
    ConvertRequest {
        lz4: mode,
        ..request(source, format, output)
    }
}

/// The paths of `ampr_emu.index` in `root`, in record order.
fn index_paths(root: &Path) -> Vec<(String, u64)> {
    let bytes = std::fs::read(root.join("ampr_emu.index")).unwrap();
    ps5_dump_forge_lz4::index::read_index(&bytes)
        .unwrap()
        .records
}

fn logged(events: &[Event], want: &str) -> bool {
    events
        .iter()
        .any(|e| matches!(e, Event::Log { line, .. } if line.contains(want)))
}

/// `tree_bytes` without the runtime and the index Forge adds.
fn assets(root: &Path) -> Vec<(String, Vec<u8>)> {
    tree_bytes(root)
        .into_iter()
        .filter(|(p, _)| p != "ampr_emu.index" && p != "fakelib/libSceAmpr.sprx")
        .collect()
}

fn zstd_request(source: &Path, output: &Path) -> ConvertRequest {
    ConvertRequest {
        zstd_pack: true,
        ..request(source, Format::Folder, output)
    }
}

/// A zstd-packed folder read through its packs, without `ampr_emu.index` (its timestamp is
/// the job's).
fn zstd_logical(root: &Path) -> Vec<(String, Vec<u8>)> {
    let tree = ScannedFolder::scan(root, &AtomicBool::new(false)).unwrap();
    let mut tree = ps5_dump_forge_zstd::reader::unpack(Box::new(tree)).unwrap();
    let files = tree.files().to_vec();
    files
        .into_iter()
        .filter(|f| f.path != "ampr_emu.index")
        .map(|f| (f.path.clone(), tree.read(&f.path).unwrap()))
        .collect()
}

#[test]
fn zstd_pack_refusals_and_packed_sources() {
    let root = dir("zstd-pack");
    let src = root.join("src");
    ampr_game(&src);
    let refused = |req: ConvertRequest, want: &str| {
        let err = run(req).1.unwrap_err();
        assert!(err.contains(want), "{want}: {err}");
    };
    refused(
        ConvertRequest {
            zstd_pack: true,
            ..request(&src, Format::Pkg, &root.join("a.pkg"))
        },
        "zstd packs go into a folder or an exfat, ffpkg, ffpfs or ffpfsc image, not",
    );
    refused(
        ConvertRequest {
            lz4: Some(Lz4Mode::Unpack),
            ..zstd_request(&src, &root.join("b"))
        },
        "zstd packing takes no LZ4 option (lz4)",
    );
    refused(
        ConvertRequest {
            zstd_level: 23,
            ..zstd_request(&src, &root.join("c"))
        },
        "the zstd level is 1 through 22, not 23",
    );

    let packed = root.join("packed");
    let (events, result) = run(zstd_request(&src, &packed));
    result.unwrap();
    assert!(logged(&events, "wrote zstd packs"), "{events:?}");
    assert!(!logged(&events, "not read whole"), "{events:?}");
    assert!(!packed.join("data/assets/level1.bin").exists());
    assert!(packed.join("data/empty").is_dir());
    // A plain conversion keeps the packs, the zstd runtime and the index byte for byte.
    let copy = root.join("copy");
    let (events, result) = run(request(&packed, Format::Folder, &copy));
    result.unwrap();
    assert!(
        logged(&events, "keeping ampr_emu.index as it is"),
        "{events:?}"
    );
    assert_eq!(tree_bytes(&copy), tree_bytes(&packed));
    // An older ampr-emu-ng there (v0.3.4's 48 MiB index cap, #59) is replaced by the bundled one.
    let old = root.join("old");
    copy_tree(&packed, &old);
    std::fs::write(
        old.join("fakelib/libSceAmpr.sprx"),
        b"AMPRPAK4 AMPRDAT3 AMPRZPK1 ampr-emu-ng 0.3.4 (zstd)",
    )
    .unwrap();
    let renewed = root.join("renewed");
    let (events, result) = run(request(&old, Format::Folder, &renewed));
    result.unwrap();
    assert!(
        logged(
            &events,
            "zstd: replacing ampr-emu-ng 0.3.4 at fakelib/libSceAmpr.sprx with the bundled"
        ),
        "{events:?}"
    );
    assert!(
        std::fs::read(renewed.join("fakelib/libSceAmpr.sprx")).unwrap()
            == ps5_dump_forge_lz4::runtime::zstd()
    );
    // Packed again, the packs are decoded first: the same logical files in new packs.
    let again = root.join("again");
    let (events, result) = run(zstd_request(&packed, &again));
    result.unwrap();
    assert!(logged(&events, "with zstd packs unpacked"), "{events:?}");
    assert!(!logged(&events, "zstd: replacing"), "{events:?}");
    assert_eq!(zstd_logical(&again), zstd_logical(&packed));
    let mut source = tree_bytes(&src);
    source.push((
        "fakelib/libSceAmpr.sprx".into(),
        ps5_dump_forge_lz4::runtime::zstd().to_vec(),
    ));
    source.sort();
    let mut logical = zstd_logical(&packed);
    logical.sort();
    assert_eq!(logical, source);
    let ng = ps5_dump_forge_lz4::runtime::zstd();
    assert!(std::fs::read(copy.join("fakelib/libSceAmpr.sprx")).unwrap() == ng);
}

/// The runtime rule (by user decision): ampr-emu-ng at the bundled version is kept by every job,
/// an ampr_emu build replaced unless the request keeps it, and a `.pkg` carries none.
#[test]
fn the_runtime_rule() {
    let root = dir("runtime-rule");
    let src = root.join("src");
    ampr_game(&src);
    let ng = bundled();
    write(&src, "fakelib/libSceAmpr.sprx", ng);
    let facts = ps5_dump_forge_core::inspect(&src).unwrap().lz4.unwrap();
    assert_eq!(facts.runtime, "zstd");
    assert_eq!(facts.runtime_action, Some("keep"));
    assert_eq!(facts.pkg_runtime_action, Some("omit"));
    let out = root.join("out");
    run(request(&src, Format::Folder, &out)).1.unwrap();
    assert!(std::fs::read(out.join("fakelib/libSceAmpr.sprx")).unwrap() == ng);
    assert_eq!(assets(&out), assets(&src));

    // LZ4 Pack and Unpack keep it.
    let packed = root.join("packed");
    let pack = lz4_request(&src, Format::Folder, &packed, Some(Lz4Mode::Pack));
    run(pack.clone()).1.unwrap();
    assert!(std::fs::read(packed.join("fakelib/libSceAmpr.sprx")).unwrap() == ng);
    let facts = ps5_dump_forge_core::inspect(&packed).unwrap().lz4.unwrap();
    assert_eq!(facts.pack_runtime_action, Some("keep"));
    let back = root.join("back");
    let unpack = lz4_request(&packed, Format::Folder, &back, Some(Lz4Mode::Unpack));
    run(unpack).1.unwrap();
    assert!(std::fs::read(back.join("fakelib/libSceAmpr.sprx")).unwrap() == ng);
    assert_eq!(assets(&back), assets(&src));

    // An ampr_emu build: replaced by default, kept on request.
    let ampr_emu = b"AMPRPAK4 AMPRDAT3 0.4.2.1 (c) Drakmor";
    write(&src, "fakelib/libSceAmpr.sprx", ampr_emu);
    let replaced = root.join("replaced");
    let (events, result) = run(request(&src, Format::Folder, &replaced));
    result.unwrap();
    assert!(
        logged(&events, "replacing the game's ampr_emu 0.4.2.1 at"),
        "{events:?}"
    );
    assert!(std::fs::read(replaced.join("fakelib/libSceAmpr.sprx")).unwrap() == ng);
    let kept = root.join("kept");
    run(ConvertRequest {
        replace_ampr_emu: false,
        ..request(&src, Format::Folder, &kept)
    })
    .1
    .unwrap();
    assert_eq!(
        std::fs::read(kept.join("fakelib/libSceAmpr.sprx")).unwrap(),
        ampr_emu
    );

    // A `.pkg` leaves it out, and carries no index at all (ampr-emu-ng builds its own).
    let pkg = root.join("plain.pkg");
    let (events, result) = run(request(&src, Format::Pkg, &pkg));
    result.unwrap();
    assert!(
        logged(&events, "a .pkg carries no AMPR runtime"),
        "{events:?}"
    );
    let facts = ps5_dump_forge_core::inspect(&pkg).unwrap().lz4.unwrap();
    assert_eq!(facts.runtime, "none");
    let out = root.join("plain.pkg.dir");
    std::fs::create_dir(&out).unwrap();
    let err = run(ConvertRequest {
        extract: vec!["ampr_emu.index".into()],
        ..request(&pkg, Format::Folder, &out)
    })
    .1
    .unwrap_err();
    assert!(err.contains("ampr_emu.index is not in the game"), "{err}");
    // A packed game goes into a `.pkg` unpacked, without being asked (issue #73).
    let pkg = root.join("packed.pkg");
    let (events, result) = run(request(&packed, Format::Pkg, &pkg));
    result.unwrap();
    assert!(
        logged(&events, "unpacking the game's LZ4 packs"),
        "{events:?}"
    );
    let facts = ps5_dump_forge_core::inspect(&pkg).unwrap().lz4.unwrap();
    assert!(facts.packed.is_none(), "{facts:?}");
    assert_eq!(facts.runtime, "none");
    let _ = std::fs::remove_dir_all(root);
}

/// zstd packs straight into a `.ffpkg`, verified as written and through the packs.
#[test]
fn zstd_pack_straight_into_an_ffpkg() {
    let root = dir("zstd-pack-image");
    let src = root.join("src");
    ampr_game(&src);
    let image = root.join("g.ffpkg");
    let (events, result) = run(ConvertRequest {
        zstd_pack: true,
        ..request(&src, Format::Ffpkg, &image)
    });
    let report = result.unwrap();
    one_bar(&events);
    assert_eq!(
        stages(&events),
        [
            "scan",
            "preflight",
            "measure",
            "write",
            "verify",
            "finalize"
        ]
    );
    assert!(logged(&events, "measured zstd packs"), "{events:?}");
    assert!(!logged(&events, "not read whole"), "{events:?}");
    assert!(report.checks.iter().any(|c| c.starts_with("zstd packs: ")));
    assert!(report.checks.iter().any(|c| c.starts_with("as written, ")));
    let file = std::fs::File::open(&image).unwrap();
    let tree = ps5upload_fpkg::ufs2_source::Ufs2Source::from_reader(Box::new(file), "ffpkg".into())
        .unwrap();
    assert!(tree.files().iter().any(|f| f.path == "ampr_zstd-000.pak"));
    let mut tree = ps5_dump_forge_zstd::reader::unpack(Box::new(tree)).unwrap();
    assert!(!tree.index().files.is_empty());
    let files = tree.files().to_vec();
    let mut logical: Vec<(String, Vec<u8>)> = (files.into_iter())
        .filter(|f| f.path != "ampr_emu.index")
        .map(|f| (f.path.clone(), tree.read(&f.path).unwrap()))
        .collect();
    logical.sort();
    let mut source = tree_bytes(&src);
    source.push((
        "fakelib/libSceAmpr.sprx".into(),
        ps5_dump_forge_lz4::runtime::zstd().to_vec(),
    ));
    source.sort();
    assert_eq!(logical, source);
    let _ = std::fs::remove_dir_all(root);
}

/// zstd unpack writes the logical files and a fresh index, and refuses what it can't unpack.
#[test]
fn zstd_unpack_restores_the_logical_files() {
    let root = dir("zstd-unpack");
    let src = root.join("src");
    ampr_game(&src);
    let packed = root.join("packed");
    run(zstd_request(&src, &packed)).1.unwrap();
    let unpack = |source: &Path, format: Format, output: &Path| ConvertRequest {
        zstd_unpack: true,
        ..request(source, format, output)
    };
    let out = root.join("out");
    let (events, result) = run(unpack(&packed, Format::Folder, &out));
    result.unwrap();
    assert!(logged(&events, "with zstd packs unpacked"), "{events:?}");
    assert!(!out.join("ampr_zstd.index").exists() && !out.join("ampr_zstd-000.pak").exists());
    assert!(std::fs::read(out.join("fakelib/libSceAmpr.sprx")).unwrap() == bundled());
    assert_eq!(assets(&out), assets(&src));
    let mut listed = index_paths(&out);
    listed.sort();
    let mut files: Vec<(String, u64)> = (tree_bytes(&out).into_iter())
        .filter(|(p, _)| p != "ampr_emu.index")
        .map(|(p, b)| (p, b.len() as u64))
        .collect();
    files.sort();
    assert_eq!(listed, files);
    // Into an image and a package too.
    for (format, name) in [
        (Format::Ffpkg, "PPSA01234.ffpkg"),
        (Format::Pkg, "game.pkg"),
    ] {
        let image = root.join(name);
        run(unpack(&packed, format, &image)).1.unwrap();
        let back = root.join(format!("{name}-back"));
        run(request(&image, Format::Folder, &back)).1.unwrap();
        assert!(!back.join("ampr_zstd.index").exists(), "{name}");
        assert!(back.join("data/assets/level1.bin").is_file(), "{name}");
        assert!(std::fs::read(back.join("fakelib/libSceAmpr.sprx")).unwrap() == bundled());
    }

    let refused = |req: ConvertRequest, want: &str| {
        let err = run(req).1.unwrap_err();
        assert!(err.contains(want), "{want}: {err}");
    };
    refused(
        unpack(&src, Format::Folder, &root.join("a")),
        "the source holds no zstd packs",
    );
    refused(
        ConvertRequest {
            lz4: Some(Lz4Mode::Unpack),
            ..unpack(&packed, Format::Folder, &root.join("b"))
        },
        "zstd unpack takes no LZ4 option",
    );
    refused(
        ConvertRequest {
            zstd_pack: true,
            ..unpack(&packed, Format::Folder, &root.join("c"))
        },
        "zstd pack and zstd unpack can't go together",
    );
    // A packed game goes into a `.pkg` unpacked, without being asked (issue #73).
    let pkg = root.join("d.pkg");
    let (events, result) = run(request(&packed, Format::Pkg, &pkg));
    result.unwrap();
    assert!(
        logged(&events, "unpacking the game's zstd packs"),
        "{events:?}"
    );
    assert!(!ps5_dump_forge_core::inspect(&pkg).unwrap().zstd_packed);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn folder_to_lz4_and_back() {
    let root = dir("lz4-round-trip");
    let src = root.join("src");
    ampr_game(&src);
    let before = snapshot(&src);
    // Folder rules: no extension, and the generated name is the folder's.
    let named = default_output(&src, Format::Lz4, &root).unwrap();
    assert_eq!(named, root.join("PPSA01234"));
    let packed = root.join("packed");
    let (events, result) = run(request(&src, Format::Lz4, &packed));
    let report = result.unwrap();
    assert_eq!(snapshot(&src), before, "the source is never touched");
    assert_eq!(
        stages(&events),
        ["scan", "preflight", "write", "pack", "verify", "finalize"]
    );
    assert!(
        logged(
            &events,
            "packing strategy: pack everything except system files"
        ),
        "{events:?}"
    );
    assert!(
        logged(&events, "wrote LZ4 packs: 4 files packed into 1 volumes"),
        "{events:?}"
    );
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.starts_with("packs: the manifest"))
    );
    // One read of each file, front to back, gave every digest: nothing was hashed again.
    assert!(!logged(&events, "not read whole"), "{events:?}");
    assert!(report.checks.iter().any(|c| c == "empty dirs: 1 match"));
    // Packed assets are gone from the folder (a root file too); system files, empty files,
    // packs, runtime and index are there.
    for gone in [
        "data/big.bin",
        "data/assets/level1.bin",
        "data/assets/noise.bin",
        "readme.txt",
    ] {
        assert!(!packed.join(gone).exists(), "{gone}");
    }
    for kept in [
        "eboot.bin",
        "data/zero.bin",
        "sce_sys/param.json",
        "ampr_assets.index",
        "ampr_assets.index.crc",
        "ampr_assets-000.pak",
    ] {
        assert!(packed.join(kept).is_file(), "{kept}");
    }
    assert!(!packed.join("ampr_assets.index.runtime").exists());
    assert!(packed.join("data/empty").is_dir());
    assert!(std::fs::read(packed.join("fakelib/libSceAmpr.sprx")).unwrap() == bundled());
    let mut want: Vec<(String, u64)> = tree_bytes(&src)
        .into_iter()
        .map(|(p, b)| (p, b.len() as u64))
        .chain([(
            "fakelib/libSceAmpr.sprx".to_string(),
            bundled().len() as u64,
        )])
        .collect();
    want.sort();
    let mut got = index_paths(&packed);
    got.sort();
    assert_eq!(got, want);
    assert!(stale_parts(&root).is_empty());

    // Unpacked, the assets are the source's, byte for byte; the runtime and index stay.
    let back = root.join("back");
    let (events, result) = run(lz4_request(
        &packed,
        Format::Folder,
        &back,
        Some(Lz4Mode::Unpack),
    ));
    result.unwrap();
    assert!(logged(
        &events,
        "with LZ4 packs unpacked (4 packed files in 1 volumes)"
    ));
    assert_eq!(assets(&back), tree_bytes(&src));
    assert!(std::fs::read(back.join("fakelib/libSceAmpr.sprx")).unwrap() == bundled());
    // Unpacking keeps the index byte for byte: it lists exactly the unpacked files.
    assert!(logged(&events, "keeping ampr_emu.index"), "{events:?}");
    let index = |dir: &Path| std::fs::read(dir.join("ampr_emu.index")).unwrap();
    assert!(index(&back) == index(&packed));
    assert!(!back.join("ampr_assets.index").exists());
    assert!(back.join("data/empty").is_dir());

    // Unpacking what holds no packs only says so.
    let again = root.join("again");
    let (events, result) = run(lz4_request(
        &back,
        Format::Folder,
        &again,
        Some(Lz4Mode::Unpack),
    ));
    result.unwrap();
    assert!(logged(&events, "nothing to unpack"));
    assert_eq!(tree_bytes(&again), tree_bytes(&back));

    // Without an option, a packed folder converts as it is: the packs are plain files.
    let image = root.join("packed.ffpkg");
    run(request(&packed, Format::Ffpkg, &image)).1.unwrap();
    let out = root.join("from-image");
    run(request(&image, Format::Folder, &out)).1.unwrap();
    assert_eq!(tree_bytes(&out), tree_bytes(&packed));
    let _ = std::fs::remove_dir_all(root);
}

/// A conversion without LZ4 options of an AMPR title: the runtime installed or replaced, the
/// index kept only when it lists exactly the files written. A non-AMPR title is untouched.
#[test]
fn a_plain_conversion_repairs_an_ampr_title() {
    let root = dir("lz4-plain-repair");
    let src = root.join("src");
    ampr_game(&src);
    let runtime = |root: &Path| std::fs::read(root.join("fakelib/libSceAmpr.sprx")).ok();

    // No runtime and no index: both written.
    let fixed = root.join("fixed");
    let (events, result) = run(request(&src, Format::Folder, &fixed));
    result.unwrap();
    assert!(logged(&events, "installing ampr-emu-ng"), "{events:?}");
    assert!(logged(&events, "no ampr_emu.index yet"), "{events:?}");
    assert!(runtime(&fixed).unwrap() == bundled());
    assert_indexes_folder(&fixed);
    assert_eq!(assets(&fixed), tree_bytes(&src));
    write(&fixed, "ampr_commands.bin", b"a session's journal");
    write(&fixed, "ampr_emu.log", b"log");

    // An exact index beside the bundled ampr-emu-ng: everything kept as it is.
    let exact = root.join("exact");
    let (events, result) = run(request(&fixed, Format::Folder, &exact));
    result.unwrap();
    assert!(!logged(&events, "LZ4"), "{events:?}");
    assert_eq!(tree_bytes(&exact), tree_bytes(&fixed));

    // A file added since: a new index, the journal and logs left out.
    write(&fixed, "data/added.bin", b"new");
    let image = root.join("PPSA01234.exfat");
    let (events, result) = run(request(&fixed, Format::Exfat, &image));
    result.unwrap();
    assert!(
        logged(&events, "does not list exactly the files written (stale)"),
        "{events:?}"
    );
    assert!(logged(&events, "leaving out ampr_commands.bin"));
    assert!(logged(&events, "leaving out ampr_emu.log"));
    let back = root.join("back");
    run(request(&image, Format::Folder, &back)).1.unwrap();
    assert!(!back.join("ampr_commands.bin").exists() && !back.join("ampr_emu.log").exists());
    assert_indexes_folder(&back);
    assert!(runtime(&back).unwrap() == bundled());

    // A damaged index is written anew too.
    write(&fixed, "ampr_emu.index", b"not an index");
    let out = root.join("damaged");
    let (events, result) = run(request(&fixed, Format::Folder, &out));
    result.unwrap();
    assert!(logged(&events, "ampr_emu.index does not read (damaged)"));
    assert_indexes_folder(&out);

    // An ampr_emu build kept on request (whatever its version), its index repaired; Pack
    // always puts ampr-emu-ng in.
    let newer: &[u8] = b"\x7fELF AMPRPAK4 AMPRDAT3 9.9 (c) Drakmor";
    let older: &[u8] = b"\x7fELF 0.4.2 (c) Drakmor";
    for (name, bytes) in [("newer", newer), ("kept-older", older)] {
        let other = root.join(name);
        copy_tree(&back, &other);
        write(&other, "fakelib/libSceAmpr.sprx", bytes);
        let out = root.join(format!("{name}-out"));
        let (events, result) = run(ConvertRequest {
            replace_ampr_emu: false,
            ..request(&other, Format::Folder, &out)
        });
        result.unwrap();
        assert!(logged(&events, "keeping the game's ampr_emu"), "{events:?}");
        assert!(logged(&events, "(stale)"), "{events:?}");
        assert!(runtime(&out).unwrap() == bytes, "{name}");
        assert_indexes_folder(&out);
        let packed = root.join(format!("{name}-packed"));
        run(ConvertRequest {
            replace_ampr_emu: false,
            ..request(&other, Format::Lz4, &packed)
        })
        .1
        .unwrap();
        assert!(runtime(&packed).unwrap() == bundled(), "{name}");
    }

    // By default an ampr_emu build, or a file naming no version, is replaced.
    for (name, bytes) in [
        (
            "replaced",
            &b"\x7fELF AMPRPAK4 AMPRDAT3 9.9 (c) Drakmor"[..],
        ),
        ("unknown", &b"\x7fELF someone else's AMPR"[..]),
    ] {
        let other = root.join(name);
        copy_tree(&back, &other);
        write(&other, "fakelib/libSceAmpr.sprx", bytes);
        let out = root.join(format!("{name}-out"));
        let (events, result) = run(request(&other, Format::Folder, &out));
        result.unwrap();
        assert!(logged(&events, "replacing the game's"), "{events:?}");
        assert!(runtime(&out).unwrap() == bundled(), "{name}");
        assert_indexes_folder(&out);
    }

    // No runtime but an index (it lists the runtime): the runtime goes in, the index is kept.
    let none = root.join("none");
    copy_tree(&src, &none);
    std::fs::copy(exact.join("ampr_emu.index"), none.join("ampr_emu.index")).unwrap();
    let out = root.join("none-out");
    let (events, result) = run(request(&none, Format::Folder, &out));
    result.unwrap();
    assert!(logged(&events, "installing ampr-emu-ng"));
    assert!(runtime(&out).unwrap() == bundled());
    assert!(
        std::fs::read(out.join("ampr_emu.index")).unwrap()
            == std::fs::read(exact.join("ampr_emu.index")).unwrap()
    );

    // A title that does not use AMPR: nothing changes.
    let plain = root.join("plain");
    game(&plain);
    write(&plain, "ampr_emu.index", b"not an index");
    let out = root.join("plain-out");
    let (events, result) = run(request(&plain, Format::Folder, &out));
    result.unwrap();
    assert!(!logged(&events, "LZ4"), "{events:?}");
    assert_eq!(tree_bytes(&out), tree_bytes(&plain));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn lz4_refusals() {
    let root = dir("lz4-refusals");
    let src = root.join("src");
    ampr_game(&src);
    let refused = |req: ConvertRequest, want: &str| {
        let out = req.output.clone();
        let err = run(req).1.unwrap_err();
        assert!(err.contains(want), "{want:?} not in:\n{err}");
        assert!(!out.exists(), "{}", out.display());
    };
    refused(
        lz4_request(&src, Format::Lz4, &root.join("u"), Some(Lz4Mode::Unpack)),
        "redundant",
    );
    refused(
        ConvertRequest {
            lz4_level: 2,
            ..request(&src, Format::Lz4, &root.join("l"))
        },
        "LZ4 level 2 is not 0 (fast) or 3 through 12",
    );

    // LZ4 Pack is ampr-emu-ng only.
    let ampr_emu = "ampr_emu is no longer bundled";
    refused(
        ConvertRequest {
            lz4_runtime: ps5_dump_forge_core::Lz4Runtime::AmprEmu,
            ..request(&src, Format::Lz4, &root.join("n"))
        },
        ampr_emu,
    );

    // A packed folder's backport is in its manifest: left out only from an unpacked view.
    let packed = root.join("packed");
    run(request(&src, Format::Lz4, &packed)).1.unwrap();
    write(
        &packed,
        "fakelib/libSceAgc.sprx",
        b"\x7fELF a system library",
    );
    refused(
        ConvertRequest {
            remove_backport: true,
            ..request(&packed, Format::Folder, &root.join("b"))
        },
        "lists its backport in its LZ4 manifest",
    );
    std::fs::remove_file(packed.join("fakelib/libSceAgc.sprx")).unwrap();

    // A file named like a pack the target writes.
    write(&src, "ampr_assets-000.PAK", b"someone else's");
    refused(
        request(&src, Format::Lz4, &root.join("c")),
        "named like an LZ4 pack file",
    );
    std::fs::remove_file(src.join("ampr_assets-000.PAK")).unwrap();
    let _ = std::fs::remove_dir_all(root);
}

/// Runs an `Lz4` job, applying `damage` to its `.part` before verification: the job's error.
fn damaged_lz4(name: &str, damage: fn(&Path)) -> String {
    let root = dir(name);
    let src = root.join("src");
    ampr_game(&src);
    let out = root.join("out");
    let (held_tx, held_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    let state = Mutex::new((Some(held_tx), go_rx, done_tx));
    let jobs = Jobs::new(move |e| {
        let mut s = state.lock().unwrap();
        match e {
            Event::Progress { ref stage, .. } if stage == "verify" => {
                if let Some(tx) = s.0.take() {
                    tx.send(()).unwrap();
                    s.1.recv().unwrap();
                }
            }
            Event::Done { result, .. } => s.2.send(result).unwrap(),
            _ => {}
        }
    });
    jobs.start(request(&src, Format::Lz4, &out));
    held_rx.recv().unwrap();
    damage(&stale_parts(&root).pop().unwrap());
    go_tx.send(()).unwrap();
    let err = done_rx.recv().unwrap().unwrap_err();
    jobs.cancel_all_and_wait();
    assert!(stale_parts(&root).is_empty());
    assert!(!out.exists());
    let _ = std::fs::remove_dir_all(root);
    err
}

/// Packs damaged after writing fail verification: no `.part`, no output. A missing sidecar
/// counts: the reader accepts packs without them, but this job wrote them.
#[test]
fn damaged_lz4_output_fails_verification() {
    let err = damaged_lz4("lz4-damaged", |part| {
        let manifest = part.join("ampr_assets.index");
        let mut bytes = std::fs::read(&manifest).unwrap();
        bytes[0] ^= 0xff;
        std::fs::write(&manifest, bytes).unwrap();
    });
    assert!(err.contains("reading the output back"), "{err}");
    let err = damaged_lz4("lz4-no-crc", |part| {
        std::fs::remove_file(part.join("ampr_assets.index.crc")).unwrap();
    });
    assert!(err.contains("ampr_assets.index.crc is missing"), "{err}");
}

// ---- LZ4 helpers -------------------------------------------------------------------------------

/// Every file of `from` (junk left out) written into `to`.
fn copy_tree(from: &Path, to: &Path) {
    for (path, bytes) in tree_bytes(from) {
        write(to, &path, &bytes);
    }
}

/// `index_paths` against the files of `root` (junk, the index and the journal left out).
fn assert_indexes_folder(root: &Path) {
    let mut want: Vec<(String, u64)> = tree_bytes(root)
        .into_iter()
        .filter(|(p, _)| p != "ampr_emu.index" && p != "ampr_commands.bin")
        .map(|(p, b)| (p, b.len() as u64))
        .collect();
    let mut got = index_paths(root);
    want.sort();
    got.sort();
    assert_eq!(got, want);
}

/// The pack files of a packed folder (or an image's files extracted as they are) without the
/// bytes that carry the job's time: every volume past its 64-byte header, the CRCs past the
/// sidecar's header, the manifest's chunk table only, and no `ampr_emu.index`. Loose files whole.
fn pack_payload(root: &Path) -> Vec<(String, Vec<u8>)> {
    tree_bytes(root)
        .into_iter()
        .filter(|(p, _)| p != "ampr_emu.index")
        .map(|(p, b)| {
            let b = if p.starts_with("ampr_assets-") {
                b[64..].to_vec()
            } else if p == "ampr_assets.index.crc" {
                b[48..].to_vec()
            } else if p == "ampr_assets.index" {
                let m = ps5_dump_forge_lz4::reader::open_manifest(&b).unwrap();
                format!("{:?}", m.chunks).into_bytes()
            } else {
                b
            };
            (p, b)
        })
        .collect()
}

/// `lz4: pack` into every image format, verified fast and in full: the image verifies (as written and through its packs), holds the same packs the folder target
/// writes, chunk for chunk, and unpacks to the source's files.
#[test]
fn lz4_pack_straight_into_each_image() {
    let root = dir("lz4-pack-image");
    let src = root.join("src");
    ampr_game(&src);
    let before = snapshot(&src);
    let images = [
        (Format::Exfat, None, "exfat"),
        (Format::Ffpkg, None, "ffpkg"),
        (Format::Ffpfs, None, "ffpfs"),
        (Format::Ffpfsc, Some(Format::Exfat), "ffpfsc"),
        (Format::Ffpfsc, Some(Format::Ffpkg), "ffpfsc"),
    ];
    for (rules, full) in [("fast", false), ("full", true)] {
        let folder = root.join(format!("folder-{rules}"));
        run(request(&src, Format::Lz4, &folder)).1.unwrap();
        let want = pack_payload(&folder);
        assert!(want.iter().any(|(p, _)| p == "ampr_assets-000.pak"));
        for (n, (format, inner, ext)) in images.into_iter().enumerate() {
            let image = root.join(format!("{rules}-{n}.{ext}"));
            let (events, result) = run(ConvertRequest {
                inner,
                lz4: Some(Lz4Mode::Pack),
                full_verify: full,
                ..request(&src, format, &image)
            });
            let report = result.unwrap_or_else(|e| panic!("{rules} {ext}: {e}"));
            one_bar(&events);
            // `run` holds this to the announced list; preflight is not reported again after
            // measure.
            assert_eq!(
                stages(&events),
                [
                    "scan",
                    "preflight",
                    "measure",
                    "write",
                    "verify",
                    "finalize"
                ]
            );
            assert!(logged(&events, "no temporary folder"), "{events:?}");
            assert!(logged(&events, "measured LZ4 packs"), "{events:?}");
            // Each logical file was read whole, front to back, through the packs.
            assert!(
                !logged(&events, "not read whole"),
                "{rules} {ext}: {events:?}"
            );
            let checks = &report.checks;
            assert!(checks.iter().any(|c| c.starts_with("packs: the manifest")));
            assert!(checks.iter().any(|c| c.starts_with("as written, manifest")));
            assert!(checks.iter().any(|c| c.ends_with("files match the source")) || !full);

            // As written: the folder target's packs and loose files.
            let plain = root.join(format!("{rules}-{n}-plain"));
            run(request(&image, Format::Folder, &plain)).1.unwrap();
            assert!(
                pack_payload(&plain) == want,
                "{rules} {ext}: not the folder's packs"
            );
            // Through the packs: the source's files, the release runtime and a fresh index.
            let back = root.join(format!("{rules}-{n}-back"));
            run(lz4_request(
                &image,
                Format::Folder,
                &back,
                Some(Lz4Mode::Unpack),
            ))
            .1
            .unwrap();
            assert_eq!(assets(&back), tree_bytes(&src), "{rules} {ext}");
            assert!(std::fs::read(back.join("fakelib/libSceAmpr.sprx")).unwrap() == bundled());
            assert!(
                index_paths(&back)
                    .iter()
                    .any(|(p, _)| p == "data/assets/level1.bin")
            );
        }
    }
    assert_eq!(snapshot(&src), before, "the source is never touched");
    assert!(stale_parts(&root).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancel_lz4_into_an_image_leaves_nothing() {
    let pack = |format: Format| {
        move |src: &Path, out: &Path| lz4_request(src, format, out, Some(Lz4Mode::Pack))
    };
    cancel_at(
        ampr_game,
        pack(Format::Ffpkg),
        "lz4m.ffpkg",
        "measure",
        false,
    );
    cancel_at(ampr_game, pack(Format::Exfat), "lz4w.exfat", "write", true);
    cancel_at(
        ampr_game,
        pack(Format::Ffpfsc),
        "lz4w.ffpfsc",
        "verify",
        true,
    );
}

/// The job's one bar, as `(stage, done, total)` per progress event, checked the way the UI
/// shows it (the largest fraction yet): `done` never goes back, and the bar is full only once
/// no byte pass is left (nothing after it moves `done`). Returns the events.
fn one_bar(events: &[Event]) -> Vec<(&str, u64, u64)> {
    let bar: Vec<(&str, u64, u64)> = events
        .iter()
        .filter_map(|e| match e {
            Event::Progress {
                stage, done, total, ..
            } => Some((stage.as_str(), *done, *total)),
            _ => None,
        })
        .collect();
    for pair in bar.windows(2) {
        assert!(
            pair[0].1 <= pair[1].1,
            "done went back: {pair:?} in {bar:?}"
        );
    }
    if let Some(full) = bar.iter().position(|&(_, d, t)| t > 0 && d >= t) {
        assert!(
            bar[full..].iter().all(|&(_, d, _)| d == bar[full].1),
            "full at {:?} with work left: {bar:?}",
            bar[full]
        );
    }
    bar
}

#[test]
fn an_interrupted_edit_blocks_other_jobs_and_goes_with_its_image() {
    let root = dir("interrupted-edit");
    let src = root.join("src");
    game(&src);
    let image = root.join("game.exfat");
    run(request(&src, Format::Exfat, &image)).1.unwrap();
    let journal = root.join("game.exfat.forge-undo");
    std::fs::write(&journal, b"x").unwrap();
    let interrupted = |req: ConvertRequest| {
        let err = run(req).1.unwrap_err();
        assert!(
            err.contains("an earlier edit of this image was interrupted"),
            "{err}"
        );
    };
    // Convert and Extract both refuse it as it is.
    interrupted(request(&image, Format::Folder, &root.join("out")));
    let out = root.join("extracted");
    std::fs::create_dir(&out).unwrap();
    interrupted(ConvertRequest {
        extract: vec!["eboot.bin".into()],
        ..request(&image, Format::Folder, &out)
    });
    assert!(!root.join("out").exists());
    assert_eq!(names_in(&out), Vec::<String>::new());
    assert!(journal.exists());
    // Deleting the image takes its journal too.
    let jobs = Jobs::new(|_| {});
    assert_eq!(deleted(&jobs, &image, &[]), "ok");
    assert!(!image.exists() && !journal.exists());
    let _ = std::fs::remove_dir_all(root);
}

/// What `delete_path` refused, or "ok".
fn deleted(jobs: &Jobs, path: &Path, protected: &[PathBuf]) -> &'static str {
    match jobs.delete_path(path, protected) {
        Ok(()) => "ok",
        Err(DeleteError::Refused(_)) => "refused",
        Err(DeleteError::Missing(_)) => "missing",
        Err(DeleteError::Busy(_)) => "busy",
        Err(DeleteError::Failed(e)) => panic!("{}: {e}", path.display()),
    }
}

#[test]
fn delete_removes_a_file_or_folder_but_not_through_links() {
    let root = dir("delete");
    let jobs = Jobs::new(|_| {});
    write(&root, "file.bin", b"x");
    assert_eq!(deleted(&jobs, &root.join("file.bin"), &[]), "ok");
    assert!(!root.join("file.bin").exists());
    game(&root.join("game"));
    write(&root, "outside/keep.bin", b"keep");
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("outside"), root.join("game/data/link")).unwrap();
    // Another spelling of `game`.
    assert_eq!(deleted(&jobs, &root.join("game/data/.."), &[]), "ok");
    assert!(!root.join("game").exists());
    assert_eq!(
        std::fs::read(root.join("outside/keep.bin")).unwrap(),
        b"keep"
    );
    assert_eq!(deleted(&jobs, &root.join("game"), &[]), "missing");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn delete_refuses_roots_links_and_special_files() {
    let root = dir("delete-refused");
    let jobs = Jobs::new(|_| {});
    let games = root.join("games");
    write(&games, "a/eboot.bin", b"x");
    let keep = [games.clone()];
    assert_eq!(deleted(&jobs, Path::new(""), &[]), "refused");
    assert_eq!(
        deleted(&jobs, root.ancestors().last().unwrap(), &[]),
        "refused"
    );
    assert_eq!(deleted(&jobs, &games, &keep), "refused");
    assert_eq!(deleted(&jobs, &root, &keep), "refused");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&games, root.join("link")).unwrap();
        assert_eq!(deleted(&jobs, &root.join("link"), &[]), "refused");
        // To the OS `link/` and `link/.` name the target; still the link, still refused.
        let spelled = root.join("link").into_os_string().into_string().unwrap();
        for p in [format!("{spelled}/"), format!("{spelled}/.")] {
            assert_eq!(deleted(&jobs, Path::new(&p), &[]), "refused", "{p}");
        }
        let fifo = std::ffi::CString::new(root.join("fifo").to_str().unwrap()).unwrap();
        // SAFETY: a valid C string.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o644) }, 0);
        assert_eq!(deleted(&jobs, &root.join("fifo"), &[]), "refused");
    }
    assert!(games.join("a/eboot.bin").exists());
    // Inside a protected root is what deleting is for.
    assert_eq!(deleted(&jobs, &games.join("a"), &keep), "ok");
    let _ = std::fs::remove_dir_all(root);
}

/// Nothing an unfinished job uses, running or queued, is deleted, nor anything around it; a
/// sibling with a similar name is. Once the jobs are done, their paths are free again.
#[test]
fn delete_leaves_what_unfinished_jobs_use() {
    let root = dir("delete-busy");
    let src = root.join("src");
    game(&src);
    let queued = root.join("queued");
    game(&queued);
    write(&root, "src2/file.bin", b"x");
    let out = root.join("out.ffpfs");

    // Held on the first write progress, with its `.part` open.
    let (at_tx, at_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    let state = Mutex::new((Some(at_tx), go_rx, done_tx));
    let jobs = Jobs::new(move |e| {
        let mut s = state.lock().unwrap();
        match e {
            Event::Progress { ref stage, .. } if stage == "write" => {
                if let Some(tx) = s.0.take() {
                    tx.send(()).unwrap();
                    s.1.recv().unwrap();
                }
            }
            Event::Done { result, .. } => s.2.send(result.map(|_| ())).unwrap(),
            _ => {}
        }
    });
    jobs.start(request(&src, Format::Ffpfs, &out));
    at_rx.recv().unwrap();
    // Queued through a link.
    let aliases = root.join("aliases");
    std::fs::create_dir_all(&aliases).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&queued, aliases.join("game")).unwrap();
    #[cfg(not(unix))]
    let aliases = queued.clone();
    let waiting = jobs.start(request(
        &aliases.join("game"),
        Format::Lz4,
        &root.join("queued-out"),
    ));
    let [part] = &stale_parts(&root)[..] else {
        panic!("one .part while writing");
    };
    for busy in [&src, &src.join("data"), part, &root, &queued, &aliases] {
        assert_eq!(deleted(&jobs, busy, &[]), "busy", "{}", busy.display());
    }
    assert_eq!(deleted(&jobs, &root.join("src2"), &[]), "ok");

    jobs.cancel(waiting);
    go_tx.send(()).unwrap();
    let mut results = [done_rx.recv().unwrap(), done_rx.recv().unwrap()];
    results.sort();
    assert_eq!(results, [Ok(()), Err("cancelled".to_string())]);
    for free in [&src, &queued, &out] {
        assert_eq!(deleted(&jobs, free, &[]), "ok", "{}", free.display());
    }
    jobs.cancel_all_and_wait();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_edit_refuses_what_it_cannot_edit_in_place() {
    let root = dir("edit-refusals");
    for (name, want) in [
        ("game.ffpfsc", "a .ffpfsc can only be rebuilt"),
        ("game.pkg", "a .pkg can only be rebuilt"),
        ("game.zip", "archives can be browsed but not edited"),
        ("game.rar", "archives can be browsed but not edited"),
    ] {
        let path = root.join(name);
        std::fs::write(&path, b"never read").unwrap();
        let req = ConvertRequest {
            edits: vec![ps5_dump_forge_core::Edit::Mkdir { path: "x".into() }],
            ..request(&path, Format::Exfat, &path)
        };
        let err = run(req).1.unwrap_err();
        assert!(
            err.starts_with("preflight failed:") && err.contains(want),
            "{name}: {err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"never read");
    }
}

/// A folder over a base `.pkg` makes an update that applies to the base as base + folder.
#[test]
fn a_folder_over_its_base_makes_an_update_package() {
    let root = dir("make-patch");
    let (src, patch) = (root.join("src"), root.join("patch"));
    game(&src);
    let param = br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST","contentVersion":"01.000.000"}"#;
    write(&src, "sce_sys/param.json", param);
    for i in 0..32 {
        write(&src, &format!("data/n{i:02}.bin"), &noise(512 * 1024, i));
    }
    let base = root.join("base.pkg");
    run(request(&src, Format::Pkg, &base)).1.unwrap();
    write(&patch, "data/n05.bin", &noise(512 * 1024, 99));
    write(
        &patch,
        "subs/fa.srt",
        b"1\n00:00:01,000 --> 00:00:02,000\nhi\n",
    );
    let out = root.join("update.pkg");
    let req = ConvertRequest {
        patch_base: Some(base.clone()),
        ..request(&patch, Format::Pkg, &out)
    };
    let (events, result) = run(req);
    let report = result.unwrap();
    let line = events
        .iter()
        .find_map(|e| match e {
            Event::Log { line, .. } if line.starts_with("patch: ") && line.contains("reused") => {
                Some(line.clone())
            }
            _ => None,
        })
        .expect("the reuse line");
    // "patch: R of N blocks reused from the base, C carried (X MiB)"
    let n: Vec<u64> = line
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|w| w.parse().ok())
        .collect();
    let (blocks, carried) = (n[1], n[2]);
    assert!(carried * 10 < blocks, "ratio: {line}");
    assert_eq!(report.bytes, std::fs::metadata(&out).unwrap().len());

    let mut base_tree = ps5_dump_forge_fpkg::FpkgSource::open(&base, None).unwrap();
    let mut applied = ps5_dump_forge_fpkg::FpkgSource::open_patched(&out, &base, None).unwrap();
    let mut want: Vec<String> = base_tree.files().iter().map(|f| f.path.clone()).collect();
    want.push("subs/fa.srt".into());
    want.sort();
    let mut got: Vec<String> = applied.files().iter().map(|f| f.path.clone()).collect();
    got.sort();
    assert_eq!(got, want);
    for path in &got {
        let bytes = applied.read(path).unwrap();
        match path.as_str() {
            "sce_sys/param.json" => {
                let text = String::from_utf8(bytes).unwrap();
                assert!(text.contains("01.001.000"), "{text}");
            }
            "data/n05.bin" | "subs/fa.srt" => {
                assert_eq!(bytes, std::fs::read(patch.join(path)).unwrap())
            }
            _ => assert!(bytes == base_tree.read(path).unwrap(), "{path}"),
        }
    }
    let names: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !names
            .iter()
            .any(|n| n.contains(".target.pkg") || n.ends_with(".part")),
        "{names:?}"
    );
}

/// A package built with the game's own PlayGo layout keeps it as a source again, and takes a patch
/// although its empty files are numbered past the file slots.
#[test]
fn an_own_layout_package_keeps_its_layout_and_takes_a_patch() {
    use ps5upload_fpkg::{PkgFile, cnt, fih};
    let tables = |pkg: &Path| -> Vec<(&str, Vec<u8>)> {
        let mut file = PkgFile::open(pkg).unwrap();
        let head = file.read_at(0, fih::HEADER_LEN).unwrap();
        let c = cnt::read(&mut file, fih::parse(&head).unwrap().cnt_offset).unwrap();
        [
            (cnt::ids::PLAYGO_CHUNK, "playgo-chunk.dat"),
            (cnt::ids::PLAYGO_HASH_TABLE, "playgo-hash-table.dat"),
            (cnt::ids::PLAYGO_FICM, "playgo-ficm.dat"),
            (cnt::ids::PLAYGO_SCENARIO_JSON, "playgo-scenario.json"),
        ]
        .map(|(id, name)| (name, c.payload(c.entry(id).unwrap()).to_vec()))
        .into()
    };
    let kept = |events: &[Event]| {
        events.iter().any(|e| {
            matches!(e, Event::Log { line, .. } if line.contains("keeping the game's own layout: 3"))
        })
    };
    let root = dir("own-layout");
    let (src, patch) = (root.join("src"), root.join("patch"));
    game(&src);
    let param = br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST","contentVersion":"01.000.000"}"#;
    write(&src, "sce_sys/param.json", param);
    for i in 0..8 {
        write(&src, &format!("data/n{i:02}.bin"), &noise(200 * 1024, i));
    }
    // Three chunks in the generated layout; its tables are then the dump's own.
    let defs = br#"<chunks><chunk id="2"/></chunks>"#;
    write(&src, "sce_sys/playgo-chunkdefs.xml", defs);
    let plain = root.join("plain.pkg");
    run(request(&src, Format::Pkg, &plain)).1.unwrap();
    for (name, data) in tables(&plain) {
        write(&src, &format!("sce_sys/{name}"), &data);
    }
    let base = root.join("base.pkg");
    let (events, result) = run(request(&src, Format::Pkg, &base));
    result.unwrap();
    assert!(kept(&events), "{events:?}");

    let again = root.join("again.pkg");
    let req = ConvertRequest {
        full_verify: true,
        ..request(&base, Format::Pkg, &again)
    };
    let (events, result) = run(req);
    result.unwrap();
    assert!(kept(&events), "{events:?}");
    assert!(tables(&again) == tables(&base));

    write(&patch, "data/n05.bin", &noise(200 * 1024, 99));
    let update = root.join("update.pkg");
    let req = ConvertRequest {
        patch_base: Some(base.clone()),
        ..request(&patch, Format::Pkg, &update)
    };
    run(req).1.unwrap();
    let applied = root.join("applied");
    let req = ConvertRequest {
        patch_base: Some(base.clone()),
        ..request(&update, Format::Folder, &applied)
    };
    run(req).1.unwrap();
    let got: std::collections::HashMap<_, _> = tree_bytes(&applied).into_iter().collect();
    assert_eq!(got["data/zero.bin"], b"");
    assert_eq!(got["data/n05.bin"], noise(200 * 1024, 99));
    assert_eq!(got["data/n04.bin"], noise(200 * 1024, 4));
}

/// `patch_rebuild`: the target is a plain rebuild, the update still opens over its base and carries blocks.
#[test]
fn a_rebuilt_update_opens_over_its_base() {
    let root = dir("make-patch-rebuild");
    let (src, patch) = (root.join("src"), root.join("patch"));
    game(&src);
    let param = br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST","contentVersion":"01.000.000"}"#;
    write(&src, "sce_sys/param.json", param);
    for i in 0..8 {
        write(&src, &format!("data/n{i:02}.bin"), &noise(512 * 1024, i));
    }
    let base = root.join("base.pkg");
    run(request(&src, Format::Pkg, &base)).1.unwrap();
    write(&patch, "data/n05.bin", &noise(512 * 1024, 99));
    let out = root.join("update.pkg");
    let req = ConvertRequest {
        patch_base: Some(base.clone()),
        patch_rebuild: true,
        ..request(&patch, Format::Pkg, &out)
    };
    run(req).1.unwrap();
    let mut applied = ps5_dump_forge_fpkg::FpkgSource::open_patched(&out, &base, None).unwrap();
    assert_eq!(
        applied.read("data/n05.bin").unwrap(),
        std::fs::read(patch.join("data/n05.bin")).unwrap()
    );
}

#[test]
fn workbench_modes_refuse_other_options() {
    let root = dir("workbench-modes");
    let src = root.join("src");
    std::fs::create_dir(&src).unwrap();
    game(&src);
    let out = root.join("out");
    let base = || request(&src, Format::Folder, &out);
    let preview = || {
        Some(ps5_dump_forge_core::MetadataRecovery {
            preview: true,
            ..Default::default()
        })
    };
    let mkdir = || vec![ps5_dump_forge_core::Edit::Mkdir { path: "x".into() }];
    let check = || ConvertRequest {
        check: true,
        ..base()
    };
    let reads = "only read the game";
    let left = "files are left out";
    #[rustfmt::skip]
    let cases = [
        ("check + edit", ConvertRequest { edits: mkdir(), ..check() }, reads),
        ("check + extract", ConvertRequest { extract: vec!["eboot.bin".into()], ..check() }, reads),
        ("check + delete", ConvertRequest { delete_source: true, ..check() }, reads),
        ("check + zstd", ConvertRequest { zstd_pack: true, ..check() }, reads),
        ("check + leave_out", ConvertRequest { leave_out: vec!["a".into()], ..check() }, reads),
        ("check + compare", ConvertRequest { compare: Some(src.clone()), ..check() }, reads),
        ("check + preview", ConvertRequest { recover_metadata: preview(), ..check() }, reads),
        ("compare + dlc", ConvertRequest { compare: Some(src.clone()), dlc: vec!["X".into()], ..base() }, reads),
        ("compare + backport", ConvertRequest { compare: Some(src.clone()), remove_backport: true, ..base() }, reads),
        ("preview + edit", ConvertRequest { recover_metadata: preview(), edits: mkdir(), ..base() }, reads),
        ("preview + unpack", ConvertRequest { recover_metadata: preview(), lz4: Some(ps5_dump_forge_core::Lz4Mode::Unpack), ..base() }, reads),
        ("patch_base + folder to folder", ConvertRequest { patch_base: Some(src.clone()), ..base() }, "made from a folder over a base"),
        ("patch_rebuild alone", ConvertRequest { patch_rebuild: true, ..base() }, "patch_rebuild goes with"),
        ("leave_out + edit", ConvertRequest { leave_out: vec!["a".into()], edits: mkdir(), ..base() }, left),
        ("leave_out + recovery", ConvertRequest { leave_out: vec!["a".into()], recover_metadata: Some(Default::default()), ..base() }, left),
    ];
    for (label, req, want) in cases {
        // Refused before any stage is announced, which `run` insists on.
        let err = run_hooked(req, "none", |_, _| {}).unwrap_err();
        assert!(
            err.starts_with("preflight failed:") && err.contains(want),
            "{label}: {err}"
        );
    }
    assert!(!out.exists() && !src.join("x").exists());
    let _ = std::fs::remove_dir_all(root);
}

/// An edit request that rebuilds `image` over itself (its `format` is ignored).
fn rebuild(image: &Path, edits: Vec<ps5_dump_forge_core::Edit>) -> ConvertRequest {
    ConvertRequest {
        edits,
        edit_rebuild: true,
        ..request(image, Format::Pkg, image)
    }
}

#[test]
fn a_rebuild_into_a_new_file_keeps_the_source() {
    for case in [REBUILT[0], REBUILT[6]] {
        let root = dir(&format!("edit-rebuild-new-{}", case.0));
        let src = root.join("src");
        game(&src);
        let image = rebuilt_image(&root, &src, case);
        let before = std::fs::read(&image).unwrap();
        let ext = image.extension().unwrap().to_str().unwrap();
        let out = root.join(format!("copy.{ext}"));
        let mut req = rebuild(
            &image,
            vec![ps5_dump_forge_core::Edit::Mkdir {
                path: "more/deep".into(),
            }],
        );
        req.output = out.clone();
        // The source under another spelling (a case-insensitive volume) or through a link is an existing output.
        let upper = root.join(image.file_name().unwrap().to_str().unwrap().to_uppercase());
        let link = root.join(format!("link.{ext}"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(&image, &link).unwrap();
        for other in [upper, link] {
            if other.exists() && other != image {
                let mut same = req.clone();
                same.output = other;
                assert!(run(same).1.unwrap_err().contains("already exists"));
                assert_eq!(std::fs::read(&image).unwrap(), before);
            }
        }
        // An existing file there is refused before anything is written.
        std::fs::write(&out, b"mine").unwrap();
        assert!(run(req.clone()).1.unwrap_err().contains("already exists"));
        assert_eq!(std::fs::read(&out).unwrap(), b"mine");
        std::fs::remove_file(&out).unwrap();
        let report = run(req).1.unwrap();
        assert_eq!(report.output, out);
        assert_eq!(std::fs::read(&image).unwrap(), before);
        let back = root.join("back");
        run(request(&out, Format::Folder, &back)).1.unwrap();
        assert!(back.join("more/deep").is_dir());
        let _ = std::fs::remove_dir_all(root);
    }
}

/// The images a rebuild is tested on: a name, the format, a `.ffpfsc`'s inner format.
const REBUILT: [(&str, Format, Option<Format>); 7] = [
    ("exfat", Format::Exfat, None),
    ("ffpkg", Format::Ffpkg, None),
    ("ffpfs", Format::Ffpfs, None),
    ("ffpfsc-exfat", Format::Ffpfsc, Some(Format::Exfat)),
    ("ffpfsc-ffpkg", Format::Ffpfsc, Some(Format::Ffpkg)),
    ("ffpfsc-ffpfs", Format::Ffpfsc, Some(Format::Ffpfs)),
    ("pkg", Format::Pkg, None),
];

/// `src` written as `name`'s image `game.<ext>` in `root`, as [`REBUILT`] names it.
fn rebuilt_image(
    root: &Path,
    src: &Path,
    (name, format, inner): (&str, Format, Option<Format>),
) -> PathBuf {
    let ext = name.split('-').next().unwrap();
    let image = root.join(format!("game.{ext}"));
    let mut req = request(src, format, &image);
    req.inner = inner;
    run(req).1.unwrap();
    image
}

/// The `.ffpfsc` container's inner image name.
fn inner_name(image: &Path) -> String {
    let file = std::fs::File::open(image).unwrap();
    let label = image.display().to_string();
    (ps5_dump_forge_pfs::open_ffpfsc(Box::new(file), &label)
        .unwrap()
        .1)
        .inner_name
}

#[test]
fn a_rebuild_replaces_the_image_with_its_edited_copy() {
    use ps5_dump_forge_core::Edit;
    for case in REBUILT {
        let (ext, format, inner) = case;
        let root = dir(&format!("edit-rebuild-{ext}"));
        let src = root.join("src");
        game(&src);
        let image = rebuilt_image(&root, &src, case);
        let name = image.file_name().unwrap().to_string_lossy().into_owned();
        // What the image holds before (a package adds files of its own).
        let held = root.join("held");
        run(request(&image, Format::Folder, &held)).1.unwrap();
        let host = root.join("host");
        write(&host, "added.bin", &[5u8; 300_000]);
        write(&host, "zero.bin", b"no longer empty");
        write(&host, "tree/a.txt", b"a");
        std::fs::create_dir_all(host.join("tree/hollow")).unwrap();
        let edits = vec![
            // A new path: a .ffpfs takes it only rebuilt.
            Edit::Add {
                from: host.join("added.bin"),
                to: "data/added.bin".into(),
            },
            Edit::Add {
                from: host.join("zero.bin"),
                to: "data/zero.bin".into(),
            },
            Edit::Add {
                from: host.join("tree"),
                to: "tree".into(),
            },
            Edit::Rename {
                from: "data/big.bin".into(),
                to: "big.bin".into(),
            },
            Edit::Delete {
                path: "data/empty".into(),
            },
            Edit::Mkdir {
                path: "more/deep".into(),
            },
        ];
        if format == Format::Ffpfs {
            // In place a .ffpfs takes no new path.
            let before = std::fs::read(&image).unwrap();
            let in_place = ConvertRequest {
                edit_rebuild: false,
                ..rebuild(&image, edits.clone())
            };
            assert!(run(in_place).1.is_err(), "{ext}");
            assert_eq!(std::fs::read(&image).unwrap(), before);
        }
        let mut req = rebuild(&image, edits);
        req.full_verify = true;
        // The source's own inner format and the request's level, whatever `inner` says.
        req.inner = Some(Format::Exfat);
        req.ffpfsc_level = 1;
        let (events, result) = run(req);
        // A conversion's stages into the image's own format.
        let middle: &[&str] = match format {
            Format::Pkg => &["check", "plan", "compress", "write"],
            _ => &["write"],
        };
        let want: Vec<&str> = (["scan", "preflight"].iter())
            .chain(middle)
            .chain(&["verify", "finalize"])
            .copied()
            .collect();
        assert_eq!(announced_stages(&events), want, "{ext}");
        let report = result.unwrap();
        assert_eq!(report.output, image);
        assert_eq!(report.verify.mode, VerifyMode::Full);
        assert!(
            report.checks.iter().any(|c| c.starts_with("replaced ")),
            "{:?}",
            report.checks
        );
        assert!(logged(&events, "rebuild: writing an edited copy beside"));
        assert_eq!(stale_parts(&root), Vec::<PathBuf>::new(), "{ext}");
        assert!(!root.join("ignored").exists());
        assert!(!root.join(format!("{name}.forge-undo")).exists());
        if let Some(inner) = inner {
            let ext = format!("{inner:?}").to_ascii_lowercase();
            assert_eq!(inner_name(&image), format!("PPSA01234.{ext}"));
        }

        let mut want = tree_bytes(&held);
        want.retain(|(p, _)| p != "data/big.bin");
        for (path, bytes) in &mut want {
            if path == "data/zero.bin" {
                *bytes = b"no longer empty".to_vec();
            }
        }
        let big: Vec<u8> = (0..9 * 1024 * 1024 + 7).map(|i| (i % 251) as u8).collect();
        want.push(("big.bin".into(), big));
        want.push(("data/added.bin".into(), vec![5u8; 300_000]));
        want.push(("tree/a.txt".into(), b"a".to_vec()));
        want.sort();
        let out = root.join("out");
        run(request(&image, Format::Folder, &out)).1.unwrap();
        let got = tree_bytes(&out);
        let names = |t: &[(String, Vec<u8>)]| t.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
        assert_eq!(names(&got), names(&want), "{ext}");
        assert!(got == want, "{ext}");
        let seen = inspect(&image).unwrap();
        let mut dirs = seen.empty_dirs.clone();
        dirs.sort();
        assert_eq!(dirs, ["more/deep", "tree/hollow"], "{ext}");
        let _ = std::fs::remove_dir_all(root);
    }
}

/// Runs `req`, calling `hook` on the job's first progress of `at` (at `verify` its `.part` is
/// written).
fn run_hooked(
    req: ConvertRequest,
    at: &'static str,
    hook: impl Fn(&Jobs, u64) + Send + Sync + 'static,
) -> Result<JobReport, String> {
    let (tx, rx) = mpsc::channel();
    let state = Arc::new(Mutex::new((Some(hook), tx, None::<std::sync::Weak<Jobs>>)));
    let hook = state.clone();
    let jobs = Arc::new(Jobs::new(move |e| {
        let mut s = hook.lock().unwrap();
        match e {
            Event::Progress { ref stage, job, .. } if stage == at => {
                if let (Some(f), Some(jobs)) = (s.0.take(), s.2.as_ref().and_then(|j| j.upgrade()))
                {
                    f(&jobs, job);
                }
            }
            Event::Done { result, .. } => s.1.send(result).unwrap(),
            _ => {}
        }
    }));
    state.lock().unwrap().2 = Some(Arc::downgrade(&jobs));
    jobs.start(req);
    let result = rx.recv().unwrap();
    jobs.cancel_all_and_wait();
    result
}

#[test]
fn a_refused_rebuild_leaves_the_image_as_it_was() {
    use ps5_dump_forge_core::Edit;
    for case in REBUILT {
        let (ext, format, _) = case;
        let root = dir(&format!("edit-rebuild-refused-{ext}"));
        let src = root.join("src");
        game(&src);
        let image = rebuilt_image(&root, &src, case);
        let before = std::fs::read(&image).unwrap();
        let unchanged = |what: &str| {
            assert_eq!(std::fs::read(&image).unwrap(), before, "{ext}: {what}");
            assert_eq!(stale_parts(&root), Vec::<PathBuf>::new(), "{ext}: {what}");
            assert!(!root.join("ignored").exists());
        };
        let delete = || {
            vec![Edit::Delete {
                path: "data/big.bin".into(),
            }]
        };

        // Preflight: an edit that does not apply, an LZ4 option, no game left.
        let err = run(rebuild(
            &image,
            vec![Edit::Delete {
                path: "nope".into(),
            }],
        ))
        .1
        .unwrap_err();
        assert!(err.contains("nope is not in the game"), "{err}");
        unchanged("missing path");
        let mut lz4 = rebuild(&image, delete());
        lz4.lz4 = Some(Lz4Mode::Unpack);
        let err = run(lz4).1.unwrap_err();
        assert!(err.contains("an edit takes no LZ4 option"), "{err}");
        unchanged("lz4");

        // Cancelled once the copy is written.
        let err = run_hooked(rebuild(&image, delete()), "verify", |jobs, job| {
            jobs.cancel(job)
        });
        assert_eq!(err.unwrap_err(), "cancelled");
        unchanged("cancel");

        // The image changed after it was read: its stamp fails at finalize.
        let touched = image.clone();
        let err = run_hooked(rebuild(&image, delete()), "verify", move |_, _| {
            let file = std::fs::File::options().write(true).open(&touched).unwrap();
            let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 20);
            file.set_modified(t).unwrap();
        })
        .unwrap_err();
        assert!(err.contains("changed"), "{err}");
        unchanged("stamp");

        // A host file changed before the copy read it fails it too.
        let host = root.join("host.bin");
        std::fs::write(&host, [7u8; 1000]).unwrap();
        let add = vec![Edit::Add {
            from: host.clone(),
            to: "data/host.bin".into(),
        }];
        // A package's builder reads the files from its first stage on.
        let first = if format == Format::Pkg {
            "check"
        } else {
            "write"
        };
        let err = run_hooked(rebuild(&image, add), first, move |_, _| {
            std::fs::write(&host, [8u8; 1000]).unwrap();
            let file = std::fs::File::options().write(true).open(&host).unwrap();
            let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 20);
            file.set_modified(t).unwrap();
        })
        .unwrap_err();
        assert!(err.contains("changed after it was added"), "{err}");
        unchanged("host file");
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn extract_copies_files_and_folders_out_of_a_folder_or_an_image() {
    let root = dir("extract");
    let src = root.join("src");
    game(&src);
    write(&src, "data/sub/deep.bin", b"deep");
    let image = rebuilt_image(&root, &src, ("exfat", Format::Exfat, None));
    let extract = |source: &Path, out: &Path, paths: &[&str], full: bool| {
        let mut req = request(source, Format::Folder, out);
        req.extract = paths.iter().map(|p| p.to_string()).collect();
        req.full_verify = full;
        run(req).1
    };
    for (label, source, full) in [("folder", &src, false), ("exfat", &image, true)] {
        let out = root.join(format!("out-{label}"));
        std::fs::create_dir(&out).unwrap();
        let report = extract(source, &out, &["eboot.bin", "data"], full)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(report.output, dunce::canonicalize(&out).unwrap(), "{label}");
        assert_eq!(report.files, 4, "{label}: eboot + big, zero, deep");
        let mode = if full {
            VerifyMode::Full
        } else {
            VerifyMode::Fast
        };
        assert_eq!(report.verify.mode, mode, "{label}");
        assert_eq!(
            std::fs::read(out.join("eboot.bin")).unwrap(),
            std::fs::read(src.join("eboot.bin")).unwrap(),
            "{label}"
        );
        assert_eq!(
            tree_bytes(&out.join("data")),
            tree_bytes(&src.join("data")),
            "{label}"
        );
        assert!(
            out.join("data/empty").is_dir(),
            "{label}: empty folder kept"
        );
        assert!(!out.join("data/._big.bin").exists(), "{label}: no junk");
        // Only the two selections and no temporary file are left in the destination.
        let mut names: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["data", "eboot.bin"], "{label}");

        // A target that exists is never replaced.
        let before = snapshot(&out);
        let err = extract(source, &out, &["data/big.bin", "eboot.bin"], false).unwrap_err();
        assert!(err.contains("preflight failed"), "{label}: {err}");
        assert!(err.contains("eboot.bin already exists"), "{label}: {err}");
        assert_eq!(snapshot(&out), before, "{label}: nothing written");
    }
    let out = root.join("out-refused");
    std::fs::create_dir(&out).unwrap();
    let cases: [(&[&str], &str); 5] = [
        (&["data/nope.bin"], "data/nope.bin is not in the game"),
        (
            &["data/big.bin", "data/big.bin"],
            "would both be named big.bin",
        ),
        (&["data", "data/sub"], "data/sub is inside data"),
        (&["data/../eboot.bin"], "'..' component"),
        (&[""], "an empty path"),
    ];
    for (paths, want) in cases {
        let err = extract(&src, &out, paths, false).unwrap_err();
        assert!(err.contains(want), "{paths:?}: {err}");
    }
    // Into a missing folder, or into the game folder itself.
    let err = extract(&src, &root.join("missing"), &["eboot.bin"], false).unwrap_err();
    assert!(err.contains("missing"), "{err}");
    let err = extract(&src, &src.join("data"), &["eboot.bin"], false).unwrap_err();
    assert!(err.contains("inside the game folder"), "{err}");
    assert_eq!(
        std::fs::read_dir(&out).unwrap().count(),
        0,
        "nothing written"
    );
}

/// Asked first ([`Jobs::existing_targets`]) and confirmed (`replace`), Extract puts a file over
/// a file and merges a folder into a folder; a kind mismatch at any level refuses it all.
#[test]
fn extract_replaces_what_exists_once_asked() {
    let root = dir("extract-replace");
    let src = root.join("src");
    game(&src);
    write(&src, "data/sub/deep.bin", b"deep");
    let out = root.join("out");
    write(&out, "eboot.bin", b"old eboot");
    write(&out, "data/zero.bin", b"old zero");
    write(&out, "data/mine.bin", b"keep");
    let req = |out: &Path, replace: bool| {
        let mut req = request(&src, Format::Folder, out);
        req.extract = vec!["eboot.bin".into(), "data".into(), "sce_sys".into()];
        req.replace = replace;
        req
    };
    let jobs = Jobs::new(|_| {});
    assert_eq!(
        jobs.existing_targets(&req(&out, false)).unwrap(),
        [out.join("eboot.bin"), out.join("data")]
    );
    let convert = request(&src, Format::Folder, &out);
    assert!(jobs.existing_targets(&convert).is_err(), "not an extract");
    assert!(
        jobs.existing_targets(&req(&root.join("missing"), false))
            .is_err()
    );

    // Without replace: refused as before, nothing written.
    let before = snapshot(&out);
    let err = run(req(&out, false)).1.unwrap_err();
    assert!(
        err.contains("eboot.bin already exists (never replaced)"),
        "{err}"
    );
    assert_eq!(snapshot(&out), before);

    let (events, result) = run(req(&out, true));
    let report = result.unwrap();
    assert_eq!(report.files, 5, "eboot, param.json, big, zero, deep");
    assert_eq!(
        std::fs::read(out.join("eboot.bin")).unwrap(),
        std::fs::read(src.join("eboot.bin")).unwrap()
    );
    assert_eq!(std::fs::read(out.join("data/zero.bin")).unwrap(), b"");
    assert_eq!(std::fs::read(out.join("data/mine.bin")).unwrap(), b"keep");
    assert_eq!(
        std::fs::read(out.join("data/sub/deep.bin")).unwrap(),
        b"deep"
    );
    assert!(out.join("data/empty").is_dir() && out.join("sce_sys/param.json").is_file());
    let logged = events.iter().any(
        |e| matches!(e, Event::Log { line, .. } if line.starts_with("replace: 2 files replaced: ")),
    );
    assert!(logged, "{events:?}");

    // A folder where a file goes, a file where a folder goes: refused, nothing written.
    let other = root.join("other");
    std::fs::create_dir_all(other.join("eboot.bin")).unwrap();
    write(&other, "data/sub", b"a file");
    let before = snapshot(&other);
    let err = run(req(&other, true)).1.unwrap_err();
    assert!(
        err.contains("eboot.bin is a folder: a file is not put in its place"),
        "{err}"
    );
    assert!(
        err.contains("sub is a file: a folder is not put in its place"),
        "{err}"
    );
    assert_eq!(snapshot(&other), before);
    let _ = std::fs::remove_dir_all(root);
}

/// Every name in `dir`, recursively, relative to it, sorted.
fn names_in(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            out.extend(names_in(&p).into_iter().map(|n| format!("{rel}/{n}")));
        }
        out.push(rel);
    }
    out.sort();
    out
}

#[test]
fn delete_source_after_a_verified_conversion() {
    let root = dir("delete-source");
    let src = root.join("src");
    game(&src);
    let image = root.join("PPSA01234.exfat");
    let mut req = request(&src, Format::Exfat, &image);
    req.delete_source = true;
    let (events, result) = run(req);
    let report = result.unwrap();
    let line = format!("source deleted: {}", src.display());
    assert!(report.checks.contains(&line), "{:?}", report.checks);
    let logged = |e: &Event| matches!(e, Event::Log { line: l, .. } if *l == line);
    assert!(events.iter().any(logged), "{events:?}");
    assert!(!src.exists());
    // The image holds the game: read back, it matches a fresh copy of it.
    let back = root.join("back");
    run(request(&image, Format::Folder, &back)).1.unwrap();
    let again = root.join("again");
    game(&again);
    assert_eq!(tree_bytes(&again), tree_bytes(&back));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn delete_source_refused_keeps_the_source_and_the_job_done() {
    let root = dir("delete-source-kept");
    let src = root.join("src");
    game(&src);
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let jobs = Jobs::new(move |e| {
        let _ = tx.lock().unwrap().send(e);
    });
    let keep = src.clone();
    jobs.set_protected(Arc::new(move || vec![keep.clone()]));
    let mut req = request(&src, Format::Exfat, &root.join("PPSA01234.exfat"));
    req.delete_source = true;
    jobs.start(req);
    let report = loop {
        if let Event::Done { result, .. } = rx.recv().unwrap() {
            break result.unwrap();
        }
    };
    let kept = report
        .checks
        .iter()
        .find(|c| c.starts_with("source kept: "));
    assert!(kept.is_some(), "{:?}", report.checks);
    assert!(src.join("eboot.bin").is_file());
    let _ = std::fs::remove_dir_all(root);
}

/// A minimal unsigned PS5 executable: an x86-64 ELF of `e_type` 0xFE10 with one PT_LOAD.
fn unsigned_eboot() -> Vec<u8> {
    let mut f: Vec<u8> = (0..0x200u32).map(|i| (i * 7 + 3) as u8).collect();
    let mut put = |at: usize, b: &[u8]| f[at..at + b.len()].copy_from_slice(b);
    put(0, b"\x7fELF");
    put(4, &[2, 1, 1, 9, 0, 0, 0, 0, 0, 0, 0, 0]);
    put(0x10, &0xFE10u16.to_le_bytes());
    put(0x12, &0x3Eu16.to_le_bytes());
    put(0x14, &1u32.to_le_bytes());
    put(0x20, &0x40u64.to_le_bytes()); // e_phoff
    put(0x28, &0u64.to_le_bytes()); // e_shoff
    for (at, v) in [
        (0x34, 0x40u16),
        (0x36, 0x38),
        (0x38, 1),
        (0x3A, 0x40),
        (0x3C, 0),
    ] {
        put(at, &v.to_le_bytes());
    }
    put(0x40, &1u32.to_le_bytes()); // PT_LOAD
    put(0x44, &5u32.to_le_bytes()); // p_flags
    put(0x48, &0x100u64.to_le_bytes()); // p_offset
    put(0x50, &0x40_0000u64.to_le_bytes()); // p_vaddr
    put(0x58, &0x40_0000u64.to_le_bytes()); // p_paddr
    put(0x60, &0x100u64.to_le_bytes()); // p_filesz
    put(0x68, &0x100u64.to_le_bytes()); // p_memsz
    put(0x70, &0x4000u64.to_le_bytes()); // p_align
    f
}

#[test]
fn a_conversion_fake_signs_an_unsigned_eboot() {
    let root = dir("fself-convert");
    let src = root.join("src");
    game(&src);
    let elf = unsigned_eboot();
    write(&src, "eboot.bin", &elf);
    let found = inspect(&src).unwrap();
    assert_eq!(found.unsigned, vec!["eboot.bin".to_string()]);
    let out = root.join("out");
    run(request(&src, Format::Folder, &out)).1.unwrap();
    let signed = std::fs::read(out.join("eboot.bin")).unwrap();
    assert_eq!(signed[..4], [0x4f, 0x15, 0x3d, 0x1d]);
    // The segment's bytes are carried; the source is untouched.
    assert!(signed.windows(0x100).any(|w| w == &elf[0x100..0x200]));
    assert_eq!(std::fs::read(src.join("eboot.bin")).unwrap(), elf);
}

#[test]
fn compare_lists_added_removed_and_changed() {
    let root = dir("compare");
    let (a, b) = (root.join("a"), root.join("b"));
    for d in [&a, &b] {
        write(d, "same.bin", b"same");
        write(d, "size.bin", b"1234");
    }
    write(&a, "only-a.bin", b"a");
    write(&b, "only-b.bin", b"bb");
    write(&a, "grow.bin", b"x");
    write(&b, "grow.bin", b"xyz");
    write(&a, "flip.bin", b"abcd");
    write(&b, "flip.bin", b"abce");
    let mut req = request(&a, Format::Folder, &root.join("unused"));
    req.compare = Some(b.clone());
    let fast = run(req.clone()).1.unwrap();
    assert_eq!(fast.output, a);
    let c = fast.compare.unwrap();
    assert_eq!((c.added, c.removed, c.changed, c.same), (1, 1, 1, 3));
    assert!(!c.full && !c.truncated);
    assert_eq!((c.added_bytes, c.removed_bytes), (2, 1));
    req.full_verify = true;
    let c = run(req).1.unwrap().compare.unwrap();
    assert!(c.full);
    assert_eq!((c.added, c.removed, c.changed, c.same), (1, 1, 2, 2));
    let line = |p: &str| c.entries.iter().find(|e| e.path == p).unwrap();
    assert_eq!(line("only-b.bin").status, CompareStatus::Added);
    assert_eq!(line("only-a.bin").b, None);
    assert_eq!(
        (
            line("flip.bin").status,
            line("flip.bin").a,
            line("flip.bin").b
        ),
        (CompareStatus::Changed, Some(4), Some(4))
    );
}

#[test]
fn leave_out_keeps_files_out_of_the_output() {
    let root = dir("leave-out");
    let src = root.join("src");
    game(&src);
    write(&src, "audio/fr/voice.bank", b"bonjour");
    write(&src, "audio/en/voice.bank", b"hello");
    let out = root.join("out");
    let mut req = request(&src, Format::Folder, &out);
    req.leave_out = vec!["audio/fr/voice.bank".into()];
    run(req.clone()).1.unwrap();
    assert!(!out.join("audio/fr").exists());
    let kept = std::fs::read(out.join("audio/en/voice.bank")).unwrap();
    assert_eq!(kept, b"hello");
    assert!(src.join("audio/fr/voice.bank").is_file());
    // A path the source does not hold: a finding naming it, nothing built.
    let other = root.join("other");
    req.output = other.clone();
    req.leave_out.push("audio/de/voice.bank".into());
    let err = run(req).1.unwrap_err();
    assert!(err.contains("audio/de/voice.bank"), "{err}");
    assert!(!other.exists() && stale_parts(&root).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn languages_never_offer_a_packed_file() {
    let root = dir("languages-packed");
    let src = root.join("src");
    ampr_game(&src);
    let param = br#"{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST",
        "localizedParameters":{"defaultLanguage":"en-US","en-US":{},"fr-FR":{}}}"#;
    write(&src, "sce_sys/param.json", param);
    write(&src, "audio/fr/voice.bank", &vec![7u8; 1 << 20]);
    let out = root.join("out");
    run(zstd_request(&src, &out)).1.unwrap();
    assert!(!out.join("audio/fr/voice.bank").exists(), "packed");
    let found = Jobs::new(|_| {}).languages(&out, None).unwrap();
    let french = &found.languages[0];
    assert_eq!((french.code.as_str(), french.bytes), ("fr-FR", 0));
    let files: Vec<_> = (french.files.iter())
        .map(|f| (f.path.as_str(), f.bytes, f.packed))
        .collect();
    assert_eq!(files, [("audio/fr/voice.bank", 1 << 20, true)]);
    // Build refuses it too: the packs hold it.
    let mut req = request(&out, Format::Folder, &root.join("again"));
    req.leave_out = vec!["audio/fr/voice.bank".into()];
    let err = run(req).1.unwrap_err();
    assert!(err.contains("audio/fr/voice.bank"), "{err}");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn packed_folder_refuses_leave_out_of_a_pack_volume() {
    let root = dir("leave-out-volume");
    let src = root.join("src");
    ampr_game(&src);
    let packed = root.join("packed");
    run(zstd_request(&src, &packed)).1.unwrap();
    let before = snapshot(&packed);
    let out = root.join("out");
    for name in [
        "ampr_zstd-000.pak",
        "ampr_zstd.index",
        "ampr_emu.index",
        "eboot.bin",
        "sce_sys/param.json",
    ] {
        let mut req = request(&packed, Format::Folder, &out);
        req.leave_out = vec![name.into()];
        req.delete_source = true;
        let err = run(req).1.unwrap_err();
        assert!(err.contains(name), "{err}");
        assert!(!out.exists() && stale_parts(&root).is_empty(), "{name}");
    }
    assert!(before == snapshot(&packed), "the source changed");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn dump_check_reports_a_corrupt_packed_chunk() {
    let root = dir("check-corrupt-chunk");
    let src = root.join("src");
    ampr_game(&src);
    let packed = root.join("packed");
    run(zstd_request(&src, &packed)).1.unwrap();
    // Offset 64 is the first chunk's first byte; the compressible text packs first among the packed.
    let pak = packed.join("ampr_zstd-000.pak");
    let mut bytes = std::fs::read(&pak).unwrap();
    bytes[70] ^= 0xff;
    std::fs::write(&pak, bytes).unwrap();
    let before = tree_bytes(&packed);
    let req = ConvertRequest {
        check: true,
        ..request(&packed, Format::Folder, &root.join("out"))
    };
    let report = run(req).1.unwrap().dump_check.unwrap();
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == CheckKind::Packs
                && f.level == ps5_dump_forge_core::CheckLevel::Problem),
        "{:?}",
        report.findings
    );
    assert!(before == tree_bytes(&packed), "the source changed");
    let _ = std::fs::remove_dir_all(root);
}
