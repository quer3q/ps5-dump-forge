//! Delta build: a target package that keeps a base package's stored inner image byte for byte
//! and appends what changed, so a `\x7FLIH` patch of the two carries only the new blocks.
//!
//! The target keeps the base's logical mount whole (replaced files' old copies and the old
//! metadata stay as unreferenced stretches) and appends the changed and new files from the
//! base's mount size on, then a new metadata region. Every base `fidx` boundary stays, so the
//! base's blocks still describe; a slot whose file is gone maps to inode -1.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::cnt_write::ExtraEntry;
use crate::crypto::Hasher;
use crate::inner::RangeRead;
use crate::kraken_image::{self, KrakenImage, Owner, StoredBlock};
use crate::plan::{self, Plan};
use crate::source::SourceFile;
use crate::{format_err, Result};

/// One file of the base's inner image.
#[derive(Debug, Clone)]
pub struct BaseFile {
    pub path: String,
    pub logical: u64,
    pub size: u64,
    pub afid: u32,
}

/// What the target build knows when it writes its container (the patch entries are made from it).
pub struct TargetFacts<'a> {
    /// The target FIH block (64 KiB).
    pub fih: &'a [u8],
    /// SHA3 per outer block, natural order (before `imagedigs`' reversal).
    pub digests: &'a [[u8; 32]],
    /// The target's `playgo-chunk.dat`.
    pub playgo_chunk: &'a [u8],
}

pub type CntExtras = dyn Fn(&TargetFacts) -> Result<Vec<ExtraEntry>> + Send + Sync;

/// The base a delta build keeps.
pub struct DeltaBase {
    /// The base `.pkg`, local.
    pub package: PathBuf,
    /// Package offset of `pfs_image.dat` (contiguous).
    pub image_at: u64,
    /// Stored inner image length (a 64 KiB multiple).
    pub image_len: u64,
    /// The base's `naps_pkg_layout.dat`.
    pub layout: Vec<u8>,
    /// Every base inner file.
    pub files: Vec<BaseFile>,
    /// Paths the patch folder supplies.
    pub changed: HashSet<String>,
    /// Target `contentVersion`, `AA.BBB.CCC`.
    pub version: String,
    pub base_version: String,
    /// The target container's `content_flags` (CNT+0x78).
    pub content_flags: u32,
    /// Base general digests: slot 0 Content, slot 1 Game.
    pub origin: [[u8; 32]; 2],
    pub cnt_extras: Arc<CntExtras>,
    /// A plain full rebuild: nothing of the base image kept, only the patch's container entries
    /// and versions (any plaintext base; the patch carries every block that shifted).
    pub rebuild: bool,
}

impl std::fmt::Debug for DeltaBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeltaBase")
            .field("package", &self.package)
            .field("image_len", &self.image_len)
            .field("files", &self.files.len())
            .field("changed", &self.changed.len())
            .field("version", &self.version)
            .field("base_version", &self.base_version)
            .finish_non_exhaustive()
    }
}

