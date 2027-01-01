//! PS4 packages, folders and images: opened as sources, an update merged into its game, a game written as a PS4 fake package.
//! The format work is vendored (`ps5upload_fpkg::ps4_*`); this is the glue and the refusals.

use std::path::Path;

use anyhow::Context;
use ps5upload_fpkg::crypto::DEFAULT_PASSCODE;
use ps5upload_fpkg::ps4_merge::Ps4Merged;
use ps5upload_fpkg::ps4_pkg::{self, Ps4Kind, Ps4Package};
use ps5upload_fpkg::ps4_pkg_write as write;
use ps5upload_fpkg::source::{self, SourceTree};

use crate::convert::{Kind, SourceStamp, open_source, preflight_failed};
use crate::jobs::Ctx;
use crate::preflight::{self, GameInfo};
use crate::{ConvertRequest, Format, JobReport, KrakenLevel};

pub(crate) const UPDATE_ALONE: &str = "a PS4 update holds only the files it changed: merge it into its game (Workbench's Apply patch, or --patch-base <game>); if this folder or image is the whole game with its update installed, say so (Build's switch, or --whole-game)";
pub(crate) const WHOLE_GAME_ONLY: &str = "the whole game with its update installed is converted from a folder, image or archive: not from a .pkg, with a base game, or by another job";
pub(crate) const WHOLE_GAME_NOT_UPDATE: &str = "the whole game with its update installed is for a PS4 source whose param.sfo says it is an update (CATEGORY gp)";
pub(crate) const PKG_ONLY_GAME: &str =
    "only a PS4 game becomes a PS4 package (an add-on goes into a folder)";
pub(crate) const ADDON_FOLDER: &str = "a PS4 add-on's files go into a folder only";
pub(crate) const BASE_PKG: &str = "the game for a PS4 update is its .pkg";
pub(crate) const KEEP_SOURCE: &str = "a PS4 source isn't deleted: its outputs don't keep every container entry (licence, PlayGo, icons)";
pub(crate) const NO_FILES: &str = "this PS4 add-on holds no files to convert: it unlocks content in the game (install it with Install)";
pub(crate) const OPTIONS: &str = "a PS4 game takes no LZ4 or zstd pack, backport, AMPR runtime, metadata, DLC package or DLC strip option";

/// A local `.pkg` whose first bytes are a bare `\x7FCNT` container (a PS5 package's are not).
pub(crate) fn is_ps4_pkg(path: &Path) -> bool {
    use std::io::Read;
    // A PS5 licence-only package starts the same way; its content type (0x74) tells them apart.
    let mut head = [0u8; 0x78];
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pkg"))
        && std::fs::File::open(path)
            .and_then(|mut f| f.read_exact(&mut head))
            .is_ok_and(|()| {
                ps4_pkg::is_ps4_magic(&head[..4])
                    && !ps5upload_fpkg::licence_only::is_licence_only(&head)
            })
}

/// A PS4 update: a `.pkg` (peek only) or a folder on this device (its `param.sfo` only).
pub(crate) fn is_update(path: &Path) -> bool {
    if path.is_dir() {
        return is_update_folder(path);
    }
    is_ps4_pkg(path)
        && ps4_pkg::peek_path(path)
            .ok()
            .flatten()
            .is_some_and(|i| i.kind == Ps4Kind::Patch)
}

