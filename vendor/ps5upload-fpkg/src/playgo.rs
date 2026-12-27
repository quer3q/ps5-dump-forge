//! The PlayGo tables: `playgo-chunk.dat`, `playgo-hash-table.dat` and `playgo-ficm.dat`.
//!
//! Measured on a Publishing Tools package with 64 chunks (Spider-Man 2, built by the
//! sdk-fpkg279 kit) and on the single-chunk packages that install:
//!
//! - **Chunks are equal slices of the data.** The mount image from its start to the end of
//!   the game files is cut into `n` slices on 64 KiB boundaries, the first `units % n` of them
//!   one unit longer; chunk `k` owns slice `k`. The rest of the image up to the container
//!   (the file system's own metadata, which a mount needs first) is one more mchunk, owned by
//!   chunk 0.
//! - **The hash table is a flat-path table of the image's files.** One entry per file (no
//!   directories): its [`flt::hash_path`], sorted. The single-chunk writer used to carry five
//!   constants here, which turned out to be path hashes from the sample packages.
//! - **The file map follows the hash table.** One `u16` chunk id per entry, in the same
//!   sorted order: the chunk holding the start of that file's data.
//!
//! `playgo-chunk.dat` is `plgx` version `0x1000` in the layout LibOrbisPkg documents for the
//! PS4, with two PS5 differences: the mchunk count is the byte at `0x20`, and a chunk's
//! mchunk list is `u32` entries. Every table is 16-byte aligned.
//!
//! A game package carries a placeholder file per chunk past 0 (see [`placeholders`]); with
//! those after the game's data, the tables take the official layout instead of the slices
//! ([`placeholder_shape`]).

use crate::flt;
use crate::{format_err, Result, BLOCK};

/// The single-chunk count: an app package's, and the floor a caller names to keep that shape.
pub const DEFAULT_CHUNKS: u16 = 1;
/// A request's chunk count that leaves it to the build: a game package then declares at least
/// [`GAME_MIN_CHUNKS`] (see [`chunks_for_request`]). What [`crate::build::BuildRequest::new`]
/// sets unless `PS5UPLOAD_FPKG_CHUNKS` names a count.
pub const AUTO_CHUNKS: u16 = 0;
/// The fewest chunks a game package declares when nothing names a count of its own.
///
/// A package with only chunk 0 answers a question about any other chunk with 0x80B2000C
/// (measured on FW 13.60), and games with no chunk table of their own still ask. Uncharted:
/// Legacy of Thieves (PPSA05684, no `playgo-chunk.dat`, not an Unreal game) stayed on a black
/// screen after its intro with one chunk, and played from the same dump with 100 chunks and a
/// placeholder in each (#1122, FW 12.40). 100 is what the official layout declares for a game
/// that carries no chunk layout of its own. A game's own table or Unreal pak chunks can ask for
/// more (up to [`MAX_CHUNKS`]).
pub const GAME_MIN_CHUNKS: u16 = 100;

/// The size of a chunk's placeholder file: 1 MiB of zeros.
pub const PLACEHOLDER_LEN: u64 = 1 << 20;
const LANGUAGE_DIR: &str = "playgo-languages/";
const CHUNK_DIR: &str = "playgo-chunks/";

/// The placeholder files of a package with `chunk_count` chunks whose game supports
/// `languages` (in [`crate::cnt_write::SCENARIO_LANGUAGES`] order): one per chunk past 0, in
/// chunk order. The console treats a chunk with no data as not installed, so each gets 1 MiB of
/// zeros of its own. Chunk `k` of the first `languages.len()` is that language's
/// (`playgo-languages/NN-xx-XX.bin`, its chunk record naming that language), every other one
/// `playgo-chunks/NNN.bin`, as in the official layout.
pub fn placeholders(chunk_count: u16, languages: &[&str]) -> Vec<String> {
    (1..chunk_count as usize)
        .map(|k| match languages.get(k - 1) {
            Some(lang) => format!("{LANGUAGE_DIR}{k:02}-{lang}.bin"),
            None => format!("{CHUNK_DIR}{k:03}.bin"),
        })
        .collect()
}

/// Whether `path` is named as a chunk placeholder (see [`placeholders`]).
pub fn is_placeholder(path: &str) -> bool {
    placeholder_chunk(path).is_some()
}

/// The chunk a placeholder belongs to.
pub fn placeholder_index(path: &str) -> Option<u16> {
    placeholder_chunk(path).map(|(k, _)| k)
}

/// The chunk a placeholder belongs to, and its language if it has one.
fn placeholder_chunk(path: &str) -> Option<(u16, Option<&str>)> {
    if let Some(name) = path.strip_prefix(LANGUAGE_DIR) {
        let (k, lang) = name.strip_suffix(".bin")?.split_once('-')?;
        if k.len() != 2 || !k.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return Some((k.parse().ok()?, Some(lang)));
    }
    let stem = path.strip_prefix(CHUNK_DIR)?.strip_suffix(".bin")?;
    if stem.len() != 3 || !stem.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((stem.parse().ok()?, None))
}

/// A language's bit in a PlayGo language mask (see [`language_mask`]); 0 for an unknown code.
fn language_bit(lang: &str) -> u64 {
    crate::cnt_write::SCENARIO_LANGUAGES
        .iter()
        .position(|l| *l == lang)
        .map_or(0, |i| 1u64 << (63 - i))
}

/// The chunk count a build uses: [`chunks_for_game`] with `requested` as the floor, and
/// [`GAME_MIN_CHUNKS`] as the floor when `requested` is [`AUTO_CHUNKS`]. A count named (an
/// app's [`DEFAULT_CHUNKS`], or `PS5UPLOAD_FPKG_CHUNKS=1` to go back to the single-chunk
/// shape) is still raised by what the game's own table or pak chunks ask for.
pub fn chunks_for_request<'a>(
    requested: u16,
    own_chunk_dat: &[u8],
    paths: impl IntoIterator<Item = &'a str>,
) -> u16 {
    let floor = match requested {
        AUTO_CHUNKS => GAME_MIN_CHUNKS,
        n => n,
    };
    chunks_for_game(floor, own_chunk_dat, paths)
}
/// The most chunks the format's scenario table and the SDK allow.
pub const MAX_CHUNKS: u16 = 255;

/// The three tables, and the map the install manifest repeats.
#[derive(Debug, Clone)]
pub struct PlayGo {
    pub chunk_dat: Vec<u8>,
    pub hash_table: Vec<u8>,
    pub ficm: Vec<u8>,
    /// Each chunk's mchunk ids, in chunk order.
    pub chunks: Vec<Vec<u32>>,
    /// Each mchunk's `(offset, size)` in the mount image.
    pub mchunks: Vec<(u64, u64)>,
}

impl PlayGo {
    /// Bytes in chunk `id`.
    pub fn chunk_size(&self, id: usize) -> u64 {
        self.chunks[id]
            .iter()
            .map(|&m| self.mchunks[m as usize].1)
            .sum()
    }
}

/// The tables for an image whose files are `files` (`(path, offset in the mount image,
/// size)`), whose container starts at `cnt_offset`, split into `chunk_count` chunks.
///
/// One chunk keeps the shape every installing single-chunk package has: one mchunk spanning
/// the whole image, and no labels. More chunks take the Publishing Tools shape above. The
/// count is lowered when the data has fewer 64 KiB units than chunks.
pub fn build(
    content_id: &str,
    files: &[(String, u64, u64)],
    cnt_offset: u64,
    chunk_count: u16,
) -> Result<PlayGo> {
    if content_id.len() != 36 {
        return format_err(format!(
            "content id must be 36 characters, got {}",
            content_id.len()
        ));
    }
    if chunk_count == 0 || chunk_count > MAX_CHUNKS {
        return format_err(format!(
            "PlayGo chunk count must be 1 through {MAX_CHUNKS}, not {chunk_count}"
        ));
    }
    let data_end = files
        .iter()
        .map(|(_, at, size)| at + size)
        .max()
        .unwrap_or(0)
        .next_multiple_of(BLOCK)
        .clamp(BLOCK, cnt_offset.max(BLOCK));
    if chunk_count > 1 {
        if let Some(p) = placeholder_shape(content_id, files, cnt_offset, chunk_count) {
            return Ok(p);
        }
    }
    let units = data_end / BLOCK;
    let n = u64::from(chunk_count).min(units).max(1);

    let (chunks, mchunks) = if n == 1 {
        (vec![vec![0u32]], vec![(0, cnt_offset)])
    } else {
        let mut mchunks = Vec::with_capacity(n as usize + 1);
        let mut at = 0u64;
        for k in 0..n {
            let len = units / n + u64::from(k < units % n);
            mchunks.push((at * BLOCK, len * BLOCK));
            at += len;
        }
        let mut chunks: Vec<Vec<u32>> = (0..n as u32).map(|k| vec![k]).collect();
        if cnt_offset > data_end {
            mchunks.push((data_end, cnt_offset - data_end));
            chunks[0].push(n as u32);
        }
        (chunks, mchunks)
    };

    // The file map, in the hash table's order.
    let mut entries: Vec<(u64, u16)> = files
        .iter()
        .map(|(path, at, _)| {
            let chunk = mchunks[..n as usize]
                .iter()
                .position(|(start, len)| *at < start + len)
                .unwrap_or(0) as u16;
            (flt::hash_path(path), if n == 1 { 0 } else { chunk })
        })
        .collect();
    entries.sort_by_key(|(hash, _)| *hash);

    Ok(PlayGo {
        chunk_dat: chunk_dat(content_id, &chunks, &mchunks, n > 1),
        hash_table: hash_table(&entries),
        ficm: ficm(&entries),
        chunks,
        mchunks,
    })
}

