//! DLC embedded in a game dump, from three traces merged by content id: `dlc_emu.ini`'s `[PSAC]` and `[PSAL]` sections, a DLC's own `sce_sys/param.*` anywhere but the game's own (a `param.sfo` of CATEGORY `ac`, else a content id not the game's), and content-id folders.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, bail};
use ps5upload_fpkg::source::{SourceFile, SourceTree};
use serde::Serialize;

use crate::jobs::Ctx;
use crate::preflight::MAX_PARAM_JSON;
use crate::{ConvertRequest, JobReport};

/// One DLC found in a dump.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dlc {
    pub content_id: String,
    /// The content id's last 16 characters, which tell a game's DLCs apart.
    pub label: String,
    pub name: Option<String>,
    /// The folder it sits in, when it has its own (else its files are merged in the game's).
    pub folder: Option<String>,
    /// Bytes under `folder`.
    pub bytes: u64,
    /// Its `dlc_emu.ini` `download_status` (`NO_EXTRA_DATA`: an entitlement only).
    pub emulated: Option<String>,
    /// The `dlc_emu.ini` section listing it (`PSAC` or `PSAL`): a `.pkg` of its own can be built
    /// ([`crate::ConvertRequest::dlc`]).
    pub section: Option<String>,
}

/// The DLC emulator's list, at the game root.
pub(crate) const DLC_EMU: &str = "dlc_emu.ini";
/// A list of a few hundred DLC is a few KiB; anything bigger is not one.
pub(crate) const MAX_DLC_EMU: u64 = 1024 * 1024;

/// Every DLC in `tree`, by content id. `game` is the game's own content id.
pub(crate) fn find(tree: &mut dyn SourceTree, game: Option<&str>) -> Vec<Dlc> {
    let mut found: BTreeMap<String, Dlc> = BTreeMap::new();
    let mut add = |id: String,
                   name: Option<String>,
                   folder: Option<String>,
                   emulated: Option<String>,
                   section: Option<String>| {
        if game == Some(id.as_str()) {
            return;
        }
        let d = found.entry(id.clone()).or_insert_with(|| Dlc {
            label: id[id.len() - 16..].to_string(),
            content_id: id,
            name: None,
            folder: None,
            bytes: 0,
            emulated: None,
            section: None,
        });
        d.name = d.name.take().or(name);
        d.folder = d.folder.take().or(folder);
        d.emulated = d.emulated.take().or(emulated);
        d.section = d.section.take().or(section);
    };

    let files = tree.files().to_vec();
    // What the DLC emulator unlocks.
    for e in emulator_list(tree, &files) {
        let folder = e.data_folder(&files);
        add(
            e.id,
            e.title,
            folder,
            Some(e.status),
            Some(e.section.into()),
        );
    }
    // Folders named by a content id, at any depth.
    for f in &files {
        let parts: Vec<&str> = f.path.split('/').collect();
        for i in 0..parts.len() - 1 {
            if let Some(id) = content_id_of(parts[i]) {
                add(id, None, Some(parts[..=i].join("/")), None, None);
            }
        }
    }
    // Metadata other than the game's own.
    for f in &files {
        let lower = f.path.to_ascii_lowercase();
        let json = lower.ends_with("sce_sys/param.json");
        if !(json || lower.ends_with("sce_sys/param.sfo")) || f.path == "sce_sys/param.json" {
            continue;
        }
        if f.size > MAX_PARAM_JSON {
            continue;
        }
        let Ok(bytes) = tree.read(&f.path) else {
            continue;
        };
        let meta = if json {
            from_json(&bytes).map(|(id, name)| (id, name, None))
        } else {
            from_sfo(&bytes)
        };
        let Some((id, name, category)) = meta else {
            continue;
        };
        let is_dlc = match category.as_deref() {
            Some(c) => c.starts_with("ac"),
            None => game.is_some_and(|g| g != id),
        };
        if is_dlc {
            // `<folder>/sce_sys/param.*`; none when it is the game root's.
            let folder = f.path.rsplitn(3, '/').nth(2).map(str::to_string);
            add(id, name, folder, None, None);
        }
    }

    let mut dlcs: Vec<Dlc> = found.into_values().collect();
    for d in &mut dlcs {
        if let Some(folder) = &d.folder {
            let under = format!("{folder}/");
            d.bytes = files
                .iter()
                .filter(|f| f.path.starts_with(&under))
                .fold(0u64, |sum, f| sum.saturating_add(f.size));
        }
    }
    dlcs
}

/// One `[PSAC]` (additional content) or `[PSAL]` (a licence) section of a `dlc_emu.ini`: the add-ons a package can carry.
struct Entry {
    id: String,
    section: &'static str,
    /// `INSTALLED` when unset, as the emulator reads it.
    status: String,
    mount: Option<String>,
    /// The `#` comment right above the section (the DLC's name in some releases).
    title: Option<String>,
    /// `entitlement_key=` as written: the DLC package's licence key.
    key: Option<String>,
}

