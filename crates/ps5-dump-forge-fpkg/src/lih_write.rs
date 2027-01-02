//! Patch package (`\x7FLIH`) writer: the delta of a base `.pkg` and a target `.pkg` built over it.
//! Tables and layouts after strongt1me's PS5-Dump-Image-Converter (`lih_bauen.py`, `lih_tabellen.py`).
//!
//! Every target block the base does not hold (by SHA3) is carried; the rest is mapped to its base
//! block by three relocation tables, `relocinfoset.dat` and the `naps_meta_301/302/304` ranges.
// ponytail: an update of an updated base is written as a first one (generation 1, one earlier
// state); a console installed it, Sony's own lists every state since the first base

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ps5upload_fpkg::app_pkg::console_version;
use ps5upload_fpkg::cnt::ids;
use ps5upload_fpkg::cnt_write::ExtraEntry;
use ps5upload_fpkg::crypto::sha3;
use ps5upload_fpkg::delta::{BaseFile, DeltaBase, TargetFacts, content_version};
use ps5upload_fpkg::{BLOCK, PkgFile, Result, si, si_write};

use crate::lih::each_digest;
use crate::mount::Layout;
use crate::pfs::{self, Container, Pkg, le32, le64};
use crate::{CORRUPT, WRONG_BASE, err};

const NONE: u32 = u32::MAX;
/// Bit of an `update-relocinfo.dat` entry: "block N of this patch file".
const PATCH: u32 = 0x1000_0000;
/// In every RLC/RIS header of the sample.
const STAMP: u32 = 0x2022_1019;
const RLC_HEAD: usize = 0x1000;
const SMALL: u64 = 64 << 20;
const B: u64 = BLOCK;
const FIRST_VERSION: &str = "01.000.000";
/// Container entry ids the patch adds (`origin-`/`target-relocinfo.dat`, `origin-`/`target-param.json`).
const ORIGIN_RLC: u32 = 0x040B;
const TARGET_RLC: u32 = 0x040C;
const ORIGIN_PARAM: u32 = 0x2100;
const TARGET_PARAM: u32 = 0x2101;

/// A base package, read as far as a patch of it needs.
pub struct PatchBase {
    pub path: PathBuf,
    pub content_id: String,
    /// The base's `contentVersion`.
    pub version: String,
    /// The FIH block (64 KiB).
    pub fih: Vec<u8>,
    /// SHA3 of each outer block.
    pub digests: Vec<[u8; 32]>,
    pub content_flags: u32,
    /// The container's general digests entry (`0x80`).
    pub general: Vec<u8>,
    pub param_json: Vec<u8>,
    pub playgo_chunk: Vec<u8>,
    pub scenario: Option<Vec<u8>>,
    /// The descriptor (`naps_pkg_layout.dat`).
    pub layout: Vec<u8>,
    pub files: Vec<BaseFile>,
    /// Package offset and stored length of `pfs_image.dat`.
    pub image_at: u64,
    pub image_len: u64,
}

fn entry(pkg: &mut Pkg, cnt: &Container, id: u32) -> Result<Option<Vec<u8>>> {
    let Some(e) = cnt.entry(id) else {
        return Ok(None);
    };
    if e.size > SMALL {
        return Err(err(
            CORRUPT,
            format!("container entry {id:#06x} is {} bytes", e.size),
        ));
    }
    let mut buf = vec![0u8; e.size as usize];
    pkg.read_at(e.at, &mut buf)?;
    Ok(Some(buf))
}

fn need(pkg: &mut Pkg, cnt: &Container, id: u32, what: &str) -> Result<Vec<u8>> {
    entry(pkg, cnt, id)?.ok_or_else(|| err(CORRUPT, format!("the container has no {what}")))
}

