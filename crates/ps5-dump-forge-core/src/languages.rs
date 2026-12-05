//! A game's files by language, and a tree without the ones left out.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ps5upload_fpkg::source::{MAX_PARAM_BYTES, SourceFile, SourceTree, read_small};
use serde_json::Value;

use crate::convert::{Kind, open_stamped};
use crate::jobs::Ctx;
use crate::lz4::first_ten;
use crate::{ArchivePassword, Language, LanguageFile, LanguageReport};

const MAX_FILES: usize = 200_000;

/// PS5 tag, English name, more aliases: a path token, or `a-b` (two tokens in a row, or joined).
/// The tag is an alias itself. No 3-letter codes: `fin`, `por` and `ger` are words in file names.
const TABLE: &[(&str, &str, &[&str])] = &[
    ("ar-AE", "Arabic", &["arabic", "العربية"]),
    ("cs-CZ", "Czech", &["czech", "cestina", "čeština"]),
    ("da-DK", "Danish", &["danish", "dansk"]),
    ("de-DE", "German", &["german", "deutsch"]),
    ("el-GR", "Greek", &["greek", "ελληνικά"]),
    ("en-GB", "English (United Kingdom)", &["english"]),
    ("en-US", "English (United States)", &["english"]),
    (
        "es-419",
        "Spanish (Latin America)",
        &["es-mx", "es-la", "latam", "spanish", "espanol", "español"],
    ),
    (
        "es-ES",
        "Spanish (Spain)",
        &["spanish", "espanol", "español", "castellano"],
    ),
    ("fi-FI", "Finnish", &["finnish", "suomi"]),
    (
        "fr-CA",
        "French (Canada)",
        &["french", "francais", "français"],
    ),
    (
        "fr-FR",
        "French (France)",
        &["french", "francais", "français"],
    ),
    ("hu-HU", "Hungarian", &["hungarian", "magyar"]),
    ("id-ID", "Indonesian", &["indonesian"]),
    ("it-IT", "Italian", &["italian", "italiano"]),
    ("ja-JP", "Japanese", &["japanese", "日本語"]),
    ("ko-KR", "Korean", &["korean", "한국어"]),
    ("nl-NL", "Dutch", &["dutch", "nederlands"]),
    ("no-NO", "Norwegian", &["norwegian", "norsk", "nb-no"]),
    ("pl-PL", "Polish", &["polish", "polski"]),
    (
        "pt-BR",
        "Portuguese (Brazil)",
        &["brazilian", "portuguese", "portugues", "português"],
    ),
    (
        "pt-PT",
        "Portuguese (Portugal)",
        &["portuguese", "portugues", "português"],
    ),
    ("ro-RO", "Romanian", &["romanian", "romana", "română"]),
    ("ru-RU", "Russian", &["russian", "русский"]),
    ("sv-SE", "Swedish", &["swedish", "svenska"]),
    ("th-TH", "Thai", &["thai", "ไทย"]),
    ("tr-TR", "Turkish", &["turkish", "turkce", "türkçe"]),
    ("uk-UA", "Ukrainian", &["ukrainian", "українська"]),
    ("vi-VN", "Vietnamese", &["vietnamese"]),
    (
        "zh-Hans",
        "Chinese (Simplified)",
        &["zh-cn", "schinese", "简体中文"],
    ),
    (
        "zh-Hant",
        "Chinese (Traditional)",
        &["zh-tw", "zh-hk", "tchinese", "繁體中文"],
    ),
];

fn known(tag: &str) -> Option<&'static (&'static str, &'static str, &'static [&'static str])> {
    TABLE.iter().find(|t| t.0.eq_ignore_ascii_case(tag))
}

/// What names each of the tags (by index); a pair of tokens is keyed `a-b`.
#[derive(Default)]
struct Aliases {
    token: HashMap<String, Vec<usize>>,
    /// The bare 2-letter code, a whole folder name only.
    folder: HashMap<String, Vec<usize>>,
}