/// The official layout, when `files` hold a placeholder for every chunk past 0, after all the
/// game's data: chunk 0 owns the game (one mchunk from the image's start to the first
/// placeholder) and the tail up to the container; chunk `k` owns its placeholder's 64 KiB units
/// and nothing else. Each language chunk names its one language and the others the game's (the
/// union of those); the scenario starts with every chunk initial. `None` for any other layout,
/// which then keeps the equal slices.
fn placeholder_shape(
    content_id: &str,
    files: &[(String, u64, u64)],
    cnt_offset: u64,
    chunk_count: u16,
) -> Option<PlayGo> {
    let n = chunk_count as usize;
    let mut placed: Vec<Option<(u64, u64, Option<&str>)>> = vec![None; n];
    let mut game_end = 0u64;
    for (path, at, size) in files {
        match placeholder_chunk(path) {
            Some((k, lang)) if (1..n).contains(&(k as usize)) => {
                if placed[k as usize].is_some() {
                    return None;
                }
                let start = at / BLOCK * BLOCK;
                let end = (at + (*size).max(1)).next_multiple_of(BLOCK);
                placed[k as usize] = Some((start, end, lang));
            }
            Some(_) => return None,
            // An empty file has no bytes to place, wherever its offset points.
            None if *size == 0 => {}
            None => game_end = game_end.max(at + size),
        }
    }
    let first = placed.get(1).copied().flatten()?.0;
    if game_end > first || first == 0 {
        return None;
    }
    let mut mchunks: Vec<(u64, u64)> = Vec::with_capacity(n + 1);
    let mut langs: Vec<Option<&str>> = vec![None; n];
    mchunks.push((0, first));
    let mut last_end = first;
    for k in 1..n {
        let (start, end, lang) = placed[k]?;
        if start < last_end {
            return None;
        }
        mchunks.push((start, end - start));
        langs[k] = lang;
        last_end = end;
    }
    if last_end > cnt_offset {
        return None;
    }
    let mut chunks: Vec<Vec<u32>> = (0..n as u32).map(|k| vec![k]).collect();
    if cnt_offset > last_end {
        mchunks.push((last_end, cnt_offset - last_end));
        chunks[0].push(n as u32);
    }
    let game_mask = langs
        .iter()
        .flatten()
        .map(|l| language_bit(l))
        .fold(0u64, |a, b| a | b);
    let game_mask = if game_mask == 0 { u64::MAX } else { game_mask };
    let masks: Vec<u64> = langs
        .iter()
        .map(|l| l.map_or(game_mask, language_bit))
        .collect();

    let mut entries: Vec<(u64, u16)> = files
        .iter()
        .map(|(path, _, _)| {
            let chunk = placeholder_chunk(path).map_or(0, |(k, _)| k);
            (flt::hash_path(path), chunk)
        })
        .collect();
    entries.sort_by_key(|(hash, _)| *hash);
    let mut chunk_dat = chunk_dat(content_id, &chunks, &mchunks, true);
    set_placeholder_fields(&mut chunk_dat, game_mask, &masks);
    Some(PlayGo {
        chunk_dat,
        hash_table: hash_table(&entries),
        ficm: ficm(&entries),
        chunks,
        mchunks,
    })
}

/// What [`placeholder_shape`] sets past [`chunk_dat`]'s fields: the game's language mask, each
/// chunk's own, and every chunk in the scenario's initial set.
fn set_placeholder_fields(d: &mut [u8], game_mask: u64, masks: &[u64]) {
    let table = |i: usize| u32::from_le_bytes(d[0xC0 + i * 8..0xC4 + i * 8].try_into().unwrap());
    let attrs = table(0) as usize;
    let scenario = table(4) as usize;
    put64(d, 0x38, game_mask);
    for (k, mask) in masks.iter().enumerate() {
        put64(d, attrs + k * 0x20 + 0x10, *mask);
    }
    put16(d, scenario + 0x14, masks.len() as u16);
}

/// The languages a `playgo-chunk.dat` says its game supports: the `u64` at `0x38`, one bit per
/// language from the top bit down in the order of `cnt_write::SCENARIO_LANGUAGES` (bit 63 is
/// `ja-JP`, bit 62 `en-US`, …). `None` when the bytes are not a PS5 chunk table.
///
/// Measured on tables read out of games and packages: one that supports only `en-US` carries
/// `0x4000_0000_0000_0000` (and a scenario listing `en-US` alone), one that supports all 31
/// carries `0xFFFF_FFFE_0000_0000` (and a scenario listing the 31, with a chunk per language at
/// `0x8000…`, `0x4000…`, `0x2000…`), and one that names no languages carries every bit, the 33
/// that stand for no language included. Each chunk's own mask is the `u64` at `+0x10` of its
/// record, in the same bits.
pub fn language_mask(chunk_dat: &[u8]) -> Option<u64> {
    if chunk_dat.get(..4)? != b"plgx" {
        return None;
    }
    Some(u64::from_le_bytes(
        chunk_dat.get(0x38..0x40)?.try_into().ok()?,
    ))
}

/// How many chunks a game's own `playgo-chunk.dat` declares (the `u16` at `0x0A`); `None` when
/// the bytes are not a PS5 chunk table or declare none.
pub fn source_chunk_count(chunk_dat: &[u8]) -> Option<u16> {
    if chunk_dat.get(..4)? != b"plgx" {
        return None;
    }
    let count = u16::from_le_bytes(chunk_dat.get(0x0A..0x0C)?.try_into().ok()?);
    (count > 0).then_some(count)
}

/// How many chunks a game's own files reference: the highest chunk id in its
/// `playgo-chunkdefs.xml` (`<chunk id="N">`) or `titlechunks.json` (numbers under chunk-named
/// keys), plus one. Read leniently: what doesn't parse names nothing.
pub fn referenced_chunks(chunkdefs: &[u8], titlechunks: &[u8]) -> Option<u32> {
    use serde_json::Value;
    let xml = String::from_utf8_lossy(chunkdefs);
    let mut top: Option<u32> = None;
    for tag in xml.split("<chunk").skip(1) {
        // `<chunkset` and `<chunks` are other elements.
        let Some(tag) = tag.strip_prefix(|c: char| c.is_ascii_whitespace()) else {
            continue;
        };
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        // XML allows spaces around `=`.
        let id = tag.match_indices("id").find_map(|(i, _)| {
            let before = &tag[..i];
            if !(before.is_empty() || before.ends_with(|c: char| c.is_ascii_whitespace())) {
                return None;
            }
            let v = tag[i + 2..].trim_start().strip_prefix('=')?.trim_start();
            v.trim_start_matches(['"', '\''])
                .split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse::<u32>()
                .ok()
        });
        top = top.max(id);
    }
    fn take(v: &Value, top: &mut Option<u32>) {
        if let Some(n) = v.as_u64().and_then(|n| u32::try_from(n).ok()) {
            *top = (*top).max(Some(n));
        }
    }
    // Only numbers under chunk-id keys: a `size` or `offset` is not a chunk.
    fn walk(v: &Value, top: &mut Option<u32>) {
        match v {
            Value::Array(a) => a.iter().for_each(|v| walk(v, top)),
            Value::Object(o) => {
                for (k, v) in o {
                    match (k.to_ascii_lowercase().as_str(), v) {
                        ("chunk" | "chunkid" | "chunk_id", _) => take(v, top),
                        ("chunks", Value::Array(a)) => {
                            for c in a {
                                take(c, top);
                                take(&c["id"], top);
                            }
                        }
                        _ => {}
                    }
                    walk(v, top);
                }
            }
            _ => {}
        }
    }
    if let Ok(v) = serde_json::from_slice(titlechunks) {
        walk(&v, &mut top);
    }
    top.map(|id| id.saturating_add(1))
}

/// The highest Unreal Engine pak chunk a game ships (`pakchunk<N>…` in a `.pak`, `.utoc` or
/// `.ucas` file name, any letter case), when it ships any.
///
/// Unreal's pak chunk `N` is PlayGo chunk `N` of the game's package, and Unreal's PlayGo
/// support asks where a chunk is (`scePlayGoGetLocus`) by that number. A package declaring fewer
/// chunks makes that call fail.
pub fn unreal_pak_chunk_max<'a>(paths: impl IntoIterator<Item = &'a str>) -> Option<u16> {
    paths
        .into_iter()
        .filter_map(|path| {
            let name = path.rsplit('/').next()?.to_ascii_lowercase();
            let ext = name.rsplit_once('.')?.1;
            if !matches!(ext, "pak" | "utoc" | "ucas") {
                return None;
            }
            let digits: String = name
                .strip_prefix("pakchunk")?
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            digits.parse::<u16>().ok()
        })
        .max()
}

