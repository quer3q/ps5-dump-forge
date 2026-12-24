//! A game's unsigned PS5 or PS4 executables (plain ELF, `e_type` `0xFE00`/`0xFE10`/`0xFE18`) served as
//! fake-signed SELFs: the console's loader refuses a plain ELF, so such a game never starts.
//! Byte for byte ampr-emu-ng's `tools/make_fself.py --ptype fake` (paid `0x3100000000000002`, ptype 1): header, entry pairs per segment, ELF and program headers, ex-info (ELF SHA-256), zero NPDRM, meta, footer, signature, the segments, `PT_SCE_VERSION`.

use std::collections::{HashMap, HashSet};

use ps5upload_fpkg::source::{SourceFile, SourceTree};
use sha2::{Digest, Sha256};

use crate::sdk::{ELF, MAX_EXECUTABLES, is_executable, le};

/// Older PS4 games' `eboot.bin`.
const ET_SCE_EXEC: u16 = 0xFE00;
const ET_SCE_EXEC_ASLR: u16 = 0xFE10;
const ET_SCE_DYNAMIC: u16 = 0xFE18;
const PT_LOAD: u32 = 1;
const PT_SCE_DYNLIBDATA: u32 = 0x6100_0000;
const PT_SCE_RELRO: u32 = 0x6100_0010;
const PT_SCE_COMMENT: u32 = 0x6FFF_FF00;
const PT_SCE_VERSION: u32 = 0x6FFF_FF01;
/// The segments a SELF carries; every other program header lies inside one of them.
const COPIED: [u32; 4] = [PT_LOAD, PT_SCE_RELRO, PT_SCE_DYNLIBDATA, PT_SCE_COMMENT];
const PHDR: usize = 0x38;
/// A data entry's block, as the script signs it (one zero digest per block).
const BLOCK: u64 = 0x4000;
/// The ELF is hashed in reads of this size.
const CHUNK: usize = 8 << 20;
/// The first read of an executable: its header and, as built, its program headers.
const HEAD: u64 = 0x4000;
/// make_fself's defaults: program authority id and program type (fake).
const PAID: u64 = 0x3100_0000_0000_0002;
const PTYPE_FAKE: u64 = 1;

/// ps5-app-dumper's `decrypted/<path>` beside the game's `<path>`: the unsigned original of a file it signed in place, loaded by nothing (#131).
pub(crate) fn dumper_copies(files: &[SourceFile]) -> HashSet<String> {
    let paths: HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let copy = |p: &&&str| {
        p.split_once('/').is_some_and(|(top, rest)| {
            top.eq_ignore_ascii_case("decrypted") && paths.contains(rest)
        })
    };
    paths.iter().filter(copy).map(|p| p.to_string()).collect()
}

/// The executables (by extension) that are unsigned ELFs, in `files()` order (`fakelib*/` included, a dumper's copies not).
/// ponytail: at most `MAX_EXECUTABLES` are found (a game has a few dozen).
pub(crate) fn unsigned(tree: &mut dyn SourceTree) -> Vec<String> {
    let copies = dumper_copies(tree.files());
    let paths: Vec<String> = tree
        .files()
        .iter()
        .filter(|f| f.size >= 0x40 && executable(&f.path) && !copies.contains(&f.path))
        .map(|f| f.path.clone())
        .collect();
    let mut found = Vec::new();
    for path in paths {
        if found.len() >= MAX_EXECUTABLES {
            break;
        }
        if tree
            .read_range(&path, 0, 0x12)
            .is_ok_and(|h| is_unsigned(&h))
        {
            found.push(path);
        }
    }
    found
}

/// `sdk::is_executable`, a `.bin` only when named `eboot*` or at the game root (issue #103: `tllr-boot.bin`).
/// ponytail: `.bin` files in folders aren't opened (a solid archive would decode to the last one); an executable `.bin` there under another name isn't seen.
pub(crate) fn executable(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let bin = name
        .rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("bin"));
    is_executable(path)
        && (!bin
            || !path.contains('/')
            || name
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("eboot")))
}

/// A second executable at the game root (`tllr-boot.bin`): the console starts it from disk, so no pack may hold it (issue #103).
pub(crate) fn root_launcher(tree: &mut dyn SourceTree, path: &str) -> bool {
    // ELF, PS4 SELF, PS5 SELF.
    const MAGIC: [[u8; 4]; 3] = [ELF, [0x4F, 0x15, 0x3D, 0x1D], [0x54, 0x14, 0xF5, 0xEE]];
    !path.contains('/')
        && path
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("bin"))
        && tree
            .read_range(path, 0, 4)
            .is_ok_and(|h| MAGIC.iter().any(|m| h == m))
}