fn is_update_folder(path: &Path) -> bool {
    use std::io::Read;
    let sfo = path.join("sce_sys/param.sfo");
    // A FIFO there would block the open.
    if !sfo.is_file() {
        return false;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(sfo)
        .and_then(|f| f.take(source::MAX_PARAM_BYTES).read_to_end(&mut bytes))
        .is_ok()
        && parse_sfo(&bytes).is_some_and(|(params, _)| {
            ps4_pkg::sfo_text(&params, "CATEGORY")
                .is_some_and(|c| Ps4Kind::of_category(&c) == Some(Ps4Kind::Patch))
        })
}

pub(crate) fn open_pkg(path: &Path) -> anyhow::Result<Ps4Package> {
    let file = std::fs::File::open(path).with_context(|| path.display().to_string())?;
    let len = file.metadata()?.len();
    Ps4Package::open(
        Box::new(file),
        len,
        DEFAULT_PASSCODE,
        format!("pkg {}", path.display()),
    )
    .map_err(|e| {
        let addon = ps4_pkg::peek_path(path)
            .ok()
            .flatten()
            .is_some_and(|i| i.kind == Ps4Kind::Addon);
        match addon && e.to_string().contains("holds no files") {
            true => anyhow::anyhow!("{}: {NO_FILES}", path.display()),
            false => anyhow::anyhow!("{}: {e}", path.display()),
        }
    })
}

/// `param.sfo`'s path and values and the title id: a PS4 game's, never a PS5 game's (`PPSA`).
fn sfo_of(tree: &mut dyn SourceTree) -> Option<(String, Params, String)> {
    let path = find(tree, "sce_sys/param.sfo")?;
    let bytes = source::read_small(tree, &path, source::MAX_PARAM_BYTES).ok()?;
    let (params, title_id) = parse_sfo(&bytes)?;
    Some((path, params, title_id))
}

fn parse_sfo(bytes: &[u8]) -> Option<(Params, String)> {
    let params = ps5upload_pkg::sfo_params(bytes).ok()?;
    let title_id = ps4_pkg::sfo_text(&params, "TITLE_ID")
        .or_else(|| {
            ps4_pkg::sfo_text(&params, "CONTENT_ID")
                .map(|c| ps5upload_pkg::kind::title_id_of_content_id(&c))
        })
        .filter(|id| !id.is_empty() && !id.starts_with("PPSA"))?;
    Some((params, title_id))
}

/// The `param.json` bytes a PS4 game's `param.sfo` bytes make; `None`: not a PS4 game's.
pub(crate) fn json_of_sfo(sfo: &[u8]) -> Option<Vec<u8>> {
    let (params, title_id) = parse_sfo(sfo)?;
    made_json(&params, &title_id, Default::default())
}

fn made_json(
    params: &Params,
    title_id: &str,
    mut json: serde_json::Map<String, serde_json::Value>,
) -> Option<Vec<u8>> {
    use serde_json::Value;
    let made = ps5upload_fpkg::ps4_param::param_json(params, title_id);
    if let Ok(Value::Object(made)) = serde_json::from_str(&made) {
        for (k, v) in made {
            json.entry(k).or_insert(v);
        }
    }
    let version = ["APP_VER", "VERSION"]
        .iter()
        .find_map(|k| ps4_pkg::sfo_text(params, k));
    if let Some(v) = version {
        json.entry("contentVersion").or_insert(Value::String(v));
    }
    let mut bytes = serde_json::to_vec_pretty(&Value::Object(json)).ok()?;
    bytes.push(b'\n');
    Some(bytes)
}

fn find(tree: &dyn SourceTree, name: &str) -> Option<String> {
    (tree.files().iter())
        .find(|f| f.path == name)
        .map(|f| f.path.clone())
}

type Params = Vec<(String, ps5upload_pkg::SfoValue)>;

/// `None`: not PS4 (the PS5 paths run unchanged).
pub(crate) fn kind(path: &Path, tree: &mut dyn SourceTree) -> Option<Ps4Kind> {
    if is_ps4_pkg(path) {
        return ps4_pkg::peek_path(path).ok().flatten().map(|i| i.kind);
    }
    // A PS5 game's `param.json` names a PS5 title id (a PS4 one's, generated by us or a tool, stays PS4).
    if let Some(json) = find(tree, "sce_sys/param.json")
        && let Ok(bytes) = source::read_small(tree, &json, preflight::MAX_PARAM_JSON)
        && preflight::parse_param(&bytes)
            .title_id
            .is_some_and(|id| id.starts_with("PPSA"))
    {
        return None;
    }
    let (_, params, _) = sfo_of(tree)?;
    let category = ps4_pkg::sfo_text(&params, "CATEGORY").unwrap_or_default();
    Some(Ps4Kind::of_category(&category).unwrap_or(Ps4Kind::Game))
}

/// The `sce_sys/param.json` a PS4 game needs, made from its `param.sfo`: its path and bytes. A real dump's own
/// `param.json` holds only `gameIntent`: it is kept and gets what it lacks. `None`: it has a title id already.
fn generated(tree: &mut dyn SourceTree) -> Option<(String, Vec<u8>)> {
    use serde_json::{Map, Value};
    let (sfo, params, title_id) = sfo_of(tree)?;
    let existing = find(tree, "sce_sys/param.json");
    let mut json = Map::new();
    if let Some(path) = &existing {
        let bytes = source::read_small(tree, path, preflight::MAX_PARAM_JSON).ok()?;
        let info = preflight::parse_param(&bytes);
        if info.title_id.is_some() {
            return None;
        }
        if let Some(Value::Object(own)) = info.param_json {
            json = own;
        }
    }
    let bytes = made_json(&params, &title_id, json)?;
    let path =
        existing.unwrap_or_else(|| format!("{}param.json", &sfo[..sfo.len() - "param.sfo".len()]));
    Some((path, bytes))
}

/// `tree`'s files with `path` at `size`.
fn listing(tree: &dyn SourceTree, path: &str, size: usize) -> Vec<source::SourceFile> {
    let mut files: Vec<_> = (tree.files().iter())
        .filter(|f| f.path != path)
        .cloned()
        .collect();
    files.push(source::SourceFile {
        path: path.into(),
        size: size as u64,
    });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// A tree that also serves a generated `param.json`; the tree beneath stays usable after it.
struct WithJson<'a> {
    inner: &'a mut dyn SourceTree,
    files: Vec<source::SourceFile>,
    path: String,
    json: Vec<u8>,
}

impl SourceTree for WithJson<'_> {
    fn release(&mut self) {
        self.inner.release();
    }
    fn files(&self) -> &[source::SourceFile] {
        &self.files
    }
    fn empty_dirs(&self) -> &[String] {
        self.inner.empty_dirs()
    }
    fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
        match path == self.path {
            true => Ok(self.json.clone()),
            false => self.inner.read(path),
        }
    }
    fn describe(&self) -> String {
        self.inner.describe()
    }
}