/// The chunk count a package of this game needs so that every chunk the game may ask PlayGo
/// about exists: the count its own `playgo-chunk.dat` declares, and one past its highest
/// Unreal pak chunk, whichever is more; at least `floor`, at most [`MAX_CHUNKS`].
///
/// Every chunk of a package installs whole, so each one reads as installed (locus 3, measured on
/// FW 13.60). A package with only chunk 0 answers a question about any other chunk with
/// 0x80B2000C, and a question about several at once that names one with 0x80B2000B (measured
/// on FW 13.60), where the game's own package would say "installed".
pub fn chunks_for_game<'a>(
    floor: u16,
    own_chunk_dat: &[u8],
    paths: impl IntoIterator<Item = &'a str>,
) -> u16 {
    let own = source_chunk_count(own_chunk_dat).unwrap_or(1);
    let unreal = unreal_pak_chunk_max(paths).map_or(1, |n| n.saturating_add(1));
    floor.max(own).max(unreal).clamp(1, MAX_CHUNKS)
}

fn put16(d: &mut [u8], at: usize, v: u16) {
    d[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put32(d: &mut [u8], at: usize, v: u32) {
    d[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn put64(d: &mut [u8], at: usize, v: u64) {
    d[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

/// The fixed header and the table directory, with the tables on 16-byte boundaries in the order
/// the header lists them; returns the zeroed file and each table's offset.
fn header(
    content_id: &str,
    chunks: usize,
    scenarios: usize,
    mchunks: usize,
    sizes: &[usize; 7],
) -> (Vec<u8>, Vec<usize>) {
    let mut offsets = Vec::with_capacity(sizes.len());
    let mut at = 0x100usize;
    for size in sizes {
        offsets.push(at);
        at = (at + size).next_multiple_of(16);
    }
    let mut d = vec![0u8; at];
    d[0x00..0x04].copy_from_slice(b"plgx");
    put16(&mut d, 0x04, 0x1000);
    put16(&mut d, 0x08, 1); // images
    put16(&mut d, 0x0A, chunks as u16);
    put16(&mut d, 0x0E, scenarios as u16);
    put32(&mut d, 0x10, at as u32);
    put16(&mut d, 0x16, 1);
    d[0x1E] = 0x85;
    // The mchunk count. It has to agree with the mchunk table's length: a package that
    // declares two while carrying one leaves the console reading a phantom pair out of the
    // record that follows, and it refuses to transfer.
    put16(&mut d, 0x20, mchunks as u16);
    d[0x24] = 0x01;
    d[0x30] = 0x11;
    d[0x40..0x40 + content_id.len()].copy_from_slice(content_id.as_bytes());
    for (i, (offset, size)) in offsets.iter().zip(sizes).enumerate() {
        put32(&mut d, 0xC0 + i * 8, *offset as u32);
        put32(&mut d, 0xC4 + i * 8, *size as u32);
    }
    (d, offsets)
}

/// `playgo-chunk.dat`. `labels` names the chunks `Chunk #k` and the scenario `Scenario #0`,
/// as the Publishing Tools package does; the single-chunk shape leaves both empty.
pub fn chunk_dat(
    content_id: &str,
    chunks: &[Vec<u32>],
    mchunks: &[(u64, u64)],
    labels: bool,
) -> Vec<u8> {
    let n = chunks.len();
    // Chunk labels, and each chunk's offset into them.
    let mut chunk_labels = Vec::new();
    let mut label_at = Vec::with_capacity(n);
    for k in 0..n {
        label_at.push(chunk_labels.len() as u32);
        if labels {
            chunk_labels.extend_from_slice(format!("Chunk #{k}").as_bytes());
            chunk_labels.push(0);
        }
    }
    if !labels {
        chunk_labels.push(0);
        label_at.fill(0);
    }
    let scenario_label: &[u8] = if labels { b"Scenario #0\0" } else { b"\0" };
    let mchunk_list: Vec<u32> = chunks.iter().flatten().copied().collect();

    let sizes = [
        n * 0x20,              // chunk attrs
        mchunk_list.len() * 4, // chunk mchunks
        chunk_labels.len(),    // chunk labels
        mchunks.len() * 0x10,  // mchunk attrs
        0x20,                  // scenario attrs
        n * 2,                 // scenario chunks
        scenario_label.len(),  // scenario labels
    ];
    let (mut d, offsets) = header(content_id, n, 1, mchunks.len(), &sizes);
    put16(&mut d, 0x14, 0);
    d[0x38..0x40].fill(0xFF);

    let mut list_at = 0u32;
    for (k, owned) in chunks.iter().enumerate() {
        let r = offsets[0] + k * 0x20;
        d[r] = 0x80;
        d[r + 2] = 0x03;
        put32(&mut d, r + 4, owned.len() as u32);
        d[r + 8] = 0x11;
        put64(&mut d, r + 0x10, u64::MAX);
        put32(&mut d, r + 0x18, list_at);
        put32(&mut d, r + 0x1C, label_at[k]);
        list_at += owned.len() as u32 * 4;
    }
    for (i, m) in mchunk_list.iter().enumerate() {
        put32(&mut d, offsets[1] + i * 4, *m);
    }
    d[offsets[2]..offsets[2] + chunk_labels.len()].copy_from_slice(&chunk_labels);
    for (i, (offset, size)) in mchunks.iter().enumerate() {
        put64(&mut d, offsets[3] + i * 0x10, *offset);
        put64(&mut d, offsets[3] + i * 0x10 + 8, *size);
    }
    // One scenario: every chunk, all of them initial (a retail one with fewer failed CE-108111-2).
    let s = offsets[4];
    d[s] = 0x21;
    put16(&mut d, s + 0x14, n as u16);
    put16(&mut d, s + 0x16, n as u16);
    for k in 0..n {
        put16(&mut d, offsets[5] + k * 2, k as u16);
    }
    d[offsets[6]..offsets[6] + scenario_label.len()].copy_from_slice(scenario_label);
    d
}

/// `playgo-hash-table.dat`: a `\x7FFLT` header and the sorted path hashes.
fn hash_table(entries: &[(u64, u16)]) -> Vec<u8> {
    let n = entries.len();
    let mut d = vec![0u8; 0x38 + n * 8];
    put32(&mut d, 0x00, 1);
    put32(&mut d, 0x04, 0x0800_0000);
    put32(&mut d, 0x08, 0x38);
    put32(&mut d, 0x0C, (n * 8) as u32);
    d[0x18..0x1C].copy_from_slice(&[0x7F, b'F', b'L', b'T']);
    put32(&mut d, 0x24, n as u32);
    d[0x28..0x38].copy_from_slice(&flt::HEADER_SEED);
    for (i, (hash, _)) in entries.iter().enumerate() {
        put64(&mut d, 0x38 + i * 8, *hash);
    }
    d
}

/// `playgo-ficm.dat`: a 16-byte header and a `u16` chunk id per hash-table entry.
fn ficm(entries: &[(u64, u16)]) -> Vec<u8> {
    let mut d = vec![0u8; 0x10 + entries.len() * 2];
    put32(&mut d, 0x00, 1);
    put32(&mut d, 0x08, 0x10);
    put32(&mut d, 0x0C, (entries.len() * 2) as u32);
    for (i, (_, chunk)) in entries.iter().enumerate() {
        put16(&mut d, 0x10 + i * 2, *chunk);
    }
    d
}

/// One scenario of a game's own `playgo-chunk.dat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub kind: u8,
    /// How many of `chunks`, from the first, it needs before it starts.
    pub initial: u16,
    pub chunks: Vec<u16>,
    pub label: Vec<u8>,
}

/// The bits of a chunk's language mask that name a language (`SCENARIO_LANGUAGES`, bit 63 first).
const KNOWN_LANGUAGES: u64 = 0xFFFF_FFFE_0000_0000;

/// A dump's own PlayGo layout, read from its `sce_sys/playgo-{chunk,hash-table,ficm}.dat` and
/// `playgo-scenario.json`: chunks, labels, masks, scenarios and the chunk of each file.
#[derive(Debug, Clone)]
pub struct OwnLayout {
    labels: Vec<Vec<u8>>,
    masks: Vec<u64>,
    language_mask: u64,
    default_language: u16,
    default_scenario: u16,
    pub scenarios: Vec<Scenario>,
    /// The content id the table was made for (header `0x40`).
    pub content_id: String,
    seed: u64,
    key: u64,
    /// `(path hash, chunk)`, sorted by hash.
    files: Vec<(u64, u16)>,
    /// The bytes to package; `None`: the generated one.
    pub scenario_json: Option<Vec<u8>>,
}

fn le16(d: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([d[at], d[at + 1]])
}

fn le32(d: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(d[at..at + 4].try_into().unwrap())
}

fn le64(d: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(d[at..at + 8].try_into().unwrap())
}

/// The NUL-terminated label at `at`: UTF-8 without control characters (XML-safe).
fn label_at(labels: &[u8], at: usize, what: &str) -> std::result::Result<Vec<u8>, String> {
    let tail = labels
        .get(at..)
        .filter(|t| !t.is_empty())
        .ok_or(format!("{what}'s label is outside the table"))?;
    let end =
        (tail.iter().position(|&b| b == 0)).ok_or(format!("{what}'s label is not terminated"))?;
    let text =
        std::str::from_utf8(&tail[..end]).map_err(|_| format!("{what}'s label is not UTF-8"))?;
    // Records may share one label, so its length is bounded before it is copied.
    if text.len() > 1024 {
        return Err(format!("{what}'s label is too long"));
    }
    if text
        .chars()
        .any(|c| (c < ' ' && !"\t\n\r".contains(c)) || c >= '\u{FFFE}')
    {
        return Err(format!("{what}'s label has control characters"));
    }
    Ok(tail[..end].to_vec())
}

fn language_list(mask: u64) -> Vec<&'static str> {
    (crate::cnt_write::SCENARIO_LANGUAGES.iter().enumerate())
        .filter(|(i, _)| mask >> (63 - i) & 1 == 1)
        .map(|(_, l)| *l)
        .collect()
}

/// The language code `s` names, in its canonical case.
fn canonical_language(s: &str) -> Option<&'static str> {
    let s = s.trim();
    (crate::cnt_write::SCENARIO_LANGUAGES.iter())
        .find(|l| l.eq_ignore_ascii_case(s))
        .copied()
}

/// The dump's `playgo-scenario.json` as `create-gp5-from-folder.py`'s `write_scenario` checks it,
/// against the chunk table's scenario count and default; the bytes to package, as that script
/// writes them: its own key order, two spaces, the languages those of the chunk masks' union.
fn check_scenario_json(
    json: &[u8],
    scenarios: usize,
    default: u16,
    mask: u64,
) -> std::result::Result<Vec<u8>, String> {
    let bad = |why: &str| format!("playgo-scenario.json: {why}");
    let v = crate::source::parse_param_json(json).ok_or_else(|| bad("not JSON"))?;
    let int = |k: &str| v.get(k).and_then(serde_json::Value::as_u64);
    if int("scenarioCount") != Some(scenarios as u64) {
        return Err(bad("scenarioCount is not the chunk table's"));
    }
    if int("scenarioDefaultId") != Some(u64::from(default)) {
        return Err(bad("scenarioDefaultId is not the chunk table's"));
    }
    let language = (v.get("scenarioDefaultLanguage").and_then(|s| s.as_str()))
        .and_then(canonical_language)
        .ok_or_else(|| bad("no valid scenarioDefaultLanguage"))?;
    let list = (v.get("scenarios").and_then(|s| s.as_array())).filter(|l| l.len() == scenarios);
    let mut seen = vec![false; scenarios];
    for s in list.ok_or_else(|| bad("scenarios does not list scenarioCount entries"))? {
        let id = (s.get("id").and_then(serde_json::Value::as_u64)).map(|i| i as usize);
        let typed = (s.get("type").and_then(|t| t.as_str())).is_some_and(|t| !t.trim().is_empty());
        let localized = s.get(language).is_some_and(|l| l.is_object());
        match id {
            Some(i) if i < scenarios && !seen[i] && typed && localized => seen[i] = true,
            _ => return Err(bad("an invalid scenario entry")),
        }
    }
    let default_chunk_language = match v.get("chunkDefaultLanguage") {
        None => language,
        Some(s) => (s.as_str().and_then(canonical_language))
            .ok_or_else(|| bad("invalid chunkDefaultLanguage"))?,
    };
    if let Some(s) = v.get("chunkSupportedLanguages") {
        let list: Vec<&'static str> = (s.as_array().filter(|a| !a.is_empty()))
            .and_then(|a| {
                a.iter()
                    .map(|l| l.as_str().and_then(canonical_language))
                    .collect()
            })
            .ok_or_else(|| bad("invalid chunkSupportedLanguages"))?;
        if (1..list.len()).any(|i| list[..i].contains(&list[i])) {
            return Err(bad("chunkSupportedLanguages has duplicates"));
        }
        if !list.contains(&default_chunk_language) {
            return Err(bad(
                "chunkDefaultLanguage is not in chunkSupportedLanguages",
            ));
        }
    }
    let wanted = language_list(mask);
    let default = if wanted.contains(&default_chunk_language) {
        default_chunk_language
    } else if wanted.contains(&"en-US") {
        "en-US"
    } else {
        wanted[0]
    };
    let set = [
        ("chunkSupportedLanguages", serde_json::Value::from(wanted)),
        ("chunkDefaultLanguage", default.into()),
    ];
    let text = String::from_utf8_lossy(json);
    let mut out = String::new();
    pretty(text.trim_start_matches('\u{feff}'), 0, &set, &mut out);
    out.push('\n');
    Ok(out.into_bytes())
}

/// Append the JSON value `text` starts with to `out`, indented by two spaces with its keys in
/// their order (`serde_json` sorts them); the top object's `set` keys get those values, added at
/// its end when absent. `text` has parsed as JSON. Returns the text after the value.
fn pretty<'a>(
    text: &'a str,
    depth: usize,
    set: &[(&str, serde_json::Value)],
    out: &mut String,
) -> &'a str {
    let line = |depth: usize, out: &mut String| {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    };
    let text = text.trim_start();
    let Some(open) = text.chars().next().filter(|c| "{[".contains(*c)) else {
        let mut one = serde_json::Deserializer::from_str(text).into_iter::<serde_json::Value>();
        if let Some(Ok(v)) = one.next() {
            out.push_str(&v.to_string());
        }
        return &text[one.byte_offset()..];
    };
    let mut set: Vec<_> = set.to_vec();
    let mut rest = text[1..].trim_start();
    let mut first = true;
    out.push(open);
    while !rest.is_empty() && !rest.starts_with(['}', ']']) {
        out.push_str(if first { "" } else { "," });
        first = false;
        line(depth + 1, out);
        let mut value = None;
        if open == '{' {
            let at = out.len();
            rest = pretty(rest, 0, &[], out)
                .trim_start()
                .trim_start_matches(':');
            let key = out[at..].trim_matches('"');
            value = (set.iter().position(|(k, _)| *k == key)).map(|i| set.remove(i).1);
            out.push_str(": ");
        }
        let mut old = String::new();
        rest = pretty(rest, depth + 1, &[], &mut old).trim_start();
        match value {
            Some(v) => drop(pretty(&v.to_string(), depth + 1, &[], out)),
            None => out.push_str(&old),
        }
        rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
    }
    for (key, v) in set {
        out.push_str(if first { "" } else { "," });
        first = false;
        line(depth + 1, out);
        out.push_str(&format!("\"{key}\": "));
        pretty(&v.to_string(), depth + 1, &[], out);
    }
    if !first {
        line(depth, out);
    }
    out.push(if open == '{' { '}' } else { ']' });
    rest.get(1..).unwrap_or("")
}

impl OwnLayout {
    /// Ok(None): none of the three tables is present. Err(why): present but not usable.
    pub fn read(
        chunk_dat: &[u8],
        hash_table: &[u8],
        ficm: &[u8],
        scenario_json: &[u8],
    ) -> std::result::Result<Option<OwnLayout>, String> {
        let present = [chunk_dat, hash_table, ficm].map(|t| !t.is_empty());
        if present == [false; 3] {
            return Ok(None);
        }
        if present != [true; 3] {
            return Err("one of its three playgo .dat tables is missing".into());
        }
        // Re-indented whole in memory: a large one grows to hundreds of MiB.
        if scenario_json.len() > 256 << 10 {
            return Err("playgo-scenario.json is over 256 KiB".into());
        }
        let d = chunk_dat;
        if d.len() < 0x100 || &d[..4] != b"plgx" || le16(d, 4) != 0x1000 || le16(d, 6) != 0 {
            return Err("playgo-chunk.dat is not a PS5 chunk table".into());
        }
        if le32(d, 0x10) as usize != d.len() {
            return Err("playgo-chunk.dat's size field is not its length".into());
        }
        let n = usize::from(le16(d, 0x0A));
        let s = usize::from(le16(d, 0x0E));
        if n == 0 || n > usize::from(MAX_CHUNKS) {
            return Err(format!("it declares {n} chunks"));
        }
        let default_scenario = le16(d, 0x14);
        if s == 0 || s > 5 || usize::from(default_scenario) >= s {
            return Err(format!(
                "it declares {s} scenarios, default {default_scenario}"
            ));
        }
        let table = |i: usize| -> std::result::Result<(usize, &[u8]), String> {
            let at = le32(d, 0xC0 + i * 8) as usize;
            let len = le32(d, 0xC4 + i * 8) as usize;
            let t = (at.checked_add(len))
                .filter(|_| at >= 0x100)
                .and_then(|end| d.get(at..end));
            Ok((
                at,
                t.ok_or_else(|| format!("table {i} is outside the file"))?,
            ))
        };
        let (attrs_at, attrs) = table(0)?;
        let (labels_at, chunk_labels) = table(2)?;
        let (_, scenario_attrs) = table(4)?;
        let (_, lists) = table(5)?;
        let (_, scenario_labels) = table(6)?;
        if attrs.len() != n * 0x20 || scenario_attrs.len() != s * 0x20 {
            return Err("its chunk or scenario records do not match their counts".into());
        }
        if attrs_at < labels_at + chunk_labels.len() && labels_at < attrs_at + attrs.len() {
            return Err("its chunk records and labels overlap".into());
        }

        let (mut masks, mut labels) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for (k, r) in attrs.chunks(0x20).enumerate() {
            masks.push(le64(r, 0x10) & KNOWN_LANGUAGES);
            let at = le32(r, 0x1C) as usize;
            labels.push(label_at(chunk_labels, at, &format!("chunk {k}"))?);
        }
        // A chunk naming no language gets the union, as the SDK script does.
        let language_mask = masks.iter().fold(0, |a, m| a | m);
        if language_mask == 0 {
            return Err("no chunk names a language".into());
        }
        for (k, m) in masks.iter_mut().enumerate() {
            if *m == 0 {
                *m = language_mask;
            }
            if labels[k].is_empty() {
                labels[k] = format!("Chunk #{k}").into_bytes();
            }
        }

        let mut scenarios = Vec::with_capacity(s);
        for (i, r) in scenario_attrs.chunks(0x20).enumerate() {
            let initial = le16(r, 0x14);
            let count = usize::from(le16(r, 0x16));
            let at = le32(r, 0x18) as usize;
            let list = (at.checked_add(count * 2))
                .and_then(|end| lists.get(at..end))
                .filter(|_| count > 0 && usize::from(initial) <= count)
                .ok_or_else(|| format!("scenario {i}'s chunk list is not in the table"))?;
            let chunks: Vec<u16> = list.chunks(2).map(|c| le16(c, 0)).collect();
            if let Some(bad) = chunks.iter().find(|&&k| usize::from(k) >= n) {
                return Err(format!("scenario {i} names chunk {bad} of {n}"));
            }
            if (1..count).any(|j| chunks[..j].contains(&chunks[j])) {
                return Err(format!("scenario {i} names a chunk twice"));
            }
            let at = le32(r, 0x1C) as usize;
            let label = label_at(scenario_labels, at, &format!("scenario {i}"))?;
            scenarios.push(Scenario {
                kind: r[0],
                initial,
                chunks,
                label,
            });
        }

        let (h, m) = (hash_table, ficm);
        let count = if h.len() >= 0x38 {
            le32(h, 0x24) as usize
        } else {
            0
        };
        if h.len() != 0x38 + count * 8
            || le32(h, 0) != 1
            || h[0x18..0x1C] != [0x7F, b'F', b'L', b'T']
            || le32(h, 8) != 0x38
            || le32(h, 0x0C) as usize != count * 8
        {
            return Err("playgo-hash-table.dat is damaged".into());
        }
        if m.len() != 0x10 + count * 2
            || le32(m, 0) != 1
            || le32(m, 8) != 0x10
            || le32(m, 0x0C) as usize != count * 2
        {
            return Err("playgo-ficm.dat does not match playgo-hash-table.dat".into());
        }
        let mut files: Vec<(u64, u16)> = Vec::with_capacity(count);
        for i in 0..count {
            let (hash, chunk) = (le64(h, 0x38 + i * 8), le16(m, 0x10 + i * 2));
            if files.last().is_some_and(|(p, _)| *p >= hash) {
                return Err("playgo-hash-table.dat's hashes are not strictly increasing".into());
            }
            if usize::from(chunk) >= n {
                return Err(format!("playgo-ficm.dat names chunk {chunk} of {n}"));
            }
            files.push((hash, chunk));
        }
        if n > 1 && files.iter().all(|f| f.1 == 0) {
            return Err("playgo-ficm.dat puts every file in chunk 0".into());
        }

        let json = if scenario_json.is_empty() {
            if s != 1 {
                return Err(format!(
                    "it declares {s} scenarios and has no playgo-scenario.json"
                ));
            }
            None
        } else {
            Some(check_scenario_json(
                scenario_json,
                s,
                default_scenario,
                language_mask,
            )?)
        };
        Ok(Some(OwnLayout {
            labels,
            masks,
            language_mask,
            default_language: le16(d, 0x16),
            default_scenario,
            scenarios,
            content_id: String::from_utf8_lossy(&d[0x40..0x64])
                .trim_end_matches('\0')
                .to_string(),
            seed: le64(h, 0x28),
            key: le64(h, 0x30),
            files,
            scenario_json: json,
        }))
    }

    pub fn chunk_count(&self) -> u16 {
        self.masks.len() as u16
    }

    /// The path's chunk in the game's map; `sce_sys/*.png` also tried as `.dds` (the SDK script's rule).
    /// ponytail: names are uppercased ASCII-only, a non-ASCII name may miss the map.
    pub fn chunk_of(&self, path: &str) -> Option<u16> {
        let find = |p: &str| {
            let upper = p.trim_start_matches('/').to_ascii_uppercase();
            let h = flt::hash_seeded(upper.as_bytes(), self.seed, self.key);
            let i = self.files.binary_search_by_key(&h, |f| f.0).ok()?;
            Some(self.files[i].1)
        };
        let lower = path.to_ascii_lowercase();
        let dds = (lower.starts_with("sce_sys/") && lower.ends_with(".png"))
            .then(|| format!("{}.dds", &path[..path.len() - 4]));
        find(path).or_else(|| dds.and_then(|p| find(&p)))
    }
}

/// `playgo-chunk.dat` for `own`'s chunks, labels, masks and scenarios over `mchunks`.
fn own_chunk_dat(
    content_id: &str,
    own: &OwnLayout,
    chunks: &[Vec<u32>],
    mchunks: &[(u64, u64)],
) -> Vec<u8> {
    let n = chunks.len();
    let mchunk_list: Vec<u32> = chunks.iter().flatten().copied().collect();
    let nul = |l: &Vec<u8>| l.iter().copied().chain([0]).collect::<Vec<u8>>();
    let chunk_labels: Vec<u8> = own.labels.iter().flat_map(nul).collect();
    let scenario_labels: Vec<u8> = own.scenarios.iter().flat_map(|s| nul(&s.label)).collect();
    let listed: usize = own.scenarios.iter().map(|s| s.chunks.len()).sum();
    let sizes = [
        n * 0x20,
        mchunk_list.len() * 4,
        chunk_labels.len(),
        mchunks.len() * 0x10,
        own.scenarios.len() * 0x20,
        listed * 2,
        scenario_labels.len(),
    ];
    let (mut d, offsets) = header(content_id, n, own.scenarios.len(), mchunks.len(), &sizes);
    put16(&mut d, 0x14, own.default_scenario);
    put16(&mut d, 0x16, own.default_language);
    put64(&mut d, 0x38, own.language_mask);
    let (mut list_at, mut label_at) = (0u32, 0u32);
    for (k, owned) in chunks.iter().enumerate() {
        let r = offsets[0] + k * 0x20;
        d[r] = 0x80;
        d[r + 2] = 0x03;
        put32(&mut d, r + 4, owned.len() as u32);
        d[r + 8] = 0x11;
        put64(&mut d, r + 0x10, own.masks[k]);
        put32(&mut d, r + 0x18, list_at);
        put32(&mut d, r + 0x1C, label_at);
        list_at += owned.len() as u32 * 4;
        label_at += own.labels[k].len() as u32 + 1;
    }
    for (i, m) in mchunk_list.iter().enumerate() {
        put32(&mut d, offsets[1] + i * 4, *m);
    }
    d[offsets[2]..][..chunk_labels.len()].copy_from_slice(&chunk_labels);
    for (i, (offset, size)) in mchunks.iter().enumerate() {
        put64(&mut d, offsets[3] + i * 0x10, *offset);
        put64(&mut d, offsets[3] + i * 0x10 + 8, *size);
    }
    let (mut list_at, mut label_at) = (0u32, 0u32);
    for (i, sc) in own.scenarios.iter().enumerate() {
        let r = offsets[4] + i * 0x20;
        d[r] = sc.kind;
        put16(&mut d, r + 0x14, sc.initial);
        put16(&mut d, r + 0x16, sc.chunks.len() as u16);
        put32(&mut d, r + 0x18, list_at);
        put32(&mut d, r + 0x1C, label_at);
        for (j, k) in sc.chunks.iter().enumerate() {
            put16(&mut d, offsets[5] + list_at as usize + j * 2, *k);
        }
        list_at += sc.chunks.len() as u32 * 2;
        label_at += sc.label.len() as u32 + 1;
    }
    d[offsets[6]..][..scenario_labels.len()].copy_from_slice(&scenario_labels);
    d
}

/// The tables for an image laid out in chunk order: `chunk_of[i]` is `files[i]`'s chunk. Each
/// run of same-chunk files (by offset) is an mchunk, and the tail to the container is chunk 0's;
/// every boundary must fall on a 64 KiB unit. A chunk with no run stays empty.
pub fn build_own(
    content_id: &str,
    files: &[(String, u64, u64)],
    chunk_of: &[u16],
    cnt_offset: u64,
    own: &OwnLayout,
) -> Result<PlayGo> {
    if content_id.len() != 36 || chunk_of.len() != files.len() {
        return format_err("PlayGo: content id or file map does not fit");
    }
    let mut placed: Vec<(u64, u64, u16)> = (files.iter().zip(chunk_of))
        .filter(|((_, _, size), _)| *size > 0)
        .map(|((_, at, size), k)| (*at, *size, *k))
        .collect();
    placed.sort_unstable();
    let data_end = (placed.iter().map(|(at, size, _)| at + size).max())
        .unwrap_or(0)
        .next_multiple_of(BLOCK);
    if data_end == 0 || data_end > cnt_offset {
        return format_err("PlayGo: the files do not fit before the container");
    }
    let mut starts: Vec<(u64, u16)> = Vec::new();
    for (at, _, k) in &placed {
        if starts.last().is_none_or(|(_, last)| last != k) {
            starts.push((if starts.is_empty() { 0 } else { *at }, *k));
        }
    }
    let mut mchunks = Vec::with_capacity(starts.len() + 1);
    let mut chunks: Vec<Vec<u32>> = vec![Vec::new(); usize::from(own.chunk_count())];
    for (i, (at, k)) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(data_end, |next| next.0);
        if !end.is_multiple_of(BLOCK) {
            return format_err(format!(
                "PlayGo: chunk {k} ends at {end:#x}, off a 64 KiB unit"
            ));
        }
        match chunks.get_mut(usize::from(*k)) {
            Some(list) => list.push(i as u32),
            None => return format_err(format!("PlayGo: chunk {k} is not one of the game's")),
        }
        mchunks.push((*at, end - at));
    }
    if cnt_offset > data_end {
        chunks[0].push(mchunks.len() as u32);
        mchunks.push((data_end, cnt_offset - data_end));
    }
    // A chunk no file maps to keeps no mchunk, as in Sony's own package (#103).
    let mut entries: Vec<(u64, u16)> = (files.iter().zip(chunk_of))
        .map(|((path, _, _), k)| (flt::hash_path(path), *k))
        .collect();
    entries.sort_by_key(|(hash, _)| *hash);
    Ok(PlayGo {
        chunk_dat: own_chunk_dat(content_id, own, &chunks, &mchunks),
        hash_table: hash_table(&entries),
        ficm: ficm(&entries),
        chunks,
        mchunks,
    })
}

