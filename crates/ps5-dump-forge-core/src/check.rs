//! A dump check job: reads only.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::bail;
use ps5upload_fpkg::source::{SourceFile, SourceTree};

use crate::convert::{Kind, Only, SourceStamp, open_stamped};
use crate::jobs::Ctx;
use crate::lz4::{IndexState, RuntimeAction, first_ten};
use crate::verify::slice;
use crate::{
    CheckFinding, CheckKind, CheckLevel, ConvertRequest, DumpCheck, Edit, JobReport, VerifyMode,
    VerifySummary,
};

/// ponytail: a kind found more often lists its first ones only ([`DumpCheck::truncated`]).
const MAX_PER_KIND: usize = 1000;
const INDEX: &str = "ampr_emu.index";

#[derive(Default)]
struct Found {
    list: Vec<CheckFinding>,
    /// Findings per [`CheckKind`], the unlisted ones too.
    seen: [usize; CheckKind::COUNT],
}

impl Found {
    fn push(&mut self, finding: CheckFinding) {
        self.seen[finding.kind as usize] += 1;
        if self.seen[finding.kind as usize] <= MAX_PER_KIND {
            self.list.push(finding);
        }
    }

    fn add(&mut self, level: CheckLevel, kind: CheckKind, path: Option<&str>, detail: String) {
        self.push(CheckFinding {
            level,
            kind,
            path: path.map(str::to_string),
            detail,
            fix: None,
        });
    }
}

pub(crate) fn run(req: &ConvertRequest, ctx: &Ctx) -> anyhow::Result<JobReport> {
    ctx.stages(&crate::convert::stages(req));
    ctx.progress("scan", 0, 1);
    let kind = Kind::of(&req.source)?;
    let mut skipped = Vec::new();
    let (tree, stamp) = match kind {
        // What the scanner can't read is a finding here, not the job's failure.
        Kind::Folder if !crate::net::is_network(&req.source) => {
            let stamp = SourceStamp::take(&req.source, kind)?;
            let (tree, unreadable) = crate::ScannedFolder::scan_readable(&req.source, ctx.cancel)?;
            skipped = unreadable;
            (Box::new(tree) as Box<dyn SourceTree>, stamp)
        }
        _ => open_stamped(&req.source, kind, req.archive_password.as_ref(), ctx)?,
    };
    ctx.log(format!("source: {}", tree.describe()));
    ctx.check()?;

    let mut found = Found::default();
    for (path, why) in skipped {
        found.add(CheckLevel::Problem, CheckKind::Unreadable, Some(&path), why);
    }
    let mut kinds = Vec::new();
    if !crate::net::is_network(&req.source) {
        kinds.push(CheckKind::Leftover);
        leftovers(req, kind, &mut found);
    }
    let (files, bytes, read) = tree_checks(tree, &mut found, &mut kinds, ctx)?;
    if !stamp.unchanged() {
        bail!("{} changed while it was read", req.source.display());
    }
    kinds.retain(|k| found.seen[*k as usize] == 0);
    let truncated = found.seen.iter().any(|n| *n > MAX_PER_KIND);
    let total: usize = found.seen.iter().sum();
    let problems = (found.list.iter())
        .filter(|f| f.level == CheckLevel::Problem)
        .count();
    // ponytail: past the cap the two counts are of the listed findings; the line says how many more.
    let more = match total - found.list.len() {
        0 => String::new(),
        n => format!(", {n} more not listed"),
    };
    let line = format!(
        "dump check: {files} files read, {problems} problems, {} warnings{more}",
        found.list.len() - problems
    );
    Ok(JobReport {
        output: req.source.clone(),
        bytes,
        files,
        checks: vec![line],
        verify: VerifySummary {
            mode: VerifyMode::Full,
            checked_bytes: read,
            total_bytes: bytes,
            ..Default::default()
        },
        source_bytes: bytes,
        dump_check: Some(Box::new(DumpCheck {
            findings: found.list,
            passed: kinds,
            files,
            bytes,
            truncated,
        })),
        ..Default::default()
    })
}