/// The game's facts; the tree stays as it is (the generated `param.json` is only read, not listed).
pub(crate) fn input(
    kind: Ps4Kind,
    path: &Path,
    tree: &mut dyn SourceTree,
) -> (GameInfo, Vec<String>) {
    if kind == Ps4Kind::Addon
        && let Some(peek) = ps4_pkg::peek_path(path).ok().flatten()
    {
        let info = GameInfo {
            title_id: Some(peek.title_id()),
            content_id: Some(peek.content_id.clone()),
            additional_content: true,
            ..GameInfo::default()
        };
        return (info, Vec::new());
    }
    let (mut info, findings) = match generated(tree) {
        Some((path, json)) => {
            let files = listing(tree, &path, json.len());
            preflight::input(&mut WithJson {
                inner: tree,
                files,
                path,
                json,
            })
        }
        None => preflight::input(tree),
    };
    // The generated `param.json` has none; the package writer takes it from `param.sfo` too (#122).
    if info.content_id.is_none() {
        info.content_id =
            sfo_of(tree).and_then(|(_, params, _)| ps4_pkg::sfo_text(&params, "CONTENT_ID"));
    }
    (info, findings)
}

/// `tree` with the `sce_sys/param.json` a PS4 game lacks and its `param.sfo` without a malformed
/// `SERVICE_ID_ADDCONT_ADD_n` (#124; the package writer blanks it too), and the keys blanked.
pub(crate) fn with_param_json(
    mut tree: Box<dyn SourceTree>,
) -> anyhow::Result<(Box<dyn SourceTree>, Vec<String>)> {
    let mut over = std::collections::HashMap::new();
    let mut blanked = Vec::new();
    if let Some(path) = find(tree.as_ref(), "sce_sys/param.sfo")
        && let Ok(mut sfo) = source::read_small(tree.as_mut(), &path, source::MAX_PARAM_BYTES)
    {
        blanked = ps5upload_fpkg::ps4_merge::blank_addcont(&mut sfo);
        if !blanked.is_empty() {
            over.insert(path, sfo.into());
        }
    }
    let mut files = tree.files().to_vec();
    if let Some((path, json)) = generated(tree.as_mut()) {
        files = listing(tree.as_ref(), &path, json.len());
        over.insert(path, json.into());
    }
    if over.is_empty() {
        return Ok((tree, blanked));
    }
    Ok((
        crate::lz4::overlay_without(tree, files, over, |_| false),
        blanked,
    ))
}

/// `update` merged into `game` (a PS4 game `.pkg`): the game at the update's version.
pub(crate) fn open_merged(
    update: &Path,
    game: &Path,
    ctx: &Ctx,
) -> anyhow::Result<(Box<dyn SourceTree>, SourceStamp)> {
    // First: the Queue tells a refused merge from a Make patch by this line too.
    ctx.log(format!(
        "PS4 merge: {} into {}",
        update.display(),
        game.display()
    ));
    let is_game = is_ps4_pkg(game)
        && ps4_pkg::peek_path(game)
            .ok()
            .flatten()
            .is_some_and(|i| i.kind == Ps4Kind::Game);
    if !is_game {
        return Err(preflight_failed(vec![BASE_PKG.into()]));
    }
    let kind = Kind::of(update)?;
    let stamp = SourceStamp::take(update, kind)?.with_parts(&[game.to_path_buf()])?;
    let merged = Ps4Merged::new(
        open_source(game, Kind::Pkg, ctx.cancel)?,
        open_source(update, kind, ctx.cancel)?,
    )
    .map_err(|e| anyhow::anyhow!("{}: {e}", update.display()))?;
    let m = merged.info();
    ctx.log(format!(
        "PS4 merge: {} {} -> {}, {} replaced, {} added",
        m.title_id, m.game_version, m.update_version, m.replaced, m.added
    ));
    if !m.blanked.is_empty() {
        ctx.log(format!(
            "PS4 merge: blanked malformed {} in the update's param.sfo",
            m.blanked.join(", ")
        ));
    }
    Ok((Box::new(merged), stamp))
}