impl Entry {
    /// The game folder `mount_point` (`/app0/<folder>`) names, when it is a plain path.
    fn mount_folder(&self) -> Option<String> {
        let folder = self
            .mount
            .as_deref()?
            .strip_prefix("/app0/")?
            .trim_end_matches('/');
        let ok = !folder.is_empty()
            && folder
                .split('/')
                .all(|p| !p.is_empty() && p != "." && p != "..");
        ok.then(|| folder.to_string())
    }

    /// The game folder `mount_point` (`/app0/<folder>`) names, when the entry has data and the folder holds files.
    fn data_folder(&self, files: &[SourceFile]) -> Option<String> {
        if self.section != "PSAC" || self.status.eq_ignore_ascii_case("NO_EXTRA_DATA") {
            return None;
        }
        let folder = self.mount_folder()?;
        let under = format!("{folder}/");
        files
            .iter()
            .any(|f| f.path.starts_with(&under))
            .then_some(folder)
    }
}

/// The root `dlc_emu.ini`'s entries; none when there is none (or it is too big to be one).
fn emulator_list(tree: &mut dyn SourceTree, files: &[SourceFile]) -> Vec<Entry> {
    match files.iter().find(|f| f.path.eq_ignore_ascii_case(DLC_EMU)) {
        Some(f) if f.size <= MAX_DLC_EMU => tree
            .read(&f.path)
            .map(|b| entries(&String::from_utf8_lossy(&b)))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Every `[PSAC]` and `[PSAL]` section with a content id, in order, the first of a repeated id kept.
fn entries(text: &str) -> Vec<Entry> {
    // (section, comment above it, keys)
    type Section = (String, Option<String>, Vec<(String, String)>);
    let mut sections: Vec<Section> = Vec::new();
    let mut comment = None;
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if let Some(c) = line.strip_prefix('#').or_else(|| line.strip_prefix(';')) {
            // A name, not a commented-out key or a rule line.
            comment = Some(c.trim().to_string())
                .filter(|c| !c.contains('=') && c.chars().any(char::is_alphanumeric));
            continue;
        }
        // `[PSAC] ; note` too: what follows the `]` is ignored.
        if let Some((head, _)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) {
            sections.push((head.trim().to_ascii_uppercase(), comment.take(), Vec::new()));
        } else if let (Some((k, v)), Some(s)) = (line.split_once('='), sections.last_mut()) {
            s.2.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
        comment = None;
    }
    let mut out: Vec<Entry> = Vec::new();
    for (head, title, keys) in sections {
        let section = match head.as_str() {
            "PSAC" => "PSAC",
            "PSAL" => "PSAL",
            _ => continue,
        };
        let key = |k: &str| keys.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        let Some(id) = key("content_id").as_deref().and_then(content_id_of) else {
            continue;
        };
        if out.iter().any(|e| e.id == id) {
            continue;
        }
        out.push(Entry {
            id,
            section,
            status: key("download_status")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "INSTALLED".into()),
            mount: key("mount_point"),
            title,
            key: key("entitlement_key"),
        });
    }
    out
}

const EMU_DIRS: [&str; 2] = ["fakelib", "fakelib2"];
const EMU_EXTS: [&str; 2] = ["sprx", "prx"];
const EMU_MODULES: [&str; 3] = [
    "libsceappcontent",
    "libscenpentitlementaccess",
    "libscegameupdate",
];

/// `tree` without the DLC emulator (`dlc_emu.ini`, its `fakelib` modules, the data folders of
/// the DLC `package` would package) and the paths left out; none when it has no root `dlc_emu.ini`.
pub(crate) fn strip_emu(
    mut tree: Box<dyn SourceTree>,
) -> anyhow::Result<(Box<dyn SourceTree>, Vec<String>)> {
    let files = tree.files().to_vec();
    let Some(ini) = files.iter().find(|f| f.path.eq_ignore_ascii_case(DLC_EMU)) else {
        return Ok((tree, Vec::new()));
    };
    // Unread, its DLC data would stay while the emulator that serves it goes.
    if ini.size > MAX_DLC_EMU {
        bail!("strip_dlc_emu: {DLC_EMU} is over {MAX_DLC_EMU} bytes: not a DLC list");
    }
    let text = tree
        .read(&ini.path)
        .map_err(|e| anyhow::anyhow!("strip_dlc_emu: reading {DLC_EMU}: {e}"))?;
    // Data folders as `package` takes them, and empty mount folders (nothing to package).
    let held: std::collections::HashSet<&str> = (files.iter())
        .flat_map(|f| f.path.match_indices('/').map(|(i, _)| &f.path[..=i]))
        .collect();
    let folders: Vec<String> = (entries(&String::from_utf8_lossy(&text)).iter())
        .filter_map(|e| {
            e.data_folder(&files).or_else(|| {
                let f = e.mount_folder()?;
                let under = format!("{f}/");
                (e.section == "PSAC" && !held.contains(under.as_str())).then_some(f)
            })
        })
        .map(|f| format!("{f}/"))
        .collect();
    let emu_module = |lower: &str| {
        let Some((dir, name)) = lower.split_once('/') else {
            return false;
        };
        let Some((stem, ext)) = name.rsplit_once('.') else {
            return false;
        };
        EMU_DIRS.contains(&dir) && EMU_EXTS.contains(&ext) && EMU_MODULES.contains(&stem)
    };
    let (out, kept): (Vec<SourceFile>, Vec<SourceFile>) = files.into_iter().partition(|f| {
        f.path.eq_ignore_ascii_case(DLC_EMU)
            || emu_module(&f.path.to_ascii_lowercase())
            || folders.iter().any(|d| f.path.starts_with(d))
    });
    let out = out.into_iter().map(|f| f.path).collect();
    // The stripped DLC folders go whole, empty ones too.
    let gone = |d: &str| {
        folders
            .iter()
            .any(|f| format!("{d}/").starts_with(f.as_str()))
    };
    Ok((
        crate::lz4::overlay_without(tree, kept, Default::default(), gone),
        out,
    ))
}

/// A DLC's licence key and where it came from.
type Keyed = Option<(String, String)>;

/// The `.pkg` tree of the DLC `content_id` that the game's `dlc_emu.ini` lists: its `mount_point`
/// folder's files when it has data, with `sce_sys/param.json` generated where the folder has none
/// (a licence alone is that one file: the PS5 installs it as the add-on, granting the licence).
/// Also the log line saying which, and the section's `entitlement_key`.
pub(crate) fn package(
    mut tree: Box<dyn SourceTree>,
    content_id: &str,
) -> anyhow::Result<(Box<dyn SourceTree>, String, Keyed)> {
    // As the ini's ids: an `-ac` suffix dropped.
    let id = content_id_of(content_id);
    let content_id = id.as_deref().unwrap_or(content_id);
    let files = tree.files().to_vec();
    let Some(entry) = emulator_list(tree.as_mut(), &files)
        .into_iter()
        .find(|e| e.id == content_id)
    else {
        bail!("{content_id} is not a [PSAC] or [PSAL] entry of the game's {DLC_EMU}");
    };
    if let Some(k) = &entry.key
        && crate::package::entitlement_key(k).is_none()
    {
        bail!(
            "{DLC_EMU} [{}] {content_id}: entitlement_key is not 32 hex digits",
            entry.section
        );
    }
    let folder = entry.data_folder(&files);
    let prefix = folder.as_ref().map(|f| format!("{f}/")).unwrap_or_default();
    // ini, then the data folder's dumper file, then the game's `entitlements.txt`.
    let key = match entry.key.clone() {
        Some(k) => Some((k, "dlc_emu.ini".to_string())),
        None => {
            let dat = match folder {
                Some(_) => crate::package::key_dat(tree.as_mut(), &prefix)?,
                None => None,
            };
            match dat {
                Some(k) => Some((k, format!("{prefix}{}", crate::package::KEY_DAT))),
                None => {
                    let label = content_id.rsplit('-').next().unwrap_or(content_id);
                    crate::package::entitlements_key(tree.as_mut(), label)?
                        .map(|k| (k, "entitlements.txt".to_string()))
                }
            }
        }
    };
    let mut listed: Vec<SourceFile> = match &folder {
        Some(_) => (files.iter())
            .filter_map(|f| {
                Some(SourceFile {
                    path: f.path.strip_prefix(&prefix)?.to_string(),
                    size: f.size,
                })
            })
            .collect(),
        None => Vec::new(),
    };
    let dirs = match &folder {
        Some(_) => (tree.empty_dirs().iter())
            .filter_map(|d| Some(d.strip_prefix(&prefix)?.to_string()))
            .collect(),
        None => Vec::new(),
    };
    let own = listed.iter().find(|f| f.path == PARAM_JSON).map(|f| f.size);
    let (param, what) = match own {
        Some(size) => {
            if size > MAX_PARAM_JSON {
                bail!("{prefix}{PARAM_JSON} is too big to be a param.json");
            }
            let bytes = tree.read(&format!("{prefix}{PARAM_JSON}"))?;
            let info = crate::preflight::parse_param(&bytes);
            let named = info.content_id;
            if named.as_deref() != Some(content_id) {
                bail!(
                    "{prefix}{PARAM_JSON} names {}, not {content_id}",
                    named.as_deref().unwrap_or("no content id")
                );
            }
            // Either key makes the builder package it as a game (class 0x20/0x26), not additional content.
            let param = info.param_json.unwrap_or_default();
            if let Some(key) = ["applicationCategoryType", "applicationDrmType"]
                .into_iter()
                .find(|k| param.get(k).is_some())
            {
                bail!("{prefix}{PARAM_JSON} has {key}, which a game's param.json has, not a DLC's");
            }
            (
                None,
                format!("{} files of {}", listed.len(), prefix.trim_end_matches('/')),
            )
        }
        None => {
            let game_param = files
                .iter()
                .find(|f| f.path == PARAM_JSON && f.size <= MAX_PARAM_JSON)
                .and_then(|f| tree.read(&f.path).ok())
                .and_then(|b| crate::preflight::parse_param(&b).param_json);
            let game = game_param.as_ref().and_then(crate::inspect::title_name);
            let label = &content_id[content_id.len() - 16..];
            let title = (entry.title.clone())
                .or_else(|| game.map(|g| format!("{g} - {label}")))
                .unwrap_or_else(|| label.to_string());
            let mut json = serde_json::json!({
                "contentId": content_id,
                "contentVersion": "01.000.000",
                "localizedParameters": {
                    "defaultLanguage": "en-US",
                    "en-US": { "titleName": title },
                },
                "masterVersion": "01.00",
                "requiredSystemSoftwareVersion": "0x0100000000000000",
                "titleId": &content_id[7..16],
            });
            // A key and no data is built as a licence-only package, which Sony's tools make only
            // with a concept id and an icon: the game's.
            let mut lent = String::new();
            if folder.is_none() && key.is_some() {
                if let Some(id) = game_param.as_ref().and_then(|g| g.get("conceptId")) {
                    json["conceptId"] = id.clone();
                    lent += ", the game's conceptId";
                }
                if let Some(icon) = files.iter().find(|f| f.path == ICON0) {
                    listed.push(icon.clone());
                    lent += ", the game's icon0.png";
                }
            }
            let bytes = serde_json::to_vec_pretty(&json).context("param.json")?;
            listed.push(SourceFile {
                path: PARAM_JSON.into(),
                size: bytes.len() as u64,
            });
            let what = match &folder {
                Some(f) => format!(
                    "{} files of {f} and a generated {PARAM_JSON}",
                    listed.len() - 1
                ),
                // Data the emulator would mount but the game doesn't hold (or holds elsewhere).
                None if entry.section == "PSAC"
                    && !entry.status.eq_ignore_ascii_case("NO_EXTRA_DATA") =>
                {
                    format!(
                        "a licence only: {} holds no files, so no data of its own is packaged{lent}",
                        entry.mount.as_deref().unwrap_or("no mount_point")
                    )
                }
                None => format!(
                    "a licence only ({}, {}): a generated {PARAM_JSON}{lent}",
                    entry.section, entry.status
                ),
            };
            (Some(bytes), what)
        }
    };
    let missing = folder.is_none()
        && entry.section == "PSAC"
        && !entry.status.eq_ignore_ascii_case("NO_EXTRA_DATA");
    let line = match missing {
        true => format!("warning: dlc: {content_id}: {what}"),
        false => format!("dlc: {content_id}: {what}"),
    };
    let tree = Package {
        inner: tree,
        prefix,
        files: listed,
        dirs,
        param,
        id: content_id.to_string(),
    };
    Ok((Box::new(tree), line, key))
}

/// Where each of `req.dlc`'s packages goes: (content id, `<output>/<content id>.pkg`).
pub(crate) fn outputs(req: &ConvertRequest) -> Vec<(String, PathBuf)> {
    (req.dlc.iter())
        .map(|id| {
            let id = content_id_of(id).unwrap_or_else(|| id.clone());
            let name = format!("{id}.pkg");
            let at = match crate::remote::FlinkPath::parse(&req.output) {
                Ok(dir) if crate::remote::is_remote(&req.output) => dir.join(&name).url(),
                _ => req.output.join(&name),
            };
            (id, at)
        })
        .collect()
}

/// Each DLC of `req.dlc` built in turn from the game into the folder `req.output`, as
/// `<content id>.pkg`; one that fails doesn't stop the rest (no rollback: those built stay),
/// one already there is kept (never replaced), so a Retry builds only what is missing.
pub(crate) fn run(req: &ConvertRequest, ctx: &Ctx) -> anyhow::Result<JobReport> {
    if req.output.as_os_str().is_empty() {
        bail!("choose an output folder for the DLC packages");
    }
    let n = req.dlc.len();
    let mut built: Vec<JobReport> = Vec::new();
    let mut ids = Vec::new();
    let mut failed = Vec::new();
    let mut kept = Vec::new();
    for (i, (id, output)) in outputs(req).into_iter().enumerate() {
        ctx.check()?;
        if crate::net::exists(&output) {
            ctx.log(format!(
                "dlc: {} already exists: kept, not built again",
                output.display()
            ));
            kept.push(format!("kept {}", output.display()));
            continue;
        }
        let one = ConvertRequest {
            output,
            dlc: Vec::new(),
            ..req.clone()
        };
        ctx.log(format!("dlc: package {} of {n}: {id}", i + 1));
        let result = crate::convert::build(&one, ctx, Some(&id));
        // shortcut: one stage list for the job, so each later package's crumbs start over at scan;
        // a stage list per package would need a per-item stage contract in the UI.
        ctx.fix_stages();
        match result {
            Ok(r) => {
                built.push(r);
                ids.push(id);
            }
            Err(e) if ctx.check().is_err() => {
                if built.is_empty() {
                    return Err(e);
                }
                bail!(
                    "cancelled; {} of {n} DLC packages were built before it and stay in {}",
                    built.len(),
                    req.output.display()
                );
            }
            Err(e) => {
                ctx.log(format!("dlc: {id} failed: {e:#}"));
                failed.push(format!("{id}: {e:#}"));
            }
        }
    }
    if !failed.is_empty() {
        bail!(
            "{} of {n} DLC packages failed ({} built stay in {}): {}",
            failed.len(),
            built.len(),
            req.output.display(),
            failed.join("; ")
        );
    }
    let sum = |f: fn(&JobReport) -> u64| built.iter().fold(0u64, |a, r| a.saturating_add(f(r)));
    let mut verify = built.first().map_or(
        crate::VerifySummary {
            mode: match req.full_verify {
                true => crate::VerifyMode::Full,
                false => crate::VerifyMode::Fast,
            },
            checked_bytes: 0,
            total_bytes: 0,
            samples: 0,
            seed: 0,
        },
        |r| r.verify,
    );
    verify.checked_bytes = sum(|r| r.verify.checked_bytes);
    verify.total_bytes = sum(|r| r.verify.total_bytes);
    verify.samples = sum(|r| r.verify.samples);
    Ok(JobReport {
        output: req.output.clone(),
        bytes: sum(|r| r.bytes),
        files: built.len() as u64,
        // Each package's own content checks (its seed among them), by content id.
        checks: (built.iter().zip(&ids))
            .flat_map(|(r, id)| {
                let own = (r.checks.iter())
                    .filter(|c| c.starts_with("sizes:") || c.starts_with("blake3:"))
                    .map(move |c| format!("{id}: {c}"));
                std::iter::once(format!("published {}", r.output.display())).chain(own)
            })
            .chain(kept)
            .collect(),
        verify,
        source_bytes: sum(|r| r.source_bytes),
        ..Default::default()
    })
}

const PARAM_JSON: &str = "sce_sys/param.json";
const ICON0: &str = "sce_sys/icon0.png";

/// A licence alone holds only its generated `param.json`: no other path reaches the game's files,
/// whose icons the builder would otherwise package.
fn licence_only(path: &str) -> ps5upload_fpkg::Error {
    std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{path}: a licence-only DLC holds only {PARAM_JSON}"),
    )
    .into()
}

