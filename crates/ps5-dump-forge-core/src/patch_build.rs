//! The make-patch job: a folder over a Forge-built base `.pkg` becomes an update package (LIH).
//! The vendor builder writes the full target beside the output in delta mode (the base's image kept
//! block for block), `lih_write` diffs it against the base, and `open_patched` checks the result.

use std::collections::HashSet;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use anyhow::{Context, bail};
use ps5_dump_forge_fpkg::FpkgSource;
use ps5_dump_forge_fpkg::lih_write::{self, PatchBase};
use ps5upload_fpkg::delta::is_version;
use ps5upload_fpkg::source::SourceTree;

use crate::convert::{Kind, SourceStamp, preflight_failed};
use crate::finalize::{Part, part_path};
use crate::jobs::Ctx;
use crate::scan::ScannedFolder;
use crate::{ConvertRequest, Edit, Format, JobReport, preflight};

const MIB: u64 = 1 << 20;
const PARAM: &str = "sce_sys/param.json";

/// Why `patch_base` or `patch_rebuild` can't go with this request; `make_patch`: a folder over a
/// base (an update is made by this job only).
pub(crate) fn refusal(req: &ConvertRequest, make_patch: bool) -> Option<&'static str> {
    if req.patch_rebuild && !make_patch {
        return Some("patch_rebuild goes with a folder over a base .pkg (patch_base)");
    }
    let base = req.patch_base.as_ref().filter(|_| make_patch)?;
    if crate::net::is_network(base) || crate::net::is_network(&req.source) {
        return Some("a patch and its base must be on this device: copy them here first");
    }
    if crate::net::is_network(&req.output) {
        return Some("the update is written on this device: choose an output folder here");
    }
    let other = req.format != Format::Pkg
        || !(base.extension()).is_some_and(|e| e.eq_ignore_ascii_case("pkg"))
        || req.install.is_some()
        || !req.transfer.is_empty()
        || !req.extract.is_empty()
        || !req.edits.is_empty()
        || !req.dlc.is_empty()
        || req.recover_metadata.is_some()
        || req.restore_metadata
        || req.check
        || req.compare.is_some()
        || !req.leave_out.is_empty()
        || req.delete_source
        || req.strip_dlc_emu
        || req.entitlement_key.is_some()
        || req.remove_backport
        || req.lz4.is_some()
        || req.zstd_pack
        || req.zstd_unpack
        || req.pack_profile.is_some();
    other.then_some(
        "an update package is made from a folder over a base .pkg, to a .pkg: no edit, extract, \
         transfer, install, DLC, metadata, check, compare, leave-out, pack or delete option",
    )
}

/// `AA.BBB.CCC` -> `AA.(BBB+1).000`.
fn next_version(base: &str) -> Option<String> {
    let minor: u32 = base[3..6].parse().ok()?;
    (minor < 999).then(|| format!("{}.{:03}.000", &base[..2], minor + 1))
}