fn is_unsigned(head: &[u8]) -> bool {
    let kind = le::<2>(head, 0x10).map(u16::from_le_bytes);
    le::<4>(head, 0) == Some(ELF)
        && matches!(kind, Some(ET_SCE_EXEC | ET_SCE_EXEC_ASLR | ET_SCE_DYNAMIC))
}

fn align16(x: u64) -> Option<u64> {
    Some(x.checked_add(15)? & !15)
}

/// One executable's SELF: `head` holds bytes `0..head.len()`, `copies` the ELF ranges after it, zeros elsewhere.
struct Plan {
    elf_size: u64,
    size: u64,
    head: Vec<u8>,
    /// The ex-info digest's place in `head`, filled on the first read that touches it.
    digest_at: usize,
    digest_done: bool,
    /// (SELF offset, ELF offset, length).
    copies: Vec<(u64, u64, u64)>,
}

/// The SELF of the ELF at `path` (`elf_size` bytes), from its headers only.
fn plan(tree: &mut dyn SourceTree, path: &str, elf_size: u64) -> Result<Plan, String> {
    let err = |e: ps5upload_fpkg::Error| e.to_string();
    // Header and program headers in one read: a second read would make a remote source fetch a read-ahead window.
    let first = tree
        .read_range(path, 0, elf_size.min(HEAD) as usize)
        .map_err(err)?;
    let h = &first[..first.len().min(0x40)];
    let u16_at = |b: &[u8], at| le::<2>(b, at).map(u16::from_le_bytes);
    let u32_at = |b: &[u8], at| le::<4>(b, at).map(u32::from_le_bytes);
    let u64_at = |b: &[u8], at| le::<8>(b, at).map(u64::from_le_bytes);
    if h.len() < 0x40 || !is_unsigned(h) {
        return Err("not a whole PS5 or PS4 ELF header".into());
    }
    // make_fself's own refusals.
    if h[4] != 2 || h[5] != 1 {
        return Err("not a 64-bit little-endian ELF".into());
    }
    if u16_at(h, 0x12) != Some(0x3E) || u32_at(h, 0x14) != Some(1) {
        return Err("not an x86-64 ELF version 1".into());
    }
    let shentsize = u16_at(h, 0x3A).unwrap_or(1);
    if u16_at(h, 0x36) != Some(PHDR as u16) || !(shentsize == 0 || shentsize == 0x40) {
        return Err("unsupported header entry size".into());
    }
    let too_big = || "headers too large for a SELF".to_string();
    let phoff = u64_at(h, 0x20).unwrap_or(0);
    let ehsize = u64::from(u16_at(h, 0x34).unwrap_or(0));
    let phnum = usize::from(u16_at(h, 0x38).unwrap_or(0));
    let end = phoff.saturating_add((phnum * PHDR) as u64);
    let table = if phnum == 0 {
        Vec::new()
    } else if end <= first.len() as u64 {
        first[phoff as usize..end as usize].to_vec()
    } else {
        tree.read_range(path, phoff, phnum * PHDR).map_err(err)?
    };
    if table.len() != phnum * PHDR {
        return Err("program headers past the end of the file".into());
    }
    // (index, type, offset, file size) per program header.
    let phdrs: Vec<(usize, u32, u64, u64)> = (0..phnum)
        .map(|i| {
            let at = i * PHDR;
            let kind = u32_at(&table, at).unwrap_or(0);
            let off = u64_at(&table, at + 8).unwrap_or(0);
            (i, kind, off, u64_at(&table, at + 0x20).unwrap_or(0))
        })
        .collect();
    let copied: Vec<_> = phdrs.iter().filter(|p| COPIED.contains(&p.1)).collect();
    let version = phdrs.iter().rfind(|p| p.1 == PT_SCE_VERSION);
    for p in copied.iter().copied().chain(version) {
        if p.3 > 0 && p.2.checked_add(p.3).is_none_or(|end| end > elf_size) {
            return Err(format!("segment {} runs past the end of the file", p.0));
        }
    }
    let n = copied.len() * 2;
    let span = (phoff
        .checked_add((phnum * PHDR) as u64)
        .ok_or_else(too_big)?)
    .max(ehsize);
    let elf_at = 0x20 + 0x20 * n;
    let elf_hs = align16(span).ok_or_else(too_big)?;
    let header_size = elf_hs
        .checked_add(elf_at as u64 + 0x40 + 0x30)
        .filter(|&s| s <= 0xFFFF)
        .ok_or_else(too_big)? as usize;
    let meta_size = 0x50 * n + 0x50 + 0x100;
    if n > 0xFFFF || meta_size > 0xFFFF {
        return Err(too_big());
    }
    let elf_hs = elf_hs as usize;
    let mut head = vec![0u8; header_size + meta_size];
    let mut put = |at: usize, bytes: &[u8]| head[at..at + bytes.len()].copy_from_slice(bytes);

    // Entries: a meta entry of zero digests, then the segment's bytes, each 16-aligned.
    let mut offset = (header_size + meta_size) as u64;
    let mut copies = Vec::new();
    for (k, p) in copied.iter().enumerate().map(|(j, p)| (2 * j, p)) {
        let digests = p.3.div_ceil(BLOCK) * 0x20;
        let meta = (1 << 2) | (1 << 16) | (((k + 1) as u64) << 20);
        let data = (1 << 2) | (1 << 11) | (2 << 12) | ((p.0 as u64) << 20);
        let entry =
            |props: u64, at: u64, len: u64| [props, at, len, len].map(u64::to_le_bytes).concat();
        put(0x20 + 0x20 * k, &entry(meta, offset, digests));
        offset = align16(offset + digests).ok_or_else(too_big)?;
        put(0x20 + 0x20 * (k + 1), &entry(data, offset, p.3));
        copies.push((offset, p.2, p.3));
        offset = offset
            .checked_add(p.3)
            .and_then(align16)
            .ok_or_else(too_big)?;
    }
    let file_size = offset;
    // Common and extended header.
    put(0, &[0x4F, 0x15, 0x3D, 0x1D, 0x00, 0x01, 0x01, 0x12]);
    put(8, &0x101u32.to_le_bytes());
    put(0xC, &(header_size as u16).to_le_bytes());
    put(0xE, &(meta_size as u16).to_le_bytes());
    put(0x10, &file_size.to_le_bytes());
    put(0x18, &(n as u16).to_le_bytes());
    put(0x1A, &0x22u16.to_le_bytes());
    // The ELF header as the script saves it: e_ident[6] is e_version, [9..15] zero,
    // e_shnum 0 (section headers ignored); then each program header at its offset.
    let mut ehdr = h[..0x40].to_vec();
    ehdr[6] = 1;
    ehdr[9..15].fill(0);
    ehdr[0x3C..0x3E].fill(0);
    put(elf_at, &ehdr);
    for i in 0..phnum {
        put(
            elf_at + phoff as usize + i * PHDR,
            &table[i * PHDR..(i + 1) * PHDR],
        );
    }
    // Ex-info (digest later), NPDRM block type 3; meta blocks, footer, signature.
    let info = elf_at + elf_hs;
    put(
        info,
        &[PAID, PTYPE_FAKE, 0, 0].map(u64::to_le_bytes).concat(),
    );
    put(info + 0x40, &3u16.to_le_bytes());
    let footer = info + 0x70 + 0x50 * n;
    put(footer + 48, &0x10000u32.to_le_bytes());

    let mut size = file_size;
    if let Some(v) = version {
        copies.push((file_size, v.2, v.3));
        size = file_size.checked_add(v.3).ok_or_else(too_big)?;
    }
    Ok(Plan {
        elf_size,
        size,
        head,
        digest_at: info + 0x20,
        digest_done: false,
        copies,
    })
}