/// One DLC's files under its folder's prefix, a generated `param.json` from memory.
struct Package {
    inner: Box<dyn SourceTree>,
    prefix: String,
    files: Vec<SourceFile>,
    dirs: Vec<String>,
    param: Option<Vec<u8>>,
    id: String,
}

impl Package {
    /// A licence alone reaches none of the game's files but the icon lent to it.
    fn shut(&self, path: &str) -> bool {
        let lent = path == ICON0 && self.files.iter().any(|f| f.path == ICON0);
        self.prefix.is_empty() && !lent
    }
}

impl SourceTree for Package {
    fn files(&self) -> &[SourceFile] {
        &self.files
    }

    fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
        match &self.param {
            Some(p) if path == PARAM_JSON => Ok(p.clone()),
            _ if self.shut(path) => Err(licence_only(path)),
            _ => self.inner.read(&format!("{}{path}", self.prefix)),
        }
    }

    fn read_range(
        &mut self,
        path: &str,
        offset: u64,
        len: usize,
    ) -> ps5upload_fpkg::Result<Vec<u8>> {
        match &self.param {
            Some(p) if path == PARAM_JSON => {
                let start = usize::try_from(offset).unwrap_or(usize::MAX).min(p.len());
                Ok(p[start..start.saturating_add(len).min(p.len())].to_vec())
            }
            _ if self.shut(path) => Err(licence_only(path)),
            _ => self
                .inner
                .read_range(&format!("{}{path}", self.prefix), offset, len),
        }
    }

    fn empty_dirs(&self) -> &[String] {
        &self.dirs
    }

    fn read_heads(
        &mut self,
        paths: &[String],
        len: usize,
        progress: &mut dyn FnMut(usize) -> bool,
    ) -> ps5upload_fpkg::Result<Vec<Vec<u8>>> {
        // A generated param.json isn't in the inner tree: the default reads one by one.
        if self.param.is_some() {
            return paths.iter().map(|p| self.read_range(p, 0, len)).collect();
        }
        let inner: Vec<String> = paths
            .iter()
            .map(|p| format!("{}{p}", self.prefix))
            .collect();
        self.inner.read_heads(&inner, len, progress)
    }

    fn describe(&self) -> String {
        format!("DLC {} of {}", self.id, self.inner.describe())
    }

    fn notes(&self) -> Vec<String> {
        self.inner.notes()
    }

    fn release(&mut self) {
        self.inner.release();
    }
}