pub(crate) fn refusal(req: &ConvertRequest, kind: Ps4Kind) -> Option<&'static str> {
    let pack = req.lz4.is_some() || req.zstd_pack || req.format == Format::Lz4;
    if kind == Ps4Kind::Patch && req.patch_base.is_none() {
        Some(UPDATE_ALONE)
    } else if kind == Ps4Kind::Addon && (req.format != Format::Folder || pack) {
        Some(ADDON_FOLDER)
    } else if req.format == Format::Pkg && kind != Ps4Kind::Game {
        Some(PKG_ONLY_GAME)
    } else if req.delete_source {
        Some(KEEP_SOURCE)
    } else if pack
        || req.zstd_unpack
        || req.remove_backport
        || req.restore_metadata
        || req.strip_dlc_emu
        || req.entitlement_key.is_some()
        || !req.dlc.is_empty()
        || req.pack_profile.is_some()
    {
        Some(OPTIONS)
    } else {
        None
    }
}

/// The zlib level of a PS4 package's image for Build's (Kraken) level chips.
pub(crate) fn zlib_level(level: KrakenLevel) -> u32 {
    match level {
        KrakenLevel::Stored => 0,
        KrakenLevel::Fast => 1,
        KrakenLevel::Balanced => 6,
        KrakenLevel::Smallest => 9,
    }
}

/// What [`package`] checks of `tree` before writing (Edit's rebuild check too): findings, its bytes and the room it needs.
pub(crate) fn package_check(source: &Path, tree: &mut dyn SourceTree) -> (Vec<String>, u64, u64) {
    let mut findings: Vec<String> = write::refusal(tree).into_iter().collect();
    // The checks of a folder or image target, on the tree with its param.json.
    findings.extend(input(Ps4Kind::Game, source, tree).1);
    if !tree.files().iter().any(|f| f.path == "eboot.bin") {
        findings.push("a PS4 game needs an eboot.bin in its root".into());
    }
    // The image stores every file in 64 KiB blocks.
    let size = (tree.files().iter()).fold(0u64, |s, f| {
        s.saturating_add(f.size.div_ceil(65536).saturating_mul(65536))
    });
    (
        findings,
        size,
        crate::package::room(size.saturating_add(64 << 20)),
    )
}