/// A tree whose unsigned executables read as fake-signed SELFs at their SELF sizes; every other file as it is.
pub(crate) struct Signed {
    inner: Box<dyn SourceTree>,
    files: Vec<SourceFile>,
    plans: HashMap<String, Plan>,
    /// `ampr_emu.index` with the signed files at their SELF sizes, when it lists any (the runtime answers `/app0` lookups from it).
    index: Option<Vec<u8>>,
    /// How many of its records were resized.
    pub(crate) resized: usize,
}

/// A path index this big is not read (as `lz4::index_state`'s cap).
const MAX_INDEX: u64 = 64 << 20;

/// `ampr_emu.index` with each signed file's record at its SELF size (a plain u64 at +8, no checksum) and the count; `None` when it lists none.
fn resized_index(
    inner: &mut dyn SourceTree,
    plans: &HashMap<String, Plan>,
) -> Option<(Vec<u8>, usize)> {
    use ps5_dump_forge_lz4::format::{IDX_HEADER, IDX_RECORD};
    let size = inner
        .files()
        .iter()
        .find(|f| f.path == ps5_dump_forge_lz4::INDEX)?
        .size;
    if plans.is_empty() || size > MAX_INDEX {
        return None;
    }
    let mut bytes = exact(inner, ps5_dump_forge_lz4::INDEX, 0, size as usize).ok()?;
    let index = ps5_dump_forge_lz4::index::read_index(&bytes).ok()?;
    let mut resized = 0;
    for (i, (path, old)) in index.records.iter().enumerate() {
        // The runtime folds ASCII case.
        let plan = plans
            .iter()
            .find(|(p, _)| p.eq_ignore_ascii_case(path))
            .map(|(_, plan)| plan);
        if let Some(plan) = plan.filter(|p| p.elf_size == *old) {
            let at = IDX_HEADER + i * IDX_RECORD + 8;
            bytes[at..at + 8].copy_from_slice(&plan.size.to_le_bytes());
            resized += 1;
        }
    }
    (resized > 0).then_some((bytes, resized))
}

