//! Patch packages (`\x7FLIH`): a built package re-wrapped as a patch that carries some of its
//! outer blocks reads back as the files those blocks hold whole.

mod common;

use common::{BIG, TempDir, build, write_tree};
use ps5_dump_forge_fpkg::FpkgSource;
use ps5_dump_forge_fpkg::lih_write::{self, PatchBase};
use ps5upload_fpkg::BLOCK;
use ps5upload_fpkg::build::{self as builder, BuildControl, BuildRequest};
use ps5upload_fpkg::source::{FolderSource, SourceTree};

const B: usize = BLOCK as usize;

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// A stored zip member's bytes, found by its name.
fn member<'a>(zip: &'a [u8], name: &str) -> &'a [u8] {
    let at = zip
        .windows(name.len())
        .position(|w| w == name.as_bytes())
        .unwrap();
    let len = le32(zip, at - 30 + 22) as usize;
    &zip[at + name.len()..][..len]
}

fn le64(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

/// `pkg` as a patch carrying every outer block but `omit`.
fn patch_of(pkg: &[u8], omit: &[usize]) -> Vec<u8> {
    let (pfs_offset, pfs_size, cnt_offset) = (
        le64(pkg, 0x10) as usize,
        le64(pkg, 0x18) as usize,
        le64(pkg, 0x58) as usize,
    );
    let cnt_end = if cnt_offset < pfs_offset {
        pfs_offset
    } else {
        pkg.len()
    };
    let mut out = vec![0u8; B];
    out.extend_from_slice(&pkg[..B]);
    for i in (0..pfs_size / B).filter(|i| !omit.contains(i)) {
        out.extend_from_slice(&pkg[pfs_offset + i * B..pfs_offset + (i + 1) * B]);
    }
    let cnt_at = out.len();
    out.extend_from_slice(&pkg[cnt_offset..cnt_end]);
    let len = out.len() as u64;
    out[..4].copy_from_slice(b"\x7FLIH");
    for (at, v) in [
        (0x18, len),
        (0x20, BLOCK),
        (0x28, BLOCK),
        (0x30, cnt_at as u64),
        (0x38, (cnt_end - cnt_offset) as u64),
    ] {
        out[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    out
}

#[test]
fn a_patch_lists_only_the_files_it_carries_whole() {
    // A random stretch of the big file is stored raw, so its bytes are found in the package.
    let built = build("patch-some", |_| {});
    let pkg = built.package();
    let pfs_offset = le64(&pkg, 0x10) as usize;
    let needle = &built.bytes(BIG)[70_000 + 1000..70_000 + 1064];
    let at = pkg
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("a raw stretch of the big file");
    let omit = (at - pfs_offset) / B;
    let path = built.path.with_extension("patch.pkg");
    std::fs::write(&path, patch_of(&pkg, &[omit])).unwrap();

    let mut source = FpkgSource::open(&path, None).unwrap();
    let listed: Vec<String> = source.files().iter().map(|f| f.path.clone()).collect();
    assert!(!listed.iter().any(|p| p == BIG), "{listed:?}");
    assert!(
        listed.iter().any(|p| p == "sce_sys/icon0.png"),
        "the container's: {listed:?}"
    );
    for p in &listed {
        assert!(source.read(p).unwrap() == built.bytes(p), "{p}");
    }
    let details = source.details().join("\n");
    let left_out = built.expected.len() - listed.len();
    assert!(
        details.contains(&format!(
            "left out: {left_out} files partly the base game's"
        )),
        "{details}"
    );
}

/// A package of the test game after `edit` changed its folder.
/// `over`: the base a delta target is built over (its changed files: the big one and the param).
fn package(
    name: &str,
    over: Option<&std::path::Path>,
    edit: impl FnOnce(&std::path::Path),
) -> (std::path::PathBuf, [TempDir; 2]) {
    let (src, out) = (
        TempDir::new(&format!("{name}-src")),
        TempDir::new(&format!("{name}-out")),
    );
    write_tree(src.path());
    edit(src.path());
    let mut request = BuildRequest::production(src.path(), out.path());
    request.time = Some((1_700_000_000, 0));
    request.threads = Some(2);
    request.delta = over.map(|b| {
        let changed = [BIG, "sce_sys/param.json"].map(String::from);
        std::sync::Arc::new(std::sync::Arc::new(PatchBase::open(b).unwrap()).delta(
            "01.002.000",
            changed.into(),
            false,
        ))
    });
    request.level = ps5upload_fpkg::kraken::Level::Fast;
    let mut tree = FolderSource::open(src.path()).unwrap();
    let prepared = builder::prepare(&mut tree, &request, &mut BuildControl::default()).unwrap();
    let path = out.path().join("game.pkg");
    let mut file = std::fs::File::create_new(&path).unwrap();
    let mut control = BuildControl::default();
    builder::write_package(
        &prepared,
        &mut tree,
        &mut file,
        &path,
        &mut |_| {},
        &mut control,
    )
    .unwrap();
    (path, [src, out])
}

#[test]
fn a_patch_written_from_two_packages_opens_over_its_base() {
    let (base, _keep_base) = package("lih-base", None, |_| {});
    let (target, _keep_target) = package("lih-target", Some(&base), |dir| {
        let big = dir.join(BIG);
        let mut bytes = std::fs::read(&big).unwrap();
        bytes[3 * 256 * 1024 + 100] ^= 0xFF; // same size: nothing shifts
        std::fs::write(big, bytes).unwrap();
        let param = dir.join("sce_sys/param.json");
        let text = std::fs::read_to_string(&param).unwrap();
        std::fs::write(param, text.replace("01.001.000", "01.002.000")).unwrap();
    });
    let dir = TempDir::new("lih-out");
    let lih = dir.path().join("update.pkg");
    let written = {
        let mut out = std::fs::File::create_new(&lih).unwrap();
        lih_write::write(
            &PatchBase::open(&base).unwrap(),
            &target,
            &mut out,
            (1_700_000_000, 0),
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap()
    };
    let bytes = std::fs::read(&lih).unwrap();
    assert_eq!(bytes.len() as u64, written.size);
    assert!(
        0 < written.carried && written.carried < written.blocks,
        "{}/{}",
        written.carried,
        written.blocks
    );
    // The header words: magic, version, block size, FIH, CNT and zip placement, length.
    assert_eq!(&bytes[..8], b"\x7FLIH\0\0\x01\0");
    assert_eq!(le64(&bytes, 0x18), bytes.len() as u64);
    assert_eq!((le64(&bytes, 0x20), le64(&bytes, 0x28)), (BLOCK, BLOCK));
    assert_eq!(le64(&bytes, 0x30), (1 + written.carried) * BLOCK);
    assert_eq!(le64(&bytes, 0x40), le64(&bytes, 0x30) + le64(&bytes, 0x38));
    assert_eq!(le64(&bytes, 0x40) + le64(&bytes, 0x48), bytes.len() as u64);

    // Byte pins: the origin RLC header (kind 0) and the RIS's self-digest.
    let zip = &bytes[le64(&bytes, 0x40) as usize..];
    let rlc = member(zip, "common/origin-relocinfo.dat");
    assert_eq!(&rlc[..8], b"\x7FRLC\0\0\x01\0");
    let n = written.blocks as u32;
    for (at, v) in [
        (0x10, B as u32),
        (0x14, n),
        (0x18, 0x1000 + 4 * n),
        (0x1C, 0x2022_1019),
        (0x20, 0x1000),
        (0x24, 4 * n),
        (0x30, 1),
        (0x34, 1),
    ] {
        assert_eq!(le32(rlc, at), v, "RLC {at:#x}");
    }
    let ris = member(zip, "common/etc/relocinfoset.dat");
    assert_eq!(&ris[..4], b"\x7FRIS");
    assert_eq!(
        ris[0x3E0..0x400],
        ps5upload_fpkg::crypto::sha3(&ris[..0x3E0])
    );

    let mut patched = FpkgSource::open_patched(&lih, &base, None).unwrap();
    let mut want = FpkgSource::open(&target, None).unwrap();
    let listed: Vec<_> = patched
        .files()
        .iter()
        .map(|f| (f.path.clone(), f.size))
        .collect();
    assert_eq!(
        listed,
        want.files()
            .iter()
            .map(|f| (f.path.clone(), f.size))
            .collect::<Vec<_>>()
    );
    for (path, _) in &listed {
        assert!(
            patched.read(path).unwrap() == want.read(path).unwrap(),
            "{path}"
        );
    }
}
