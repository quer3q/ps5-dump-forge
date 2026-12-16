//! Patch packages (`\x7FLIH`): a delta of a whole package, served as that package.
//!
//! Layout (measured on PPSA23566 01.006; no public spec): a 64 KiB little-endian header, the file's
//! length at `0x18`, `{offset, size}` pairs for the patched package's FIH block (`0x20`), its CNT
//! (`0x30`) and a stored zip of PlayGo/relocation tables (`0x40`). Between FIH and CNT sit the
//! changed outer blocks, each placed by its SHA3 in `imagedigs`; any other block is the base game's
//! ([`crate::IN_BASE`]).
// ponytail: blocks placed by digest, so every open reads and hashes the whole patch once,
// uncancellable (472 MB: 0.2 s here; a 30 GB one takes minutes over USB); decoding the zip's
// relocation tables would place them without reading them

use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Seek, SeekFrom};

use ps5upload_fpkg::crypto::sha3;
use ps5upload_fpkg::{BLOCK, ReadSeek, Result};

use crate::pfs::{Pkg, le64};
use crate::{CORRUPT, IN_BASE, WRONG_BASE, err};

pub(crate) const MAGIC: &[u8; 4] = b"\x7FLIH";
const FIH_LEN: u64 = 0x100;
const CNT_HEADER: usize = 0x1000;
const CNT_ENTRY_LEN: usize = 0x20;
const MAX_CNT_ENTRIES: usize = 4096;
const IMAGE_DIGESTS: u32 = 0x040A;
const DIGEST_CHUNK: usize = 1 << 20;
/// Stored blocks read and hashed at once (16 MiB).
const HASH_BATCH: usize = 256;

pub(crate) struct Facts {
    /// The outer blocks the patch itself carries (a block of zeros it stores once may stand for many);
    /// `None` with a base: every outer block is present (the patch's or the base's).
    pub present: Option<HashSet<u64>>,
    pub outer_blocks: u64,
}

impl Facts {
    pub fn has(&self, block: u64) -> bool {
        (self.present.as_ref()).is_none_or(|p| p.contains(&block))
    }

    pub fn count(&self) -> u64 {
        (self.present.as_ref()).map_or(self.outer_blocks, |p| p.len() as u64)
    }
}

/// No more blocks than a `u32` index holds (`u32::MAX` itself marks "none").
fn block_count(blocks: u64, what: &str) -> Result<()> {
    match blocks < u64::from(u32::MAX) {
        true => Ok(()),
        false => Err(err(
            CORRUPT,
            format!("{what} has {blocks} outer blocks, more than this reader handles"),
        )),
    }
}

/// The patched package, as bytes: FIH at 0, the outer image at `pfs_offset`, CNT at `cnt_offset`.
pub(crate) struct View {
    pkg: Pkg,
    /// Offsets in the patch: `fih_at`, `cnt_at`.
    fih_at: u64,
    pfs_offset: u64,
    pfs_size: u64,
    cnt_offset: u64,
    cnt_at: u64,
    cnt_size: u64,
    /// Outer block index → its offset in the patch.
    blocks: HashMap<u64, u64>,
    /// With a base, by outer block: the base block index holding it (`u32::MAX`: the patch's own).
    from_base: Vec<u32>,
    base: Option<Base>,
    /// The base block last read: its index and bytes.
    cached: Option<(u64, Vec<u8>)>,
    len: u64,
    pos: u64,
}

/// The package a patch was made from: its blocks by SHA3.
pub(crate) struct Base {
    pkg: Pkg,
    label: String,
    content_id: String,
    pfs_offset: u64,
    /// SHA3 of each outer block, in block order.
    digests: Vec<[u8; 32]>,
    /// Block indexes sorted by digest (about 36 bytes per 64 KiB block).
    order: Vec<u32>,
}

impl Base {
    /// The base block with this SHA3, if any.
    fn find(&self, want: &[u8; 32]) -> Option<u32> {
        let at = self
            .order
            .binary_search_by(|&i| self.digests[i as usize].cmp(want))
            .ok()?;
        Some(self.order[at])
    }