/// `name` as a content id (`XX0000-XXXX00000_00-` + a 16-character label), `-ac` allowed.
fn content_id_of(name: &str) -> Option<String> {
    let id = name.strip_suffix("-ac").unwrap_or(name);
    let b = id.as_bytes();
    let upper_digit = |c: &u8| c.is_ascii_uppercase() || c.is_ascii_digit();
    let ok = b.len() == 36
        && b[..2].iter().all(u8::is_ascii_uppercase)
        && b[2..6].iter().all(u8::is_ascii_digit)
        && b[6] == b'-'
        && b[7..11].iter().all(u8::is_ascii_uppercase)
        && b[11..16].iter().all(u8::is_ascii_digit)
        && b[16] == b'_'
        && b[17..19].iter().all(u8::is_ascii_digit)
        && b[19] == b'-'
        && b[20..].iter().all(upper_digit);
    ok.then(|| id.to_string())
}

/// (content id, title) from a `param.json`.
fn from_json(bytes: &[u8]) -> Option<(String, Option<String>)> {
    let info = crate::preflight::parse_param(bytes);
    let id = info.content_id.as_deref().and_then(content_id_of)?;
    Some((
        id,
        info.param_json
            .as_ref()
            .and_then(crate::inspect::title_name),
    ))
}