/// The temp target, removed on drop.
struct Temp(PathBuf);

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(crate) fn run(req: &ConvertRequest, ctx: &Ctx) -> anyhow::Result<JobReport> {
    ctx.stages(&crate::convert::stages(req));
    ctx.progress("scan", 0, 1);
    let base_path = req.patch_base.clone().expect("dispatched on patch_base");
    let base = PatchBase::open(&base_path)
        .map_err(|e| preflight_failed(vec![format!("{}: {e}", base_path.display())]))?;
    let folder = ScannedFolder::scan(&req.source, ctx.cancel)?;
    let files: Vec<String> = folder.files().iter().map(|f| f.path.clone()).collect();
    let out = preflight::output_path(&req.output)?;
    let mut findings = preflight::output(&req.source, &out, Format::Pkg);
    if std::fs::canonicalize(&base_path)
        .is_ok_and(|b| std::fs::canonicalize(&req.source).is_ok_and(|s| b.starts_with(s)))
    {
        findings.push("the base package is inside the changes folder".to_string());
    }
    if files.is_empty() {
        findings.push("the folder holds no files".to_string());
    }
    // Capped at 1 MiB; the folder scan already refused links.
    let bytes = match crate::scan::open_nofollow(&req.source.join(PARAM)) {
        Ok(f) => {
            let mut b = Vec::new();
            f.take(MIB).read_to_end(&mut b)?;
            Some(b)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(anyhow::Error::new(e).context(PARAM)),
    };
    let own = match bytes {
        Some(b) => match serde_json::from_slice::<serde_json::Value>(
            b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&b),
        ) {
            Ok(j) => Some(j),
            Err(e) => {
                findings.push(format!("{PARAM} is not valid JSON ({e})"));
                None
            }
        },
        None => None,
    };
    let text = |key: &str| own.as_ref()?.get(key)?.as_str().map(str::to_string);
    if text("contentId").is_some_and(|id| id != base.content_id) {
        findings.push(format!(
            "{PARAM} is for another content id than the base's {}",
            base.content_id
        ));
    }
    // The builder takes the id from param.json, the update's check from the container.
    let base_param = serde_json::from_slice::<serde_json::Value>(
        (base.param_json.strip_prefix(b"\xEF\xBB\xBF")).unwrap_or(&base.param_json),
    );
    if let Some(id) = (base_param.ok().as_ref())
        .and_then(|j| j.get("contentId")?.as_str())
        .filter(|id| *id != base.content_id)
    {
        findings.push(format!(
            "the base's param.json is for {id}, its container for {}",
            base.content_id
        ));
    }
    let base_ok = is_version(&base.version);
    if !base_ok {
        findings.push(format!(
            "the base's contentVersion {:?} is not AA.BBB.CCC",
            base.version
        ));
    }
    let own_version = text("contentVersion");
    if own.is_some() && own_version.is_none() {
        findings.push(format!(
            "{PARAM} names no contentVersion: give it one above the base's {}",
            base.version
        ));
    }
    if let Some(v) = own_version.as_ref().filter(|v| !is_version(v)) {
        findings.push(format!(
            "the folder's contentVersion {v:?} is not AA.BBB.CCC"
        ));
    }
    // Equal-width digits: string order is version order.
    let version = match own_version {
        Some(v) if is_version(&v) && base_ok && v <= base.version => {
            findings.push(format!(
                "the update's contentVersion must be above the base's {}",
                base.version
            ));
            v
        }
        Some(v) => v,
        None if base_ok => next_version(&base.version).unwrap_or_else(|| {
            findings.push(format!(
                "the base is at {}: no higher minor version is left (give the folder's own \
                 {PARAM} a contentVersion)",
                base.version
            ));
            String::new()
        }),
        None => String::new(),
    };
    if !findings.is_empty() {
        return Err(preflight_failed(findings));
    }
    ctx.log(format!("patch: version {} -> {version}", base.version));

    let mut edits: Vec<Edit> = files
        .iter()
        .map(|f| Edit::Add {
            from: req.source.join(f),
            to: f.clone(),
        })
        .collect();
    // Empty folders are part of the game's tree.
    let empty = folder.empty_dirs().iter();
    edits.extend(empty.map(|path| Edit::Mkdir { path: path.clone() }));
    let stamp = SourceStamp::take(&req.source, Kind::Folder)?
        .with_parts(std::slice::from_ref(&base_path))?;
    let tree = FpkgSource::open(&base_path, None)
        .map_err(|e| anyhow::anyhow!("{}: {e}", base_path.display()))?;
    let tree = crate::edit::Edited::new(Box::new(tree), &edits, None, ctx.cancel)?
        .map_err(preflight_failed)?;
    let mut tree: Box<dyn SourceTree> = Box::new(tree);
    let (info, findings) = preflight::input(tree.as_mut());
    ctx.progress("scan", 1, 1);
    // The target beside the output (the base's stored image kept under the changed files), then
    // the update (at most the target's size) next to it.
    let dir = out.parent().expect("output_path gives a parent");
    let size = crate::package::size(req, tree.as_mut(), &info, dir, ctx.cancel)
        .map_err(preflight_failed)?;
    let kept = if req.patch_rebuild { 0 } else { base.image_len };
    let target = crate::package::room(size).saturating_add(kept);
    if let Some(free) = crate::free_space(dir)
        && free < target.saturating_add(size)
    {
        return Err(preflight_failed(vec![format!(
            "not enough space in {}: about {} MiB for the target package plus up to {} MiB for the update, {} MiB free",
            dir.display(),
            target / MIB,
            size / MIB,
            free / MIB
        )]));
    }

    // `.part`: a killed job's leftover is listed (`finalize::stale_parts`).
    let temp = out.with_file_name(format!(
        ".forge-{}-{}.target.part",
        std::process::id(),
        ctx.job
    ));
    if temp.symlink_metadata().is_ok() {
        return Err(preflight_failed(vec![format!(
            "{} exists: remove it first",
            temp.display()
        )]));
    }
    let base = Arc::new(base);
    let delta = base.delta(
        &version,
        files.into_iter().collect::<HashSet<_>>(),
        req.patch_rebuild,
    );
    ctx.log(if req.patch_rebuild {
        "patch: plain full rebuild of the target (the base's image layout not kept)"
    } else {
        "patch: target keeps the base's image layout"
    });
    let delta = Arc::new(delta);
    let target = ConvertRequest {
        output: temp.clone(),
        replace_ampr_emu: false,
        ..req.clone()
    };
    let built = crate::package::run(
        &target,
        ctx,
        tree,
        &info,
        findings,
        &temp,
        &stamp,
        false,
        Some(delta),
    )?;
    // The file is ours now: removed on every exit.
    let _temp = Temp(temp.clone());

    // The update itself, through the job's `.part`.
    ctx.progress("finalize", 0, 1);
    let (part, mut file) = Part::create_file(&part_path(&out, ctx.job))?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let time = (i64::try_from(now).unwrap_or(0), 0);
    let mut sink = BufWriter::with_capacity(MIB as usize, &mut file);
    ctx.check()?;
    let written =
        lih_write::write(&base, &temp, &mut sink, time, ctx.cancel).map_err(|e| match e {
            ps5upload_fpkg::Error::Cancelled => anyhow::anyhow!("cancelled"),
            e => anyhow::anyhow!("writing the update package failed ({e})"),
        })?;
    sink.flush()?;
    drop(sink);
    file.sync_all().context("syncing the update package")?;
    drop(file);
    ctx.check()?;
    let line = format!(
        "patch: {} of {} blocks reused from the base, {} carried ({} MiB)",
        written.blocks - written.carried,
        written.blocks,
        written.carried,
        (written.carried * 0x10000).div_ceil(MIB)
    );
    ctx.log(line.clone());
    ctx.check()?;
    let same = check_patched(part.path(), &base_path, &temp, req.full_verify, ctx)?;
    stamp.check()?;
    part.publish(&out)?;
    ctx.progress("finalize", 1, 1);
    let checks = vec![line, same, format!("published {}", out.display())];
    for c in &checks {
        ctx.log(format!("check: {c}"));
    }
    Ok(JobReport {
        output: out,
        bytes: written.size,
        checks,
        ..built
    })
}

