//! What a game's `fakelib/` holds, and leaving its backport out of a conversion.
//!ShadowMountPlus overlays `fakelib/` (or `fakelib2/`) on the system libraries; most dumps carry emulators there, each naming its project in its files, the rest is the backport proper. Removing it is safe only while `eboot.bin`'s SDK was left alone.

use std::collections::HashSet;

use ps5upload_fpkg::source::{SourceFile, SourceTree};
use serde_json::Value;

use crate::Emulator;
use crate::inspect::is_fakelib;

/// An emulator's marker (its project's name, in its files and build path), and its name.
const EMULATORS: &[(&[u8], &str)] = &[
    (b"ampr_emu", "AMPR"),
    (b"dlc_emu", "DLC"),
    (b"playgo_stub", "PlayGo"),
    (b"PlayGo PRX stub", "PlayGo"),
];

/// Libraries are a few hundred KiB; the marker is searched in this much of one.
const MAX_SCAN: u64 = 64 * 1024 * 1024;

/// A `fakelib`/`fakelib2`'s files: backport libraries, and the emulators kept beside them.
#[derive(Debug, Default)]
pub(crate) struct Fakelib {
    pub libs: Vec<String>,
    pub emulators: Vec<Emulator>,
}

/// The emulator `path` is, by its marker; `None` for a backport library. Fails closed: an unreadable file counts as an emulator.
/// ponytail: `/app0/` is the homebrew signal; a Sony library carrying it is kept, the safe side.
fn emulator(tree: &mut dyn SourceTree, path: &str, size: u64) -> Option<&'static str> {
    const OTHER: Option<&str> = Some("Other");
    let Some(len) = usize::try_from(size).ok().filter(|_| size <= MAX_SCAN) else {
        return OTHER;
    };
    let Ok(bytes) = tree.read_range(path, 0, len) else {
        return OTHER;
    };
    let has = |marker: &[u8]| bytes.windows(marker.len()).any(|w| w == marker);
    EMULATORS
        .iter()
        .find(|(marker, _)| has(marker))
        .map(|(_, name)| *name)
        .or_else(|| has(b"/app0/").then_some("Other"))
}

pub(crate) fn classify(tree: &mut dyn SourceTree) -> Fakelib {
    let files: Vec<SourceFile> = tree
        .files()
        .iter()
        .filter(|f| is_fakelib(&f.path))
        .cloned()
        .collect();
    let mut found = Fakelib::default();
    for f in files {
        match emulator(tree, &f.path, f.size) {
            Some(name) => found.emulators.push(Emulator {
                path: f.path,
                name: name.to_string(),
            }),
            None => found.libs.push(f.path),
        }
    }
    found
}

fn is_playgo(bytes: &[u8]) -> bool {
    EMULATORS
        .iter()
        .filter(|(_, name)| *name == "PlayGo")
        .any(|(marker, _)| bytes.windows(marker.len()).any(|w| w == *marker))
}

/// A package keeps the game's PlayGo library (issue #90: without the stub some games don't start); the log says which it is.
pub(crate) fn playgo_line(tree: &mut dyn SourceTree) -> Option<String> {
    let f = tree
        .files()
        .iter()
        .find(|f| {
            is_fakelib(&f.path) && f.path.to_ascii_lowercase().ends_with("/libsceplaygo.sprx")
        })?
        .clone();
    // A stub is small: a big file is not read.
    let kind = if f.size > 1 << 20 {
        "not a known stub"
    } else {
        match tree.read_range(&f.path, 0, f.size as usize) {
            Ok(b) if is_playgo(&b) => "pgo_stub",
            Ok(_) => "not a known stub",
            Err(_) => "unreadable",
        }
    };
    Some(format!("keeping {} ({kind})", f.path))
}

/// Why the backport can't be removed: `eboot.bin`'s SDK (it alone: a backport patches it first) is lower than `param.json`'s `sdkVersion`, or either is unreadable.
pub(crate) fn blocked(tree: &mut dyn SourceTree, param: Option<&Value>) -> Option<String> {
    let declared = param
        .and_then(|p| p.get("sdkVersion"))
        .and_then(Value::as_str);
    let Some((want, shown)) = declared.and_then(|w| Some((sdk_word(w)?, w))) else {
        return Some(
            "remove backport: param.json has no readable sdkVersion, so whether the backport \
             lowered the executables' SDK can't be told"
                .to_string(),
        );
    };
    let eboot = tree
        .files()
        .iter()
        .find(|f| f.path.eq_ignore_ascii_case("eboot.bin"))
        .map(|f| f.path.clone());
    let sdk = eboot.and_then(|p| crate::sdk::ps5_sdk(tree, &p));
    let Some(have) = sdk.filter(|&w| crate::sdk::firmware(w).is_some()) else {
        return Some(
            "remove backport: eboot.bin has no readable SDK version, so whether the backport \
             lowered it can't be told"
                .to_string(),
        );
    };
    // BCD compares as numbers; the whole word, so a lower build of the same SDK counts.
    (have < want).then(|| {
        format!(
            "remove backport: eboot.bin's SDK {} ({have:#010x}) is lower than param.json's \
             sdkVersion {} ({want:#010x}); the backport lowered it and the original can't be restored",
            crate::sdk::firmware(have).unwrap_or_default(),
            crate::inspect::bcd(shown).unwrap_or_default(),
        )
    })
}