/// An undo journal of the image and `.part` files named after the source, beside it.
fn leftovers(req: &ConvertRequest, kind: Kind, found: &mut Found) {
    let journal = ps5_dump_forge_patch::journal_path(&req.source);
    if !matches!(kind, Kind::Folder | Kind::Archive(_)) && journal.symlink_metadata().is_ok() {
        found.add(
            CheckLevel::Problem,
            CheckKind::Leftover,
            None,
            format!(
                "{}: an earlier edit of this image was interrupted: open it in Edit to restore it",
                journal.display()
            ),
        );
    }
    let (Some(dir), Some(name)) = (req.source.parent(), req.source.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    for part in crate::finalize::stale_parts(dir) {
        // `<name>.<one word>.part`: `game.exfat.1-2.part` is the image's, not the folder `game`'s.
        let is_ours = (part.file_name()).is_some_and(|p| {
            let p = p.to_string_lossy();
            let word = p.strip_prefix(&*name).and_then(|r| r.strip_prefix('.'));
            word.is_some_and(|w| w.matches('.').count() == 1)
        });
        if is_ours {
            let detail = format!("{}: left by an unfinished job", part.display());
            found.add(CheckLevel::Warning, CheckKind::Leftover, None, detail);
        }
    }
}

/// A pack volume by its root name: `ampr_assets-NNN.pak` (LZ4) or `ampr_zstd-NNN.pak`.
fn is_volume(path: &str) -> bool {
    let pack = path.starts_with("ampr_assets-") || path.starts_with("ampr_zstd-");
    pack && path.ends_with(".pak") && !path.contains('/')
}

/// Every check a tree answers; `(files, bytes, bytes read)`.
fn tree_checks(
    mut tree: Box<dyn SourceTree>,
    found: &mut Found,
    kinds: &mut Vec<CheckKind>,
    ctx: &Ctx,
) -> anyhow::Result<(u64, u64, u64)> {
    use CheckKind::*;
    let mut listing = tree.files().to_vec();
    let sum = |files: &[SourceFile]| files.iter().fold(0u64, |n, f| n.saturating_add(f.size));
    let (files, bytes) = (listing.len() as u64, sum(&listing));
    ctx.progress("scan", 1, 1);

    kinds.extend([Missing, ModuleCase, CaseCollision, Unsigned]);
    let has = |path: &str| listing.iter().any(|f| f.path == path);
    // A PS4 game has param.sfo; conversions make its param.json.
    let ps4 = crate::ps4::kind(std::path::Path::new(""), tree.as_mut()).is_some();
    if !has("sce_sys/param.json") && !ps4 {
        let detail = "sce_sys/param.json is missing: the PS5 can't tell what this is".into();
        let path = Some("sce_sys/param.json");
        found.add(CheckLevel::Problem, Missing, path, detail);
    }
    if !has("eboot.bin") {
        let detail = "no eboot.bin: fine for additional content, not for a game".into();
        found.add(CheckLevel::Warning, Missing, Some("eboot.bin"), detail);
    }
    let has_index = has(INDEX);
    for fix in ps5upload_fpkg::module_case::tree_fixes(tree.as_mut()) {
        found.push(CheckFinding {
            level: CheckLevel::Problem,
            kind: ModuleCase,
            path: Some(fix.from.clone()),
            detail: format!("the game loads it as {}", fix.to),
            fix: Some(Edit::Rename {
                from: fix.from,
                to: fix.to,
            }),
        });
    }
    for names in case_collisions(listing.iter().map(|f| f.path.as_str())) {
        let detail = format!("differ only by case: {}", first_ten(&names));
        found.add(CheckLevel::Warning, CaseCollision, Some(&names[0]), detail);
    }
    for path in crate::fself::unsigned(tree.as_mut()) {
        let detail = "an unsigned executable: a conversion fake-signs it".into();
        found.add(CheckLevel::Warning, Unsigned, Some(&path), detail);
    }

    // The packs first: once they open, their volumes are read decoded and not raw again.
    let mut packed = true;
    {
        let lent = Only::new(tree.as_mut() as &mut dyn SourceTree, |_| true);
        match crate::lz4::unpack_all(Box::new(lent)) {
            Ok((_, false, _)) => packed = false,
            Ok((mut view, _, differing)) => {
                // A chunk is decoded only when read: every file the packs serve, not the loose ones again.
                let stored: HashSet<&str> = listing.iter().map(|f| f.path.as_str()).collect();
                let served: Vec<SourceFile> = (view.files().iter())
                    .filter(|f| !stored.contains(f.path.as_str()) || differing.contains(&f.path))
                    .cloned()
                    .collect();
                drop(stored);
                // ponytail: a volume's header, padding and the chunks of a file also loose are read only by the open's checks.
                listing.retain(|f| !is_volume(&f.path));
                // ponytail: the decoded size is known only here, so the job's total grows now.
                ctx.reserve(sum(&listing));
                ctx.expect_rest(sum(&served));
                read_files(view.as_mut(), &served, Packs, found, ctx)?;
                ctx.reserve(0);
            }
            Err(why) => found.add(CheckLevel::Problem, Packs, None, format!("{why:#}")),
        }
    }
    if !packed && has_index {
        kinds.push(AmprIndex);
        // Against the files as they are: `Keep` adds no runtime to the listing.
        let plain = crate::lz4::plain_listing(&listing, RuntimeAction::Keep);
        let (level, detail) = match crate::lz4::index_state(tree.as_mut(), &plain) {
            Ok(IndexState::Ok(_) | IndexState::Missing) => (None, String::new()),
            Ok(IndexState::Stale) => (
                Some(CheckLevel::Warning),
                "lists other files or sizes than the game holds: a conversion rebuilds it".into(),
            ),
            Ok(IndexState::Damaged(why)) => (Some(CheckLevel::Problem), format!("damaged: {why}")),
            Err(e) => (Some(CheckLevel::Problem), format!("{e:#}")),
        };
        if let Some(level) = level {
            found.add(level, AmprIndex, Some(INDEX), detail);
        }
    }

    kinds.push(Unreadable);
    let raw = sum(&listing);
    ctx.expect_rest(raw);
    let done = read_files(tree.as_mut(), &listing, Unreadable, found, ctx)?;
    if packed {
        kinds.push(Packs);
    }
    // The volumes left out count as read.
    Ok((files, bytes, done + (bytes - raw)))
}

/// Reads `files` whole in slices; one that fails or ends early is a `kind` finding. The bytes read.
fn read_files(
    tree: &mut dyn SourceTree,
    files: &[SourceFile],
    kind: CheckKind,
    found: &mut Found,
    ctx: &Ctx,
) -> anyhow::Result<u64> {
    let bytes = files.iter().fold(0u64, |n, f| n.saturating_add(f.size));
    let mut done = 0u64;
    for file in files {
        let mut at = 0u64;
        let mut failed = None;
        while at < file.size && failed.is_none() {
            ctx.check()?;
            match slice(tree, &file.path, at, file.size) {
                Ok(buf) => at += buf.len() as u64,
                Err(why) => failed = Some(why),
            }
            ctx.progress("check", done + at, bytes);
        }
        // A cancelled reader's error is not the file's.
        ctx.check()?;
        if let Some(why) = failed {
            found.add(CheckLevel::Problem, kind, Some(&file.path), why);
        }
        done += at;
    }
    ctx.progress("check", bytes, bytes);
    Ok(done)
}

/// Files and folders whose paths differ only by case, each group's spellings sorted.
fn case_collisions<'a>(paths: impl Iterator<Item = &'a str>) -> Vec<Vec<String>> {
    // The first spelling of each lowercased name; only a second one costs a group.
    let mut first: HashMap<String, &str> = HashMap::new();
    let mut folders: HashSet<&str> = HashSet::new();
    let mut groups: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for path in paths {
        // The path and every folder above it, a folder once.
        let ends = path.match_indices('/').map(|(i, _)| i).chain([path.len()]);
        for name in ends.map(|end| &path[..end]) {
            if name.len() < path.len() && !folders.insert(name) {
                continue;
            }
            let lower = name.to_lowercase();
            let seen = *first.entry(lower.clone()).or_insert(name);
            if seen != name {
                groups.entry(lower).or_default().extend([seen, name]);
            }
        }
    }
    (groups.into_values())
        .map(|names| names.into_iter().map(str::to_string).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    /// Every file holds 4 bytes, whatever its listed size.
    struct Mem(Vec<SourceFile>);

    impl SourceTree for Mem {
        fn files(&self) -> &[SourceFile] {
            &self.0
        }
        fn read(&mut self, _: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
            Ok(vec![7; 4])
        }
        fn describe(&self) -> String {
            "mem".into()
        }
    }

    #[test]
    fn dump_check_finds_short_and_case_colliding_files() {
        let files = [
            ("Data/a.bin", 4),
            ("data/b.bin", 4),
            ("short.bin", 9),
            ("sce_sys/param.json", 4),
        ]
        .map(|(p, size)| SourceFile {
            path: p.into(),
            size,
        });
        let emit: Box<dyn Fn(crate::Event) + Send + Sync> = Box::new(|_| {});
        let cancel = AtomicBool::new(false);
        let (mut found, mut kinds) = (Found::default(), Vec::new());
        let ctx = Ctx::new(1, &emit, &cancel);
        let (count, bytes, read) =
            tree_checks(Box::new(Mem(files.to_vec())), &mut found, &mut kinds, &ctx).unwrap();
        assert_eq!((count, bytes, read), (4, 21, 12));
        let of = |kind: CheckKind| -> Vec<Option<&str>> {
            let hits = found.list.iter().filter(|f| f.kind == kind);
            hits.map(|f| f.path.as_deref()).collect()
        };
        assert_eq!(of(CheckKind::Unreadable), [Some("short.bin")]);
        assert_eq!(of(CheckKind::CaseCollision), [Some("Data")]);
        assert_eq!(of(CheckKind::Missing), [Some("eboot.bin")]);
        assert!(of(CheckKind::Packs).is_empty() && !kinds.contains(&CheckKind::Packs));
    }
}