impl Aliases {
    fn of(tags: &[String]) -> Self {
        let mut out = Self::default();
        for (i, tag) in tags.iter().enumerate() {
            let tag = tag.to_lowercase();
            let more = known(&tag).map_or(&[][..], |t| t.2);
            for alias in std::iter::once(tag.as_str()).chain(more.iter().copied()) {
                if let Some((a, b)) = alias.split_once('-') {
                    out.token.entry(format!("{a}{b}")).or_default().push(i);
                } else if alias.chars().count() < 3 {
                    continue;
                }
                out.token.entry(alias.to_string()).or_default().push(i);
            }
            if let Some(code) = tag.split('-').next().filter(|c| c.len() == 2) {
                out.folder.entry(code.to_string()).or_default().push(i);
            }
        }
        out
    }

    /// The tags `path` names.
    fn matched(&self, path: &str) -> Vec<usize> {
        let path = path.to_lowercase();
        let mut found: Vec<usize> = Vec::new();
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_some() {
                found.extend(self.folder.get(part).into_iter().flatten());
            }
            let tokens: Vec<&str> = part.split(['_', '-', '.']).collect();
            for (i, token) in tokens.iter().enumerate() {
                found.extend(self.token.get(*token).into_iter().flatten());
                if let Some(next) = tokens.get(i + 1) {
                    let pair = format!("{token}-{next}");
                    found.extend(self.token.get(&pair).into_iter().flatten());
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// The files that name exactly one declared language, the default's never listed.
pub(crate) fn report(tree: &mut dyn SourceTree) -> LanguageReport {
    let param = read_small(tree, "sce_sys/param.json", MAX_PARAM_BYTES)
        .ok()
        .and_then(|b| crate::preflight::parse_param(&b).param_json);
    let localized = (param.as_ref())
        .and_then(|p| p.get("localizedParameters"))
        .and_then(Value::as_object);
    let default = localized
        .and_then(|l| l.get("defaultLanguage"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let mut tags: Vec<String> = (localized.into_iter().flatten())
        .filter(|(_, v)| v.is_object())
        .map(|(k, _)| k.clone())
        .collect();
    // Matched too, so a file of the default language is never another's.
    tags.extend(default.clone().filter(|d| !tags.contains(d)));
    let aliases = Aliases::of(&tags);
    let mut languages: Vec<Language> = (tags.iter())
        .map(|tag| Language {
            code: tag.clone(),
            name: known(tag).map_or(tag.as_str(), |t| t.1).to_string(),
            bytes: 0,
            files: Vec::new(),
        })
        .collect();
    let files = tree.files();
    // The game's own metadata is no language pack.
    for f in (files.iter().take(MAX_FILES)).filter(|f| !f.path.starts_with("sce_sys/")) {
        if let [one] = aliases.matched(&f.path)[..] {
            languages[one].bytes += f.size;
            languages[one].files.push(LanguageFile {
                path: f.path.clone(),
                bytes: f.size,
                packed: false,
            });
        }
    }
    languages.retain(|l| !l.files.is_empty() && Some(&l.code) != default.as_ref());
    LanguageReport {
        default,
        languages,
        truncated: files.len() > MAX_FILES,
    }
}

/// [`report`] of `source` as a job opens it; a packed game's files inside the packs are listed
/// `packed` and counted in no `bytes`.
pub(crate) fn read(
    source: &Path,
    password: Option<ArchivePassword>,
) -> anyhow::Result<LanguageReport> {
    let cancel = AtomicBool::new(false);
    let emit: Box<dyn Fn(crate::Event) + Send + Sync> = Box::new(|_| {});
    let ctx = Ctx::new(0, &emit, &cancel);
    let tree = open_stamped(source, Kind::of(source)?, password.as_ref(), &ctx)?.0;
    let loose: HashSet<String> = tree.files().iter().map(|f| f.path.clone()).collect();
    let (mut tree, unpacked, _) = crate::lz4::unpack_all(tree)?;
    let mut found = report(tree.as_mut());
    if unpacked {
        for language in &mut found.languages {
            for f in &mut language.files {
                f.packed = !loose.contains(&f.path);
            }
            language.bytes = (language.files.iter().filter(|f| !f.packed))
                .map(|f| f.bytes)
                .sum();
        }
    }
    Ok(found)
}

/// `tree` without `paths`; one that is not in it is an error naming it.
pub(crate) fn leave_out(
    tree: Box<dyn SourceTree>,
    paths: &[String],
) -> anyhow::Result<Box<dyn SourceTree>> {
    let out: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let files: Vec<SourceFile> = (tree.files().iter())
        .filter(|f| !out.contains(f.path.as_str()))
        .cloned()
        .collect();
    let listed: HashSet<&str> = tree.files().iter().map(|f| f.path.as_str()).collect();
    let unknown: Vec<String> = (paths.iter())
        .filter(|p| !listed.contains(p.as_str()))
        .cloned()
        .collect();
    if !unknown.is_empty() {
        let unknown = first_ten(&unknown);
        anyhow::bail!("leave out: not in the source: {unknown}");
    }
    // A pack without one of its files, or a game without these, builds and verifies but never runs.
    let needed: Vec<String> = (paths.iter())
        .filter(|p| {
            let p = p.to_ascii_lowercase();
            crate::zstd_pack::loose(&p) || (p.starts_with("ampr_assets") && !p.contains('/'))
        })
        .cloned()
        .collect();
    if !needed.is_empty() {
        anyhow::bail!(
            "leave out: the game needs these (packs, runtime, executables, sce_sys): {}",
            first_ten(&needed)
        );
    }
    Ok(crate::lz4::overlay(tree, files, HashMap::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(name: &str, files: &[&str]) -> (std::path::PathBuf, Box<dyn SourceTree>) {
        let root = std::env::temp_dir().join(format!("forge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for rel in files {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let bytes = match *rel {
                "sce_sys/param.json" => {
                    r#"{"localizedParameters":{"defaultLanguage":"en-US",
                    "en-US":{},"fr-FR":{},"de-DE":{},"pt-BR":{},"pt-PT":{},"ja-JP":{}}}"#
                }
                _ => "12345",
            };
            std::fs::write(path, bytes).unwrap();
        }
        let tree = crate::ScannedFolder::scan(&root, &AtomicBool::new(false)).unwrap();
        (root, Box::new(tree))
    }

    #[test]
    fn languages_group_files_by_declared_language() {
        let files = [
            "sce_sys/param.json",
            "eboot.bin",
            "audio/fr/voice.bank",
            "audio/French/menu.bank",
            "audio/en/voice.bank",
            "text/loc_de-DE.bin",
            "text/loc_dede.bin",
            "text/JA_JP/a.bin",
            // The default's, two languages', an undeclared one's, a code inside a name.
            "text/english_fr.bin",
            "text/portuguese.bin",
            "audio/it/voice.bank",
            "data/fr.pak",
            "data/defr/x.bin",
            "sce_sys/fr/icon0.png",
        ];
        let (root, mut tree) = game("languages", &files);
        let found = report(tree.as_mut());
        assert_eq!(found.default.as_deref(), Some("en-US"));
        assert!(!found.truncated);
        let got: Vec<(&str, &str, u64, Vec<&str>)> = (found.languages.iter())
            .map(|l| {
                let paths = l.files.iter().map(|f| f.path.as_str()).collect();
                (l.code.as_str(), l.name.as_str(), l.bytes, paths)
            })
            .collect();
        let want = vec![
            (
                "de-DE",
                "German",
                10,
                vec!["text/loc_de-DE.bin", "text/loc_dede.bin"],
            ),
            (
                "fr-FR",
                "French (France)",
                10,
                vec!["audio/French/menu.bank", "audio/fr/voice.bank"],
            ),
            ("ja-JP", "Japanese", 5, vec!["text/JA_JP/a.bin"]),
        ];
        assert_eq!(got, want);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn leave_out_drops_listed_files() {
        let files = ["eboot.bin", "audio/fr/voice.bank", "audio/en/voice.bank"];
        let (root, tree) = game("leave-out", &files);
        let tree = leave_out(tree, &["audio/fr/voice.bank".to_string()]).unwrap();
        let mut left: Vec<&str> = tree.files().iter().map(|f| f.path.as_str()).collect();
        left.sort_unstable();
        assert_eq!(left, ["audio/en/voice.bank", "eboot.bin"]);
        let Err(e) = leave_out(tree, &["audio/FR/voice.bank".into(), "eboot.bin".into()]) else {
            panic!("an unknown path was left out");
        };
        assert!(e.to_string().contains("audio/FR/voice.bank"), "{e}");
        let (_, tree) = game("leave-out", &files);
        let Err(e) = leave_out(tree, &["eboot.bin".into()]) else {
            panic!("eboot.bin was left out");
        };
        assert!(e.to_string().contains("eboot.bin"), "{e}");
        let _ = std::fs::remove_dir_all(root);
    }
}
