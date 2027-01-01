//! Streaming reader for debug FPKG packages (`.pkg`): the package's game tree as a [`SourceTree`].
//!
//! A read maps mount bytes to Kraken blocks (up to 256 KiB, or raw for a flat image), their stored
//! bytes to 64 KiB outer blocks through the outer block map, each decrypted when native and checked
//! against `imagedigs`. Memory beyond small rings: 4 B per outer block, ~32 B per Kraken block.
//!
//! Errors are [`ps5upload_fpkg::Error::Format`] messages led by one of the prefixes below.

mod lih;
pub mod lih_write;
mod mount;
mod pfs;
mod protected;
mod tree;

use std::path::Path;

use ps5upload_fpkg::cnt::ids;
use ps5upload_fpkg::cnt_write::{PROTECTED, presentation};
use ps5upload_fpkg::crypto::{
    DEFAULT_PASSCODE, derive_ekpfs, derive_pfs_key, derive_xts_keys, sha3,
};
use ps5upload_fpkg::outer::{Dinode, OuterImage, parse_dinodes};
use ps5upload_fpkg::ps4_param;
use ps5upload_fpkg::ps4_pkg::Ps4Kind;
use ps5upload_fpkg::source::{SourceFile, SourceTree};
use ps5upload_fpkg::xts::Xts;
use ps5upload_fpkg::{BLOCK, Error, ReadSeek, Result, naps};

use crate::mount::Layout;
use crate::pfs::{Outer, OuterFile, Pkg};
use crate::tree::InnerFile;

pub const NOT_PS5: &str = "not a PS5 package";
/// The header's signed byte is not the debug `0x00`.
pub const RETAIL: &str = "retail package";
pub const WRONG_PASSCODE: &str = "wrong passcode";
/// A native image that does not decrypt although nothing says the passcode is wrong.
pub const NATIVE_UNDECODABLE: &str = "native-encrypted image this reader cannot decode";
pub const UNSUPPORTED_CODEC: &str = "unsupported codec";
/// Truncated, damaged, or structurally inconsistent.
pub const CORRUPT: &str = "corrupt package";
/// A base package that is not the one a patch was made from.
pub const WRONG_BASE: &str = "wrong base package";
/// A patch package's read of a block only the base game holds.
pub const IN_BASE: &str = "not in this patch";

/// The most [`SourceTree::read`] returns whole; larger files go through `read_range`.
pub const MAX_WHOLE_READ: u64 = 256 << 20;
/// The most one `read_range` call returns (short reads are allowed).
const MAX_RANGE: usize = 64 << 20;

pub(crate) fn err(kind: &str, msg: impl std::fmt::Display) -> Error {
    Error::Format(format!("{kind}: {msg}"))
}