#[cfg(test)]
mod tests {
    /// Demon's Souls' chunk definitions and MGS Delta's title chunks name chunk ids past 0.
    #[test]
    fn referenced_chunks_read_both_files_leniently() {
        let defs = br#"<psproject><chunks><chunk id="0" label="a"/><chunk id="23" label="b"/>
            </chunks><chunkset name="x" chunks="0,1"/></psproject>"#;
        let json =
            br#"{"size":77777,"files":{"a.bin":{"chunk":0},"b.bin":{"chunk":3,"size":99999}},"chunks":[0,{"id":2,"size":88888}],"chunk_info":{"size":66666}}"#;
        assert_eq!(referenced_chunks(defs, b""), Some(24));
        assert_eq!(
            referenced_chunks(b"<chunk label=\"x\" id = '5'/>", b""),
            Some(6)
        );
        assert_eq!(referenced_chunks(b"", json), Some(4));
        assert_eq!(referenced_chunks(b"\xff<chunk", b"{"), None);
    }

    use super::*;

    const ID: &str = "UP0000-PPSA01234_00-TESTGAME00000000";

    /// A game's own chunk table and its Unreal pak chunks each set a floor on the chunk count.
    #[test]
    fn a_package_has_every_chunk_its_game_asks_about() {
        let paths = [
            "eboot.bin",
            "Game/Content/Paks/pakchunk0-ps5.pak",
            "Game/Content/Paks/pakchunk0optional-ps5.utoc",
            "Game/Content/Paks/PakChunk7-PS5.ucas",
            "Game/Content/Paks/pakchunk12-ps5.sig",
            "Game/Content/Movies/pakchunk40.mp4",
        ];
        assert_eq!(unreal_pak_chunk_max(paths), Some(7));
        assert_eq!(unreal_pak_chunk_max(["eboot.bin", "data/a.pak"]), None);
        assert_eq!(chunks_for_game(1, &[], paths), 8);
        assert_eq!(chunks_for_game(1, &[], ["eboot.bin"]), 1);
        assert_eq!(chunks_for_game(10, &[], paths), 10);

        // A table of the game's own (a Publishing Tools package's, 64 chunks) counts too.
        let own = build(ID, &files(), 0x80_0000, 64).unwrap().chunk_dat;
        assert_eq!(source_chunk_count(&own), Some(64));
        assert_eq!(chunks_for_game(1, &own, ["eboot.bin"]), 64);
        assert_eq!(chunks_for_game(1, &own, paths), 64);
        assert_eq!(source_chunk_count(b"nope"), None);
        let one = build(ID, &files(), 0x80_0000, 1).unwrap().chunk_dat;
        assert_eq!(source_chunk_count(&one), Some(1));

        // Never past what the format holds.
        assert_eq!(
            chunks_for_game(1, &[], ["x/pakchunk999-ps5.pak"]),
            MAX_CHUNKS
        );
    }