/// The digests `imagedigs` lists, in SHA3 order.
fn image_digests(pkg: &mut Pkg, cnt: &Container, blocks: u64) -> Result<Vec<[u8; 32]>> {
    // The origin tables index package blocks (the FIH one too) by u32.
    let e = (cnt.entry(ids::IMAGE_DIGESTS))
        .filter(|e| {
            e.size == blocks * 32
                && blocks < u64::from(u32::MAX)
                && e.at.checked_add(e.size).is_some_and(|end| end <= pkg.len)
        })
        .ok_or_else(|| err(CORRUPT, "imagedigs does not fit the outer blocks"))?;
    let mut out = Vec::with_capacity(blocks as usize);
    each_digest(pkg, e.at, blocks, |d| out.push(d))?;
    Ok(out)
}

/// The outer block where `pfs_image.dat` starts, when it is on consecutive outer blocks and
/// ends where the FIH's inner block count (`0x90`) says; the writer assumes both.
fn image_start(reader: &crate::Reader, fih: &[u8]) -> Result<u64> {
    let image = &reader.image;
    let mut blocks = image.outer_blocks(0..image.size).peekable();
    let first = blocks.peek().copied();
    let straight = blocks.zip(first.unwrap_or(0)..).all(|(b, k)| b == k);
    let (Some(first), true, true) = (first, straight, image.size.is_multiple_of(B)) else {
        return Err(err(
            WRONG_BASE,
            "pfs_image.dat is not on consecutive outer blocks",
        ));
    };
    if first + image.size / B != u64::from(le32(fih, 0x90)) {
        return Err(err(
            WRONG_BASE,
            "pfs_image.dat does not end where the package header says",
        ));
    }
    Ok(first)
}