/// A PS4 game (or a merged one) written as a PS4 fake package, read back and compared;
/// `in_place` (Edit's rebuild) puts it over the source once it verifies.
pub(crate) fn package(
    req: &ConvertRequest,
    ctx: &Ctx,
    mut tree: Box<dyn SourceTree>,
    out: &Path,
    stamp: &SourceStamp,
    in_place: bool,
) -> anyhow::Result<JobReport> {
    if crate::remote::is_remote(out) {
        return Err(preflight_failed(vec![
            "a PS4 package is written on this device".into(),
        ]));
    }
    ctx.progress("preflight", 1, 1);
    let mut findings = match in_place {
        true => Vec::new(),
        false => preflight::output(&req.source, out, Format::Pkg),
    };
    ctx.progress("check", 1, 1);
    let (checks, size, room) = package_check(&req.source, tree.as_mut());
    findings.extend(checks);
    let dir = out.parent().expect("output_path gives a parent");
    // U7: so a probe that fails because the drive went away says so.
    #[cfg(target_os = "freebsd")]
    ctx.watch(dir);
    let checked = preflight::destination(dir, room, size, ctx.cancel);
    for note in checked.notes {
        ctx.log(note);
    }
    findings.extend(checked.findings);
    if !findings.is_empty() {
        return Err(preflight_failed(findings));
    }
    ctx.progress("plan", 1, 1);
    ctx.check()?;
    // No shadowing: `file` must drop before `part`, which deletes the `.part`.
    #[cfg_attr(not(target_os = "freebsd"), allow(unused_mut))]
    let (mut part, mut file) =
        crate::finalize::Part::create_file(&crate::finalize::part_path(out, ctx.job))?;
    #[cfg(target_os = "freebsd")]
    part.set_dest(&checked.dest.context("the destination was not probed")?);
    let image = std::cell::Cell::new(0u64);
    let written = write::write(
        tree.as_mut(),
        &mut file,
        &write::Options {
            zlib_level: zlib_level(req.kraken_level),
            ..Default::default()
        },
        // The package stages: writing the image is "compress", hashing it "write".
        &mut |step, done, of| match step {
            write::Step::Write => {
                image.set(of);
                ctx.progress("compress", done, of);
            }
            write::Step::Hash => ctx.progress("write", done, of),
        },
        ctx.cancel,
    )
    .map_err(|e| anyhow::anyhow!("writing the PS4 package: {e}"))?;
    ctx.log(format!("PS4 package: {}", written.content_id));
    ctx.log(format!(
        "PS4 package: PlayGo: {} chunk{}",
        written.chunks,
        if written.chunks == 1 { "" } else { "s" }
    ));
    if let Some(path) = &written.left_out_trophy {
        ctx.log(format!(
            "PS4 package: left out {path}, an extra trophy file added by the dump"
        ));
    }
    if !written.blanked.is_empty() {
        ctx.log(format!(
            "PS4 package: blanked malformed {} in param.sfo",
            written.blanked.join(", ")
        ));
    }
    // ponytail: the vendored writer's own `sync_all` and `set_len` have no U4 retries nor SyncEvery; the upgrade is a vendor patch.
    #[cfg(target_os = "freebsd")]
    if matches!(
        crate::durable::sync_retry(&file, false, ctx.cancel).context("syncing the package")?,
        crate::durable::Synced::Retried
    ) {
        return Err(crate::durable::retried_sync().into());
    }
    #[cfg(not(target_os = "freebsd"))]
    crate::extract::sync_file(&file).context("syncing the package")?;
    drop(file);
    ctx.check()?;
    write::read_back(
        part.path(),
        &written,
        &mut |done, of| ctx.progress("verify", done, of),
        ctx.cancel,
    )
    .map_err(|e| anyhow::anyhow!("reading the PS4 package back: {e}"))?;
    ctx.log(format!(
        "PS4 package: read back {} files: match",
        written.files.len()
    ));
    ctx.progress("finalize", 0, 1);
    ctx.check()?;
    stamp.check()?;
    let summary = crate::verify::summary(tree.files(), crate::verify::Mode::Full);
    // The source's handles close before `Part::replace` renames over it (Windows refuses otherwise).
    drop(tree);
    let mut checks = Vec::new();
    if in_place {
        if let Some(why) = crate::edit_job::smp_finding(out) {
            anyhow::bail!("{why}; the source was not replaced");
        }
        if let Some(backup) = part.replace(out)? {
            ctx.log(format!(
                "in place: the original package is still at {}; delete it once the new one works",
                backup.display()
            ));
        }
        checks.push(format!("replaced {} with the verified copy", out.display()));
    } else {
        part.publish(out)?;
        checks.push(format!("published {}", out.display()));
    }
    ctx.progress("finalize", 1, 1);
    Ok(JobReport {
        output: out.to_path_buf(),
        bytes: written.size,
        files: written.files.len() as u64,
        checks,
        verify: summary,
        source_bytes: size,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;

    use ps5upload_fpkg::ps4_pkg_write::{SfoField, param_sfo};

    use super::*;
    use crate::Event;

    const CONTENT_ID: &str = "UP0000-CUSA01234_00-TESTGAME00000000";

    fn put(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn data(seed: u8, len: usize) -> Vec<u8> {
        (0..len).map(|i| (i as u8).wrapping_mul(seed)).collect()
    }

    /// A PS4 game folder at `version`: `param.sfo` (CATEGORY `category`) and the given files.
    fn game(root: &Path, version: &str, category: &str, files: &[(&str, Vec<u8>)]) {
        let sfo = param_sfo(&[
            ("APP_VER", SfoField::Text(version, 8)),
            ("CATEGORY", SfoField::Text(category, 4)),
            ("CONTENT_ID", SfoField::Text(CONTENT_ID, 48)),
            ("TITLE", SfoField::Text("Test Game", 128)),
            ("TITLE_ID", SfoField::Text("CUSA01234", 12)),
        ])
        .unwrap();
        put(root, "sce_sys/param.sfo", &sfo);
        for (rel, bytes) in files {
            put(root, rel, bytes);
        }
    }

    fn request(source: &Path, format: &str, output: &Path) -> ConvertRequest {
        serde_json::from_value(serde_json::json!({
            "source": source, "format": format, "output": output
        }))
        .unwrap()
    }

    fn run(req: &ConvertRequest) -> anyhow::Result<JobReport> {
        let cancel = AtomicBool::new(false);
        let emit: Box<dyn Fn(Event) + Send + Sync> = Box::new(|_| {});
        crate::convert::run(req, &Ctx::new(1, &emit, &cancel))
    }

    /// Every file under `root` (relative path -> bytes).
    fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut all = BTreeMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    let rel = p
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    all.insert(rel, std::fs::read(&p).unwrap());
                }
            }
        }
        all
    }

    fn refused(req: &ConvertRequest, why: &str) {
        let e = format!("{:#}", run(req).unwrap_err());
        assert!(e.contains(why), "{e}");
    }

    fn files_v1() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            ("eboot.bin", data(3, 70_000)),
            ("data/a.bin", data(5, 150_000)),
            ("data/b.bin", data(7, 90_000)),
        ]
    }

    /// A game folder as a PS4 package.
    fn pkg_of(dir: &Path, name: &str, version: &str, files: &[(&str, Vec<u8>)]) -> PathBuf {
        let src = dir.join(format!("{name}-src"));
        game(&src, version, "gd", files);
        let out = dir.join(format!("{name}.pkg"));
        run(&request(&src, "pkg", &out)).unwrap();
        out
    }

    /// A plain ELF fails with CE-100008-9 on the console (#131).
    #[test]
    fn unsigned_executables_are_signed() {
        const SELF: [u8; 4] = [0x4F, 0x15, 0x3D, 0x1D];
        let elf = crate::fself::tests::elf;
        let dir = crate::test_dir("ps4-fself");
        let src = dir.join("src");
        let files = [
            ("eboot.bin", elf(0xFE00)),
            ("sce_module/libc.prx", elf(0xFE18)),
            ("data/a.bin", data(5, 90_000)),
        ];
        game(&src, "01.00", "gd", &files);
        // A dumper's unsigned copy: not listed, kept in a folder, not packaged.
        let spare = "decrypted/eboot.bin";
        put(&src, spare, &elf(0xFE00));
        // The game's own file there has no original beside it: it stays.
        let own = "decrypted/level.dat";
        put(&src, own, &data(3, 5000));
        let unsigned = |path: &Path| crate::inspect_with(path, None).unwrap().unsigned;
        assert_eq!(unsigned(&src), ["eboot.bin", "sce_module/libc.prx"]);

        let folder = dir.join("folder");
        run(&request(&src, "folder", &folder)).unwrap();
        let signed = tree(&folder);
        assert!(signed["eboot.bin"].starts_with(&SELF));
        assert!(signed["sce_module/libc.prx"].starts_with(&SELF));
        assert_eq!(signed["data/a.bin"], files[2].1);
        assert_eq!(signed[spare], elf(0xFE00));

        // Through the package the same bytes; an executable signed already stays as it is.
        let pkg = dir.join("game.pkg");
        run(&request(&src, "pkg", &pkg)).unwrap();
        assert!(unsigned(&pkg).is_empty());
        let back = dir.join("back");
        run(&request(&pkg, "folder", &back)).unwrap();
        let back = tree(&back);
        assert!(!back.contains_key(spare));
        assert_eq!(back[own], data(3, 5000));
        for (path, _) in &files {
            assert_eq!(back[*path], signed[*path], "{path}");
        }
        // The source is never touched.
        assert_eq!(tree(&src)["eboot.bin"], files[0].1);
    }

    #[test]
    fn game_round_trips_through_a_ps4_package() {
        let dir = crate::test_dir("ps4-round");
        let src = dir.join("src");
        game(&src, "01.00", "gd", &files_v1());

        // Build offers FPKG only for a game with a content ID (#122).
        let found = crate::inspect_with(&src, None).unwrap();
        assert_eq!(found.content_id.as_deref(), Some(CONTENT_ID));

        // Folder -> folder: only the generated param.json is new.
        let copy = dir.join("copy");
        run(&request(&src, "folder", &copy)).unwrap();
        let (before, after) = (tree(&src), tree(&copy));
        let added: Vec<&String> = after.keys().filter(|k| !before.contains_key(*k)).collect();
        assert_eq!(added, ["sce_sys/param.json"]);
        assert!(before.iter().all(|(k, v)| after[k] == *v));

        // Folder -> pkg -> read back as a PS4 game -> folder with the same game files.
        let pkg = dir.join("game.pkg");
        run(&request(&src, "pkg", &pkg)).unwrap();
        let found = crate::inspect_with(&pkg, None).unwrap();
        assert_eq!(found.ps4_kind, Some(Ps4Kind::Game));
        assert_eq!(found.title_id.as_deref(), Some("CUSA01234"));
        let back = dir.join("back");
        run(&request(&pkg, "folder", &back)).unwrap();
        let out = tree(&back);
        assert!(out.contains_key("sce_sys/param.json"));
        // The package rewrites param.sfo (PUBTOOLINFO).
        for (k, v) in before.iter().filter(|(k, _)| *k != "sce_sys/param.sfo") {
            assert_eq!(out[k], *v, "{k}");
        }

        // Edit's rebuild: the package replaced by a PS4 package with the change.
        let added = dir.join("c.bin");
        std::fs::write(&added, data(9, 40_000)).unwrap();
        let mut edit = request(&pkg, "pkg", &pkg);
        edit.edit_rebuild = true;
        edit.edits = vec![
            crate::Edit::Delete {
                path: "data/b.bin".into(),
            },
            crate::Edit::Add {
                from: added,
                to: "data/c.bin".into(),
            },
        ];
        run(&edit).unwrap();
        assert_eq!(
            crate::inspect_with(&pkg, None).unwrap().ps4_kind,
            Some(Ps4Kind::Game)
        );
        let again = dir.join("again");
        run(&request(&pkg, "folder", &again)).unwrap();
        let out = tree(&again);
        assert!(!out.contains_key("data/b.bin"));
        assert_eq!(out["data/c.bin"], data(9, 40_000));
        assert_eq!(out["data/a.bin"], before["data/a.bin"]);
    }

    #[test]
    fn update_merges_into_its_game() {
        let dir = crate::test_dir("ps4-merge");
        let base = pkg_of(&dir, "game", "01.00", &files_v1());
        let changed = data(11, 120_000);
        let new = data(13, 50_000);
        let update = pkg_of(
            &dir,
            "update",
            "01.01",
            &[
                ("eboot.bin", data(3, 70_000)),
                ("data/a.bin", changed.clone()),
                ("data/c.bin", new.clone()),
            ],
        );
        // The writer makes games only: the package becomes an update by its container's CATEGORY and type.
        let mut bytes = std::fs::read(&update).unwrap();
        let sfo_at = bytes.windows(4).position(|w| w == b"\0PSF").unwrap();
        let gd = bytes[sfo_at..]
            .windows(4)
            .position(|w| w == b"gd\0\0")
            .unwrap()
            + sfo_at;
        bytes[gd..gd + 2].copy_from_slice(b"gp");
        bytes[0x74..0x78].copy_from_slice(&0x1Eu32.to_be_bytes());
        std::fs::write(&update, bytes).unwrap();
        assert_eq!(
            crate::inspect_with(&update, None).unwrap().ps4_kind,
            Some(Ps4Kind::Patch)
        );

        refused(
            &request(&update, "folder", &dir.join("alone")),
            UPDATE_ALONE,
        );
        // The update as a folder, with the `param.json` a real dump carries (issue #126).
        let folder = dir.join("update-folder");
        game(
            &folder,
            "01.01",
            "gp",
            &[
                ("eboot.bin", data(3, 70_000)),
                ("data/a.bin", changed.clone()),
                ("data/c.bin", new.clone()),
                ("sce_sys/param.json", br#"{"gameIntent":{}}"#.to_vec()),
            ],
        );
        refused(
            &request(&folder, "folder", &dir.join("alone")),
            UPDATE_ALONE,
        );

        let check = |out: &Path| {
            let merged = tree(out);
            assert_eq!(merged["data/a.bin"], changed);
            assert_eq!(merged["data/c.bin"], new);
            assert_eq!(merged["data/b.bin"], files_v1()[2].1);
            let params = ps5upload_pkg::sfo_params(&merged["sce_sys/param.sfo"]).unwrap();
            let text = |k| ps4_pkg::sfo_text(&params, k).unwrap();
            assert_eq!(
                (text("CATEGORY"), text("APP_VER")),
                ("gd".into(), "01.01".into())
            );
            let json = preflight::parse_param(&merged["sce_sys/param.json"]);
            assert_eq!(json.title_id.as_deref(), Some("CUSA01234"));
            assert_eq!(json.param_json.unwrap()["contentVersion"], "01.01");
        };
        for (name, source) in [("file", &update), ("dir", &folder)] {
            let out = dir.join(format!("merged-{name}"));
            let mut req = request(source, "folder", &out);
            req.patch_base = Some(base.clone());
            run(&req).unwrap();
            check(&out);

            let pkg = dir.join(format!("merged-{name}.pkg"));
            let mut req = request(source, "pkg", &pkg);
            req.patch_base = Some(base.clone());
            run(&req).unwrap();
            let back = dir.join(format!("back-{name}"));
            run(&request(&pkg, "folder", &back)).unwrap();
            check(&back);
        }
        let mut req = request(&folder, "pkg", &folder.join("in.pkg"));
        req.patch_base = Some(base);
        refused(&req, "is inside the source folder");
    }

    #[test]
    fn whole_game_converts_a_gp_folder_and_only_that() {
        let dir = crate::test_dir("ps4-whole");
        let src = dir.join("src");
        game(&src, "01.01", "gp", &[("eboot.bin", data(3, 70_000))]);
        let before = tree(&src);
        refused(&request(&src, "folder", &dir.join("no")), UPDATE_ALONE);
        let whole = |source: &Path, format: &str, out: &Path| {
            let mut req = request(source, format, out);
            req.whole_game = true;
            req
        };
        let category = |out: &Path| {
            let params = ps5upload_pkg::sfo_params(&tree(out)["sce_sys/param.sfo"]).unwrap();
            ps4_pkg::sfo_text(&params, "CATEGORY").unwrap()
        };
        run(&whole(&src, "folder", &dir.join("out"))).unwrap();
        assert_eq!(category(&dir.join("out")), "gd");
        run(&whole(&src, "pkg", &dir.join("out.pkg"))).unwrap();
        run(&request(&dir.join("out.pkg"), "folder", &dir.join("back"))).unwrap();
        assert_eq!(category(&dir.join("back")), "gd");
        assert_eq!(tree(&src), before);

        let mut req = whole(&src, "folder", &dir.join("base"));
        req.patch_base = Some(dir.join("out.pkg"));
        refused(&req, WHOLE_GAME_ONLY);
        let gd = whole(&dir.join("out"), "folder", &dir.join("gd"));
        refused(&gd, WHOLE_GAME_NOT_UPDATE);
    }

    #[test]
    fn merge_blanks_a_malformed_addcont_service_id() {
        let sfo = param_sfo(&[
            ("CATEGORY", SfoField::Text("gp", 4)),
            ("SERVICE_ID_ADDCONT_ADD_1", SfoField::Text("\n\n\n", 20)),
            (
                "SERVICE_ID_ADDCONT_ADD_2",
                SfoField::Text("EP0001-CUSA12345_00", 20),
            ),
        ])
        .unwrap();
        let (out, blanked) = ps5upload_fpkg::ps4_merge::with_category(&sfo, "gd").unwrap();
        assert_eq!(blanked, ["SERVICE_ID_ADDCONT_ADD_1"]);
        let p = ps5upload_pkg::sfo_params(&out).unwrap();
        let t = |k| ps4_pkg::sfo_text(&p, k).unwrap_or_default();
        assert_eq!(t("SERVICE_ID_ADDCONT_ADD_1"), "");
        assert_eq!(t("SERVICE_ID_ADDCONT_ADD_2"), "EP0001-CUSA12345_00");
    }

    #[test]
    fn with_param_json_serves_a_blanked_sfo_of_the_same_size() {
        let dir = crate::test_dir("ps4-addcont");
        let sfo = param_sfo(&[
            ("CATEGORY", SfoField::Text("gd", 4)),
            ("SERVICE_ID_ADDCONT_ADD_1", SfoField::Text("\n\n\n", 20)),
            ("TITLE_ID", SfoField::Text("CUSA01234", 12)),
        ])
        .unwrap();
        put(&dir, "sce_sys/param.sfo", &sfo);
        let tree = open_source(&dir, Kind::Folder, &AtomicBool::new(false)).unwrap();
        let (mut tree, blanked) = with_param_json(tree).unwrap();
        assert_eq!(blanked, ["SERVICE_ID_ADDCONT_ADD_1"]);
        let got = source::read_small(tree.as_mut(), "sce_sys/param.sfo", 1 << 20).unwrap();
        assert_eq!(got.len(), sfo.len());
        let p = ps5upload_pkg::sfo_params(&got).unwrap();
        let t = ps4_pkg::sfo_text(&p, "SERVICE_ID_ADDCONT_ADD_1");
        assert_eq!(t.unwrap_or_default(), "");
    }

    #[test]
    fn param_json_with_a_title_id_stays_ps5() {
        let dir = crate::test_dir("ps4-ps5");
        game(&dir, "01.00", "gd", &files_v1());
        put(&dir, "sce_sys/param.json", br#"{"titleId":"PPSA01234"}"#);
        assert_eq!(
            kind(
                &dir,
                &mut *open_source(&dir, Kind::Folder, &AtomicBool::new(false)).unwrap()
            ),
            None
        );
        // A PS4 title id in param.json (ours, generated) keeps it PS4.
        put(&dir, "sce_sys/param.json", br#"{"titleId":"CUSA01234"}"#);
        let mut tree = open_source(&dir, Kind::Folder, &AtomicBool::new(false)).unwrap();
        assert_eq!(kind(&dir, &mut *tree), Some(Ps4Kind::Game));
    }

    #[test]
    fn refusals() {
        let dir = crate::test_dir("ps4-refuse");
        let src = dir.join("src");
        game(&src, "01.00", "gd", &files_v1());
        let mut lz4 = request(&src, "folder", &dir.join("lz4"));
        lz4.lz4 = Some(crate::Lz4Mode::Pack);
        refused(&lz4, OPTIONS);

        let update = dir.join("update");
        game(&update, "01.01", "gp", &[("data/a.bin", data(1, 10))]);
        refused(&request(&update, "folder", &dir.join("u")), UPDATE_ALONE);

        let addon = dir.join("addon");
        game(&addon, "01.00", "ac", &[("dlc/x.bin", data(1, 10))]);
        refused(
            &request(&addon, "exfat", &dir.join("a.exfat")),
            ADDON_FOLDER,
        );
        refused(&request(&addon, "pkg", &dir.join("a.pkg")), ADDON_FOLDER);

        let mut keep = request(&src, "folder", &dir.join("k"));
        keep.delete_source = true;
        refused(&keep, KEEP_SOURCE);
    }
}