/// `f` over `items` on every core, results in order.
// ponytail: threads spawned per call (a few per 4 MiB read); a pool if the spawns ever show up
pub(crate) fn par_map<T: Send, R: Send>(items: Vec<T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    if cores < 2 || items.len() < 2 {
        return items.into_iter().map(f).collect();
    }
    let per = items.len().div_ceil(cores);
    let mut shares: Vec<Vec<T>> = Vec::new();
    for (k, item) in items.into_iter().enumerate() {
        if k % per == 0 {
            shares.push(Vec::with_capacity(per));
        }
        shares.last_mut().unwrap().push(item);
    }
    let f = &f;
    std::thread::scope(|s| {
        let handles: Vec<_> = shares
            .into_iter()
            .map(|share| s.spawn(move || share.into_iter().map(f).collect::<Vec<R>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// The game's PlayGo tables in the container: game files only when the package kept the game's
/// own layout, else the builder's metadata.
const PLAYGO_TABLES: [(u32, &str); 4] = [
    (ids::PLAYGO_CHUNK, "sce_sys/playgo-chunk.dat"),
    (ids::PLAYGO_HASH_TABLE, "sce_sys/playgo-hash-table.dat"),
    (ids::PLAYGO_FICM, "sce_sys/playgo-ficm.dat"),
    (ids::PLAYGO_SCENARIO_JSON, "sce_sys/playgo-scenario.json"),
];

/// The container entries that carry a game file (presentation set, `param.json`, the protected
/// np files); the rest of a container is the package's own metadata.
fn container_paths() -> impl Iterator<Item = (u32, &'static str)> {
    [
        (ids::ICON0_PNG, "sce_sys/icon0.png"),
        (ids::ICON0_DDS, "sce_sys/icon0.dds"),
        (ids::PARAM_JSON, "sce_sys/param.json"),
    ]
    .into_iter()
    .chain(presentation().map(|(id, path, _)| (*id, *path)))
    .chain(PROTECTED.iter().map(|(id, path, _, _)| (*id, *path)))
}

/// Where container entry `e` is read from; a protected one is decrypted onto `held`. `None`
/// when that fails (left out, `facts` says why).
fn place_entry(
    pkg: &mut Pkg,
    cnt: &pfs::Container,
    e: &pfs::Entry,
    path: &str,
    passcode: &str,
    held: &mut Vec<Vec<u8>>,
    facts: &mut Vec<String>,
) -> Option<Where> {
    if e.flags1 & protected::FLAG == 0 {
        return Some(Where::Container(e.at));
    }
    match protected::plaintext(pkg, cnt, e, passcode) {
        Ok(bytes) => {
            held.push(bytes);
            Some(Where::Held(held.len() - 1))
        }
        Err(why) => {
            facts.push(format!("{path}: protected container entry left out: {why}"));
            None
        }
    }
}

enum Where {
    /// A mount offset (Kraken) or an on-disk one (flat).
    Inner(u64),
    /// An absolute package offset.
    Container(u64),
    /// `held[n]`, decrypted at open.
    Held(usize),
}

pub(crate) struct Reader {
    outer: Outer,
    image: OuterFile,
    layout: Layout,
}

impl Reader {
    /// Every outer block behind mount bytes `at..at + size` is in `present`.
    pub(crate) fn carried(&self, at: u64, size: u64, present: &lih::Facts) -> bool {
        let has = |r: std::ops::Range<u64>| self.image.outer_blocks(r).all(|b| present.has(b));
        match &self.layout {
            Layout::Kraken(k) => k.stored(at, size).all(has),
            Layout::Flat(_) => has(at..at + size),
        }
    }

    /// Exactly `buf.len()` bytes at `off`: of the mount (Kraken) or the stored image (flat,
    /// see [`flat_placements`]).
    pub(crate) fn mount(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        match &mut self.layout {
            Layout::Kraken(k) => k.read(&mut self.outer, &self.image, off, buf),
            Layout::Flat(_) => self.image.read(&mut self.outer, off, buf),
        }
    }
}

/// An opened package. Reads decode only the blocks a range touches.
pub struct FpkgSource {
    files: Vec<SourceFile>,
    /// Parallel to `files`.
    places: Vec<Where>,
    held: Vec<Vec<u8>>,
    empty_dirs: Vec<String>,
    conflicts: Vec<String>,
    details: Vec<String>,
    label: String,
    content_id: String,
    /// `None` for a licence-only package: no image, its two files are `held`.
    reader: Option<Reader>,
    patch: bool,
}

/// What `open_view` and [`base_layout`] share: the outer image opened, the inner layout parsed and
/// the inner tree walked.
pub(crate) struct Opened {
    h: pfs::Header,
    cnt: pfs::Container,
    reader: Reader,
    plaintext: bool,
    facts: Vec<String>,
    inner: tree::InnerTree,
    /// The descriptor blob, kept on request.
    blob: Option<Vec<u8>>,
}

fn open_layout(
    mut pkg: Pkg,
    passcode: &str,
    patch: Option<&lih::Facts>,
    keep_blob: bool,
) -> Result<Opened> {
    let h = pfs::header(&mut pkg)?;
    let cnt = pfs::container(&mut pkg, h.cnt_offset)?;
    let digests = cnt
        .entry(ids::IMAGE_DIGESTS)
        .ok_or_else(|| err(CORRUPT, "the container has no imagedigs entry"))?;
    if digests.size != h.outer_blocks * 32 {
        return Err(err(
            CORRUPT,
            format!(
                "imagedigs holds {} bytes for {} outer blocks",
                digests.size, h.outer_blocks
            ),
        ));
    }
    let len = pkg.len;
    let mut outer = Outer::new(pkg, &h, digests.at, None);

    // The superblock is stored plain in both modes; its digest is the header's.
    let sb_bytes = outer
        .try_load(h.sb_index)?
        .filter(|b| sha3(b) == h.game_digest)
        .ok_or_else(|| err(CORRUPT, "the outer superblock does not match its digests"))?;
    let sb = pfs::superblock(&sb_bytes)?;
    let mut facts = vec![
        format!("content id: {}", cnt.content_id),
        format!(
            "package: {len} bytes, debug, FIH format {}",
            h.format_version
        ),
    ];
    if let Some(p) = patch {
        facts.push(format!(
            "patch package (LIH): holds {} of the patched package's {} outer blocks",
            p.count(),
            p.outer_blocks
        ));
    }
    if sb.plaintext {
        facts.push("image mode: plaintext (PPRPLAIN-NOAUTH!), no passcode needed".into());
    } else {
        facts.push("image mode: native AES-XTS, keys from the passcode".into());
        outer.set_xts(Some(Xts::new(&derive_xts_keys(
            &derive_ekpfs(&cnt.content_id, passcode),
            &sb.seed,
        ))));
    }
    if sb.inode_table_block == h.sb_index {
        return Err(err(CORRUPT, "the outer inode table is the superblock"));
    }
    let table = match outer.try_load(sb.inode_table_block)? {
        Some(t) if sha3(&t) == sb.inode_table_digest => t,
        Some(_) => {
            return Err(err(
                CORRUPT,
                "the outer inode table does not match its record",
            ));
        }
        None if sb.plaintext => {
            return Err(err(
                CORRUPT,
                "the outer inode table does not match its digest",
            ));
        }
        None => return Err(native_failure(&mut outer, &cnt, passcode)?),
    };
    let nodes = parse_dinodes(&table, sb.dinode_count);
    let uroot = child(&mut outer, &nodes, 0, "uroot")?;
    let image_ino = child(&mut outer, &nodes, uroot, "pfs_image.dat")?;
    let naps_ino = child(&mut outer, &nodes, uroot, "naps_pkg_layout.dat")?;
    let image = OuterFile::map(&mut outer, &nodes[image_ino], "pfs_image.dat")?;
    // `Layout::parse` bounds what the descriptor's counts cost; this bounds the blob itself.
    if nodes[naps_ino].size > mount::MAX_OPEN {
        return Err(err(
            CORRUPT,
            format!(
                "the layout descriptor is {} bytes (at most {} read)",
                nodes[naps_ino].size,
                mount::MAX_OPEN
            ),
        ));
    }
    let naps_file = OuterFile::map(&mut outer, &nodes[naps_ino], "naps_pkg_layout.dat")?;
    let mut blob = vec![0u8; naps_file.size as usize];
    naps_file.read(&mut outer, 0, &mut blob)?;
    let kept = keep_blob.then(|| blob.clone());
    let layout = Layout::parse(blob, image.size)?;

    let meta_base = h.meta_base;
    let mount_size = match &layout {
        Layout::Kraken(k) => {
            facts.push(format!(
                "layout: Kraken, {} blocks ({} stored raw)",
                k.block_count(),
                k.raw_blocks()
            ));
            k.mount_size()
        }
        Layout::Flat(l) => {
            facts.push("layout: flat, stored".into());
            // From the metadata base on, a flat image is its own mount.
            if l.mount_size() > image.size {
                return Err(err(
                    CORRUPT,
                    format!(
                        "the flat image is {} bytes, short of its {}-byte mount",
                        image.size,
                        l.mount_size()
                    ),
                ));
            }
            l.mount_size()
        }
    };
    facts.push(format!(
        "sizes: outer image {} bytes, inner image {} bytes stored, mount {mount_size} bytes, metadata base {meta_base:#x}",
        h.outer_blocks * BLOCK,
        image.size
    ));

    let mut reader = Reader {
        outer,
        image,
        layout,
    };
    let mut inner = tree::walk(&mut reader, meta_base, mount_size, patch.is_some())?;
    if let Layout::Flat(l) = &reader.layout {
        flat_placements(&mut inner.files, l, meta_base)?;
    }
    Ok(Opened {
        plaintext: sb.plaintext,
        h,
        cnt,
        reader,
        facts,
        inner,
        blob: kept,
    })
}

/// The base of a patch build: its package opened without a passcode, the descriptor kept; refuses a patch.
pub(crate) fn base_layout(path: &Path) -> Result<Opened> {
    let file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let mut pkg = Pkg::new(Box::new(file), len);
    if lih::is_lih_at(&mut pkg)? {
        return Err(err(
            WRONG_BASE,
            format!("{} is itself a patch package", path.display()),
        ));
    }
    open_layout(pkg, DEFAULT_PASSCODE, None, true)
}

impl FpkgSource {
    /// Open `path` with `passcode` (the debug default when `None`).
    pub fn open(path: &Path, passcode: Option<&str>) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        let len = file.metadata()?.len();
        Self::from_reader(Box::new(file), len, path.display().to_string(), passcode)
    }

    /// [`FpkgSource::open`] over any seekable bytes of known length (a file, a view into one).
    pub fn from_reader(
        file: Box<dyn ReadSeek>,
        len: u64,
        label: impl Into<String>,
        passcode: Option<&str>,
    ) -> Result<Self> {
        Self::open_view(file, len, label.into(), passcode, None)
    }

    /// A patch package over its base: the whole updated game, the base's blocks SHA3-checked.
    pub fn open_patched(patch: &Path, base: &Path, passcode: Option<&str>) -> Result<Self> {
        let open = |p: &Path| -> Result<(Box<dyn ReadSeek>, u64)> {
            let f = std::fs::File::open(p)?;
            let len = f.metadata()?.len();
            Ok((Box::new(f), len))
        };
        let (file, len) = open(patch)?;
        let mut pkg = Pkg::new(file, len);
        if !lih::is_lih_at(&mut pkg)? {
            return Err(err(
                WRONG_BASE,
                format!("{} is not a patch package", patch.display()),
            ));
        }
        let at = lih::container_at(&mut pkg)?;
        let id = pfs::container(&mut pkg, at)?.content_id;
        let (bf, blen) = open(base)?;
        let base = lih::Base::open(bf, blen, base.display().to_string(), &id)?;
        Self::open_view(
            pkg.into_file(),
            len,
            patch.display().to_string(),
            passcode,
            Some(base),
        )
    }

    fn open_view(
        file: Box<dyn ReadSeek>,
        len: u64,
        label: String,
        passcode: Option<&str>,
        base: Option<lih::Base>,
    ) -> Result<Self> {
        let passcode = passcode.unwrap_or(DEFAULT_PASSCODE);
        let mut pkg = Pkg::new(file, len);
        if licence_only_at(&mut pkg)? {
            let mut file = ps5upload_fpkg::PkgFile::from_reader(pkg.into_file(), len);
            let lo = ps5upload_fpkg::licence_only::read(&mut file, passcode)?;
            // In path order, as `index` searches.
            let (files, held): (Vec<_>, Vec<_>) = ["sce_sys/icon0.png", "sce_sys/param.json"]
                .iter()
                .filter_map(|p| {
                    let bytes = lo.file(p)?.to_vec();
                    let file = SourceFile {
                        path: p.to_string(),
                        size: bytes.len() as u64,
                    };
                    Some((file, bytes))
                })
                .unzip();
            return Ok(Self {
                files,
                places: (0..held.len()).map(Where::Held).collect(),
                held,
                empty_dirs: Vec::new(),
                conflicts: Vec::new(),
                details: Vec::new(),
                label,
                content_id: lo.cnt.content_id,
                reader: None,
                patch: false,
            });
        }
        let patch = lih::is_lih_at(&mut pkg)?;
        let mut patch_facts = None;
        let patched = base.is_some();
        if patch {
            let (view, facts) = lih::View::open(pkg.into_file(), len, base)?;
            let len = view.len();
            pkg = Pkg::new(Box::new(view), len);
            patch_facts = Some(facts);
        }
        let Opened {
            cnt,
            mut reader,
            mut facts,
            mut inner,
            ..
        } = open_layout(pkg, passcode, patch_facts.as_ref(), false)?;
        let mut files: Vec<(SourceFile, Where)> = inner
            .files
            .into_iter()
            .map(|f| {
                (
                    SourceFile {
                        path: f.path,
                        size: f.size,
                    },
                    Where::Inner(f.logical),
                )
            })
            .collect();
        let mut empty_dirs = inner.empty_dirs;
        let dirs: std::collections::HashSet<String> = inner.dirs.into_iter().collect();

        // The container's copies of game files: added where the image has nothing; the image wins.
        let mut conflicts = Vec::new();
        let mut from_container = 0usize;
        let mut held: Vec<Vec<u8>> = Vec::new();
        // The own-layout flag of a game (additional content always has it), without the patch bit:
        // a patch and its target carry their base's flags over generated tables.
        let own_layout = cnt.content_type == 0x20 && cnt.content_flags & 0x0840_0000 == 0x0800_0000;
        let playgo = PLAYGO_TABLES.into_iter().filter(|_| own_layout);
        for (id, path) in container_paths().chain(playgo) {
            let Some(e) = cnt.entry(id) else { continue };
            // An empty slot is how the builder leaves an icon out.
            if e.size == 0 {
                continue;
            }
            if dirs.contains(path) {
                conflicts.push(format!(
                    "{path}: the container carries a file where the image has a directory; the image wins"
                ));
                continue;
            }
            // A file of the image where the entry needs a directory (`sce_sys` itself a file).
            let blocked = path
                .match_indices('/')
                .map(|(at, _)| &path[..at])
                .find(|dir| files.iter().any(|(f, _)| f.path == *dir));
            if let Some(dir) = blocked {
                conflicts.push(format!(
                    "{path}: the image has a file at {dir}, where the container's entry needs a directory; the image wins"
                ));
                continue;
            }
            if let Some((f, _)) = files.iter().find(|(f, _)| f.path == path) {
                if f.size != e.size {
                    conflicts.push(format!(
                        "{path}: the image holds {} bytes, the container {}; the image wins",
                        f.size, e.size
                    ));
                }
                continue;
            }
            // Without the protected np files trophies don't register from a converted copy.
            let Some(place) = place_entry(
                &mut reader.outer.pkg,
                &cnt,
                &e,
                path,
                passcode,
                &mut held,
                &mut facts,
            ) else {
                continue;
            };
            empty_dirs.retain(|d| !path.starts_with(&format!("{d}/")));
            files.push((
                SourceFile {
                    path: path.to_string(),
                    size: e.size,
                },
                place,
            ));
            from_container += 1;
        }
        // A patch lists only the files it carries whole: the rest read the base game's blocks.
        if let Some(p) = &patch_facts {
            let mut partial = Vec::new();
            files.retain(|(f, at)| {
                let whole = match at {
                    Where::Container(_) | Where::Held(_) => true,
                    Where::Inner(at) => reader.carried(*at, f.size, p),
                };
                if !whole {
                    partial.push(f.path.clone());
                }
                whole
            });
            partial.sort();
            inner.in_base.sort();
            facts.push(format!(
                "patch: {} files carried whole; left out: {} files partly the base game's{}, {} \
                 entries the base game lists{}",
                files.len(),
                partial.len(),
                first_ten(&partial),
                inner.in_base.len(),
                first_ten(&inner.in_base)
            ));
        }
        files.sort_by(|a, b| a.0.path.cmp(&b.0.path));
        empty_dirs.sort();
        facts.push(format!(
            "files: {} ({from_container} from the container only), {} empty directories, {} conflicts",
            files.len(),
            empty_dirs.len(),
            conflicts.len()
        ));
        let (files, places) = files.into_iter().unzip();
        Ok(Self {
            files,
            places,
            held,
            empty_dirs,
            conflicts,
            details: facts,
            label,
            content_id: cnt.content_id,
            reader: Some(reader),
            // With its base the whole game is listed: nothing is left out.
            patch: patch && !patched,
        })
    }

    /// A patch package (`\x7FLIH`): only the files it carries whole are listed.
    pub fn is_patch(&self) -> bool {
        self.patch
    }

    /// Format facts for `inspect`, one per line.
    pub fn details(&self) -> Vec<String> {
        self.details.clone()
    }

    /// Unlists the PlayGo tables read from the container: a build rewrites them, so a job's
    /// verify has no source bytes to hold them to.
    pub fn drop_playgo_tables(&mut self) {
        for i in (0..self.files.len()).rev() {
            if matches!(self.places[i], Where::Container(_))
                && PLAYGO_TABLES.iter().any(|(_, p)| *p == self.files[i].path)
            {
                self.files.remove(i);
                self.places.remove(i);
            }
        }
    }

    /// Paths image and container disagree on; the image's copy is served.
    pub fn conflicts(&self) -> &[String] {
        &self.conflicts
    }

    fn index(&self, path: &str) -> Result<usize> {
        self.files
            .binary_search_by(|f| f.path.as_str().cmp(path))
            .map_err(|_| Error::Format(format!("{path} is not in {}", self.label)))
    }
}

/// `path` starts with a patch package's magic (`\x7FLIH`); `false` when it can't be read.
pub fn is_patch(path: &Path) -> bool {
    use std::io::Read;
    let mut magic = [0u8; 4];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_ok_and(|()| lih::is_lih(&magic))
}

/// What a package says from its header and container alone (a few KiB; the image is never opened).
#[derive(Debug, Clone)]
pub struct Peek {
    /// A patch package: a `\x7FLIH` one, whose container is the patched package's, or a PS4
    /// update, which says so in its own container.
    pub patch: bool,
    pub content_id: String,
    /// `0x20`/`0x26` a game, `0x21` additional content; a PS4 package's are `0x1A`..`0x1E`.
    pub content_type: u32,
    /// A PS4 package (a bare `\x7FCNT` at offset 0): what its header and `param.sfo` say it is.
    pub ps4_kind: Option<Ps4Kind>,
    /// A PS4 package's `param.sfo` version; a PS5 one carries its version in `param.json`.
    pub version: Option<String>,
    /// The plaintext `param.json`, when at most `max_param` bytes. A PS4 package has none, so
    /// its titles are read into one (`ps4_param::param_json`) - but only when its `param.sfo`
    /// names a title, since that function would otherwise invent "Unknown Game".
    pub param_json: Option<Vec<u8>>,
    pub icon0_size: Option<u64>,
}

/// A PS4 package's `param.sfo`, the one container entry its title and version come from.
const PARAM_SFO: u32 = 0x1000;

/// [`Peek`] at the package `path`.
pub fn peek(path: &Path, max_param: u64) -> Result<Peek> {
    let file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let mut pkg = Pkg::new(Box::new(file), len);
    let patch = lih::is_lih_at(&mut pkg)?;
    // A PS4 package is a bare container, read here as the PS5 one's is: the same header and
    // entry table (`param.sfo` where a PS5 package has `param.json`), its image never opened.
    if !patch && is_ps4(&mut pkg)? {
        return peek_ps4(&mut pkg, max_param);
    }
    let cnt_offset = if patch {
        lih::container_at(&mut pkg)?
    } else if licence_only_at(&mut pkg)? {
        0
    } else {
        pfs::header(&mut pkg)?.cnt_offset
    };
    let cnt = pfs::container(&mut pkg, cnt_offset)?;
    // As the merge reads them: an empty slot or a protected (encrypted) entry is no file.
    let plain = |id| {
        cnt.entry(id)
            .filter(|e| e.size > 0 && e.flags1 & protected::FLAG == 0)
    };
    let param_json = match plain(ids::PARAM_JSON).filter(|e| e.size <= max_param) {
        Some(e) => {
            let mut bytes = vec![0u8; e.size as usize];
            pkg.read_at(e.at, &mut bytes)?;
            Some(bytes)
        }
        None => None,
    };
    Ok(Peek {
        patch,
        content_type: cnt.content_type,
        ps4_kind: None,
        version: None,
        icon0_size: plain(ids::ICON0_PNG).map(|e| e.size),
        content_id: cnt.content_id,
        param_json,
    })
}

/// The entitlement key of an additional-content PS5 package: `license.info` (0x0401, protected)
/// carries it at 0x30 when its type (0x40, big-endian) is 33. `None` for anything else or on any
/// read problem.
pub fn entitlement_key(path: &Path) -> Option<[u8; 16]> {
    let file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let mut pkg = Pkg::new(Box::new(file), len);
    if lih::is_lih_at(&mut pkg).ok()? || is_ps4(&mut pkg).ok()? {
        return None;
    }
    let cnt_offset = match licence_only_at(&mut pkg).ok()? {
        true => 0,
        false => pfs::header(&mut pkg).ok()?.cnt_offset,
    };
    let cnt = pfs::container(&mut pkg, cnt_offset).ok()?;
    let e = cnt
        .entry(0x0401)
        .filter(|e| (0x48..=0x10000).contains(&e.size))?;
    let info = if e.flags1 & protected::FLAG == 0 {
        let mut b = vec![0u8; e.size as usize];
        pkg.read_at(e.at, &mut b).ok()?;
        b
    } else {
        protected::plaintext(&mut pkg, &cnt, &e, DEFAULT_PASSCODE).ok()?
    };
    // 34 in a licence-only package, which has a 1 ahead of it.
    matches!(info.get(0x44..0x48)?, [0, 0, 0, 33 | 34])
        .then(|| info[0x30..0x40].try_into().unwrap())
}

/// A PS5 licence-only package: a bare container like a PS4 package's, of content type 0x22.
fn licence_only_at(pkg: &mut Pkg) -> Result<bool> {
    let mut head = [0u8; 0x78];
    if pkg.len < 0x78 {
        return Ok(false);
    }
    pkg.read_at(0, &mut head)?;
    Ok(ps5upload_fpkg::licence_only::is_licence_only(&head))
}

/// The package starts with a PS4 package's magic.
fn is_ps4(pkg: &mut Pkg) -> Result<bool> {
    let mut magic = [0u8; 4];
    pkg.read_at(0, &mut magic)?;
    Ok(&magic == b"\x7FCNT" && !licence_only_at(pkg)?)
}

/// [`Peek`] at a PS4 package: its container's header, its `param.sfo`, and the kind the two
/// name together (`ps5upload_pkg::kind::classify`, the rules `ps4_pkg` reads them by).
fn peek_ps4(pkg: &mut Pkg, max_param: u64) -> Result<Peek> {
    let cnt = pfs::container(pkg, 0)?;
    let entry = (cnt.entry(PARAM_SFO))
        .filter(|e| e.size > 0 && e.size <= max_param && e.flags1 & protected::FLAG == 0);
    let mut sfo = vec![0u8; entry.map_or(0, |e| e.size as usize)];
    if let Some(e) = entry {
        pkg.read_at(e.at, &mut sfo)?;
    }
    let params = ps5upload_pkg::sfo_params(&sfo).unwrap_or_default();
    let text = |key| ps5upload_fpkg::ps4_pkg::sfo_text(&params, key);
    let category = text("CATEGORY").unwrap_or_default();
    let kind = match ps5upload_pkg::kind::classify(cnt.content_type, cnt.content_flags, &category).0
    {
        ps5upload_pkg::kind::Kind::Base => Ps4Kind::Game,
        ps5upload_pkg::kind::Kind::Patch => Ps4Kind::Patch,
        ps5upload_pkg::kind::Kind::Dlc => Ps4Kind::Addon,
    };
    let title_id = text("TITLE_ID")
        .unwrap_or_else(|| ps5upload_pkg::kind::title_id_of_content_id(&cnt.content_id));
    let titled = text("TITLE").is_some() || text("TITLE_01").is_some();
    let param_json = titled.then(|| ps4_param::param_json(&params, &title_id).into_bytes());
    Ok(Peek {
        patch: kind == Ps4Kind::Patch,
        content_type: cnt.content_type,
        ps4_kind: Some(kind),
        version: text("APP_VER").or_else(|| text("VERSION")),
        icon0_size: (cnt.entry(ids::ICON0_PNG))
            .filter(|e| e.size > 0 && e.flags1 & protected::FLAG == 0)
            .map(|e| e.size),
        content_id: cnt.content_id,
        param_json,
    })
}

impl SourceTree for FpkgSource {
    fn files(&self) -> &[SourceFile] {
        &self.files
    }

    fn read(&mut self, path: &str) -> Result<Vec<u8>> {
        let size = self.files[self.index(path)?].size;
        if size > MAX_WHOLE_READ {
            return Err(Error::Format(format!(
                "{path} is {size} bytes, over the {MAX_WHOLE_READ} read whole; read it by range"
            )));
        }
        let mut out = Vec::with_capacity(size as usize);
        while (out.len() as u64) < size {
            let chunk = self.read_range(path, out.len() as u64, MAX_RANGE)?;
            if chunk.is_empty() {
                break;
            }
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }

    fn read_range(&mut self, path: &str, offset: u64, len: usize) -> Result<Vec<u8>> {
        let i = self.index(path)?;
        let size = self.files[i].size;
        if offset >= size {
            return Ok(Vec::new());
        }
        let n = (size - offset).min(len.min(MAX_RANGE) as u64) as usize;
        let mut buf = vec![0u8; n];
        let no_image = || err(CORRUPT, "a licence-only package has no image");
        match self.places[i] {
            Where::Inner(at) => {
                let reader = self.reader.as_mut().ok_or_else(no_image)?;
                reader.mount(at + offset, &mut buf)?
            }
            Where::Container(at) => {
                let reader = self.reader.as_mut().ok_or_else(no_image)?;
                reader.outer.pkg.read_at(at + offset, &mut buf)?
            }
            Where::Held(h) => {
                let from = offset as usize;
                buf.copy_from_slice(&self.held[h][from..from + n]);
            }
        }
        Ok(buf)
    }

    fn empty_dirs(&self) -> &[String] {
        &self.empty_dirs
    }

    fn describe(&self) -> String {
        format!("fpkg {} ({})", self.label, self.content_id)
    }
}

/// ` (a, b, … and N more)`; empty for none.
fn first_ten(items: &[String]) -> String {
    match items.len() {
        0 => String::new(),
        n if n <= 10 => format!(" ({})", items.join(", ")),
        n => format!(" ({} and {} more)", items[..10].join(", "), n - 10),
    }
}

/// Why a native image's inode table did not decrypt, by the entry-keys slot's check of key 1.
fn native_failure(outer: &mut Outer, cnt: &pfs::Container, passcode: &str) -> Result<Error> {
    let key = derive_pfs_key(&cnt.content_id, passcode, 1);
    let check = protected::key_check(&mut outer.pkg, cnt, &key, 1)?;
    Ok(match check {
        Some(false) => err(
            WRONG_PASSCODE,
            "the container's key check fails for this passcode",
        ),
        Some(true) => err(
            NATIVE_UNDECODABLE,
            "the passcode passes the container's key check, but the outer blocks do not \
             decrypt with the keys it derives",
        ),
        None => err(
            NATIVE_UNDECODABLE,
            "the outer blocks do not decrypt with this passcode, and the container has no key \
             check to tell a wrong passcode from another key scheme",
        ),
    })
}

/// The inode `name` names in directory dinode `dir` of the outer image.
fn child(outer: &mut Outer, nodes: &[Dinode], dir: usize, name: &str) -> Result<usize> {
    let node = nodes
        .get(dir)
        .ok_or_else(|| err(CORRUPT, format!("outer dinode {dir} is missing")))?;
    let block = outer.block(u64::from(node.direct[0].block))?;
    OuterImage::parse_dirents(block, node.size)
        .into_iter()
        .find(|d| d.name == name)
        .map(|d| d.ino as usize)
        .filter(|&ino| ino < nodes.len())
        .ok_or_else(|| err(CORRUPT, format!("the outer image has no {name}")))
}

/// A flat image stores each file at its own 64 KiB boundary in afid order; the descriptor doesn't
/// say where, so placements are re-derived as the planner lays them out and checked against the
/// descriptor's file starts, data end and metadata base. Rewrites each `logical` to on-disk.
fn flat_placements(files: &mut [InnerFile], layout: &naps::Layout, meta_base: u64) -> Result<()> {
    let n = files.len();
    let refuse = |why: &str| {
        Err(err(
            CORRUPT,
            format!("a flat image whose file placement cannot be derived: {why}"),
        ))
    };
    let fidx = &layout.fidx;
    if fidx.len() != n + 3 {
        return refuse("the descriptor's file count differs from the tree's");
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| files[i].afid);
    let mut on_disk = 0u64;
    for (k, &i) in order.iter().enumerate() {
        if files[i].afid != k as i32 || fidx[k].0 != files[i].logical {
            return refuse("the afids do not match the descriptor's file starts");
        }
        files[i].logical = on_disk;
        match on_disk
            .checked_add(files[i].size)
            .and_then(|e| e.checked_next_multiple_of(BLOCK))
        {
            Some(next) if next <= meta_base => on_disk = next,
            _ => return refuse("the files run past the metadata base"),
        }
    }
    if fidx[n].0 != on_disk || fidx[n + 1].0 != meta_base {
        return refuse("the data end or metadata base differs from the descriptor's");
    }
    Ok(())
}