impl Signed {
    /// The tree, the paths it signs, and `(path, why)` for each unsigned executable served unchanged.
    pub(crate) fn new(
        mut inner: Box<dyn SourceTree>,
    ) -> (Self, Vec<String>, Vec<(String, String)>) {
        let sizes: HashMap<String, u64> = inner
            .files()
            .iter()
            .map(|f| (f.path.clone(), f.size))
            .collect();
        let mut plans = HashMap::new();
        let mut refused = Vec::new();
        for path in unsigned(inner.as_mut()) {
            match plan(inner.as_mut(), &path, sizes[&path]) {
                Ok(p) => {
                    plans.insert(path, p);
                }
                Err(why) => refused.push((path, why)),
            }
        }
        let files: Vec<SourceFile> = inner
            .files()
            .iter()
            .map(|f| SourceFile {
                path: f.path.clone(),
                size: plans.get(&f.path).map_or(f.size, |p| p.size),
            })
            .collect();
        let signed = files
            .iter()
            .filter(|f| plans.contains_key(&f.path))
            .map(|f| f.path.clone())
            .collect();
        let (index, resized) = match resized_index(inner.as_mut(), &plans) {
            Some((bytes, n)) => (Some(bytes), n),
            None => (None, 0),
        };
        let tree = Self {
            inner,
            files,
            plans,
            index,
            resized,
        };
        (tree, signed, refused)
    }
}

/// Exactly `len` bytes of `path` at `at`: a shorter read means the file changed.
fn exact(
    tree: &mut dyn SourceTree,
    path: &str,
    at: u64,
    len: usize,
) -> ps5upload_fpkg::Result<Vec<u8>> {
    let bytes = tree.read_range(path, at, len)?;
    if bytes.len() != len {
        return Err(ps5upload_fpkg::Error::Format(format!(
            "{path} changed while it was signed"
        )));
    }
    Ok(bytes)
}

/// SHA-256 of the whole ELF, for the ex-info.
/// ponytail: the ELF is read twice, for this digest in front of its segments.
fn digest(tree: &mut dyn SourceTree, path: &str, size: u64) -> ps5upload_fpkg::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    let mut at = 0;
    while at < size {
        let len = (size - at).min(CHUNK as u64) as usize;
        hash.update(exact(tree, path, at, len)?);
        at += len as u64;
    }
    Ok(hash.finalize().into())
}

impl SourceTree for Signed {
    fn files(&self) -> &[SourceFile] {
        &self.files
    }

    fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
        if let Some(bytes) = self
            .index
            .as_ref()
            .filter(|_| path == ps5_dump_forge_lz4::INDEX)
        {
            return Ok(bytes.clone());
        }
        match self.plans.get(path) {
            Some(p) => {
                let size = usize::try_from(p.size).unwrap_or(usize::MAX);
                self.read_range(path, 0, size)
            }
            None => self.inner.read(path),
        }
    }

    fn read_range(
        &mut self,
        path: &str,
        offset: u64,
        len: usize,
    ) -> ps5upload_fpkg::Result<Vec<u8>> {
        let Self {
            inner,
            plans,
            index,
            ..
        } = self;
        if let Some(bytes) = index.as_ref().filter(|_| path == ps5_dump_forge_lz4::INDEX) {
            let start = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(bytes.len());
            return Ok(bytes[start..start.saturating_add(len).min(bytes.len())].to_vec());
        }
        let Some(p) = plans.get_mut(path) else {
            return inner.read_range(path, offset, len);
        };
        let start = offset.min(p.size);
        let end = start.saturating_add(len as u64).min(p.size);
        let mut out = vec![0u8; (end - start) as usize];
        let head = p.head.len() as u64;
        if start < head {
            let digest_at = p.digest_at as u64;
            if !p.digest_done && start < digest_at + 32 && digest_at < end {
                let d = digest(inner.as_mut(), path, p.elf_size)?;
                p.head[p.digest_at..p.digest_at + 32].copy_from_slice(&d);
                p.digest_done = true;
            }
            let to = end.min(head);
            out[..(to - start) as usize].copy_from_slice(&p.head[start as usize..to as usize]);
        }
        for &(at, from, n) in &p.copies {
            let (s, e) = (start.max(at), end.min(at + n));
            if s < e {
                let bytes = exact(inner.as_mut(), path, from + (s - at), (e - s) as usize)?;
                out[(s - start) as usize..(e - start) as usize].copy_from_slice(&bytes);
            }
        }
        Ok(out)
    }

    fn empty_dirs(&self) -> &[String] {
        self.inner.empty_dirs()
    }

    fn describe(&self) -> String {
        self.inner.describe()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::sdk::tests::Files;
    use crate::sdk::{PROCESS_PARAM_MAGIC, PT_SCE_PROCPARAM, highest_sdk, ps5_sdk};

    const SDK: u32 = 0x0450_0031;

    /// An eboot-like ELF: a PT_LOAD of 0x4321 bytes holding the process param, a RELRO,
    /// a PT_DYNAMIC (no entry), a PT_SCE_VERSION, section headers left at the end.
    pub(crate) fn elf(kind: u16) -> Vec<u8> {
        let mut f: Vec<u8> = (0..0x58C0u32).map(|i| (i * 7 + 3) as u8).collect();
        let mut put = |at: usize, b: &[u8]| f[at..at + b.len()].copy_from_slice(b);
        put(0, &ELF);
        put(
            4,
            &[2, 1, 1, 9, 0, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0x55],
        );
        put(0x10, &kind.to_le_bytes());
        put(0x12, &0x3Eu16.to_le_bytes());
        put(0x14, &1u32.to_le_bytes());
        put(0x18, &0x1234u64.to_le_bytes()); // e_entry
        put(0x20, &0x40u64.to_le_bytes()); // e_phoff
        put(0x28, &0x5800u64.to_le_bytes()); // e_shoff
        put(0x30, &0u32.to_le_bytes());
        for (at, v) in [
            (0x34, 0x40u16),
            (0x36, 0x38),
            (0x38, 5),
            (0x3A, 0x40),
            (0x3C, 3),
            (0x3E, 2),
        ] {
            put(at, &v.to_le_bytes());
        }
        let phdrs: [(u32, u64, u64); 5] = [
            (PT_LOAD, 0x1000, 0x4321),
            (PT_SCE_PROCPARAM, 0x1200, 0x40),
            (PT_SCE_RELRO, 0x5400, 0x123),
            (0x2, 0x5600, 0x80), // PT_DYNAMIC
            (PT_SCE_VERSION, 0x5700, 0x25),
        ];
        for (i, (t, off, size)) in phdrs.into_iter().enumerate() {
            let at = 0x40 + i * PHDR;
            put(at, &t.to_le_bytes());
            put(at + 4, &4u32.to_le_bytes()); // p_flags
            put(at + 8, &off.to_le_bytes());
            put(at + 0x10, &(0x10_0000 + off).to_le_bytes()); // p_vaddr
            put(at + 0x18, &(0x10_0000 + off).to_le_bytes()); // p_paddr
            put(at + 0x20, &size.to_le_bytes());
            put(at + 0x28, &(size + 0x100).to_le_bytes()); // p_memsz
            put(at + 0x30, &0x4000u64.to_le_bytes()); // p_align
        }
        put(0x1200, &PROCESS_PARAM_MAGIC.to_le_bytes());
        put(0x120C, &SDK.to_le_bytes());
        f
    }

    fn signed() -> Signed {
        let files = Files::new(vec![("eboot.bin", elf(ET_SCE_EXEC_ASLR))]);
        let (tree, signed, refused) = Signed::new(Box::new(files));
        assert_eq!((signed, refused), (vec!["eboot.bin".to_string()], vec![]));
        tree
    }

    #[test]
    fn a_root_launcher_is_never_packed() {
        let ps4_self = vec![0x4F, 0x15, 0x3D, 0x1D, 0];
        let mut tree = Files::new(vec![
            ("tllr-boot.bin", ps4_self.clone()),
            ("raw.BIN", elf(ET_SCE_EXEC_ASLR)),
            ("root.bin", vec![1; 16]),
            ("data/x.bin", ps4_self),
        ]);
        for (path, keep) in [
            ("tllr-boot.bin", true),
            ("raw.BIN", true),
            ("root.bin", false),
            ("data/x.bin", false),
        ] {
            assert_eq!(root_launcher(&mut tree, path), keep, "{path}");
        }
    }

    #[test]
    fn signs_as_make_fself_does() {
        // `make_fself.py --ptype fake` (ampr-emu-ng 0.3.0) on `elf(ET_SCE_EXEC_ASLR)`.
        const LEN: usize = 18917;
        const BLAKE3: &str = "d3539ca69b63349fc50f624471f88bf7e6ad91dbaa7deb57b02202931f60eb1b";
        let mut tree = signed();
        assert_eq!(tree.files()[0].size, LEN as u64);
        let whole = tree.read("eboot.bin").unwrap();
        assert_eq!(
            (whole.len(), blake3::hash(&whole).to_hex().to_string()),
            (LEN, BLAKE3.into())
        );
        // Windows across the digest, head/zeros/segment, segment/pad/meta/RELRO and the end.
        for (at, len) in [
            (0x230, 7),
            (0x4F0, 0x60),
            (0x4860, 0x40),
            (0x49B0, 0x100),
            (LEN + 5, 9),
        ] {
            let mut fresh = signed();
            let got = fresh.read_range("eboot.bin", at as u64, len).unwrap();
            let want = &whole[at.min(LEN)..(at + len).min(LEN)];
            assert_eq!(got, want, "window {at:#x}+{len:#x}");
        }
    }

    #[test]
    fn signed_keeps_its_sdk() {
        let mut plain = Files::new(vec![("eboot.bin", elf(ET_SCE_EXEC_ASLR))]);
        assert_eq!(ps5_sdk(&mut plain, "eboot.bin"), Some(SDK));
        let mut tree = signed();
        assert_eq!(ps5_sdk(&mut tree, "eboot.bin"), Some(SDK));
        assert_eq!(highest_sdk(&mut tree), Some(SDK));
    }

    #[test]
    fn finds_only_unsigned_executables() {
        let self_bytes = signed().read("eboot.bin").unwrap();
        let mut tree = Files::new(vec![
            ("eboot.bin", elf(ET_SCE_EXEC_ASLR)),
            ("tllr-boot.bin", elf(ET_SCE_EXEC_ASLR)),
            ("sce_module/libfoo.prx", self_bytes),
            ("fakelib/libSceFoo.sprx", elf(ET_SCE_DYNAMIC)),
            ("data/blob.bin", vec![7; 0x100]),
            ("data/elf.dat", elf(ET_SCE_DYNAMIC)),
            // A data `.bin` isn't opened, whatever it holds.
            ("data/level.bin", elf(ET_SCE_DYNAMIC)),
        ]);
        assert_eq!(
            unsigned(&mut tree),
            ["eboot.bin", "tllr-boot.bin", "fakelib/libSceFoo.sprx"]
        );
    }

    #[test]
    fn the_path_index_lists_the_signed_sizes() {
        let elf = elf(ET_SCE_EXEC_ASLR);
        let self_size = signed().files()[0].size;
        let records = |eboot: u64| {
            vec![
                ("EBOOT.BIN".to_string(), eboot),
                ("data/a.bin".to_string(), 5),
            ]
        };
        let index = ps5upload_fpkg::ampr_index::build(&records(elf.len() as u64), 7).unwrap();
        let tree = Files::new(vec![
            ("eboot.bin", elf),
            ("data/a.bin", vec![1; 5]),
            (ps5_dump_forge_lz4::INDEX, index.clone()),
        ]);
        let (mut tree, _, _) = Signed::new(Box::new(tree));
        assert_eq!(tree.resized, 1);
        let served = tree.read(ps5_dump_forge_lz4::INDEX).unwrap();
        assert_eq!(served.len(), index.len());
        let read = ps5_dump_forge_lz4::index::read_index(&served).unwrap();
        let mut want = records(self_size);
        want.sort();
        let mut got = read.records;
        got.sort();
        assert_eq!(got, want);
        assert_eq!(
            tree.read_range(ps5_dump_forge_lz4::INDEX, 3, 9).unwrap(),
            served[3..12]
        );
    }
}