impl PatchBase {
    /// Refuses a patch, a native image, a flat layout and a `pfs_image.dat` that is not on
    /// consecutive outer blocks.
    pub fn open(path: &Path) -> Result<Self> {
        let crate::Opened {
            h,
            cnt,
            mut reader,
            plaintext,
            inner,
            blob,
            ..
        } = crate::base_layout(path)?;
        if !plaintext {
            return Err(err(WRONG_BASE, "the base's image is native-encrypted"));
        }
        if !matches!(reader.layout, Layout::Kraken(_)) {
            return Err(err(WRONG_BASE, "the base's image has a flat layout"));
        }
        if !inner.files.iter().any(|f| f.path == "eboot.bin") {
            return Err(err(
                WRONG_BASE,
                "the base is additional content, not a game",
            ));
        }
        let pkg = &mut reader.outer.pkg;
        let mut fih = vec![0u8; BLOCK as usize];
        pkg.read_at(0, &mut fih)?;
        let first = image_start(&reader, &fih)?;
        let (image_at, image_len) = (h.pfs_offset + first * B, reader.image.size);
        let pkg = &mut reader.outer.pkg;
        let general = need(pkg, &cnt, ids::GENERAL_DIGESTS, "general digests")?;
        if general.len() < 0x60 {
            return Err(err(CORRUPT, "the general digests entry is short"));
        }
        let param_json = need(pkg, &cnt, ids::PARAM_JSON, "param.json")?;
        let version = content_version(&param_json)
            .ok_or_else(|| err(CORRUPT, "the base's param.json names no contentVersion"))?;
        let files = (inner.files.into_iter())
            .map(|f| {
                Ok(BaseFile {
                    afid: u32::try_from(f.afid)
                        .map_err(|_| err(CORRUPT, format!("{} has afid {}", f.path, f.afid)))?,
                    path: f.path,
                    logical: f.logical,
                    size: f.size,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            path: path.to_path_buf(),
            digests: image_digests(pkg, &cnt, h.outer_blocks)?,
            playgo_chunk: need(pkg, &cnt, ids::PLAYGO_CHUNK, "playgo-chunk.dat")?,
            scenario: entry(pkg, &cnt, ids::PLAYGO_SCENARIO_JSON)?,
            content_id: cnt.content_id,
            content_flags: cnt.content_flags,
            layout: blob.expect("kept"),
            version,
            fih,
            general,
            param_json,
            files,
            image_at,
            image_len,
        })
    }

    /// The vendor's delta base: flags and origin digests per the patch layout, the container
    /// entries the patch adds made by [`cnt_extras`].
    pub fn delta(
        self: &Arc<Self>,
        version: &str,
        changed: HashSet<String>,
        rebuild: bool,
    ) -> DeltaBase {
        let first = console_version(&self.version).as_deref() == Some(FIRST_VERSION);
        // FIRST_PATCH or SUBSEQUENT_PATCH, with UPGRADABLE_APPLICATION and REMASTER
        let patch = if first { 0x0010_0000 } else { 0x4000_0000 };
        let slot = |k: usize| {
            self.general[0x20 + 32 * k..0x40 + 32 * k]
                .try_into()
                .unwrap()
        };
        let this = Arc::clone(self);
        DeltaBase {
            package: self.path.clone(),
            image_at: self.image_at,
            image_len: self.image_len,
            layout: self.layout.clone(),
            files: self.files.clone(),
            changed,
            version: version.to_string(),
            base_version: self.version.clone(),
            content_flags: self.content_flags | 0x0840_0000 | patch,
            origin: [slot(0), slot(1)],
            cnt_extras: Arc::new(move |t| cnt_extras(&this, t)),
            rebuild,
        }
    }
}

/// For each package block (0 = FIH, `i` = outer block `i - 1`) the base package block that holds
/// the same bytes, or `u32::MAX`: the same index when its digest is equal, else the one block with
/// that digest; from package block `tail_from` on (the last inner block and the outer metadata) nothing is reused.
pub fn origin_map(base: &[[u8; 32]], target: &[[u8; 32]], tail_from: u64) -> Vec<u32> {
    let mut by: HashMap<&[u8; 32], (u32, u32)> = HashMap::new();
    for (j, d) in base.iter().enumerate() {
        by.entry(d).or_insert((j as u32 + 1, 0)).1 += 1;
    }
    let mut out = vec![NONE; target.len() + 1];
    for (i, d) in target
        .iter()
        .enumerate()
        .take_while(|(i, _)| (*i as u64) + 1 < tail_from)
    {
        out[i + 1] = match (base.get(i), by.get(d)) {
            (Some(b), _) if b == d => i as u32 + 1,
            (_, Some(&(at, 1))) => at,
            _ => NONE,
        };
    }
    out
}

/// The numbers and tables a patch of `base` by one target comes down to.
struct Tables<'a> {
    origin: Vec<u32>,
    n: u32,
    base_n: u32,
    /// Patch blocks, FIH included.
    carried: u32,
    reused: u32,
    playgo_end: u32,
    zd: &'a [u8],
    bd: &'a [u8],
    /// The packed `contentVersion` (FIH 0x9C) of the target and of the base.
    zv: &'a [u8],
    bv: &'a [u8],
}

fn tables<'a>(
    base: &'a PatchBase,
    fih: &'a [u8],
    digests: &[[u8; 32]],
    playgo: &[u8],
) -> Result<Tables<'a>> {
    // `image_start` checked the image ends there: the last inner block and the metadata are carried.
    let tail_from = u64::from(le32(fih, 0x90)).saturating_sub(1);
    let origin = origin_map(&base.digests, digests, tail_from);
    // The end, in blocks, of PlayGo's second chunk (else its first): table at 0xD8, entries (offset, size).
    let (tab, len) = (le32(playgo, 0xD8) as usize, le32(playgo, 0xDC));
    let at = tab + 0x10 * usize::from(len >= 0x20);
    let end = playgo.get(at..at + 16).ok_or_else(|| {
        err(
            CORRUPT,
            "playgo-chunk.dat's chunk table is outside the file",
        )
    })?;
    Ok(Tables {
        n: origin.len() as u32,
        base_n: base.digests.len() as u32 + 1,
        carried: origin.iter().filter(|&&o| o == NONE).count() as u32,
        reused: origin.iter().filter(|&&o| o != NONE).count() as u32,
        playgo_end: ((le64(end, 0) + le64(end, 8)) / B) as u32,
        zd: &fih[0x70..0x90],
        bd: &base.fih[0x70..0x90],
        zv: &fih[0x9C..0xA0],
        bv: &base.fih[0x9C..0xA0],
        origin,
    })
}

fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn put64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

impl Tables<'_> {
    /// The patch block (1-based among the carried ones) of each carried block, else `NONE`.
    fn gathered(&self) -> Vec<u32> {
        let mut next = 0;
        (self.origin.iter())
            .map(|&o| {
                if o == NONE {
                    next += 1;
                    next
                } else {
                    NONE
                }
            })
            .collect()
    }

    /// The base block of each reused block, else the patch block flagged [`PATCH`].
    fn update(&self) -> Vec<u32> {
        (self.origin.iter().zip(self.gathered()))
            .map(|(&o, g)| if o == NONE { PATCH | g } else { o })
            .collect()
    }

    /// An `\x7FRLC` table's header: kind 0 origin/target, 1 gathered, 2 update.
    fn rlc_head(&self, kind: u16, extras: &[(usize, u32)]) -> Vec<u8> {
        let n = self.n;
        let mut k = vec![0u8; RLC_HEAD];
        k[..4].copy_from_slice(b"\x7FRLC");
        k[4..6].copy_from_slice(&kind.to_le_bytes());
        k[6] = 1;
        for (i, v) in [
            B as u32,
            n,
            RLC_HEAD as u32 + 4 * n,
            STAMP,
            RLC_HEAD as u32,
            4 * n,
        ]
        .into_iter()
        .enumerate()
        {
            put32(&mut k, 0x10 + 4 * i, v);
        }
        for &(at, v) in extras {
            put32(&mut k, at, v);
        }
        k[0xA0..0xC0].copy_from_slice(self.bd);
        k[0x100..0x104].copy_from_slice(self.zv);
        put32(&mut k, 0x104, n);
        k[0x120..0x140].copy_from_slice(self.zd);
        if kind != 1 {
            k[0x140..0x144].copy_from_slice(self.bv);
            put32(&mut k, 0x144, self.base_n);
            k[0x160..0x180].copy_from_slice(self.bd);
        }
        k
    }

    fn rlc(&self, kind: u16, extras: &[(usize, u32)], values: &[u32]) -> Vec<u8> {
        let mut k = self.rlc_head(kind, extras);
        k.extend(values.iter().flat_map(|v| v.to_le_bytes()));
        k
    }

    fn origin_head(&self) -> Vec<u8> {
        let extras = [
            (0x30, 1),
            (0x34, 1),
            (0x38, self.reused),
            (0x3C, self.playgo_end),
        ];
        self.rlc_head(0, &extras)
    }

    fn origin_rlc(&self) -> Vec<u8> {
        let mut k = self.origin_head();
        k.extend(self.origin.iter().flat_map(|v| v.to_le_bytes()));
        k
    }

    /// `relocinfoset.dat` (`\x7FRIS`) over the origin table `o`.
    fn ris(&self, o: &[u8]) -> Vec<u8> {
        let n = self.n as usize;
        let data_off = 0x440;
        let data_len = o.len().next_multiple_of(16);
        let bmp_off = data_off + data_len;
        let mut bmp = b"\x7Fbmp\x03\0\0\0".to_vec();
        for set in [true, false, false] {
            let mut field = vec![0u8; n.div_ceil(8)];
            for (i, &o) in self.origin.iter().enumerate() {
                if set && o != NONE {
                    field[i >> 3] |= 1 << (i & 7);
                }
            }
            bmp.extend(b"\x7Fbit");
            bmp.extend((n as u32).to_le_bytes());
            bmp.extend(field);
            bmp.resize(bmp.len().next_multiple_of(8), 0);
        }
        let total = bmp_off + bmp.len();
        let mut r = vec![0u8; total];
        r[..4].copy_from_slice(b"\x7FRIS");
        r[6] = 1;
        for (at, v) in [
            (0x10, B as u32),
            (0x14, 1),
            (0x1C, STAMP),
            (0x20, total as u32),
            (0x28, 0x400),
            (0x2C, 0x40),
        ] {
            put32(&mut r, at, v);
        }
        for (at, v) in [
            (0x30, data_off),
            (0x38, data_len),
            (0x40, bmp_off),
            (0x48, bmp.len()),
        ] {
            put64(&mut r, at, v as u64);
        }
        r[0x400..0x404].copy_from_slice(self.zv);
        r[0x404..0x408].copy_from_slice(self.bv);
        put64(&mut r, 0x410, data_off as u64);
        put64(&mut r, 0x418, o.len() as u64);
        r[0x420..0x440].copy_from_slice(&sha3(o));
        r[data_off..data_off + o.len()].copy_from_slice(o);
        r[bmp_off..].copy_from_slice(&bmp);
        r[0x80..0x84].copy_from_slice(self.zv);
        put32(&mut r, 0x84, self.n);
        r[0xA0..0xC0].copy_from_slice(self.zd);
        r[0xC0..0xE0].copy_from_slice(self.bd);
        let (a, b) = (sha3(&r[0x400..0x440]), sha3(&bmp));
        r[0xE0..0x100].copy_from_slice(&a);
        r[0x100..0x120].copy_from_slice(&b);
        let head = sha3(&r[..0x3E0]);
        r[0x3E0..0x400].copy_from_slice(&head);
        r
    }

    /// `naps_meta_300`/`301`/`302`/`304`. 24-byte rows (chunk, offset, size): the whole stored image,
    /// its new ranges by their place in the patch, and the same by their place in the image. `304`,
    /// 12-byte rows (chunk, first block, count): the base's blocks the target does not reuse.
    fn ranges(&self, inner: u32, base_inner: u32) -> [Vec<u8>; 4] {
        let rows = |v: &[[u64; 3]]| -> Vec<u8> {
            v.iter().flatten().flat_map(|w| w.to_le_bytes()).collect()
        };
        let all = [(0u64, 0, inner - 1), (0x3E9, inner - 1, inner)];
        let (mut added, mut placed, mut done) = (Vec::new(), Vec::new(), 0u64);
        for &(chunk, from, to) in &all {
            if let Some(first) = (from..to).find(|&i| self.origin[i as usize + 1] == NONE) {
                let size = u64::from(to - first) * B;
                added.push([chunk, done, size]);
                placed.push([chunk, u64::from(first) * B, size]);
                done += size;
            }
        }
        let whole = all.map(|(c, from, to)| [c, u64::from(from) * B, u64::from(to - from) * B]);
        let used: HashSet<u32> = (self.origin.iter().copied())
            .filter(|&o| o != NONE)
            .collect();
        let last = base_inner - 1;
        let mut gone = Vec::new();
        for (chunk, from, to) in [(0u32, 0, last), (0x3E9, last, base_inner)] {
            for (s, c) in runs((from..to).map(|i| !used.contains(&(i + 1)))) {
                gone.extend([chunk, from + s, c].iter().flat_map(|v| v.to_le_bytes()));
            }
        }
        [rows(&whole), rows(&added), rows(&placed), gone]
    }
}