/// Whether `v` reads `AA.BBB.CCC`, digits only.
pub fn is_version(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 2 || i == 6 {
                *c == b'.'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// `param.json`'s `contentVersion` string.
pub fn content_version(param: &[u8]) -> Option<String> {
    let json = crate::source::parse_param_json(param)?;
    Some(json.get("contentVersion")?.as_str()?.to_string())
}

/// `param.json` with `contentVersion` set to `version` and the origin/target versions Sony's
/// patches carry, both the base's in a first update; `None` when it does not parse.
pub fn param_rewrite(param: &[u8], version: &str, base_version: &str) -> Option<Vec<u8>> {
    if !is_version(version) || !is_version(base_version) {
        return None;
    }
    crate::source::parse_param_json(param)?;
    let mut text = String::from_utf8(param.to_vec()).ok()?;
    // `"key"`'s start and the inside of its string value.
    let span = |text: &str, key: &str| -> Option<(usize, usize, usize)> {
        let at = text.find(&format!("\"{key}\""))?;
        let after = at + key.len() + 2;
        let colon = after + text[after..].find(':')?;
        let open = colon + 1 + text[colon + 1..].find('"')?;
        let close = open + 1 + text[open + 1..].find('"')?;
        Some((at, open + 1, close))
    };
    let (key_at, start, end) = span(&text, "contentVersion")?;
    text.replace_range(start..end, version);
    let value_end = start + version.len() + 1;
    // A missing key goes in after contentVersion, in the file's own spacing.
    let lead = text[text[..key_at].trim_end().len()..key_at].to_string();
    let sep = text[key_at + "\"contentVersion\"".len()..start - 1].to_string();
    for (key, value) in [
        ("targetContentVersion", base_version),
        ("originContentVersion", base_version),
    ] {
        match span(&text, key) {
            Some((_, s, e)) => text.replace_range(s..e, value),
            None => text.insert_str(value_end, &format!(",{lead}\"{key}\"{sep}\"{value}\"")),
        }
    }
    let json = crate::source::parse_param_json(text.as_bytes())?;
    let reads = |k: &str, v: &str| json.get(k).and_then(|x| x.as_str()) == Some(v);
    (reads("contentVersion", version)
        && reads("targetContentVersion", base_version)
        && reads("originContentVersion", base_version))
    .then(|| text.into_bytes())
}

/// What [`plan`] fixed beyond the [`Plan`].
pub(crate) struct DeltaPlan {
    /// The target's `fidx` before its data end, metadata base and mount: the base's slots, then
    /// the appended files' starts.
    pub fidx: Fidx,
    pub base_blocks: Vec<StoredBlock>,
    pub base_mount: u64,
    /// The base's records to keep, when its descriptor doesn't re-encode byte for byte.
    pub splice: Option<kraken_image::Splice>,
    /// `(logical, size)` of each reused file, in afid order (`afid_order` positions `0..`).
    pub kept: Vec<(u64, u64)>,
}

/// A descriptor's `fidx` table: `(logical offset, type)` per entry.
type Fidx = Vec<(u64, u8)>;

/// The base descriptor's `fidx` table, laid out as [`kraken_image::describe`] reads it.
fn fidx_of(blob: &[u8]) -> Result<Fidx> {
    let word = |at: usize| {
        blob.get(at..at + 8)
            .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
    };
    let (Some(w0), Some(w1)) = (word(0), word(8)) else {
        return format_err("the base's layout descriptor is too short");
    };
    let files = (w0 & 0xFF_FFFF) as usize + 1;
    let at = 16 + ((w1 & 0xFF_FFFF) as usize + ((w0 >> 28) & 0xF) as usize) * 8;
    let Some(table) = blob.get(at..at + files * 6) else {
        return format_err("the base's layout descriptor is shorter than its file table");
    };
    Ok(table
        .chunks(6)
        .map(|r| {
            (
                u64::from_le_bytes([r[0], r[1], r[2], r[3], r[4], 0, 0, 0]),
                r[5],
            )
        })
        .collect())
}

/// The base gate: its descriptor must describe stored blocks only (no sparse extent, no
/// shuffle) and either re-encode byte for byte from them or lay out again with its own records
/// kept, or the target can't keep them as they are. Returns the base's blocks, its whole `fidx`
/// and the records to keep when it doesn't re-encode.
pub(crate) fn check(
    base: &DeltaBase,
) -> Result<(Vec<StoredBlock>, Fidx, Option<kraken_image::Splice>)> {
    let described = kraken_image::describe(&base.layout)?;
    if described.iter().any(|b| b.is_sparse() || b.shuffle != 0) {
        return format_err(
            "the base package has sparse or shuffled blocks, which a patch can't keep",
        );
    }
    let fidx = fidx_of(&base.layout)?;
    let n = fidx.len();
    let blocks: Vec<StoredBlock> = described
        .iter()
        .map(kraken_image::stored_from_described)
        .collect::<Result<_>>()?;
    let stored_end = blocks
        .iter()
        .map(|b| b.stored_at + b.stored_len())
        .max()
        .unwrap_or(0);
    if n < 3 || stored_end > base.image_len {
        return format_err("the base's layout descriptor does not fit its image");
    }
    let image = KrakenImage {
        blocks,
        image_len: base.image_len,
        file_digests: Vec::new(),
        file_stored_at: Vec::new(),
        mount_size: fidx[n - 1].0,
        block_digests: None,
        data_end: fidx[n - 3].0,
        meta_base: fidx[n - 2].0,
    };
    let again = kraken_image::layout_entries(&image, &fidx[..n - 3]);
    if again.ok().as_deref() == Some(base.layout.as_slice()) {
        return Ok((image.blocks, fidx, None));
    }
    // Another builder's records: kept as they are, then laid out over the base alone, which the
    // walk-back check must describe block for block as the base's did.
    let splice = kraken_image::splice_of(&base.layout)
        .and_then(|s| kraken_image::layout_spliced(&image, &fidx[..n - 3], Some(&s)).map(|_| s))
        .map_err(|e| {
            crate::Error::Format(format!(
                "the base package's layout descriptor can't be kept for a patch ({e}); a plain \
                 rebuild of the update doesn't need it"
            ))
        })?;
    Ok((image.blocks, fidx, Some(splice)))
}

/// [`plan::build_tree_delta`] over the base's slots, and the target's `fidx`. A base file is
/// reused when the tree has it at the same size, the patch doesn't supply it and `reuse` agrees.
pub(crate) fn plan(
    files: &[SourceFile],
    empty_dirs: &[String],
    base: &DeltaBase,
    reuse: &dyn Fn(&str) -> bool,
) -> Result<(Plan, DeltaPlan)> {
    let (base_blocks, base_fidx, splice) = check(base)?;
    let count = base_fidx.len() - 1;
    let base_mount = base_fidx[count].0;
    let sizes: HashMap<&str, u64> = files.iter().map(|f| (f.path.as_str(), f.size)).collect();
    let mut reused = HashMap::new();
    let mut afids = HashSet::new();
    for f in &base.files {
        // A file slot (not the data end or the metadata base) whose boundary is the file's start.
        let at = f.afid as usize;
        // An own-layout base numbers its empty files past every slot: the target adds them anew.
        if f.size == 0 && at >= count {
            continue;
        }
        if at + 2 >= count || base_fidx[at].0 != f.logical || !afids.insert(at) {
            return format_err(format!(
                "the base's file table disagrees with its layout descriptor at {}",
                f.path
            ));
        }
        if sizes.get(f.path.as_str()) == Some(&f.size)
            && !base.changed.contains(&f.path)
            && reuse(&f.path)
        {
            reused.insert(f.path.clone(), (f.afid, f.logical));
        }
    }
    let slots = plan::Slots {
        reused,
        count: count as u32,
        mount: base_mount,
    };
    let plan = plan::build_tree_delta(files, empty_dirs, &slots)?;
    let kept = slots.reused.len();
    // `sce_sys/param.json` is always appended, so there is a tail; the compressor needs one.
    if plan.afid_order.len() == kept {
        return format_err("the patch changes no file");
    }
    let mut fidx = base_fidx[..count].to_vec();
    fidx.extend(
        plan.afid_order[kept..]
            .iter()
            .map(|&fi| (plan.files[fi].logical_offset, 0)),
    );
    let kept = plan.afid_order[..kept]
        .iter()
        .map(|&fi| (plan.files[fi].logical_offset, plan.files[fi].size))
        .collect();
    Ok((
        plan,
        DeltaPlan {
            fidx,
            base_blocks,
            base_mount,
            splice,
            kept,
        },
    ))
}

/// SHA3 of each reused file's bytes (`afid_order` positions `0..reused`), read through `read`.
pub(crate) fn reused_digests(
    plan: &Plan,
    reused: usize,
    read: RangeRead,
    cancel: &AtomicBool,
) -> Result<Vec<[u8; 32]>> {
    let mut out = Vec::with_capacity(reused);
    for &fi in &plan.afid_order[..reused] {
        let f = &plan.files[fi];
        let mut h = Hasher::new();
        let mut off = 0u64;
        while off < f.size {
            if crate::workshop::checkpoint(cancel) {
                return Err(crate::Error::Cancelled);
            }
            let n = (f.size - off).min(8 << 20) as usize;
            let b = read(&f.path, off, n)?;
            if b.len() != n {
                return format_err(format!(
                    "{} gave {} bytes at {off}, not {n}",
                    f.path,
                    b.len()
                ));
            }
            h.update(&b);
            off += n as u64;
        }
        out.push(h.finish());
    }
    Ok(out)
}

/// Copy the base's stored image to `out`, 8 MiB at a time.
pub(crate) fn copy_image(base: &DeltaBase, out: &mut dyn Write, cancel: &AtomicBool) -> Result<()> {
    let mut file = std::fs::File::open(&base.package)?;
    file.seek(SeekFrom::Start(base.image_at))?;
    let mut buf = vec![0u8; 8 << 20];
    let mut left = base.image_len;
    while left > 0 {
        if crate::workshop::checkpoint(cancel) {
            return Err(crate::Error::Cancelled);
        }
        let n = left.min(buf.len() as u64) as usize;
        file.read_exact(&mut buf[..n])?;
        out.write_all(&buf[..n])?;
        left -= n as u64;
    }
    Ok(())
}

/// The target's image: the base's blocks (owned by the reused file they lie in, else a gap),
/// then `tail`'s, stored `base_len` on.
pub(crate) fn merge(
    d: &DeltaPlan,
    base_len: u64,
    reused: usize,
    reused_digests: Vec<[u8; 32]>,
    tail: KrakenImage,
) -> KrakenImage {
    debug_assert_eq!(tail.blocks.first().map(|b| b.logical), Some(d.base_mount));
    let mut blocks: Vec<StoredBlock> = d
        .base_blocks
        .iter()
        .map(|b| {
            let at = d.kept.partition_point(|k| k.0 <= b.logical);
            let mut b = b.clone();
            if at > 0 && b.logical < d.kept[at - 1].0 + d.kept[at - 1].1 {
                b.owner = Owner::File(at - 1);
            }
            b
        })
        .collect();
    let mut file_stored_at: Vec<u64> = d
        .kept
        .iter()
        .map(|k| {
            let i = blocks.partition_point(|b| b.logical < k.0);
            blocks.get(i).map_or(base_len, |b| b.stored_at)
        })
        .collect();
    file_stored_at.extend(tail.file_stored_at.iter().map(|s| s + base_len));
    blocks.extend(tail.blocks.into_iter().map(|mut b| {
        b.stored_at += base_len;
        if let Owner::File(p) = b.owner {
            b.owner = Owner::File(p + reused);
        }
        b
    }));
    let mut file_digests = reused_digests;
    file_digests.extend(tail.file_digests);
    KrakenImage {
        blocks,
        image_len: base_len + tail.image_len,
        file_digests,
        file_stored_at,
        mount_size: tail.mount_size,
        block_digests: None,
        data_end: tail.data_end,
        meta_base: tail.meta_base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{self, BuildControl, BuildRequest};
    use crate::source::SourceTree;
    use std::path::Path;

    const ID: &str = "UP0000-PPSA01234_00-TESTGAME00000000";

    fn bytes(seed: u32, len: usize) -> Vec<u8> {
        let mut x = seed.wrapping_mul(2_654_435_761) | 1;
        (0..len)
            .map(|i| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                // Half noise, half runs, so the blocks compress unevenly.
                if i % 4096 < 2048 {
                    x as u8
                } else {
                    (i / 512) as u8
                }
            })
            .collect()
    }

    fn put(root: &Path, path: &str, data: &[u8]) {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, data).unwrap();
    }

    fn request(src: &Path, out: &Path, name: &str) -> BuildRequest {
        BuildRequest {
            time: Some((1_700_000_000, 0)),
            level: crate::kraken::Level::Fast,
            file_name: Some(name.into()),
            ..BuildRequest::production(src, out)
        }
    }

    /// Where a descriptor's records start, and how many it has.
    fn records(blob: &[u8]) -> (usize, usize) {
        let word = |at: usize| u64::from_le_bytes(blob[at..at + 8].try_into().unwrap());
        let (w0, w1) = (word(0), word(8));
        let tables = (w1 & 0xFF_FFFF) as usize + ((w0 >> 28) & 0xF) as usize;
        let files = (w0 & 0xFF_FFFF) as usize + 1;
        let groups = ((w0 >> 32) & 0xFF_FFFF) as usize / 8 + 1;
        let at = (16 + tables * 8 + files * 6 + groups * 10).next_multiple_of(8) + 3;
        (at, ((w1 >> 24) & 0xFF_FFFF) as usize + 2)
    }

    /// Another builder's base: a mark byte and a record bit `describe` doesn't read, so the
    /// descriptor no longer re-encodes and the target keeps its records instead.
    fn foreign(base: &mut DeltaBase) {
        let (at, _) = records(&base.layout);
        base.layout[at - 1] = 0x06;
        base.layout[at + 9 + 5] |= 1; // record 1 (a block), bit 40
    }

    /// The delta round trip: a target over a base with one file changed (resized) and one
    /// added keeps every base block where it was, opens, and reads back the target's files.
    #[test]
    fn a_delta_target_keeps_the_base_image_and_reads_back() {
        round_trip("delta", |_| {});
    }

    /// A base whose descriptor doesn't re-encode keeps its whole windows byte for byte.
    #[test]
    fn a_foreign_base_keeps_its_records() {
        let (base, target) = round_trip("splice", foreign);
        let ((b, n), (t, _)) = (records(&base), records(&target));
        let kept = (n - 2) / 16 * 16;
        assert!(kept >= 16, "{n} records leave no whole window");
        assert_eq!(base[b..b + kept * 9], target[t..t + kept * 9]);
        assert_eq!(target[t - 1], 0x06);
    }

    /// A plain rebuild keeps nothing of the base image but still reads back as the patch's target.
    #[test]
    fn a_rebuild_target_reads_back() {
        round_trip("rebuild", |b| b.rebuild = true);
    }

    /// Builds a base and a target over it (`tweak` applied to the delta), checks the target, and
    /// returns the base's descriptor as given and the target's.
    fn round_trip(name: &str, tweak: fn(&mut DeltaBase)) -> (Vec<u8>, Vec<u8>) {
        let dir = std::env::temp_dir().join(format!("fpkg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (base_dir, target_dir, out) = (dir.join("base"), dir.join("target"), dir.join("out"));
        std::fs::create_dir_all(&out).unwrap();
        let param = format!(
            "{{\n  \"applicationCategoryType\": 0,\n  \"contentId\": \"{ID}\",\n  \"contentVersion\": \"01.000.000\",\n  \"titleId\": \"PPSA01234\"\n}}\n"
        );
        for root in [&base_dir, &target_dir] {
            put(root, "eboot.bin", &bytes(1, 4096));
            put(root, "data/a.bin", &bytes(2, 300 << 10));
            put(root, "data/b.bin", &bytes(3, 700 << 10));
            put(root, "data/c.bin", &bytes(4, 4 << 20));
            put(root, "sce_sys/param.json", param.as_bytes());
        }
        put(&target_dir, "data/b.bin", &bytes(5, 710 << 10));
        put(&target_dir, "data/new.bin", &bytes(6, 90 << 10));

        let base_req = request(&base_dir, &out, "base");
        let base_pkg = build::build(&base_req, &mut |_| {}).unwrap().path;
        let mut tree = crate::source::open(&base_dir).unwrap();
        let prepared = build::prepare(&mut *tree, &base_req, &mut BuildControl::default()).unwrap();
        let files = prepared
            .plan()
            .files
            .iter()
            .map(|f| BaseFile {
                path: f.path.clone(),
                logical: f.logical_offset,
                size: f.size,
                afid: f.afid,
            })
            .collect();
        let base_bytes = std::fs::read(&base_pkg).unwrap();
        let image_at = u64::from_le_bytes(base_bytes[0x10..0x18].try_into().unwrap());
        let image_len = u64::from(u32::from_le_bytes(
            base_bytes[0x90..0x94].try_into().unwrap(),
        )) * crate::BLOCK;
        let called = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&called);
        let mut base = DeltaBase {
            package: base_pkg.clone(),
            image_at,
            image_len,
            layout: crate::pkg_source::layout_descriptor(
                &base_pkg,
                crate::crypto::DEFAULT_PASSCODE,
            )
            .unwrap(),
            files,
            changed: ["data/b.bin", "data/new.bin"].map(String::from).into(),
            version: "01.001.000".into(),
            base_version: "01.000.000".into(),
            content_flags: 0x0A52_0000,
            origin: [[1; 32], [2; 32]],
            cnt_extras: Arc::new(move |t: &TargetFacts| {
                assert_eq!(t.fih.len(), crate::BLOCK as usize);
                seen.store(true, std::sync::atomic::Ordering::Relaxed);
                Ok(Vec::new())
            }),
            rebuild: false,
        };
        tweak(&mut base);
        let rebuild = base.rebuild;
        let layout = base.layout.clone();
        let target_req = BuildRequest {
            delta: Some(Arc::new(base)),
            ..request(&target_dir, &out, "target")
        };
        let target_pkg = build::build(&target_req, &mut |_| {}).unwrap().path;
        assert!(called.load(std::sync::atomic::Ordering::Relaxed));

        // (b) every base image block sits unchanged where it was.
        let target_bytes = std::fs::read(&target_pkg).unwrap();
        let at = image_at as usize;
        assert!(
            rebuild
                || target_bytes[at..at + image_len as usize]
                    == base_bytes[at..at + image_len as usize]
        );
        let blocks = |b: &[u8]| {
            b.chunks(crate::BLOCK as usize)
                .map(<[u8]>::to_vec)
                .collect::<Vec<_>>()
        };
        let (old, new) = (blocks(&base_bytes), blocks(&target_bytes));
        let same = new.iter().zip(&old).filter(|(a, b)| a == b).count();
        eprintln!(
            "delta: {same} of {} target blocks equal the base's at the same index ({} base image blocks)",
            new.len(),
            image_len / crate::BLOCK
        );

        // (a) the target opens and reads back the target folder.
        let mut pkg =
            crate::pkg_source::open(&target_pkg, crate::crypto::DEFAULT_PASSCODE).unwrap();
        let listed: Vec<String> = pkg.files().iter().map(|f| f.path.clone()).collect();
        for path in [
            "eboot.bin",
            "data/a.bin",
            "data/b.bin",
            "data/c.bin",
            "data/new.bin",
        ] {
            assert!(listed.iter().any(|p| p == path), "{path} is listed");
            let want = std::fs::read(target_dir.join(path)).unwrap();
            assert_eq!(pkg.read_range(path, 0, want.len()).unwrap(), want, "{path}");
        }
        let param = pkg.read_range("sce_sys/param.json", 0, 4096).unwrap();
        let json = crate::source::parse_param_json(&param).unwrap();
        assert_eq!(json["contentVersion"], "01.001.000");
        assert_eq!(json["originContentVersion"], "01.000.000");
        assert_eq!(json["targetContentVersion"], "01.000.000");
        let target_layout =
            crate::pkg_source::layout_descriptor(&target_pkg, crate::crypto::DEFAULT_PASSCODE)
                .unwrap();
        std::fs::remove_dir_all(&dir).ok();
        (layout, target_layout)
    }
}