/// `0x0900000000000000` (or 32-bit `0x09000000`) as `0x09000000`, the word an SDK compares with.
fn sdk_word(word: &str) -> Option<u32> {
    let hex = word
        .strip_prefix("0x")
        .or_else(|| word.strip_prefix("0X"))?;
    let width = if hex.len() <= 8 { 8 } else { 16 };
    let hex = format!("{hex:0>width$}");
    let digits = hex.bytes().all(|b| b.is_ascii_hexdigit());
    if word.len() == 2
        || hex.len() != width
        || !digits
        || !hex[..4].bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    u32::from_str_radix(&hex[..8], 16).ok()
}

/// A source without some of its files; a top-level `fakelib`/`fakelib2` left empty goes too (an empty overlay would hide the console's libraries).
pub(crate) struct Without {
    inner: Box<dyn SourceTree>,
    files: Vec<SourceFile>,
    empty_dirs: Vec<String>,
}

impl Without {
    pub(crate) fn new(inner: Box<dyn SourceTree>, drop: &[String]) -> Self {
        let drop: HashSet<&str> = drop.iter().map(String::as_str).collect();
        let files: Vec<SourceFile> = inner
            .files()
            .iter()
            .filter(|f| !drop.contains(f.path.as_str()))
            .cloned()
            .collect();
        let top = |p: &str| p.split('/').next().unwrap_or(p).to_string();
        let busy: HashSet<String> = files.iter().map(|f| top(&f.path)).collect();
        let empty_dirs = inner
            .empty_dirs()
            .iter()
            .filter(|d| {
                let t = top(d);
                let fakelib =
                    t.eq_ignore_ascii_case("fakelib") || t.eq_ignore_ascii_case("fakelib2");
                !fakelib || busy.contains(&t)
            })
            .cloned()
            .collect();
        Self {
            inner,
            files,
            empty_dirs,
        }
    }
}

impl SourceTree for Without {
    fn files(&self) -> &[SourceFile] {
        &self.files
    }

    fn read(&mut self, path: &str) -> ps5upload_fpkg::Result<Vec<u8>> {
        self.inner.read(path)
    }

    fn read_range(
        &mut self,
        path: &str,
        offset: u64,
        len: usize,
    ) -> ps5upload_fpkg::Result<Vec<u8>> {
        self.inner.read_range(path, offset, len)
    }

    fn empty_dirs(&self) -> &[String] {
        &self.empty_dirs
    }

    fn describe(&self) -> String {
        self.inner.describe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdk::tests::Files;
    use crate::sdk::{
        MODULE_PARAM_MAGIC, PROCESS_PARAM_MAGIC, PT_SCE_MODULE_PARAM, PT_SCE_PROCPARAM, test_elf,
    };

    fn game(sdk: u32) -> Files {
        Files::new(vec![
            (
                "eboot.bin",
                test_elf(PT_SCE_PROCPARAM, PROCESS_PARAM_MAGIC, sdk, false),
            ),
            (
                "sce_module/libgame.prx",
                test_elf(PT_SCE_MODULE_PARAM, MODULE_PARAM_MAGIC, 0x0200_0009, false),
            ),
            // The fakelib's own (lowered) SDK never counts.
            (
                "fakelib/libSceAgc.sprx",
                test_elf(PT_SCE_MODULE_PARAM, MODULE_PARAM_MAGIC, 0x0100_0000, false),
            ),
        ])
    }

    #[test]
    fn a_lowered_sdk_blocks_removal() {
        let param = serde_json::json!({"sdkVersion": "0x1200000000000000"});
        assert_eq!(blocked(&mut game(0x1200_0038), Some(&param)), None);
        assert_eq!(blocked(&mut game(0x1250_0000), Some(&param)), None);
        let lowered = blocked(&mut game(0x0900_0040), Some(&param)).unwrap();
        assert!(
            lowered.contains("SDK 9.00 (0x09000040) is lower than param.json's sdkVersion 12.00")
        );
        // A lower build of the declared SDK counts too.
        let built = serde_json::json!({"sdkVersion": "0x0900004000000000"});
        assert!(blocked(&mut game(0x0900_0038), Some(&built)).is_some());
        assert_eq!(blocked(&mut game(0x0900_0040), Some(&built)), None);
        // A module left at 12.00 does not hide a lowered eboot.bin.
        let mut patched = Files::new(vec![
            (
                "eboot.bin",
                test_elf(PT_SCE_PROCPARAM, PROCESS_PARAM_MAGIC, 0x0500_0033, false),
            ),
            (
                "sce_module/libother.prx",
                test_elf(PT_SCE_MODULE_PARAM, MODULE_PARAM_MAGIC, 0x1200_0038, false),
            ),
        ]);
        assert!(blocked(&mut patched, Some(&param)).is_some());
        // 32-bit words are read too.
        let short = serde_json::json!({"sdkVersion": "0x09000000"});
        assert_eq!(blocked(&mut game(0x0900_0040), Some(&short)), None);
        // Unknown either way: refused.
        assert!(blocked(&mut game(0x1200_0038), None).is_some());
        let bad = serde_json::json!({"sdkVersion": "12.00"});
        assert!(blocked(&mut game(0x1200_0038), Some(&bad)).is_some());
        let empty = serde_json::json!({"sdkVersion": "0x"});
        assert!(blocked(&mut game(0x1200_0038), Some(&empty)).is_some());
        let mut no_exe = Files::new(vec![("eboot.bin", vec![0; 16])]);
        assert!(
            blocked(&mut no_exe, Some(&param))
                .unwrap()
                .contains("eboot.bin has no")
        );
    }
}