/// The update over its base lists the target's files and sizes (and, `full`, their bytes).
fn check_patched(
    patch: &Path,
    base: &Path,
    target: &Path,
    full: bool,
    ctx: &Ctx,
) -> anyhow::Result<String> {
    let mut want = FpkgSource::open(target, None)?;
    let mut got = FpkgSource::open_patched(patch, base, None)
        .map_err(|e| anyhow::anyhow!("the update does not open over its base: {e}"))?;
    let list = |t: &dyn SourceTree| {
        let mut v: Vec<_> = t.files().iter().map(|f| (f.path.clone(), f.size)).collect();
        v.sort();
        v
    };
    let files = list(&want);
    if files != list(&got) {
        bail!("the update over its base does not list the files of the package it was made from");
    }
    if full {
        for (path, size) in files {
            let mut at = 0;
            while at < size {
                ctx.check()?;
                let n = (size - at).min(8 * MIB);
                if want.read_range(&path, at, n as usize)?
                    != got.read_range(&path, at, n as usize)?
                {
                    bail!(
                        "{path}: the update over its base differs from the package it was made from"
                    );
                }
                at += n;
            }
        }
    }
    Ok(format!(
        "patch: the update over its base lists the same {} files{}",
        want.files().len(),
        if full { " and bytes" } else { "" }
    ))
}