/// Maximal runs `(start, count)` of true flags.
fn runs(flags: impl Iterator<Item = bool>) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    let mut prev = false;
    for (i, f) in flags.enumerate() {
        match (f, prev, out.last_mut()) {
            (true, true, Some(r)) => r.1 += 1,
            (true, _, _) => out.push((i as u32, 1)),
            _ => {}
        }
        prev = f;
    }
    out
}

/// The container entries the patch's target carries beyond a plain build.
pub fn cnt_extras(base: &PatchBase, t: &TargetFacts) -> Result<Vec<ExtraEntry>> {
    let tables = tables(base, t.fih, t.digests, t.playgo_chunk)?;
    let head = tables.origin_head();
    let entry = |id, name, data: &Vec<u8>| ExtraEntry {
        id,
        name,
        data: data.clone(),
        key_index: None,
    };
    Ok(vec![
        entry(ORIGIN_RLC, "origin-relocinfo.dat", &head),
        entry(TARGET_RLC, "target-relocinfo.dat", &head),
        entry(ORIGIN_PARAM, "origin-param.json", &base.param_json),
        entry(TARGET_PARAM, "target-param.json", &base.param_json),
    ])
}

pub struct Written {
    pub size: u64,
    /// Package blocks of the target.
    pub blocks: u64,
    /// Package blocks the patch holds (the FIH included).
    pub carried: u64,
}