    /// Opens the base of the patch whose content ID is `patch_id`, refusing another package
    /// before its digest table is read.
    pub fn open(file: Box<dyn ReadSeek>, len: u64, label: String, patch_id: &str) -> Result<Self> {
        let mut pkg = Pkg::new(file, len);
        if is_lih_at(&mut pkg)? {
            return Err(err(
                WRONG_BASE,
                format!("{label} is itself a patch package"),
            ));
        }
        let h = crate::pfs::header(&mut pkg)?;
        block_count(h.outer_blocks, &label)?;
        let cnt = crate::pfs::container(&mut pkg, h.cnt_offset)?;
        if cnt.content_id != patch_id {
            return Err(wrong_id(&label, &cnt.content_id, patch_id));
        }
        let digests = cnt
            .entry(crate::ids::IMAGE_DIGESTS)
            .filter(|d| d.size == h.outer_blocks * 32)
            .ok_or_else(|| {
                err(
                    CORRUPT,
                    format!("{label}: imagedigs does not fit its blocks"),
                )
            })?;
        if digests.at.checked_add(digests.size).is_none_or(|e| e > len) {
            return Err(err(
                CORRUPT,
                format!("{label}: imagedigs lies outside the file"),
            ));
        }
        let mut list: Vec<[u8; 32]> = Vec::with_capacity(h.outer_blocks as usize);
        each_digest(&mut pkg, digests.at, h.outer_blocks, |d| list.push(d))?;
        let mut order: Vec<u32> = (0..list.len() as u32).collect();
        order.sort_unstable_by_key(|&i| list[i as usize]);
        Ok(Self {
            pkg,
            label,
            content_id: cnt.content_id,
            pfs_offset: h.pfs_offset,
            digests: list,
            order,
        })
    }
}

pub(crate) fn is_lih(head: &[u8]) -> bool {
    head.starts_with(MAGIC)
}

/// The package starts with a patch's magic (a file under 4 bytes does not).
pub(crate) fn is_lih_at(pkg: &mut Pkg) -> Result<bool> {
    let mut magic = [0u8; 4];
    if pkg.len >= 4 {
        pkg.read_at(0, &mut magic)?;
    }
    Ok(is_lih(&magic))
}

pub(crate) fn wrong_id(label: &str, base_id: &str, patch_id: &str) -> crate::Error {
    err(
        WRONG_BASE,
        format!("{label} is {base_id}, the patch is for {patch_id}"),
    )
}

/// `count` digests of `imagedigs` at `at`, each reversed to SHA3 order, to `f` in block order.
pub(crate) fn each_digest(
    pkg: &mut Pkg,
    at: u64,
    count: u64,
    mut f: impl FnMut([u8; 32]),
) -> Result<()> {
    let mut chunk = vec![0u8; DIGEST_CHUNK];
    let mut done = 0u64;
    while done < count {
        let n = ((count - done) * 32).min(DIGEST_CHUNK as u64) as usize;
        pkg.read_at(at + done * 32, &mut chunk[..n])?;
        for d in chunk[..n].as_chunks::<32>().0 {
            let mut d = *d;
            d.reverse();
            f(d);
            done += 1;
        }
    }
    Ok(())
}

/// The patched package's container offset in the patch, from its header alone.
pub(crate) fn container_at(pkg: &mut Pkg) -> Result<u64> {
    if pkg.len < BLOCK {
        return Err(err(CORRUPT, "the patch header is truncated"));
    }
    let mut head = [0u8; 0x40];
    pkg.read_at(0, &mut head)?;
    let (off, size) = (le64(&head, 0x30), le64(&head, 0x38));
    if off < BLOCK || off.checked_add(size).is_none_or(|e| e > pkg.len) {
        return Err(err(
            CORRUPT,
            format!("the patch's container ({size} bytes at {off:#x}) is outside the file"),
        ));
    }
    Ok(off)
}