    /// A game build declares at least 100 chunks (#1122); its own table or Unreal pak chunks
    /// raise that, up to 255, and a named count (an app's 1) is only a floor.
    #[test]
    fn a_game_gets_at_least_a_hundred_chunks() {
        let none: [&str; 0] = [];
        // No chunk table of its own, not Unreal (Uncharted).
        assert_eq!(
            chunks_for_request(AUTO_CHUNKS, b"", ["eboot.bin", "data/a.psarc"]),
            100
        );
        // Unreal with pak chunks up to 50: still 100.
        let paks = [
            "Game/Content/Paks/pakchunk0-ps5.pak",
            "Game/Content/Paks/pakchunk50-ps5.utoc",
        ];
        assert_eq!(chunks_for_request(AUTO_CHUNKS, b"", paks), 100);
        // Unreal with pak chunks up to 130: 131.
        assert_eq!(
            chunks_for_request(AUTO_CHUNKS, b"", ["x/pakchunk130-ps5.pak"]),
            131
        );
        // Its own table asking for 120: 120.
        let mut d = vec![0u8; 0x40];
        d[..4].copy_from_slice(b"plgx");
        d[0x0A..0x0C].copy_from_slice(&120u16.to_le_bytes());
        assert_eq!(chunks_for_request(AUTO_CHUNKS, &d, none), 120);
        // Never past what the format holds.
        assert_eq!(
            chunks_for_request(AUTO_CHUNKS, b"", ["x/pakchunk900-ps5.pak"]),
            MAX_CHUNKS
        );
        // A named count is a floor: an app keeps one chunk, a game still raises it.
        assert_eq!(chunks_for_request(DEFAULT_CHUNKS, b"", ["eboot.bin"]), 1);
        assert_eq!(chunks_for_request(DEFAULT_CHUNKS, b"", paks), 51);
        assert_eq!(chunks_for_request(7, b"", none), 7);
    }

