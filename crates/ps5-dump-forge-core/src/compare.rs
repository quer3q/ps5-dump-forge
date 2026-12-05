//! A compare job: reads only.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::bail;
use ps5upload_fpkg::source::{SourceFile, SourceTree};

use crate::convert::{Kind, SourceStamp, open_stamped};
use crate::jobs::Ctx;
use crate::prefetch::Prefetch;
use crate::verify::{SLICE, slice};
use crate::{
    CompareEntry, CompareStatus, Comparison, ConvertRequest, JobReport, VerifyMode, VerifySummary,
};

/// The UI lists 500.
const MAX_ENTRIES: usize = 2000;

/// The tree, read one slice ahead on its own thread, and its stamp.
fn open(req: &ConvertRequest, path: &Path, ctx: &Ctx) -> anyhow::Result<(Prefetch, SourceStamp)> {
    let password = req.archive_password.as_ref();
    let (tree, stamp) = open_stamped(path, Kind::of(path)?, password, ctx)?;
    ctx.check()?;
    Ok((Prefetch::new(tree)?, stamp))
}

fn note(cmp: &mut Comparison, path: &str, status: CompareStatus, a: Option<u64>, b: Option<u64>) {
    match status {
        CompareStatus::Added => {
            cmp.added += 1;
            cmp.added_bytes += b.unwrap_or(0);
        }
        CompareStatus::Removed => {
            cmp.removed += 1;
            cmp.removed_bytes += a.unwrap_or(0);
        }
        CompareStatus::Changed => cmp.changed += 1,
    }
    if cmp.entries.len() < MAX_ENTRIES {
        let path = path.to_string();
        cmp.entries.push(CompareEntry { path, status, a, b });
    } else {
        cmp.truncated = true;
    }
}

pub(crate) fn run(req: &ConvertRequest, ctx: &Ctx) -> anyhow::Result<JobReport> {
    let Some(other) = req.compare.as_deref() else {
        bail!("no game to compare with");
    };
    ctx.stages(&crate::convert::stages(req));
    ctx.progress("scan", 0, 1);
    let (mut a, a_stamp) = open(req, &req.source, ctx)?;
    let (mut b, b_stamp) = open(req, other, ctx)?;
    let full = req.full_verify;
    // In `a`'s own order: an archive read backwards decodes again from its start.
    let (fa, fb) = (a.files().to_vec(), b.files().to_vec());
    let in_a: HashSet<&str> = fa.iter().map(|f| f.path.as_str()).collect();
    let in_b: HashMap<&str, u64> = fb.iter().map(|f| (f.path.as_str(), f.size)).collect();
    let mut cmp = Comparison {
        other: other.to_path_buf(),
        full,
        a_bytes: fa.iter().fold(0u64, |n, f| n.saturating_add(f.size)),
        b_bytes: fb.iter().fold(0u64, |n, f| n.saturating_add(f.size)),
        ..Default::default()
    };
    // Same-size files are read on both sides in Full: the bytes to read.
    let same_size = |f: &&SourceFile| in_b.get(&*f.path) == Some(&f.size);
    let total =
        (fa.iter().filter(same_size)).fold(0u64, |n, f| n.saturating_add(f.size.saturating_mul(2)));
    let (mut done, mut checked) = (0u64, 0u64);
    ctx.progress("compare", 0, 1);
    if full {
        ctx.expect_rest(total);
    }
    for f in &fa {
        ctx.check()?;
        let (path, size) = (f.path.as_str(), f.size);
        match in_b.get(path) {
            None => note(&mut cmp, path, CompareStatus::Removed, Some(size), None),
            Some(&b_size) if b_size != size => note(
                &mut cmp,
                path,
                CompareStatus::Changed,
                Some(size),
                Some(b_size),
            ),
            Some(_) if full => {
                // Slice by slice, each side's next one read ahead; the first difference settles it.
                let (mut at, mut differs) = (0, false);
                while at < size && !differs {
                    ctx.check()?;
                    let read = |tree: &mut Prefetch| {
                        slice(tree, path, at, size).map_err(|why| anyhow::anyhow!("{path}: {why}"))
                    };
                    differs = read(&mut a)? != read(&mut b)?;
                    let next = (at + SLICE).min(size);
                    checked += (next - at) * 2;
                    at = next;
                    ctx.progress("compare", done + at * 2, total);
                }
                // The rest of a file that differs is not read: progress only, not `checked`.
                done += size * 2;
                ctx.progress("compare", done, total);
                match differs {
                    true => note(
                        &mut cmp,
                        path,
                        CompareStatus::Changed,
                        Some(size),
                        Some(size),
                    ),
                    false => cmp.same += 1,
                }
            }
            Some(_) => cmp.same += 1,
        }
    }
    for f in fb.iter().filter(|f| !in_a.contains(f.path.as_str())) {
        ctx.check()?;
        note(&mut cmp, &f.path, CompareStatus::Added, None, Some(f.size));
    }
    if !full {
        ctx.progress("compare", 1, 1);
    }
    for stamp in [&a_stamp, &b_stamp] {
        if !stamp.unchanged() {
            bail!("{} changed while it was read", stamp.path().display());
        }
    }
    // Entries by path, whatever side they came from.
    cmp.entries.sort_by(|x, y| x.path.cmp(&y.path));
    let mode = match full {
        true => VerifyMode::Full,
        false => VerifyMode::Fast,
    };
    Ok(JobReport {
        output: req.source.clone(),
        files: fa.len() as u64,
        verify: VerifySummary {
            mode,
            checked_bytes: checked,
            // Fast reads no file data.
            total_bytes: if full { total } else { 0 },
            ..Default::default()
        },
        source_bytes: cmp.a_bytes,
        compare: Some(Box::new(cmp)),
        ..Default::default()
    })
}