impl View {
    pub fn open(file: Box<dyn ReadSeek>, len: u64, base: Option<Base>) -> Result<(Self, Facts)> {
        let mut pkg = Pkg::new(file, len);
        let mut head = vec![0u8; BLOCK as usize];
        if len < BLOCK {
            return Err(err(CORRUPT, "the patch header is truncated"));
        }
        pkg.read_at(0, &mut head)?;
        if le64(&head, 0x18) != len {
            return Err(err(
                CORRUPT,
                format!(
                    "the patch header says {} bytes, the file has {len} (truncated?)",
                    le64(&head, 0x18)
                ),
            ));
        }
        let pair = |at: usize, what: &str| -> Result<(u64, u64)> {
            let (off, size) = (le64(&head, at), le64(&head, at + 8));
            if off < BLOCK || off.checked_add(size).is_none_or(|e| e > len) {
                return Err(err(
                    CORRUPT,
                    format!("the patch's {what} ({size} bytes at {off:#x}) is outside the file"),
                ));
            }
            Ok((off, size))
        };
        let (fih_at, fih_len) = pair(0x20, "package header")?;
        let (cnt_at, cnt_size) = pair(0x30, "container")?;
        if fih_len != BLOCK || !fih_at.is_multiple_of(BLOCK) || !cnt_at.is_multiple_of(BLOCK) {
            return Err(err(CORRUPT, "the patch's regions are not whole blocks"));
        }
        let data = fih_at + BLOCK..cnt_at;
        if data.is_empty() {
            return Err(err(CORRUPT, "the patch holds no outer blocks"));
        }

        let mut fih = vec![0u8; FIH_LEN as usize];
        pkg.read_at(fih_at, &mut fih)?;
        if &fih[0..4] != b"\x7FFIH" {
            return Err(err(CORRUPT, "the patch carries no \\x7FFIH package header"));
        }
        let parsed = ps5upload_fpkg::fih::parse(&fih)?;
        let (pfs_offset, pfs_size, cnt_offset) =
            (parsed.pfs_offset, parsed.pfs_size, parsed.cnt_offset);
        let outer_blocks = pfs_size / BLOCK;
        block_count(outer_blocks, "the patched package")?;
        let image_end = pfs_offset.checked_add(pfs_size);
        let cnt_end = cnt_offset.checked_add(cnt_size);
        let (Some(image_end), Some(cnt_end)) = (image_end, cnt_end) else {
            return Err(err(CORRUPT, "the patched package's regions overflow"));
        };
        let apart = image_end <= cnt_offset || cnt_end <= pfs_offset;
        if pfs_offset < BLOCK || cnt_offset < BLOCK || pfs_size == 0 || !apart {
            return Err(err(
                CORRUPT,
                format!(
                    "the patched package's layout (image {pfs_size:#x} at {pfs_offset:#x}, \
                     container at {cnt_offset:#x}) is not one this reader knows"
                ),
            ));
        }

        if let Some(b) = &base {
            let id = crate::pfs::container(&mut pkg, cnt_at)?.content_id;
            if id != b.content_id {
                return Err(wrong_id(&b.label, &b.content_id, &id));
            }
        }
        let digests = image_digests(&mut pkg, cnt_at, cnt_size)?;
        if digests.1 != outer_blocks * 32 {
            return Err(err(
                CORRUPT,
                format!(
                    "imagedigs holds {} bytes for {outer_blocks} outer blocks",
                    digests.1
                ),
            ));
        }

        // A digest `imagedigs` lists more than once (a block of zeros) serves each of its blocks.
        // ponytail: two maps of ~50 B per stored block (40 MB for a 50 GB patch)
        let offsets: Vec<u64> = data.step_by(BLOCK as usize).collect();
        let mut stored: HashMap<[u8; 32], u64> = HashMap::new();
        for batch in offsets.chunks(HASH_BATCH) {
            let mut raw = Vec::with_capacity(batch.len());
            for &off in batch {
                let mut b = vec![0u8; BLOCK as usize];
                pkg.read_at(off, &mut b)?;
                raw.push((off, b));
            }
            stored.extend(crate::par_map(raw, |(off, b)| (sha3(&b), off)));
        }
        let mut blocks = HashMap::new();
        let mut from_base = Vec::new();
        let mut found = 0u64;
        let mut missing = 0u64;
        let mut index = 0u64;
        each_digest(&mut pkg, digests.0, outer_blocks, |want| {
            let mut at = u32::MAX;
            if let Some(&off) = stored.get(&want) {
                blocks.insert(index, off);
            } else if let Some(b) = &base {
                match b.find(&want) {
                    Some(i) => {
                        at = i;
                        found += 1;
                    }
                    None => missing += 1,
                }
            }
            if base.is_some() {
                from_base.push(at);
            }
            index += 1;
        })?;
        // Identical stored blocks share one digest (and one offset): count digests, not blocks.
        let placed: HashSet<u64> = blocks.values().copied().collect();
        if placed.len() != stored.len() {
            return Err(err(
                CORRUPT,
                format!(
                    "{} of the patch's {} distinct blocks match no outer block of the package it \
                     patches",
                    stored.len() - placed.len(),
                    stored.len()
                ),
            ));
        }
        if let (Some(b), true) = (&base, missing > 0) {
            return Err(err(
                WRONG_BASE,
                format!(
                    "{} is not the package this patch was made from: {missing} of {} blocks it \
                     needs are not in it",
                    b.label,
                    missing + found
                ),
            ));
        }
        let facts = Facts {
            present: base.is_none().then(|| blocks.keys().copied().collect()),
            outer_blocks,
        };
        Ok((
            Self {
                pkg,
                fih_at,
                pfs_offset,
                pfs_size,
                cnt_offset,
                cnt_at,
                cnt_size,
                blocks,
                from_base,
                base,
                cached: None,
                len: image_end.max(cnt_end),
                pos: 0,
            },
            facts,
        ))
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    /// `pos` in the patch, and how many bytes from there are contiguous.
    fn locate(&self, pos: u64) -> io::Result<(u64, u64)> {
        if pos < BLOCK {
            return Ok((self.fih_at + pos, BLOCK - pos));
        }
        if pos >= self.pfs_offset && pos < self.pfs_offset + self.pfs_size {
            let rel = pos - self.pfs_offset;
            let index = rel / BLOCK;
            let within = rel % BLOCK;
            return match self.blocks.get(&index) {
                Some(&off) => Ok((off + within, BLOCK - within)),
                None => Err(io::Error::other(format!(
                    "{IN_BASE}: outer block {index} is the base game's; this patch holds only \
                     the blocks it changed"
                ))),
            };
        }
        if pos >= self.cnt_offset && pos < self.cnt_offset + self.cnt_size {
            let rel = pos - self.cnt_offset;
            return Ok((self.cnt_at + rel, self.cnt_size - rel));
        }
        Err(io::Error::other(format!(
            "{CORRUPT}: offset {pos:#x} is outside the patched package"
        )))
    }
}

impl View {
    /// A read inside a block the base holds (SHA3-checked), or `None`.
    fn read_base(&mut self, buf: &mut [u8]) -> io::Result<Option<usize>> {
        let (Some(base), Some(rel)) = (self.base.as_mut(), self.pos.checked_sub(self.pfs_offset))
        else {
            return Ok(None);
        };
        let index = rel / BLOCK;
        let Some(&at) = self
            .from_base
            .get(index as usize)
            .filter(|&&a| a != u32::MAX && rel < self.pfs_size)
        else {
            return Ok(None);
        };
        let (off, want) = (
            base.pfs_offset + u64::from(at) * BLOCK,
            base.digests[at as usize],
        );
        if self.cached.as_ref().is_none_or(|c| c.0 != index) {
            let mut b = (self.cached.take()).map_or_else(|| vec![0u8; BLOCK as usize], |c| c.1);
            base.pkg
                .read_at(off, &mut b)
                .map_err(|e| io::Error::other(e.to_string()))?;
            if sha3(&b) != want {
                return Err(io::Error::other(format!(
                    "{CORRUPT}: {} block {index} does not match its digest",
                    base.label
                )));
            }
            self.cached = Some((index, b));
        }
        let within = (rel % BLOCK) as usize;
        let n = buf.len().min(BLOCK as usize - within);
        buf[..n].copy_from_slice(&self.cached.as_ref().unwrap().1[within..within + n]);
        self.pos += n as u64;
        Ok(Some(n))
    }
}

impl Read for View {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len || buf.is_empty() {
            return Ok(0);
        }
        if let Some(n) = self.read_base(buf)? {
            return Ok(n);
        }
        let (at, run) = self.locate(self.pos)?;
        let n = (buf.len() as u64).min(run) as usize;
        self.pkg
            .read_at(at, &mut buf[..n])
            .map_err(|e| io::Error::other(e.to_string()))?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for View {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let pos = match to {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
        };
        self.pos = pos.ok_or_else(|| io::Error::other("seek out of range"))?;
        Ok(self.pos)
    }
}

/// `imagedigs`: its offset in the patch and its size.
fn image_digests(pkg: &mut Pkg, cnt_at: u64, cnt_size: u64) -> Result<(u64, u64)> {
    let mut head = vec![0u8; CNT_HEADER];
    pkg.read_at(cnt_at, &mut head)?;
    if &head[0..4] != b"\x7FCNT" {
        return Err(err(CORRUPT, "the patch's container has no \\x7FCNT magic"));
    }
    let be32 = |b: &[u8], at: usize| u32::from_be_bytes(b[at..at + 4].try_into().unwrap());
    let count = be32(&head, 0x10) as usize;
    let table = u64::from(be32(&head, 0x18));
    if count > MAX_CNT_ENTRIES {
        return Err(err(
            CORRUPT,
            format!("the container claims {count} entries"),
        ));
    }
    let mut rows = vec![0u8; count * CNT_ENTRY_LEN];
    pkg.read_at(cnt_at + table, &mut rows)?;
    for row in rows.as_chunks::<CNT_ENTRY_LEN>().0 {
        if be32(row, 0) == IMAGE_DIGESTS {
            let (off, size) = (u64::from(be32(row, 16)), u64::from(be32(row, 20)));
            if off + size > cnt_size {
                return Err(err(CORRUPT, "imagedigs runs past the patch's container"));
            }
            return Ok((cnt_at + off, size));
        }
    }
    Err(err(CORRUPT, "the patch's container has no imagedigs entry"))
}