/// (content id, title, category) from a `param.sfo` (PSF: header, key table, data table).
fn from_sfo(bytes: &[u8]) -> Option<(String, Option<String>, Option<String>)> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.get(..4)? != b"\0PSF" {
        return None;
    }
    let keys = u32_at(0x8)? as usize;
    let data = u32_at(0xC)? as usize;
    let count = u32_at(0x10)? as usize;
    let mut id = None;
    let mut title = None;
    let mut category = None;
    for i in 0..count.min(1024) {
        let e = 0x14 + i * 0x10;
        let key_at = keys.checked_add(usize::from(u16_at(e)?))?;
        let key_end = key_at + bytes.get(key_at..)?.iter().position(|&b| b == 0)?;
        let key = bytes.get(key_at..key_end)?;
        let len = u32_at(e + 4)? as usize;
        let at = data.checked_add(u32_at(e + 0xC)? as usize)?;
        let value = bytes.get(at..at.checked_add(len)?)?;
        let text = || {
            let end = value.iter().position(|&b| b == 0).unwrap_or(value.len());
            String::from_utf8(value[..end].to_vec()).ok()
        };
        match key {
            b"CONTENT_ID" => id = text(),
            b"TITLE" => title = text(),
            b"CATEGORY" => category = text(),
            _ => {}
        }
    }
    Some((
        content_id_of(&id?)?,
        title.filter(|t| !t.is_empty()),
        category.filter(|c| !c.is_empty()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ps5upload_fpkg::source::SourceFile;

    struct Files(Vec<(String, Vec<u8>)>, Vec<SourceFile>);

    impl Files {
        fn new(list: Vec<(&str, Vec<u8>)>) -> Self {
            let meta = list
                .iter()
                .map(|(p, b)| SourceFile {
                    path: p.to_string(),
                    size: b.len() as u64,
                })
                .collect();
            Self(
                list.into_iter().map(|(p, b)| (p.to_string(), b)).collect(),
                meta,
            )
        }
    }

    impl SourceTree for Files {
        fn files(&self) -> &[SourceFile] {
            &self.1
        }
        fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
            Ok(self.0.iter().find(|f| f.0 == path).unwrap().1.clone())
        }
        fn describe(&self) -> String {
            "test".into()
        }
    }

    #[test]
    fn strip_emu_leaves_out_the_emulator_and_dlc_data() {
        let ini =
            "[PSAC]\ncontent_id=EP0000-CUSA00000_00-AAAAAAAAAAAAAAAA\nmount_point=/app0/dlc1\n";
        let tree = Files::new(vec![
            ("dlc_emu.ini", ini.as_bytes().to_vec()),
            ("fakelib/libSceAppContent.SPRX", vec![1]),
            ("fakelib2/libSceGameUpdate.prx", vec![1]),
            ("fakelib/libSceOther.sprx", vec![1]),
            ("dlc1/data.bin", vec![1]),
            ("eboot.bin", vec![1]),
        ]);
        let (tree, out) = strip_emu(Box::new(tree)).unwrap();
        let mut left: Vec<&str> = tree.files().iter().map(|f| f.path.as_str()).collect();
        left.sort_unstable();
        assert_eq!(left, ["eboot.bin", "fakelib/libSceOther.sprx"]);
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn ini_entitlement_key_goes_to_its_package() {
        let id = "EP0000-CUSA00000_00-AAAAAAAAAAAAAAAA";
        let pkg = |key: &str| {
            let ini = format!("[PSAC]\ncontent_id={id}\nentitlement_key={key}\n");
            let tree = Files::new(vec![("dlc_emu.ini", ini.into_bytes())]);
            package(Box::new(tree), id).map(|(_, _, k)| k.map(|k| k.0))
        };
        let key = "00112233445566778899aabbccddeeff";
        assert_eq!(pkg(key).unwrap().as_deref(), Some(key));
        assert!(pkg("nothex").is_err());
    }

    #[test]
    fn key_fallback_order() {
        let id = |l: &str| format!("EP0000-CUSA00000_00-{l}");
        let [k1, k2, k3, k4] = ["11", "22", "33", "44"].map(|b| b.repeat(16));
        let ini = format!(
            "[PSAC]\ncontent_id={}\nentitlement_key={k1}\n\
             [PSAC]\ncontent_id={}\nmount_point=/app0/b\n\
             [PSAC]\ncontent_id={}\n\
             [PSAC]\ncontent_id={}\nmount_point=/app0/d\n",
            id("AAAAAAAAAAAAAAAA"),
            id("BBBBBBBBBBBBBBBB"),
            id("CCCCCCCCCCCCCCCC"),
            id("DDDDDDDDDDDDDDDD")
        );
        let txt = format!(
            "AAAAAAAAAAAAAAAA {k4}\nBBBBBBBBBBBBBBBB {k4}\nCCCCCCCCCCCCCCCC {k3}\nDDDDDDDDDDDDDDDD nothex\n"
        );
        let game = || {
            Files::new(vec![
                ("dlc_emu.ini", ini.clone().into_bytes()),
                ("entitlements.txt", txt.clone().into_bytes()),
                ("b/data.bin", vec![1]),
                ("b/entitlement_key.dat", k2.clone().into_bytes()),
                ("d/data.bin", vec![1]),
            ])
        };
        let key = |l: &str| package(Box::new(game()), &id(l)).map(|(_, _, k)| k);
        let (a, b, c, d) = (
            "AAAAAAAAAAAAAAAA",
            "BBBBBBBBBBBBBBBB",
            "CCCCCCCCCCCCCCCC",
            "DDDDDDDDDDDDDDDD",
        );
        assert_eq!(key(a).unwrap(), Some((k1, "dlc_emu.ini".into())));
        assert_eq!(
            key(b).unwrap(),
            Some((k2.clone(), "b/entitlement_key.dat".into()))
        );
        assert_eq!(key(c).unwrap(), Some((k3, "entitlements.txt".into())));
        // The matching line is bad: the DLC fails, naming the file.
        let e = key(d).err().unwrap().to_string();
        assert!(e.contains("entitlements.txt"), "{e}");
    }

    /// A `param.sfo` with these UTF-8 entries.
    fn sfo(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut keys = Vec::new();
        let mut data = Vec::new();
        let mut table = Vec::new();
        for (k, v) in entries {
            let (ko, dof) = (keys.len() as u16, data.len() as u32);
            keys.extend_from_slice(k.as_bytes());
            keys.push(0);
            data.extend_from_slice(v.as_bytes());
            data.push(0);
            let len = v.len() as u32 + 1;
            table.extend_from_slice(&ko.to_le_bytes());
            table.extend_from_slice(&0x0204u16.to_le_bytes());
            table.extend_from_slice(&len.to_le_bytes());
            table.extend_from_slice(&len.to_le_bytes());
            table.extend_from_slice(&dof.to_le_bytes());
        }
        let key_at = 0x14 + table.len() as u32;
        let data_at = key_at + keys.len() as u32;
        let mut f = b"\0PSF".to_vec();
        f.extend_from_slice(&0x0101u32.to_le_bytes());
        f.extend_from_slice(&key_at.to_le_bytes());
        f.extend_from_slice(&data_at.to_le_bytes());
        f.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        f.extend(table);
        f.extend(keys);
        f.extend(data);
        f
    }

    const GAME: &str = "EP1003-PPSA09017_00-FALLOUT4GAME0000";

    #[test]
    fn both_layouts_are_found_and_merged() {
        let dlc_json = br#"{"contentId":"EP1003-PPSA09017_00-FALLOUT4DLC00003",
            "localizedParameters":{"defaultLanguage":"en-US","en-US":{"titleName":"Far Harbor"}}}"#;
        let mut tree = Files::new(vec![
            ("eboot.bin", b"x".to_vec()),
            (
                "sce_sys/param.json",
                format!(r#"{{"contentId":"{GAME}"}}"#).into_bytes(),
            ),
            // The game's own generated param.sfo, even with a stale content id: not a DLC.
            (
                "sce_sys/param.sfo",
                sfo(&[
                    ("CONTENT_ID", "EP1003-PPSA09017_00-OLDGAMEID0000000"),
                    ("CATEGORY", "gd"),
                    ("TITLE", "Fallout 4"),
                ]),
            ),
            // A DLC in its own content-id folder, with its metadata.
            (
                "EP1003-PPSA09017_00-FALLOUT4DLC00003-ac/sce_sys/param.json",
                dlc_json.to_vec(),
            ),
            (
                "EP1003-PPSA09017_00-FALLOUT4DLC00003-ac/data/a.bin",
                vec![0; 100],
            ),
            // A content-id folder with no metadata.
            ("EP1003-PPSA09017_00-FALLOUT4DLC00004/b.bin", vec![0; 7]),
            // A DLC merged into a sub-folder, only its param.sfo left to tell.
            (
                "dlc/sce_sys/param.sfo",
                sfo(&[
                    ("CONTENT_ID", "EP1003-PPSA09017_00-NUKAWORLD0000005"),
                    ("CATEGORY", "ac"),
                    ("TITLE", "Nuka-World"),
                ]),
            ),
        ]);
        let nuka_len = tree.1[6].size;
        let found = find(&mut tree, Some(GAME));
        let ids: Vec<(&str, Option<&str>, Option<&str>, u64)> = found
            .iter()
            .map(|d| {
                (
                    d.label.as_str(),
                    d.name.as_deref(),
                    d.folder.as_deref(),
                    d.bytes,
                )
            })
            .collect();
        assert_eq!(
            ids,
            [
                (
                    "FALLOUT4DLC00003",
                    Some("Far Harbor"),
                    Some("EP1003-PPSA09017_00-FALLOUT4DLC00003-ac"),
                    100 + dlc_json.len() as u64
                ),
                (
                    "FALLOUT4DLC00004",
                    None,
                    Some("EP1003-PPSA09017_00-FALLOUT4DLC00004"),
                    7
                ),
                (
                    "NUKAWORLD0000005",
                    Some("Nuka-World"),
                    Some("dlc"),
                    nuka_len
                ),
            ]
        );
        let mut plain = Files::new(vec![("eboot.bin", b"x".to_vec())]);
        assert!(find(&mut plain, Some(GAME)).is_empty());
        // No game id to compare with: an uncategorised param.sfo can't be told from the game's.
        let mut unknown = Files::new(vec![(
            "sce_sys/param.sfo",
            sfo(&[("CONTENT_ID", "EP1003-PPSA09017_00-FALLOUT4GAME0000")]),
        )]);
        assert!(find(&mut unknown, None).is_empty());
    }

    #[test]
    fn a_dlc_package_is_its_mount_folder_or_a_generated_licence() {
        let ini = "[PSAC]\ncontent_id=UP1001-PPSA01494_00-BOUNTYPACK000000\nmount_point=/app0/addcont0\n\n\
            # Deluxe [bundle]\n[PSAL]\ncontent_id=UP1001-PPSA01494_00-DELUXE0000000000\n\
            download_status=NO_EXTRA_DATA\n\n[PSCONS]\ncontent_id=UP1001-PPSA01494_00-CONSUMABLE000000\n\n\
            [PSAC]\ncontent_id=UP1001-PPSA01494_00-WRONGPARAM000000\nmount_point=/app0/addcont1\n";
        let own = br#"{"contentId":"UP1001-PPSA01494_00-BOUNTYPACK000000"}"#.to_vec();
        let other = br#"{"contentId":"UP1001-PPSA01494_00-SOMETHINGELSE000"}"#.to_vec();
        let game = || {
            Box::new(Files::new(vec![
                ("eboot.bin", b"x".to_vec()),
                ("sce_sys/icon0.png", b"icon".to_vec()),
                ("dlc_emu.ini", ini.as_bytes().to_vec()),
                ("addcont0/sce_sys/param.json", own.clone()),
                ("addcont0/data.bin", vec![7; 9]),
                ("addcont1/sce_sys/param.json", other.clone()),
            ])) as Box<dyn SourceTree>
        };
        let listed: Vec<_> = find(game().as_mut(), None)
            .into_iter()
            .map(|d| (d.label, d.section, d.name))
            .collect();
        assert_eq!(
            listed,
            [
                ("BOUNTYPACK000000".into(), Some("PSAC".into()), None),
                (
                    "DELUXE0000000000".into(),
                    Some("PSAL".into()),
                    Some("Deluxe [bundle]".into())
                ),
                ("WRONGPARAM000000".into(), Some("PSAC".into()), None),
            ]
        );
        // Data: the mount folder's files, its own param.json kept.
        let (mut tree, _, _) = package(game(), "UP1001-PPSA01494_00-BOUNTYPACK000000").unwrap();
        let paths: Vec<_> = tree.files().iter().map(|f| f.path.clone()).collect();
        assert_eq!(paths, ["sce_sys/param.json", "data.bin"]);
        assert_eq!(tree.read("data.bin").unwrap(), vec![7; 9]);
        assert_eq!(tree.read("sce_sys/param.json").unwrap(), own);
        // A licence: one generated param.json naming the entry.
        let (mut tree, _, _) = package(game(), "UP1001-PPSA01494_00-DELUXE0000000000").unwrap();
        assert_eq!(tree.files().len(), 1);
        let param = crate::preflight::parse_param(&tree.read("sce_sys/param.json").unwrap());
        assert_eq!(
            param.content_id.as_deref(),
            Some("UP1001-PPSA01494_00-DELUXE0000000000")
        );
        assert_eq!(param.title_id.as_deref(), Some("PPSA01494"));
        // The game's own files stay out of reach: the builder reads its icons by name.
        assert!(tree.read("sce_sys/icon0.png").is_err());
        assert!(tree.read_range("sce_sys/icon0.png", 0, 4).is_err());
        // Refused: a folder naming another content id, a section that isn't an add-on.
        assert!(package(game(), "UP1001-PPSA01494_00-WRONGPARAM000000").is_err());
        assert!(package(game(), "UP1001-PPSA01494_00-CONSUMABLE000000").is_err());
    }
}