    #[test]
    fn placeholders_are_named_per_chunk_and_language() {
        let p = placeholders(100, &["ja-JP", "en-US"]);
        assert_eq!(p.len(), 99);
        assert_eq!(p[0], "playgo-languages/01-ja-JP.bin");
        assert_eq!(p[1], "playgo-languages/02-en-US.bin");
        assert_eq!(p[2], "playgo-chunks/003.bin");
        assert_eq!(p[98], "playgo-chunks/099.bin");
        assert!(p.iter().all(|x| is_placeholder(x)));
        let k: Vec<u16> = p.iter().map(|x| placeholder_index(x).unwrap()).collect();
        assert_eq!(k, (1..100).collect::<Vec<u16>>());
        assert!(placeholders(1, &["ja-JP"]).is_empty());
        assert!(!is_placeholder("playgo-chunks/a.bin"));
        assert!(!is_placeholder("playgo-chunks/01.bin"));
        assert!(!is_placeholder("data/playgo-chunks/001.bin"));
        assert!(!is_placeholder("playgo-languages/1-ja-JP.bin"));
    }

    /// The game in chunk 0, a placeholder per other chunk on its own 64 KiB units, each
    /// language chunk naming its language, every chunk in the initial set.
    #[test]
    fn placeholders_take_the_official_layout() {
        let langs = ["ja-JP", "en-US"];
        let mut files: Vec<(String, u64, u64)> = vec![
            ("eboot.bin".into(), BLOCK, 5 * BLOCK + 7),
            ("a.pak".into(), 7 * BLOCK, 3),
        ];
        for (i, path) in placeholders(5, &langs).into_iter().enumerate() {
            files.push((path, (8 + i as u64 * 16) * BLOCK, PLACEHOLDER_LEN));
        }
        let cnt = 80 * BLOCK;
        let p = build(ID, &files, cnt, 5).unwrap();
        assert_eq!(p.chunks.len(), 5);
        assert_eq!(p.mchunks[0], (0, 8 * BLOCK));
        assert_eq!(p.mchunks[1], (8 * BLOCK, PLACEHOLDER_LEN));
        assert_eq!(p.mchunks[4], (56 * BLOCK, PLACEHOLDER_LEN));
        assert_eq!(p.mchunks[5], (72 * BLOCK, 8 * BLOCK));
        assert_eq!(p.chunks[0], vec![0, 5]);
        assert_eq!(p.chunk_size(3), PLACEHOLDER_LEN);
        let covered: u64 = p.mchunks.iter().map(|m| m.1).sum();
        assert_eq!(
            covered, cnt,
            "the mchunks tile the image up to the container"
        );
        let d = &p.chunk_dat;
        let word = |at: usize| u64::from_le_bytes(d[at..at + 8].try_into().unwrap());
        assert_eq!(source_chunk_count(d), Some(5));
        assert_eq!(language_mask(d), Some(0xC000_0000_0000_0000));
        assert_eq!(word(0x100 + 0x10), 0xC000_0000_0000_0000);
        assert_eq!(word(0x100 + 0x20 + 0x10), 0x8000_0000_0000_0000);
        assert_eq!(word(0x100 + 0x40 + 0x10), 0x4000_0000_0000_0000);
        assert_eq!(word(0x100 + 0x60 + 0x10), 0xC000_0000_0000_0000);
        // Every chunk initial.
        let s = u32::from_le_bytes(d[0xE0..0xE4].try_into().unwrap()) as usize;
        assert_eq!(u16::from_le_bytes([d[s + 0x14], d[s + 0x15]]), 5);
        assert_eq!(u16::from_le_bytes([d[s + 0x16], d[s + 0x17]]), 5);
        // The file map: the game in chunk 0, each placeholder in its own.
        let mut map: Vec<u16> = p.ficm[0x10..]
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        map.sort();
        assert_eq!(map, vec![0, 0, 1, 2, 3, 4]);

        // Placeholders that are not after the game's data keep the slices.
        files[0].1 = 200 * BLOCK;
        let p = build(ID, &files, 240 * BLOCK, 5).unwrap();
        assert_eq!(p.chunks[1], vec![1]);
        assert_ne!(p.mchunks[1], (8 * BLOCK, PLACEHOLDER_LEN));
        // So does a package missing one.
        files[0].1 = BLOCK;
        files.pop();
        let p = build(ID, &files, cnt, 5).unwrap();
        assert_ne!(p.mchunks[1], (8 * BLOCK, PLACEHOLDER_LEN));
    }