/// A STORED zip's member by its file name.
fn member(pkg: &mut Pkg, si: &si::Si, name: &str) -> Result<Vec<u8>> {
    let m = (si.members.iter())
        .find(|m| m.name.rsplit('/').next() == Some(name))
        .ok_or_else(|| err(CORRUPT, format!("the target's SI zip has no {name}")))?;
    let mut buf = vec![0u8; m.size as usize];
    pkg.read_at(m.offset, &mut buf)?;
    Ok(buf)
}

/// The patch of `base` that makes `target` (a package of the same content id), to `out`; `time`
/// stamps the zip. Refuses a target whose container holds another origin RLC header than the one
/// computed here.
pub fn write(
    base: &PatchBase,
    target: &Path,
    out: &mut dyn Write,
    time: (i64, u32),
    cancel: &AtomicBool,
) -> Result<Written> {
    let file = File::open(target)?;
    let len = file.metadata()?.len();
    let mut pkg = Pkg::new(Box::new(file.try_clone()?), len);
    let h = pfs::header(&mut pkg)?;
    let cnt = pfs::container(&mut pkg, h.cnt_offset)?;
    if cnt.content_id != base.content_id {
        return Err(crate::lih::wrong_id(
            &target.display().to_string(),
            &cnt.content_id,
            &base.content_id,
        ));
    }
    let mut fih = vec![0u8; BLOCK as usize];
    pkg.read_at(0, &mut fih)?;
    let digests = image_digests(&mut pkg, &cnt, h.outer_blocks)?;
    let playgo = need(&mut pkg, &cnt, ids::PLAYGO_CHUNK, "playgo-chunk.dat")?;
    image_start(&crate::base_layout(target)?.reader, &fih)?;
    let t = tables(base, &fih, &digests, &playgo)?;
    let origin_rlc = t.origin_rlc();
    if entry(&mut pkg, &cnt, ORIGIN_RLC)?.is_none_or(|have| have != origin_rlc[..RLC_HEAD]) {
        return Err(err(
            CORRUPT,
            "the target's origin-relocinfo entry is missing or not the one this patch computes",
        ));
    }

    let mut zip_file = PkgFile::from_reader(Box::new(file), len);
    let si = si::read(&mut zip_file)?.ok_or_else(|| err(CORRUPT, "the target has no SI zip"))?;
    let cnt_at = (1 + u64::from(t.carried)) * B;
    let cnt_len = (si.zip_start.checked_sub(h.cnt_offset))
        .filter(|&l| l >= RLC_HEAD as u64 && h.cnt_offset >= h.pfs_offset + u64::from(t.n - 1) * B)
        .ok_or_else(|| err(CORRUPT, "the target's container does not end at its SI zip"))?;

    if t.carried < 2 {
        return Err(err(CORRUPT, "the patch carries no inner blocks"));
    }
    let [d300, d301, d302, d304] = t.ranges(le32(&fih, 0x90), le32(&base.fih, 0x90));
    let cid = &base.content_id;
    let mut members: Vec<(String, Vec<u8>)> = vec![
        ("common/etc/naps_meta_301.dat".into(), d301),
        ("common/etc/naps_meta_302.dat".into(), d302),
        ("common/etc/naps_meta_304.dat".into(), d304),
        ("common/etc/naps_meta_300.dat".into(), d300.clone()),
        ("common/etc/naps_meta_308.dat".into(), d300),
        (
            "common/etc/origin-playgo-chunk.dat".into(),
            base.playgo_chunk.clone(),
        ),
        ("common/etc/playgo-chunk.dat".into(), playgo),
        ("common/etc/relocinfoset.dat".into(), t.ris(&origin_rlc)),
        (
            "common/etc/target-playgo-chunk.dat".into(),
            base.playgo_chunk.clone(),
        ),
        (
            "common/gathered-relocinfo.dat".into(),
            t.rlc(1, &[(0x28, (cnt_at / B) as u32)], &t.gathered()),
        ),
        ("common/target-relocinfo.dat".into(), origin_rlc.clone()),
        (
            "common/update-relocinfo.dat".into(),
            t.rlc(
                2,
                &[(0x2C, 2), (0xC0, t.reused), (0xC4, t.carried)],
                &t.update(),
            ),
        ),
        ("common/origin-relocinfo.dat".into(), origin_rlc),
    ];
    // Members the target's own zip already holds.
    let cfg = format!("config/{cid}");
    for (dir, name) in [
        ("common/etc", "naps_meta_18.dat"),
        (cfg.as_str(), "playgo-chunk.crc"),
    ] {
        members.push((format!("{dir}/{name}"), member(&mut pkg, &si, name)?));
    }
    if let Some(s) = &base.scenario {
        for name in ["origin-playgo-scenario.json", "target-playgo-scenario.json"] {
            members.push((format!("config/{cid}/{name}"), s.clone()));
        }
    }
    if let Some(s) = entry(&mut pkg, &cnt, ids::PLAYGO_SCENARIO_JSON)? {
        members.push((format!("config/{cid}/playgo-scenario.json"), s));
    }
    members.sort_by(|a, b| a.0.cmp(&b.0));
    let zip = si_write::zip(&members, time);

    let total = cnt_at + cnt_len + zip.len() as u64;
    let mut head = vec![0u8; BLOCK as usize];
    head[..4].copy_from_slice(b"\x7FLIH");
    head[6] = 1;
    put32(&mut head, 0x10, B as u32);
    put32(&mut head, 0x14, (cnt_at / B) as u32);
    for (at, v) in [
        (0x18, total),
        (0x20, B),
        (0x28, B),
        (0x30, cnt_at),
        (0x38, cnt_len),
        (0x40, cnt_at + cnt_len),
        (0x48, zip.len() as u64),
    ] {
        put64(&mut head, at, v);
    }
    out.write_all(&head)?;
    out.write_all(&fih)?;
    let mut block = vec![0u8; BLOCK as usize];
    for (k, i) in (1..t.n as usize)
        .filter(|&i| t.origin[i] == NONE)
        .enumerate()
    {
        if k % 256 == 0 && cancel.load(Ordering::Relaxed) {
            return Err(ps5upload_fpkg::Error::Cancelled);
        }
        pkg.read_at(h.pfs_offset + (i as u64 - 1) * B, &mut block)?;
        out.write_all(&block)?;
    }
    let mut cnt_bytes = vec![0u8; cnt_len as usize];
    pkg.read_at(h.cnt_offset, &mut cnt_bytes)?;
    out.write_all(&cnt_bytes)?;
    out.write_all(&zip)?;
    Ok(Written {
        size: total,
        blocks: u64::from(t.n),
        carried: u64::from(t.carried),
    })
}
