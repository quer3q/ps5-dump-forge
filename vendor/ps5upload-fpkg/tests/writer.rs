//! Gate G2: a package this crate builds must verify with its own reader, and the inner
//! image must walk back to the exact source bytes.

use std::path::{Path, PathBuf};

use ps5upload_fpkg::build::{self, BuildRequest};
use ps5upload_fpkg::crypto::DEFAULT_PASSCODE;
use ps5upload_fpkg::inner::MetaCodec;
use ps5upload_fpkg::{cnt, fih, inner, naps, outer, plan, source, PkgFile};

const CONTENT_ID: &str = "UP0000-PPSA01234_00-TESTGAME00000000";

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = crate::test_tmp::temp_path(format!("fpkg-writer-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// A small app tree: a module, the `sce_sys` files the container carries, one file that
/// crosses a block boundary, one empty directory and one file that only exists in `uroot`.
fn write_tree(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut put = |path: &str, data: Vec<u8>| {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, &data).unwrap();
        files.push((path.to_string(), data));
    };
    put("eboot.bin", (0..4096u32).map(|i| (i % 251) as u8).collect());
    put(
        "data/small.bin",
        (0..100u32).map(|i| (i % 13) as u8).collect(),
    );
    put("data/large.bin", vec![0xAB; 600 * 1024]);
    put(
        "sce_sys/param.json",
        format!(
            "{{\"contentId\":\"{CONTENT_ID}\",\"contentVersion\":\"01.001.000\",\"titleId\":\"PPSA01234\",\"applicationCategoryType\":0,\"attributePub\":0}}"
        )
        .into_bytes(),
    );
    put("sce_sys/icon0.png", vec![0x89; 2048]);
    put("sce_sys/icon0.dds", vec![0x44; 4096]);
    put(
        "sce_sys/about/right.sprx",
        vec![0x54, 0x14, 0xF5, 0xEE, 0, 0, 0, 0],
    );
    std::fs::create_dir_all(root.join("data/empty")).unwrap();
    files
}

/// The inner image as stored in the built package's outer PFS.
fn outer_file(pkg: &Path, name: &str) -> Vec<u8> {
    let mut file = PkgFile::open(pkg).unwrap();
    let head = file.read_at(0, fih::HEADER_LEN).unwrap();
    let parsed = fih::parse(&head).unwrap();
    let container = cnt::read(&mut file, parsed.cnt_offset).unwrap();
    let image = outer::open(&mut file, &parsed, &container, DEFAULT_PASSCODE).unwrap();
    let nodes = image.dinodes();
    let uroot = nodes.get(2).unwrap();
    let ino = image
        .dirents(uroot)
        .into_iter()
        .find(|d| d.name == name)
        .unwrap()
        .ino as usize;
    image.file_data(&nodes[ino])
}

#[test]
fn gate_g2_a_built_package_verifies_and_round_trips() {
    let source_dir = TempDir::new("source");
    let output_dir = TempDir::new("out");
    let expected = write_tree(source_dir.path());

    let request = BuildRequest {
        time: Some((1_700_000_000, 0)),
        seed: Some([0x42; 16]),
        // This gate asserts the container shape (a stored image shorter than the mount), so it
        // pins the codec the container belongs to. The default is `Stored`, whose round trip
        // `mounts.rs` covers.
        metadata_codec: MetaCodec::Zlib,
        // The flat layout, which this gate reads back directly.
        kraken: false,
        // One chunk: this gate re-plans the source as it is, without the PlayGo placeholders a
        // game build adds.
        playgo_chunks: ps5upload_fpkg::playgo::DEFAULT_CHUNKS,
        ..BuildRequest::new(source_dir.path(), output_dir.path())
    };
    let mut phases = Vec::new();
    let report = build::build(&request, &mut |phase| phases.push(phase.to_string())).unwrap();
    assert!(report.verify.ok(), "{}", report.verify);
    assert_eq!(report.content_id, CONTENT_ID);
    assert!(report.size > 600 * 1024);
    assert!(phases.contains(&"verifying".to_string()));
    assert!(report.path.extension().unwrap() == "pkg");
    assert!(!output_dir
        .path()
        .join(format!("{CONTENT_ID}.pkg.partial"))
        .exists());

    // The reader's own report must include the checks the writer was built against.
    for required in [
        "cnt package digest",
        "cnt header rollup digest",
        "cnt body digest",
        "cnt finalized-image digest",
        "cnt general digest playgo",
        "outer flat-path table hashes the uroot names",
        "si playgo-chunk.crc",
    ] {
        assert!(
            report
                .verify
                .checks
                .iter()
                .any(|c| c.name == required && c.ok),
            "missing check: {required}"
        );
    }

    // The plan's geometry is what the package carries — less the icons, which the container
    // carries instead of the image.
    let only_in_container = |path: &str| ps5upload_fpkg::cnt_write::CONTAINER_ONLY.contains(&path);
    let (mut files, empty_dirs) = source::scan_tree(source_dir.path()).unwrap();
    files.retain(|f| !only_in_container(&f.path));
    let built = plan::build_tree(&files, &empty_dirs, false).unwrap();
    let mut pkg = PkgFile::open(&report.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let parsed = fih::parse(&head).unwrap();
    let fih_block = pkg.read_at(0, ps5upload_fpkg::BLOCK as usize).unwrap();
    assert_eq!(
        u32::from_le_bytes(fih_block[0x50..0x54].try_into().unwrap()) as u64,
        built.meta_base / ps5upload_fpkg::BLOCK,
        "the header must point at the inner metadata base in mount blocks, which the console \
         multiplies by the block size the header carries at 0x60"
    );
    assert_eq!(
        u32::from_le_bytes(fih_block[0x94..0x98].try_into().unwrap()),
        built.content_inodes
    );
    assert_eq!(
        u64::from_le_bytes(fih_block[0xA0..0xA8].try_into().unwrap()),
        built.ndblock * ps5upload_fpkg::BLOCK
    );

    // The inner image walks back to the source bytes, and the layout reconstructs the mount.
    let inner_image = outer_file(&report.path, "pfs_image.dat");
    assert_eq!(
        u32::from_le_bytes(fih_block[0x90..0x94].try_into().unwrap()) as u64,
        inner_image.len() as u64 / ps5upload_fpkg::BLOCK,
        "the header's 0x90 is the stored image's block count"
    );
    assert!(
        (inner_image.len() as u64) < built.ndblock * ps5upload_fpkg::BLOCK,
        "the fixture's metadata deflates, so the stored image must be shorter than the mount"
    );
    assert!(parsed.pfs_size >= inner_image.len() as u64);
    // What the mount reads at the metadata base is the container expanded, not the container.
    let mount_image = inner::logical_mount(
        &inner_image,
        built.meta_base,
        MetaCodec::Zlib,
        &built.placements(),
    )
    .unwrap();
    assert!(
        mount_image.len() as u64 >= built.ndblock * ps5upload_fpkg::BLOCK,
        "the mount reaches at least to the end the plan fixed"
    );
    let mount = inner::read(&mount_image, built.meta_base).unwrap();
    assert!(
        mount.flt_ok,
        "the inner flat-path table must hash every path"
    );
    let mut recovered: Vec<(String, Vec<u8>)> = mount
        .files
        .iter()
        .map(|f| {
            let at = f.offset as usize;
            (
                f.path.clone(),
                mount_image[at..at + f.size as usize].to_vec(),
            )
        })
        .collect();
    recovered.sort();
    let mut wanted: Vec<(String, Vec<u8>)> = expected
        .iter()
        .filter(|(p, _)| !only_in_container(p))
        .map(|(p, d)| (p.clone(), d.clone()))
        .chain([(
            "sce_sys/keystone".to_string(),
            inner::keystone(DEFAULT_PASSCODE).to_vec(),
        )])
        .collect();
    wanted.sort();
    assert_eq!(recovered, wanted);

    let layout = naps::parse(&outer_file(&report.path, "naps_pkg_layout.dat")).unwrap();
    assert_eq!(layout.mount_size(), built.ndblock * ps5upload_fpkg::BLOCK);
    assert_eq!(
        layout.compression_type, 1,
        "the layout must declare the codec its payloads use (1 = zlib)"
    );
    assert_eq!(layout.num_files as usize, built.afid_order.len() + 3);
    let faces: Vec<u64> = layout.fidx.iter().map(|(o, _)| *o).collect();
    assert_eq!(
        faces[faces.len() - 3..],
        [
            built.data_end,
            built.meta_base,
            built.ndblock * ps5upload_fpkg::BLOCK
        ]
    );
    // The layout's own reconstruction has to land on the same mount the container expands to.
    let rebuilt = naps::reconstruct(&inner_image, &layout, &built.placements()).unwrap();
    let data_end = built.data_end as usize;
    assert_eq!(
        &rebuilt[..data_end],
        &mount_image[..data_end],
        "the data region is stored where the mount reads it"
    );
    assert_eq!(
        &rebuilt[built.meta_base as usize..],
        &mount_image[built.meta_base as usize..],
        "the layout's metadata region is the container's expansion"
    );
}

/// The chunk count of the `playgo-chunk.dat` a package of `source` carries.
fn packaged_chunk_count(source: &Path, name: &str) -> u16 {
    let output_dir = TempDir::new(name);
    let request = BuildRequest {
        time: Some((1_700_000_000, 0)),
        seed: Some([7; 16]),
        playgo_chunks: 1,
        ..BuildRequest::new(source, output_dir.path())
    };
    let report = build::build(&request, &mut |_| {}).unwrap();
    assert!(report.verify.ok());
    let mut pkg = PkgFile::open(&report.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let parsed = fih::parse(&head).unwrap();
    let container = cnt::read(&mut pkg, parsed.cnt_offset).unwrap();
    let entry = container.entry(cnt::ids::PLAYGO_CHUNK).unwrap();
    ps5upload_fpkg::playgo::source_chunk_count(container.payload(entry)).unwrap()
}

/// A package has every PlayGo chunk its game asks about. The console answers a question about a
/// chunk the package doesn't declare with an error (0x80B2000C, measured on FW 13.60). An
/// Unreal game's pak chunks are PlayGo chunks (`pakchunk3-ps5.pak` is chunk 3), and a dump's own
/// chunk table says how many chunks its game was shipped with.
#[test]
fn a_package_declares_the_chunks_its_game_asks_about() {
    // Bytes that don't compress, so the image has a 64 KiB unit for every chunk.
    let noise = |len: usize| -> Vec<u8> {
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect()
    };
    let plain = TempDir::new("chunks-plain");
    write_tree(plain.path());
    std::fs::write(plain.path().join("data/noise.bin"), noise(500 * 1024)).unwrap();
    assert_eq!(packaged_chunk_count(plain.path(), "chunks-plain-out"), 1);

    let unreal = TempDir::new("chunks-unreal");
    write_tree(unreal.path());
    let paks = unreal.path().join("Game/Content/Paks");
    std::fs::create_dir_all(&paks).unwrap();
    for (name, len) in [
        ("pakchunk0-ps5.pak", 300 * 1024),
        ("pakchunk0-ps5.utoc", 2048),
        ("pakchunk3-ps5.ucas", 200 * 1024),
    ] {
        std::fs::write(paks.join(name), noise(len)).unwrap();
    }
    assert_eq!(packaged_chunk_count(unreal.path(), "chunks-unreal-out"), 4);

    // The dump's own chunk table (left out of the package as a stale copy) counts too.
    let own = TempDir::new("chunks-own");
    write_tree(own.path());
    std::fs::write(own.path().join("data/noise.bin"), noise(500 * 1024)).unwrap();
    let chunks: Vec<Vec<u32>> = (0..6).map(|k| vec![k]).collect();
    let mchunks: Vec<(u64, u64)> = (0..6).map(|k| (k * 0x10000, 0x10000)).collect();
    std::fs::write(
        own.path().join("sce_sys/playgo-chunk.dat"),
        ps5upload_fpkg::playgo::chunk_dat(CONTENT_ID, &chunks, &mchunks, true),
    )
    .unwrap();
    assert_eq!(packaged_chunk_count(own.path(), "chunks-own-out"), 6);
}

/// Pre-patch pins (Task 0, PlayGo own layout): a dump without usable PlayGo tables builds the
/// same package as before, byte for byte. (b) is the same dump with the fixture's tables, one
/// of them cut.
#[test]
fn a_dump_without_usable_tables_builds_as_before() {
    use sha2::{Digest, Sha256};
    const PIN_PLAIN: &str = "2f91f294f88b068ab699c3c8f86710e0096246ec9dce3e27e91df032814e346c";
    const PIN_BAD_FICM: &str = "8154e6de6e6ad15adfc7bb251ed36feb74d93831d29e084270efb504fd4dfc0c";
    let build_sha = |name: &str, source: &Path| -> (String, Vec<String>) {
        let out = TempDir::new(name);
        let mut request = BuildRequest::production(source, out.path());
        request.time = Some((1_700_000_000, 0));
        let mut log = Vec::new();
        let report = build::build(&request, &mut |l| log.push(l.to_string())).unwrap();
        assert!(report.verify.ok(), "{}", report.verify);
        let bytes = std::fs::read(&report.path).unwrap();
        let sha = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (sha, log)
    };

    let plain = TempDir::new("pins-plain");
    write_tree(plain.path());
    std::fs::write(plain.path().join("data/noise.bin"), noise(0, 500 * 1024)).unwrap();
    let (plain_sha, _) = build_sha("pins-plain-out", plain.path());
    eprintln!("PIN_PLAIN = {plain_sha}");
    assert_eq!(plain_sha, PIN_PLAIN);

    // Its own package's one-chunk tables, put back into the dump, change nothing.
    let out = TempDir::new("pins-one-chunk-src");
    let request = BuildRequest::production(plain.path(), out.path());
    let built = build::build(&request, &mut |_| {}).unwrap();
    let mut pkg = PkgFile::open(&built.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let container = cnt::read(&mut pkg, fih::parse(&head).unwrap().cnt_offset).unwrap();
    for (id, name) in [
        (cnt::ids::PLAYGO_CHUNK, "playgo-chunk.dat"),
        (cnt::ids::PLAYGO_HASH_TABLE, "playgo-hash-table.dat"),
        (cnt::ids::PLAYGO_FICM, "playgo-ficm.dat"),
        (cnt::ids::PLAYGO_SCENARIO_JSON, "playgo-scenario.json"),
    ] {
        let data = container.payload(container.entry(id).unwrap());
        std::fs::write(plain.path().join("sce_sys").join(name), data).unwrap();
    }
    let (one_sha, log) = build_sha("pins-one-chunk-out", plain.path());
    eprintln!("one-chunk tables = {one_sha}");
    assert_eq!(one_sha, PIN_PLAIN);
    assert!(
        log.iter().any(|l| l.contains("every file is in chunk 0")),
        "{log:?}"
    );

    // Fixture tables are not vendored (D1): the test runs only with PS5UPLOAD_PLAYGO_MULTI set.
    let Some(fixture) = std::env::var_os("PS5UPLOAD_PLAYGO_MULTI") else {
        return;
    };
    let fixture = PathBuf::from(fixture);
    let bad = TempDir::new("pins-bad-ficm");
    write_tree(bad.path());
    std::fs::write(bad.path().join("data/noise.bin"), noise(0, 500 * 1024)).unwrap();
    let sce = bad.path().join("sce_sys");
    for name in [
        "playgo-chunk.dat",
        "playgo-hash-table.dat",
        "playgo-ficm.dat",
    ] {
        let mut data = std::fs::read(fixture.join(name)).unwrap();
        if name == "playgo-ficm.dat" {
            data.truncate(data.len() - 2);
        }
        std::fs::write(sce.join(name), data).unwrap();
    }
    let (bad_sha, log) = build_sha("pins-bad-ficm-out", bad.path());
    eprintln!("PIN_BAD_FICM = {bad_sha}");
    assert_eq!(bad_sha, PIN_BAD_FICM);
    assert!(
        log.iter()
            .any(|l| l.starts_with("PlayGo: the game's own layout is not kept")),
        "{log:?}"
    );
}

/// A dump with valid PlayGo tables (Publishing Tools' output for a 3-chunk, 2-scenario game)
/// keeps its chunks, labels, scenarios and file map, with PT's install records and SI members.
#[test]
fn a_dump_with_its_playgo_tables_keeps_its_layout() {
    use ps5upload_fpkg::playgo::{OwnLayout, Scenario};
    // Fixture tables are not vendored (D1): the test runs only with PS5UPLOAD_PLAYGO_MULTI set.
    let Some(fixture) = std::env::var_os("PS5UPLOAD_PLAYGO_MULTI") else {
        return;
    };
    let fixture = PathBuf::from(fixture);
    const SCENARIOS: &str = r#"{
  "scenarioCount": 2,
  "scenarioDefaultId": 0,
  "scenarioDefaultLanguage": "en-US",
  "scenarios": [
    { "id": 0, "type": "playmode", "en-US": { "title": "Story" } },
    { "id": 1, "type": "playmode", "en-US": { "title": "Extra" } }
  ],
  "chunkSupportedLanguages": ["ja-JP", "en-US", "fr-FR", "de-DE"],
  "chunkDefaultLanguage": "en-US"
}
"#;
    let src = TempDir::new("own-layout");
    write_tree(src.path());
    for name in [
        "playgo-chunk.dat",
        "playgo-hash-table.dat",
        "playgo-ficm.dat",
    ] {
        // The fixture's chunk table names PPSA99999, another title: kept, as Sony's EU
        // Uncharted carries the US one's (#103).
        let data = std::fs::read(fixture.join(name)).unwrap();
        std::fs::write(src.path().join("sce_sys").join(name), data).unwrap();
    }
    std::fs::write(src.path().join("sce_sys/playgo-scenario.json"), SCENARIOS).unwrap();
    for i in 0..6u64 {
        std::fs::write(
            src.path().join(format!("data{i}.bin")),
            noise(i << 20, 200_000),
        )
        .unwrap();
    }
    // write_tree's large.bin is not in the fixture's map; a dump's game files are.
    std::fs::remove_file(src.path().join("data/large.bin")).unwrap();
    let out = TempDir::new("own-layout-out");
    let mut request = BuildRequest::production(src.path(), out.path());
    request.time = Some((1_700_000_000, 0));
    let mut log = Vec::new();
    let report = build::build(&request, &mut |l| log.push(l.to_string())).unwrap();
    assert!(report.verify.ok(), "{}", report.verify);
    assert!(
        log.iter()
            .any(|l| l.starts_with("PlayGo: keeping the game's own layout: 3 chunks, 2 scenarios")),
        "{log:?}"
    );

    let mut pkg = PkgFile::open(&report.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let parsed = fih::parse(&head).unwrap();
    let container = cnt::read(&mut pkg, parsed.cnt_offset).unwrap();
    let payload = |id: u32| container.payload(container.entry(id).unwrap()).to_vec();
    let chunk_dat = payload(cnt::ids::PLAYGO_CHUNK);
    let json = payload(cnt::ids::PLAYGO_SCENARIO_JSON);
    let own = OwnLayout::read(
        &chunk_dat,
        &payload(cnt::ids::PLAYGO_HASH_TABLE),
        &payload(cnt::ids::PLAYGO_FICM),
        &json,
    )
    .unwrap()
    .unwrap();
    assert_eq!(own.chunk_count(), 3);
    let scenario = |initial: u16, chunks: Vec<u16>, label: &[u8]| Scenario {
        kind: 0x21,
        initial,
        chunks,
        label: label.to_vec(),
    };
    assert_eq!(
        own.scenarios,
        [
            scenario(1, vec![0, 2, 1], b"Scenario #0"),
            scenario(2, vec![0, 1, 2], b"Scenario #1"),
        ]
    );
    // Chunk records at table 0, their labels at table 2 (offset at 0x1C of each record).
    let le32 = |at: usize| u32::from_le_bytes(chunk_dat[at..at + 4].try_into().unwrap()) as usize;
    let (records, labels) = (le32(0xC0), le32(0xD0));
    let label = |k: usize| {
        let at = labels + le32(records + k * 0x20 + 0x1C);
        let end = chunk_dat[at..].iter().position(|&b| b == 0).unwrap();
        String::from_utf8(chunk_dat[at..at + end].to_vec()).unwrap()
    };
    assert_eq!(
        (0..3).map(label).collect::<Vec<_>>(),
        ["Chunk #0", "Voice JP EN", "Voice FR"]
    );
    for (path, k) in [
        ("data0.bin", 1),
        ("data1.bin", 2),
        ("data2.bin", 2),
        ("data3.bin", 0),
        ("data4.bin", 0),
        ("data5.bin", 0),
        ("eboot.bin", 0),
    ] {
        assert_eq!(own.chunk_of(path), Some(k), "{path}");
    }

    let si = ps5upload_fpkg::si::read(&mut pkg).unwrap().unwrap();
    let names: Vec<&str> = si.members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "common/etc/naps_meta_18.dat".to_string(),
            "common/etc/naps_meta_300.dat".into(),
            "common/etc/naps_meta_301.dat".into(),
            "common/etc/naps_meta_302.dat".into(),
            "common/etc/naps_meta_308.dat".into(),
            "common/etc/playgo-chunk.dat".into(),
            format!("config/{CONTENT_ID}/playgo-chunk.crc"),
            format!("config/{CONTENT_ID}/playgo-scenario.json"),
        ]
    );
    let member = &si.members[1];
    let meta_300 = pkg.read_at(member.offset, member.size as usize).unwrap();
    let q = |i: usize| u64::from_le_bytes(meta_300[i * 8..i * 8 + 8].try_into().unwrap());
    let records: Vec<(u64, u64, u64)> = (1..meta_300.len() / 24)
        .map(|r| (q(r * 3), q(r * 3 + 1), q(r * 3 + 2)))
        .collect();
    assert_eq!(
        records.iter().map(|r| r.0).collect::<Vec<_>>(),
        [1, 2, 0x3E9]
    );
    let stored = outer_file(&report.path, "pfs_image.dat").len() as u64;
    let mut spans: Vec<(u64, u64)> = records.iter().map(|r| (r.1, r.1 + r.2)).collect();
    spans.sort();
    for (i, (at, end)) in spans.iter().enumerate() {
        assert!(at % 0x10000 == 0 && end % 0x10000 == 0 && at < end && *end <= stored);
        assert!(i == 0 || spans[i - 1].1 <= *at, "{records:x?}");
    }

    let json: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(json["scenarioCount"], 2);
    assert_eq!(
        json["chunkSupportedLanguages"],
        serde_json::json!(["ja-JP", "en-US", "fr-FR", "de-DE"])
    );

    // Tables of another build: most of the game's bytes are not in the map, so they are not kept.
    std::fs::write(src.path().join("data/large.bin"), noise(7 << 20, 2_000_000)).unwrap();
    let out = TempDir::new("own-layout-unmapped-out");
    let mut request = BuildRequest::production(src.path(), out.path());
    request.time = Some((1_700_000_000, 0));
    let mut log = Vec::new();
    build::build(&request, &mut |l| log.push(l.to_string())).unwrap();
    assert!(
        log.iter().any(|l| {
            l.starts_with(
            "PlayGo: the game's own layout is not kept (its file map places 37% of the game's bytes"
        )
        }),
        "{log:?}"
    );
}

/// A libSceAmpr game whose own `ampr_emu.index` is stale: the check of the folder says so (it
/// matters for the folder used as it is), but the package leaves it out, so the build reports no
/// warning about it.
#[test]
fn a_stale_index_the_build_replaces_is_no_warning() {
    let source_dir = TempDir::new("stale-warning-source");
    let output_dir = TempDir::new("stale-warning-out");
    write_tree(source_dir.path());
    let mut eboot = vec![0u8; 8192];
    eboot[4096..4096 + 14].copy_from_slice(b"libSceAmpr.prx");
    std::fs::write(source_dir.path().join("eboot.bin"), &eboot).unwrap();
    // The index of some other day: a file that is gone, and eboot.bin at another size.
    let stale = ps5upload_fpkg::ampr_index::build(
        &[
            ("eboot.bin".to_string(), 100),
            ("data/gone.bin".to_string(), 5),
        ],
        0,
    )
    .unwrap();
    std::fs::write(source_dir.path().join("ampr_emu.index"), &stale).unwrap();

    let inspection = build::inspect(source_dir.path(), output_dir.path()).unwrap();
    let check = inspection
        .checks
        .iter()
        .find(|c| c.name == "ampr_emu.index for a libSceAmpr title")
        .expect("the index check");
    assert!(!check.ok, "{}", check.detail);
    assert!(check.detail.contains("is stale"), "{}", check.detail);
    assert_eq!(check.applies_to, Some(source::applies::SOURCE_AS_IS));

    let request = BuildRequest {
        time: Some((1_700_000_000, 0)),
        seed: Some([7; 16]),
        ..BuildRequest::new(source_dir.path(), output_dir.path())
    };
    let report = build::build(&request, &mut |_| {}).unwrap();
    assert!(report.verify.ok());
    assert!(
        !report.warnings.iter().any(|w| w.contains("ampr_emu.index")),
        "{:?}",
        report.warnings
    );
    // Left out: ampr-emu-ng builds its own.
    let pkg = source::open(&report.path).unwrap();
    assert!(!pkg.files().iter().any(|f| f.path == "ampr_emu.index"));
}

/// A game whose param.json names a content id with a path in it (36 characters, like a real
/// one) is refused: the id names the package file, which landed outside the chosen folder.
#[test]
fn a_content_id_with_a_path_in_it_is_refused() {
    let source_dir = TempDir::new("cid-source");
    let output_dir = TempDir::new("cid-out");
    write_tree(source_dir.path());
    let escaped = format!("../fpkg-writer-{}-cid-escaped", std::process::id());
    let id = format!("{escaped}{}", "A".repeat(36 - escaped.len()));
    assert_eq!(id.len(), 36);
    std::fs::write(
        source_dir.path().join("sce_sys/param.json"),
        format!(
            "{{\"contentId\":\"{id}\",\"contentVersion\":\"01.001.000\",\"titleId\":\"PPSA01234\",\"applicationCategoryType\":0,\"attributePub\":0}}"
        ),
    )
    .unwrap();
    let request = BuildRequest {
        time: Some((1_700_000_000, 0)),
        seed: Some([7; 16]),
        ..BuildRequest::new(source_dir.path(), output_dir.path())
    };
    let Err(e) = build::build(&request, &mut |_| {}) else {
        panic!("a content id with a path in it was built");
    };
    let e = e.to_string();
    assert!(e.contains("characters a content id never has"), "{e}");
    let outside = output_dir.path().join(format!("{id}.pkg"));
    let outside_partial = output_dir.path().join(format!("{id}.pkg.partial"));
    assert!(!outside.exists() && !outside_partial.exists());
    assert!(build::content_id_is_plain(CONTENT_ID));
    assert!(!build::content_id_is_plain(""));
    assert!(!build::content_id_is_plain("UP0000-PPSA01234_00\\X"));
}

#[test]
fn a_build_never_overwrites_an_existing_package() {
    let source_dir = TempDir::new("preserve-source");
    let output_dir = TempDir::new("preserve-out");
    write_tree(source_dir.path());
    let request = BuildRequest::new(source_dir.path(), output_dir.path());
    let first = build::build(&request, &mut |_| {}).unwrap();
    let original = std::fs::read(&first.path).unwrap();
    let error = build::build(&request, &mut |_| {}).err().unwrap();
    assert!(error.to_string().contains("output already exists"));
    assert_eq!(std::fs::read(&first.path).unwrap(), original);
}

/// A Kraken package decodes back to its source: every block through the descriptor, the way
/// the console reads it, then the inner file system walked and each file compared.
#[test]
fn a_kraken_package_decodes_back_to_its_source() {
    use ps5upload_fpkg::kraken_image;
    let source_dir = TempDir::new("kraken-src");
    let out = TempDir::new("kraken-out");
    let expected = write_tree(source_dir.path());
    // The default: the block layout, Kraken-compressed.
    let mut request = BuildRequest::new(source_dir.path(), out.path());
    assert!(request.kraken, "the block layout is the default");
    request.time = Some((1_700_000_000, 0));
    // One chunk (the source is re-planned below as it is).
    request.playgo_chunks = ps5upload_fpkg::playgo::DEFAULT_CHUNKS;
    let report = build::build(&request, &mut |_| {}).unwrap();
    assert!(report.verify.ok(), "{}", report.verify);

    let naps = outer_file(&report.path, "naps_pkg_layout.dat");
    let image = outer_file(&report.path, "pfs_image.dat");
    let blocks = kraken_image::describe(&naps).unwrap();
    let mount_size = blocks.last().map(|b| b.logical + b.len).unwrap();
    assert!((image.len() as u64) < mount_size, "the image is compressed");
    let mut mount = vec![0u8; mount_size as usize];
    for b in &blocks {
        let bytes = kraken_image::decode_described(&image, b).unwrap();
        mount[b.logical as usize..(b.logical + b.len) as usize].copy_from_slice(&bytes);
    }
    let files = source::scan(source_dir.path()).unwrap();
    // A Kraken build plans with the compressed image's rules (see plan::build_with).
    let meta_base = plan::build_with(
        &files
            .into_iter()
            .filter(|f| !ps5upload_fpkg::cnt_write::CONTAINER_ONLY.contains(&f.path.as_str()))
            .collect::<Vec<_>>(),
        true,
    )
    .unwrap()
    .meta_base;
    let walked = inner::read(&mount, meta_base).unwrap();
    assert!(walked.flt_ok);
    for (path, data) in &expected {
        if ps5upload_fpkg::cnt_write::CONTAINER_ONLY.contains(&path.as_str())
            || path == "sce_sys/param.json"
        {
            continue;
        }
        let f = walked
            .files
            .iter()
            .find(|f| &f.path == path)
            .unwrap_or_else(|| panic!("{path} missing from the mount"));
        assert_eq!(
            &mount[f.offset as usize..(f.offset + f.size) as usize],
            &data[..],
            "{path}"
        );
    }
}

/// With the game's own PlayGo layout, localized icons and scenario images go into the container
/// under Publishing Tools' ids, not into the image; other packages keep them in the image. Both
/// read back byte for byte.
#[test]
fn localized_images_are_container_entries_with_the_own_layout() {
    let images = [
        ("sce_sys/icon0_00.png", 0x1201),
        ("sce_sys/icon0_30.dds", 0x129F),
        ("sce_sys/pic1_00.png", 0x1241),
        ("sce_sys/pic2_11.dds", 0x206C),
        ("sce_sys/playgo-scenario00.png", 0x3010),
        ("sce_sys/playgo-scenario01.dds", 0x3051),
    ];
    let src = TempDir::new("localized-src");
    write_tree(src.path());
    std::fs::write(src.path().join("data/noise.bin"), noise(0, 600_000)).unwrap();
    for (i, (path, _)) in images.iter().enumerate() {
        std::fs::write(src.path().join(path), noise(i as u64 * 9_000, 5_000 + i)).unwrap();
    }
    let build = |name: &str| {
        let out = TempDir::new(name);
        let mut request = BuildRequest::production(src.path(), out.path());
        request.playgo_chunks = 3;
        let report = build::build(&request, &mut |_| {}).unwrap();
        assert!(report.verify.ok(), "{}", report.verify);
        let mut pkg = PkgFile::open(&report.path).unwrap();
        let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
        let at = fih::parse(&head).unwrap().cnt_offset;
        let container = cnt::read(&mut pkg, at).unwrap();
        let naps = outer_file(&report.path, "naps_pkg_layout.dat");
        let image = outer_file(&report.path, "pfs_image.dat");
        let mut mount = Vec::new();
        for b in ps5upload_fpkg::kraken_image::describe(&naps).unwrap() {
            mount.resize(b.logical as usize, 0);
            mount.extend(ps5upload_fpkg::kraken_image::decode_described(&image, &b).unwrap());
        }
        let mut back = ps5upload_fpkg::pkg_source::open(&report.path, DEFAULT_PASSCODE).unwrap();
        for (i, (path, _)) in images.iter().enumerate() {
            let read = source::SourceTree::read(&mut back, path).unwrap();
            assert_eq!(read, noise(i as u64 * 9_000, 5_000 + i), "{path}");
        }
        (container, mount)
    };
    let in_image = |mount: &[u8], path: &str| {
        let name = path.rsplit('/').next().unwrap().as_bytes();
        mount.windows(name.len()).any(|w| w == name)
    };
    let (plain, mount) = build("localized-plain-out");
    assert_eq!(plain.bytes[0x78..0x7C], [0x02, 0x02, 0, 0]);
    for (path, id) in images {
        assert!(
            plain.entry(id).is_none() && in_image(&mount, path),
            "{path}"
        );
    }
    // The tables that package has are a valid own layout of the same files.
    for (id, name) in [
        (cnt::ids::PLAYGO_CHUNK, "playgo-chunk.dat"),
        (cnt::ids::PLAYGO_HASH_TABLE, "playgo-hash-table.dat"),
        (cnt::ids::PLAYGO_FICM, "playgo-ficm.dat"),
        (cnt::ids::PLAYGO_SCENARIO_JSON, "playgo-scenario.json"),
    ] {
        let data = plain.payload(plain.entry(id).unwrap());
        std::fs::write(src.path().join("sce_sys").join(name), data).unwrap();
    }
    let (own, mount) = build("localized-own-out");
    assert_eq!(own.bytes[0x78..0x7C], [0x0A, 0x02, 0, 0]);
    for (path, id) in images {
        assert!(own.entry(id).is_some() && !in_image(&mount, path), "{path}");
    }

    // Over the whole-read limit they all stay in the image; the build does not fail.
    for i in 0..9 {
        let path = src.path().join(format!("sce_sys/pic1_{i:02}.png"));
        let file = std::fs::File::create(path).unwrap();
        file.set_len(30 << 20).unwrap();
    }
    let out = TempDir::new("localized-large-out");
    let request = BuildRequest::production(src.path(), out.path());
    let mut log = Vec::new();
    let report = build::build(&request, &mut |l| log.push(l.to_string())).unwrap();
    assert!(report.verify.ok(), "{}", report.verify);
    assert!(
        log.iter().any(|l| l.contains("they stay in the image")),
        "{log:?}"
    );
    let mut pkg = PkgFile::open(&report.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let container = cnt::read(&mut pkg, fih::parse(&head).unwrap().cnt_offset).unwrap();
    assert_eq!(container.bytes[0x78..0x7C], [0x0A, 0x02, 0, 0]);
    assert!(images.iter().all(|(_, id)| container.entry(*id).is_none()));
}

/// Tables that split off only an earlier build's placeholders are a one-chunk layout: the
/// placeholders are dropped, so they are not kept.
#[test]
fn placeholders_alone_in_later_chunks_keep_the_generated_layout() {
    let src = TempDir::new("placeholder-split-src");
    write_tree(src.path());
    std::fs::write(src.path().join("data/noise.bin"), noise(0, 600_000)).unwrap();
    let out = TempDir::new("placeholder-split-tables");
    let mut request = BuildRequest::production(src.path(), out.path());
    request.playgo_placeholders = true;
    request.playgo_chunks = 3;
    // One language: chunk 2's placeholder is `playgo-chunks/002.bin`.
    request.language = Some("en-US".into());
    let report = build::build(&request, &mut |_| {}).unwrap();
    let mut pkg = PkgFile::open(&report.path).unwrap();
    let head = pkg.read_at(0, fih::HEADER_LEN).unwrap();
    let container = cnt::read(&mut pkg, fih::parse(&head).unwrap().cnt_offset).unwrap();
    for (id, name) in [
        (cnt::ids::PLAYGO_CHUNK, "playgo-chunk.dat"),
        (cnt::ids::PLAYGO_HASH_TABLE, "playgo-hash-table.dat"),
        (cnt::ids::PLAYGO_FICM, "playgo-ficm.dat"),
    ] {
        let data = container.payload(container.entry(id).unwrap());
        std::fs::write(src.path().join("sce_sys").join(name), data).unwrap();
    }
    std::fs::create_dir(src.path().join("playgo-chunks")).unwrap();
    std::fs::write(src.path().join("playgo-chunks/002.bin"), [0u8; 4096]).unwrap();
    let out = TempDir::new("placeholder-split-out");
    let request = BuildRequest::production(src.path(), out.path());
    let mut log = Vec::new();
    build::build(&request, &mut |l| log.push(l.to_string())).unwrap();
    assert!(
        log.iter().any(|l| l.contains("every file is in chunk 0")),
        "{log:?}"
    );
}

/// A dump's own `ampr_emu.index` is left out of the package (ampr-emu-ng builds its own), while
/// the executable repair and the param.json rewrite still land.
#[test]
fn a_dumps_ampr_index_is_left_out() {
    use ps5upload_fpkg::kraken_image;
    let src = TempDir::new("stale-index-src");
    write_tree(src.path());
    // "free" DRM is rewritten to "standard", which changes param.json's size.
    std::fs::write(
        src.path().join("sce_sys/param.json"),
        format!(
            "{{\"contentId\":\"{CONTENT_ID}\",\"contentVersion\":\"01.001.000\",\
             \"titleId\":\"PPSA01234\",\"applicationDrmType\":\"free\"}}"
        ),
    )
    .unwrap();
    let mut eboot: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
    eboot[1000..1014].copy_from_slice(b"libSceAmpr.prx");
    std::fs::write(src.path().join("eboot.bin"), &eboot).unwrap();
    // A module whose version records start 3 bytes before its header's marker: the repair
    // inserts 3 bytes.
    let record = |name: &str| {
        let mut r = vec![0, 0];
        r.extend_from_slice(&((name.len() + 17) as u16).to_le_bytes());
        r.push(8);
        r.extend_from_slice(name.as_bytes());
        r.extend_from_slice(&0x0100_0000u64.to_le_bytes());
        r.extend_from_slice(&0x0100_0000u64.to_le_bytes());
        r
    };
    let mut module = vec![0x54, 0x14, 0xF5, 0xEE];
    module.resize(0x200, 0x22);
    let records_at = module.len();
    module.extend_from_slice(&record("libc:"));
    module[0x10..0x18].copy_from_slice(&((records_at + 3) as u64).to_le_bytes());
    std::fs::write(src.path().join("data/mod.sprx"), &module).unwrap();
    // Left out of every package as a stale packaging sidecar.
    std::fs::write(src.path().join("sce_sys/ext_info.dat"), [1u8; 40]).unwrap();
    std::fs::write(src.path().join("ampr_emu.index"), b"stale").unwrap();

    let out = TempDir::new("stale-index-out");
    let mut request = BuildRequest::new(src.path(), out.path());
    request.time = Some((1_700_000_000, 0));
    let mut phases = Vec::new();
    let report = build::build(&request, &mut |p| phases.push(p.to_string())).unwrap();
    assert!(report.verify.ok(), "{}", report.verify);
    assert!(
        phases
            .iter()
            .any(|p| p.starts_with("leaving out ampr_emu.index")),
        "{phases:?}"
    );

    let naps = outer_file(&report.path, "naps_pkg_layout.dat");
    let image = outer_file(&report.path, "pfs_image.dat");
    let blocks = kraken_image::describe(&naps).unwrap();
    let size = blocks.last().map(|b| b.logical + b.len).unwrap();
    let mut mount = vec![0u8; size as usize];
    for b in &blocks {
        let bytes = kraken_image::decode_described(&image, b).unwrap();
        mount[b.logical as usize..(b.logical + b.len) as usize].copy_from_slice(&bytes);
    }
    // The inner superblock opens the metadata region, on a block boundary after the data.
    let meta_base = (0..mount.len() / 0x10000)
        .rev()
        .map(|b| b * 0x10000)
        .find(|&at| {
            mount[at..at + 8] == 2u64.to_le_bytes()
                && mount[at + 8..at + 16] == 20_130_315u64.to_le_bytes()
        })
        .unwrap() as u64;
    let walked = inner::read(&mount, meta_base).unwrap();
    let file = |path: &str| walked.files.iter().find(|f| f.path == path).unwrap();
    assert!(!walked.files.iter().any(|f| f.path == "ampr_emu.index"));
    assert_eq!(file("data/mod.sprx").size, module.len() as u64 + 3);
    assert!(!walked
        .files
        .iter()
        .any(|f| f.path == "sce_sys/ext_info.dat"));
    assert_ne!(
        file("sce_sys/param.json").size,
        std::fs::metadata(src.path().join("sce_sys/param.json"))
            .unwrap()
            .len()
    );
}

/// A package too big for the console it is for is refused before a byte of the game is read or
/// written: 300 GiB (a sparse file, so no disk is used) is past what 9.60 opens.
#[cfg(unix)]
#[test]
fn a_package_too_big_for_its_firmware_is_refused_before_any_work() {
    use ps5upload_fpkg::package_limit::Firmware;
    let source_dir = TempDir::new("too-big-src");
    let out = TempDir::new("too-big-out");
    write_tree(source_dir.path());
    let huge = std::fs::File::create(source_dir.path().join("data/huge.bin")).unwrap();
    huge.set_len(300 << 30).unwrap();
    drop(huge);
    let mut request = BuildRequest::new(source_dir.path(), out.path());
    request.level = ps5upload_fpkg::kraken::Level::Stored;
    request.size_target.target = Firmware::parse("9.60");
    let started = std::time::Instant::now();
    let mut lines = Vec::new();
    let err = build::build(&request, &mut |l| lines.push(l.to_string()))
        .map(|_| ())
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("This package would be 300.5 GiB. PS5 firmware 7.xx to 10.xx can't open a fake package larger than 256 GiB")
            && err.contains("Keep it as a game image instead"),
        "{err}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(60));
    assert!(
        !lines.iter().any(|l| l.contains("planning")),
        "refused before planning: {lines:?}"
    );
    assert_eq!(
        std::fs::read_dir(out.path()).unwrap().count(),
        0,
        "nothing written"
    );
}

/// A game with a file no compressor shrinks (`size` bytes of a hashed counter, made as it is
/// read: nothing on disk) beside the real tree.
struct Incompressible {
    inner: Box<dyn source::SourceTree>,
    files: Vec<source::SourceFile>,
    size: u64,
}

const NOISE: &str = "data/noise.bin";

/// `len` bytes of noise at `offset`: each 8-byte word from its own index, so any range reads
/// the same bytes.
fn noise(offset: u64, len: usize) -> Vec<u8> {
    let skip = (offset % 8) as usize;
    let mut out = Vec::with_capacity(len + 16);
    let mut word = offset / 8;
    while out.len() < len + skip {
        let mut x = word.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x2545_F491_4F6C_DD1D;
        x ^= x >> 31;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 29;
        out.extend_from_slice(&x.to_le_bytes());
        word += 1;
    }
    out[skip..skip + len].to_vec()
}

impl source::SourceTree for Incompressible {
    fn files(&self) -> &[source::SourceFile] {
        &self.files
    }
    fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
        assert_ne!(path, NOISE, "the whole noise file is never read");
        self.inner.read(path)
    }
    fn read_range(
        &mut self,
        path: &str,
        offset: u64,
        len: usize,
    ) -> ps5upload_fpkg::Result<Vec<u8>> {
        if path == NOISE {
            let len = self.size.saturating_sub(offset).min(len as u64) as usize;
            return Ok(noise(offset, len));
        }
        self.inner.read_range(path, offset, len)
    }
    fn describe(&self) -> String {
        "a game with noise".into()
    }
}

/// A compressed build whose uncompressed size is past the ceiling is refused before anything
/// is written when a sample shows it doesn't shrink enough: 300 GiB of noise is past what 9.60
/// opens, compressed or not.
#[test]
fn a_compressed_package_that_wont_shrink_enough_is_refused_before_any_work() {
    use ps5upload_fpkg::package_limit::Firmware;
    if std::env::var("PS5UPLOAD_FPKG_KRAKEN_STORE").as_deref() == Ok("1") {
        return;
    }
    let source_dir = TempDir::new("noise-src");
    let out = TempDir::new("noise-out");
    write_tree(source_dir.path());
    let mut request = BuildRequest::new(source_dir.path(), out.path());
    request.kraken = true;
    request.level = ps5upload_fpkg::kraken::Level::Fast;
    request.size_target.target = Firmware::parse("9.60");
    request.reader = Some(build::SourceReader(std::sync::Arc::new(|inner| {
        let size = 300u64 << 30;
        let mut files = inner.files().to_vec();
        files.push(source::SourceFile {
            path: NOISE.into(),
            size,
        });
        Ok(Box::new(Incompressible { inner, files, size }) as Box<dyn source::SourceTree>)
    })));
    let mut lines = Vec::new();
    let err = build::build(&request, &mut |l| lines.push(l.to_string()))
        .map(|_| ())
        .unwrap_err()
        .to_string();
    assert!(
        err.starts_with("This package would be about 29")
            && err.contains(
                "PS5 firmware 7.xx to 10.xx can't open a fake package larger than 256 GiB"
            ),
        "{err}"
    );
    assert!(
        lines.iter().any(|l| l.contains("sampling how far")),
        "{lines:?}"
    );
    assert!(!lines.iter().any(|l| l.contains("planning")), "{lines:?}");
    assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 0);
}

// Test scratch paths removed when the test process exits (engine/test-support/test_tmp.rs).
#[path = "../../test-support/test_tmp.rs"]
mod test_tmp;