    fn files() -> Vec<(String, u64, u64)> {
        vec![
            ("eboot.bin".into(), BLOCK, 5 * BLOCK),
            ("data/a.bin".into(), 7 * BLOCK, 30 * BLOCK),
            ("data/b.bin".into(), 40 * BLOCK, 60 * BLOCK),
            ("sce_sys/keystone".into(), 101 * BLOCK, 96),
        ]
    }

    /// The language mask is read from a chunk table and from nothing else. A table written
    /// here still carries every bit, as the packages that install do.
    #[test]
    fn the_language_mask_is_read_from_a_chunk_table() {
        let mut d = build(ID, &files(), 0x20_0000, 1).unwrap().chunk_dat;
        assert_eq!(language_mask(&d), Some(u64::MAX));
        d[0x38..0x40].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0x40]);
        assert_eq!(language_mask(&d), Some(0x4000_0000_0000_0000));
        d[0x38..0x40].copy_from_slice(&[0, 0, 0, 0, 0xFE, 0xFF, 0xFF, 0xFF]);
        assert_eq!(language_mask(&d), Some(0xFFFF_FFFE_0000_0000));
        assert_eq!(language_mask(&d[..0x3C]), None);
        assert_eq!(language_mask(b""), None);
        d[0] = b'x';
        assert_eq!(language_mask(&d), None);
    }

    #[test]
    fn one_chunk_matches_the_installing_samples() {
        // The third-party profile: one chunk, one mchunk spanning the whole mount image,
        // and the container's own offset as its size (crimson: 0x80000 against a 0x80000
        // container).
        let chunk = build(
            "IV9999-WEBB00002_00-XXXXXXXXXXXXXXXX",
            &[("eboot.bin".into(), BLOCK, 5)],
            0xC0000,
            1,
        )
        .unwrap()
        .chunk_dat;
        assert_eq!(chunk.len(), 400);
        assert_eq!(&chunk[..4], b"plgx");
        assert_eq!(&chunk[0x40..0x64], b"IV9999-WEBB00002_00-XXXXXXXXXXXXXXXX");
        assert_eq!(
            u32::from_le_bytes(chunk[0x10..0x14].try_into().unwrap()),
            400
        );
        // One mchunk: {offset 0, size}, and chunk #0 references mchunk #0. The header's
        // mchunk count must match the single pair the attrs record carries.
        assert_eq!(u32::from_le_bytes(chunk[0x20..0x24].try_into().unwrap()), 1);
        assert_eq!(
            u32::from_le_bytes(chunk[0xDC..0xE0].try_into().unwrap()),
            0x10,
            "one 16-byte mchunk pair"
        );
        assert_eq!(
            u32::from_le_bytes(chunk[0x104..0x108].try_into().unwrap()),
            1
        );
        assert_eq!(
            u64::from_le_bytes(chunk[0x140..0x148].try_into().unwrap()),
            0
        );
        assert_eq!(
            u64::from_le_bytes(chunk[0x148..0x150].try_into().unwrap()),
            0xC0000
        );
        assert_eq!(
            u32::from_le_bytes(chunk[0x120..0x124].try_into().unwrap()),
            0
        );
    }

    /// The Publishing Tools package's own `playgo-chunk.dat`, regenerated from its content id
    /// and its data span alone. Skips when the sample is absent.
    #[test]
    fn reproduces_a_publishing_tools_chunk_table() {
        let Ok(dir) = std::env::var("PS5UPLOAD_PLAYGO_SAMPLE") else {
            eprintln!(
                "skip: set PS5UPLOAD_PLAYGO_SAMPLE to a folder with a 64-chunk playgo-chunk.dat"
            );
            return;
        };
        let want = std::fs::read(std::path::Path::new(&dir).join("playgo-chunk.dat")).unwrap();
        let id = std::str::from_utf8(&want[0x40..0x64]).unwrap();
        // Recover the data span and container offset from the sample's own mchunk table.
        let n = u16::from_le_bytes(want[0x0A..0x0C].try_into().unwrap()) as usize;
        let at = u32::from_le_bytes(want[0xD8..0xDC].try_into().unwrap()) as usize;
        let span = |i: usize| {
            let r = at + i * 16;
            (
                u64::from_le_bytes(want[r..r + 8].try_into().unwrap()),
                u64::from_le_bytes(want[r + 8..r + 16].try_into().unwrap()),
            )
        };
        let (tail_at, tail_len) = span(n);
        let files = vec![("data".to_string(), 0u64, tail_at)];
        let got = build(id, &files, tail_at + tail_len, n as u16).unwrap();
        assert_eq!(got.chunk_dat, want);
    }

    fn multi() -> Option<[Vec<u8>; 3]> {
        let dir = std::path::PathBuf::from(std::env::var("PS5UPLOAD_PLAYGO_MULTI").ok()?);
        Some(
            [
                "playgo-chunk.dat",
                "playgo-hash-table.dat",
                "playgo-ficm.dat",
            ]
            .map(|n| std::fs::read(dir.join(n)).unwrap()),
        )
    }

    const SCENARIO_JSON: &str = r#"{"scenarioCount":2,"scenarioDefaultId":0,"scenarioDefaultLanguage":"en-US",
        "scenarios":[{"id":0,"type":"playmode","en-US":{"title":"Story"}},{"id":1,"type":"playmode","en-US":{"title":"Extra"}}],
        "chunkSupportedLanguages":["ja-JP","en-US","fr-FR","de-DE"],"chunkDefaultLanguage":"en-US"}"#;

    #[test]
    fn own_layout_reads_a_publishing_tools_table() {
        assert!(OwnLayout::read(b"", b"", b"", b"").unwrap().is_none());
        let Some([c, h, f]) = multi() else {
            eprintln!("skip: set PS5UPLOAD_PLAYGO_MULTI to the playgo-multi fixture folder");
            return;
        };
        let own = OwnLayout::read(&c, &h, &f, SCENARIO_JSON.as_bytes())
            .unwrap()
            .unwrap();
        assert_eq!(own.content_id, "EP9999-PPSA99999_00-PSVIETHOATEST000");
        assert_eq!(own.chunk_count(), 3);
        assert_eq!(
            own.masks,
            [
                0xE800_0000_0000_0000,
                0xC000_0000_0000_0000,
                0x2000_0000_0000_0000
            ]
        );
        assert_eq!(
            (
                own.language_mask,
                own.default_language,
                own.default_scenario
            ),
            (0xE800_0000_0000_0000, 1, 0)
        );
        let sc = |initial, chunks: &[u16], l: &[u8]| Scenario {
            kind: 0x21,
            initial,
            chunks: chunks.to_vec(),
            label: l.to_vec(),
        };
        assert_eq!(
            own.scenarios,
            [
                sc(1, &[0, 2, 1], b"Scenario #0"),
                sc(2, &[0, 1, 2], b"Scenario #1")
            ]
        );
        let of = |p| own.chunk_of(p);
        assert_eq!(
            [
                of("data0.bin"),
                of("data1.bin"),
                of("data2.bin"),
                of("data3.bin")
            ],
            [Some(1), Some(2), Some(2), Some(0)]
        );
        assert_eq!(
            [
                of("data4.bin"),
                of("data5.bin"),
                of("eboot.bin"),
                of("sce_sys/keystone")
            ],
            [Some(0); 4]
        );
        assert_eq!(
            (of("sce_sys/pfs-version.dat"), of("sce_sys/param.json")),
            (Some(0), None)
        );
        assert_eq!(flt::hash_path("data0.bin"), 0x62e7_fc4e_2cd3_5afd);
        assert_eq!(
            own.scenario_json.unwrap()[..24],
            *b"{\n  \"scenarioCount\": 2,\n"
        );
        // A JSON without the language list gets the chunk masks' union.
        let bare = SCENARIO_JSON.replace(
            r#""chunkSupportedLanguages":["ja-JP","en-US","fr-FR","de-DE"],"#,
            "",
        );
        let own = OwnLayout::read(&c, &h, &f, bare.as_bytes())
            .unwrap()
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&own.scenario_json.unwrap()).unwrap();
        assert_eq!(
            v["chunkSupportedLanguages"],
            serde_json::json!(["ja-JP", "en-US", "fr-FR", "de-DE"])
        );
    }

    /// As `create-gp5-from-folder.py` writes it: the source's key order and two spaces, the chunk
    /// table's languages.
    #[test]
    fn the_scenario_json_keeps_its_key_order() {
        let json = "\u{feff}{\"scenarios\":[{\"type\":\"playmode\",\"id\":0,\"en-US\":{\"title\":\"\\u00e9 \\\"x\\\", }\"}}],\
            \"chunkSupportedLanguages\" : [\"fr-FR\"],\"x\":[],\"y\":{},\"scenarioCount\":1,\
            \"chunkDefaultLanguage\":\"fr-FR\",\"scenarioDefaultId\":0,\"scenarioDefaultLanguage\":\"en-US\"}";
        let mask = language_bit("ja-JP") | language_bit("en-US");
        let out = check_scenario_json(json.as_bytes(), 1, 0, mask).unwrap();
        let want = r#"{
  "scenarios": [
    {
      "type": "playmode",
      "id": 0,
      "en-US": {
        "title": "é \"x\", }"
      }
    }
  ],
  "chunkSupportedLanguages": [
    "ja-JP",
    "en-US"
  ],
  "x": [],
  "y": {},
  "scenarioCount": 1,
  "chunkDefaultLanguage": "en-US",
  "scenarioDefaultId": 0,
  "scenarioDefaultLanguage": "en-US"
}
"#;
        assert_eq!(String::from_utf8(out).unwrap(), want);
    }

    #[test]
    fn own_layout_refuses_damaged_tables() {
        let big = vec![b' '; (256 << 10) + 1];
        let why = OwnLayout::read(b"x", b"x", b"x", &big).unwrap_err();
        assert!(why.contains("256 KiB"), "{why}");
        let Some([c, h, f]) = multi() else {
            return;
        };
        let json = SCENARIO_JSON;
        let read = |c: &[u8], h: &[u8], f: &[u8], j: &str| OwnLayout::read(c, h, f, j.as_bytes());
        assert!(read(&c, &h, &f, json).is_ok());
        assert!(read(&c, &h[..h.len() - 8], &f, json).is_err());
        assert!(read(&c, &h, &f[..f.len() - 2], json).is_err());
        let mut swapped = h.clone();
        let (a, b) = (0x38, 0x40);
        for i in 0..8 {
            swapped.swap(a + i, b + i);
        }
        assert!(read(&c, &swapped, &f, json).is_err());
        let mut id3 = f.clone();
        id3[0x10] = 3;
        assert!(read(&c, &h, &id3, json).is_err());
        assert!(read(
            &c,
            &h,
            &f.iter()
                .take(0x10)
                .chain(&vec![0; f.len() - 0x10])
                .copied()
                .collect::<Vec<_>>(),
            json
        )
        .is_err());
        let with = |at: usize, v: &[u8]| {
            let mut d = c.clone();
            d[at..at + v.len()].copy_from_slice(v);
            d
        };
        assert!(read(&with(0x10, &[0x41, 2]), &h, &f, json).is_err());
        assert!(read(&with(0x0A, &256u16.to_le_bytes()), &h, &f, json).is_err());
        // Scenario 0's list (at 0x210) names chunk 3, then repeats a chunk; initial 4 of 3.
        assert!(read(&with(0x210, &[3]), &h, &f, json).is_err());
        assert!(read(&with(0x212, &[0]), &h, &f, json).is_err());
        assert!(read(&with(0x1E4, &[4]), &h, &f, json).is_err());
        assert!(read(
            &c,
            &h,
            &f,
            &json.replace("\"scenarioCount\":2", "\"scenarioCount\":1")
        )
        .is_err());
        assert!(read(
            &c,
            &h,
            &f,
            &json.replace("\"scenarioDefaultId\":0", "\"scenarioDefaultId\":1")
        )
        .is_err());
    }

    #[test]
    fn build_own_reproduces_the_publishing_tools_table() {
        let Some([c, h, f]) = multi() else {
            return;
        };
        let own = OwnLayout::read(&c, &h, &f, SCENARIO_JSON.as_bytes())
            .unwrap()
            .unwrap();
        let id = "EP9999-PPSA99999_00-PSVIETHOATEST000";
        let mut files: Vec<(String, u64, u64)> = [
            ("sce_sys/keystone", 0x10000, 96),
            ("eboot.bin", 0x20000, 0x10000),
            ("data0.bin", 0x30000, 0x10000),
            ("data1.bin", 0x40000, 0x8000),
            ("data2.bin", 0x48000, 0x8000),
        ]
        .map(|(p, at, size)| (p.to_string(), at, size))
        .into();
        let p = build_own(id, &files, &[0, 0, 1, 2, 2], 0xD0000, &own).unwrap();
        assert_eq!(
            p.mchunks,
            [
                (0, 0x30000),
                (0x30000, 0x10000),
                (0x40000, 0x10000),
                (0x50000, 0x80000)
            ]
        );
        assert_eq!(p.chunks, [vec![0, 3], vec![1], vec![2]]);
        assert_eq!(p.chunk_dat, c);
        let mut ids: Vec<u16> = p.ficm[0x10..].chunks(2).map(|c| le16(c, 0)).collect();
        ids.sort();
        assert_eq!(ids, [0, 0, 1, 2, 2]);
        files[2].1 = 0x30010;
        assert!(build_own(id, &files, &[0, 0, 1, 2, 2], 0xD0000, &own).is_err());
    }

    /// A chunk no file maps to stays empty (no mchunk), as Sony's packages and fix15 leave it (#103).
    #[test]
    fn build_own_keeps_an_empty_chunk_empty() {
        let scenario = |chunks: Vec<u16>| Scenario {
            kind: 0x21,
            initial: 1,
            chunks,
            label: b"s".to_vec(),
        };
        let own = OwnLayout {
            labels: vec![b"a".to_vec(), b"b".to_vec(), b"c".to_vec()],
            masks: vec![1 << 62; 3],
            language_mask: 1 << 62,
            default_language: 0,
            default_scenario: 0,
            scenarios: vec![scenario(vec![0, 1, 2])],
            content_id: String::new(),
            seed: 0,
            key: 0,
            files: Vec::new(),
            scenario_json: None,
        };
        let id = "EP9999-PPSA99999_00-PSVIETHOATEST000";
        let files: Vec<(String, u64, u64)> =
            [("eboot.bin", 0, 0x10000), ("data.bin", 0x10000, 0x10000)]
                .map(|(p, at, size)| (p.to_string(), at, size))
                .into();
        let p = build_own(id, &files, &[0, 2], 0x30000, &own).unwrap();
        assert_eq!(p.chunks, [vec![0, 2], vec![], vec![1]]);
        assert_eq!(p.chunk_size(1), 0);
        let back = OwnLayout::read(&p.chunk_dat, &p.hash_table, &p.ficm, b"")
            .unwrap()
            .unwrap();
        assert_eq!(back.chunk_count(), 3);
        assert_eq!(back.chunk_of("data.bin"), Some(2));
    }
}
