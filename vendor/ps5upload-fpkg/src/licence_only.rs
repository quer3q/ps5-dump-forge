//! A licence-only additional content package (Publishing Tools' `prospero_al`, "PSAL"): an
//! entitlement key and nothing to mount. The file is a bare container at offset 0 (no
//! finalized-image header, no image) followed by the SI, whose one member here is the CRC table.
//! Publishing Tools also stores its own check log (`common/etc/verify.log`), which is not written.

use crate::cnt::{self, ids};
use crate::{be32, format_err, PkgFile, Result};

/// `param.json` keys Publishing Tools accepts in a licence-only package (it refuses
/// `contentVersion` and any key it does not define).
const PARAM_KEYS: [&str; 7] = [
    "conceptId",
    "contentId",
    "localizedParameters",
    "masterVersion",
    "pubtools",
    "requiredSystemSoftwareVersion",
    "titleId",
];

/// Publishing Tools' value where the source names none.
const DEFAULT_FIRMWARE: &str = "0x0500000000000000";

/// `head` (a file's first 0x78 bytes or more) opens a PS5 licence-only package. A PS4 package
/// starts with the same magic and is of content type 0x1A to 0x1E.
pub fn is_licence_only(head: &[u8]) -> bool {
    head.len() >= 0x78
        && head.starts_with(b"\x7FCNT")
        && be32(head, 0x74) == crate::cnt_write::LICENCE_ONLY
}

/// The package's `param.json` from the source's, and what was changed, for the log.
pub fn param_json(source: &[u8], time: i64) -> Result<(Vec<u8>, Vec<String>)> {
    let stamped = crate::sdk_rules::pubtools_param(source, time, false)
        .and_then(|p| crate::source::parse_param_json(&p));
    let Some(serde_json::Value::Object(mut root)) = stamped else {
        return format_err("sce_sys/param.json does not read as a JSON object");
    };
    let mut notes = Vec::new();
    let dropped: Vec<String> = (root.keys())
        .filter(|k| {
            !PARAM_KEYS.contains(&k.as_str())
                && !["addcont", "versionFileUri"].contains(&k.as_str())
        })
        .cloned()
        .collect();
    if !dropped.is_empty() {
        notes.push(format!(
            "licence-only package: param.json goes without {} (not part of one)",
            dropped.join(", ")
        ));
    }
    root.retain(|k, _| PARAM_KEYS.contains(&k.as_str()));
    root["pubtools"]["submission"] = true.into();
    if !root.contains_key("requiredSystemSoftwareVersion") {
        root.insert(
            "requiredSystemSoftwareVersion".into(),
            DEFAULT_FIRMWARE.into(),
        );
        notes.push(format!(
            "licence-only package: param.json names no requiredSystemSoftwareVersion, \
             {DEFAULT_FIRMWARE} written"
        ));
    }
    let firmware = root["requiredSystemSoftwareVersion"].as_str();
    let firmware = firmware.and_then(|f| u64::from_str_radix(f.trim_start_matches("0x"), 16).ok());
    if firmware.is_none_or(|f| f >> 56 < 5) {
        notes.push(
            "warning: licence-only package: param.json's requiredSystemSoftwareVersion is \
             under 5.00 (Sony's tools refuse that); kept"
                .into(),
        );
    }
    if !root.contains_key("conceptId") {
        notes.push(
            "warning: licence-only package: param.json has no conceptId (Sony's tools refuse \
             a package without one); none is written"
                .into(),
        );
    }
    let text = serde_json::to_string_pretty(&root)
        .map_err(|e| crate::Error::Format(e.to_string()))?
        + "\n";
    Ok((text.replace('\n', "\r\n").into_bytes(), notes))
}

/// Why `icon_png` is not what Publishing Tools demands of a licence-only package's icon.
pub fn icon_note(icon_png: &[u8]) -> Option<String> {
    let ok = icon_png.len() > 26
        && icon_png.starts_with(b"\x89PNG\r\n\x1a\n")
        && icon_png[16..26] == [0, 0, 2, 0, 0, 0, 2, 0, 8, 2];
    (!ok).then(|| {
        "warning: licence-only package: sce_sys/icon0.png is not a 512x512 RGB PNG without \
         alpha (Sony's tools refuse any other); written as it is"
            .into()
    })
}

/// The whole package: the container, then the SI.
pub fn write(
    content_id: &str,
    passcode: &str,
    key: [u8; 16],
    param_json: &[u8],
    icon_png: &[u8],
    time: (i64, u32),
) -> Result<Vec<u8>> {
    let mut out =
        crate::cnt_write::write_licence_only(content_id, passcode, key, param_json, icon_png)?;
    let crc = crate::si_write::chunk_crc(&out);
    let member = (format!("config/{content_id}/playgo-chunk.crc"), crc);
    out.extend_from_slice(&crate::si_write::zip(&[member], time));
    Ok(out)
}

/// What a licence-only package holds.
pub struct LicenceOnly {
    pub cnt: cnt::Cnt,
    pub key: [u8; 16],
}

impl LicenceOnly {
    /// The bytes of `sce_sys/param.json` or `sce_sys/icon0.png`.
    pub fn file(&self, path: &str) -> Option<&[u8]> {
        let id = match path {
            "sce_sys/param.json" => ids::PARAM_JSON,
            "sce_sys/icon0.png" => ids::ICON0_PNG,
            _ => return None,
        };
        self.cnt.entry(id).map(|e| self.cnt.payload(e))
    }
}

/// Open a licence-only package; its key is `license.info`'s, which `passcode` decrypts.
pub fn read(file: &mut PkgFile, passcode: &str) -> Result<LicenceOnly> {
    if !is_licence_only(&file.read_at(0, 0x78)?) {
        return format_err("not a licence-only package");
    }
    let cnt = cnt::read(file, 0)?;
    let Some(info) = cnt.entry(0x0401) else {
        return format_err("the licence-only package has no license.info");
    };
    let info = crate::protected::plaintext(&cnt, info, passcode)
        .map_err(|why| crate::Error::Format(format!("license.info: {why}")))?;
    let Some(key) = info.get(0x30..0x40) else {
        return format_err("license.info is too short to hold a key");
    };
    let key = key.try_into().unwrap();
    Ok(LicenceOnly { cnt, key })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::DEFAULT_PASSCODE;
    use sha2::{Digest, Sha256};

    const CID: &str = "EP0101-PPSA21159_00-ITEM000000000000";
    const PARAM: &[u8] = br#"{"contentId":"EP0101-PPSA21159_00-ITEM000000000000","contentVersion":"01.000.000",
        "conceptId":"1","localizedParameters":{"defaultLanguage":"en-US","en-US":{"titleName":"Unlock"}},
        "masterVersion":"01.00","titleId":"PPSA21159"}"#;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn the_package_is_pinned_and_reads_back() {
        let time = (1_798_806_757, 0);
        let (param, notes) = param_json(PARAM, time.0).unwrap();
        assert_eq!(notes.len(), 2, "{notes:?}");
        let mut key = [0u8; 16];
        key[15] = 0x0b;
        let pkg = write(CID, DEFAULT_PASSCODE, key, &param, b"icon", time).unwrap();
        assert_eq!(
            hex(&Sha256::digest(&pkg)),
            "05b1f6595c79e906716a5340b8217cba5fc2949be7c6b60d96c84300cabac70c"
        );
        let len = pkg.len() as u64;
        // Cut short, or with its ZIP directory damaged.
        let mut bad = pkg.clone();
        let directory = bad.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
        bad[directory] = 0;
        for bad in [bad, pkg[..pkg.len() - 30].to_vec()] {
            let len = bad.len() as u64;
            let file = PkgFile::from_reader(Box::new(std::io::Cursor::new(bad)), len);
            let report = crate::verify::verify_file_controlled(
                file,
                DEFAULT_PASSCODE,
                None,
                None,
                &mut |_, _| {},
            );
            assert!(!report.is_ok_and(|r| r.ok()), "a damaged package passed");
        }
        let mut file = PkgFile::from_reader(Box::new(std::io::Cursor::new(pkg)), len);
        let back = read(&mut file, DEFAULT_PASSCODE).unwrap();
        assert_eq!(back.cnt.content_id, CID);
        assert_eq!(back.key, key);
        assert_eq!(back.file("sce_sys/param.json"), Some(&param[..]));
        assert_eq!(back.file("sce_sys/icon0.png"), Some(&b"icon"[..]));
        let report = crate::verify::verify_file_controlled(
            file,
            DEFAULT_PASSCODE,
            None,
            None,
            &mut |_, _| {},
        )
        .unwrap();
        assert!(report.ok(), "{report}");
    }

    /// `PS5UPLOAD_AL_REFERENCE`: a licence-only package made by Publishing Tools 2.79, rebuilt
    /// from what it holds. Every container byte and the CRC table must come out the same.
    #[test]
    fn a_publishing_tools_package_is_rebuilt_byte_for_byte() {
        let Ok(path) = std::env::var("PS5UPLOAD_AL_REFERENCE") else {
            return;
        };
        let theirs = std::fs::read(&path).unwrap();
        let mut file = PkgFile::open(std::path::Path::new(&path)).unwrap();
        let back = read(&mut file, DEFAULT_PASSCODE).unwrap();
        let param = back.file("sce_sys/param.json").unwrap();
        let icon = back.file("sce_sys/icon0.png").unwrap();
        assert_eq!(icon_note(icon), None);
        let id = &back.cnt.content_id;
        let ours = write(id, DEFAULT_PASSCODE, back.key, param, icon, (0, 0)).unwrap();
        let cnt = back.cnt.bytes.len();
        assert!(ours[..cnt] == theirs[..cnt], "the container differs");
        let crc = crate::si_write::chunk_crc(&ours[..cnt]);
        assert!(theirs[cnt..].windows(crc.len()).any(|w| w == crc));
        // Its param.json is what ours becomes, but for the build time.
        let (again, notes) = param_json(param, 0).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        let undated = |p: &[u8]| {
            let text = String::from_utf8_lossy(p).into_owned();
            let lines = text.lines().filter(|l| !l.contains("creationDate"));
            lines.collect::<Vec<_>>().join("\n")
        };
        assert_eq!(undated(&again), undated(param));
        assert_eq!(again.len(), param.len());
        let report = crate::verify::verify_file_controlled(
            file,
            DEFAULT_PASSCODE,
            None,
            None,
            &mut |_, _| {},
        );
        let report = report.unwrap();
        assert!(report.ok(), "{report}");
    }

    fn built(name: &str, key: Option<[u8; 16]>, extra: Option<&str>) -> Vec<u8> {
        let dir = crate::test_tmp::temp_path(format!("al-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src/sce_sys")).unwrap();
        std::fs::write(dir.join("src/sce_sys/param.json"), PARAM).unwrap();
        std::fs::write(dir.join("src/sce_sys/icon0.png"), b"icon").unwrap();
        if let Some(path) = extra {
            std::fs::write(dir.join("src").join(path), vec![7u8; 100_000]).unwrap();
        }
        let mut request = crate::build::BuildRequest::production(dir.join("src"), dir.join("out"));
        request.time = Some((1_700_000_000, 0));
        request.entitlement_key = key;
        let report = crate::build::build(&request, &mut |_| {}).unwrap();
        assert!(report.verify.ok(), "{}", report.verify);
        std::fs::read(&report.path).unwrap()
    }

    /// Only a key without data makes a licence-only package: with data, or without a key, the
    /// package is the one built before there was such a thing.
    #[test]
    fn only_a_key_without_data_builds_a_licence_only_package() {
        let key = Some([0x0b; 16]);
        let sha = |pkg: Vec<u8>| hex(&Sha256::digest(pkg));
        assert_eq!(
            sha(built("keyed-data", key, Some("a.bin"))),
            "5b83d5c6ca458a8626f622df100195454ca8f80be54252a15c918fb8a82a52eb"
        );
        assert_eq!(
            sha(built("keyless-data", None, Some("a.bin"))),
            "28096186313509e8aa7524faa8eff2621bdc0ea05cfe43c9571913646f157705"
        );
        assert_eq!(
            sha(built("keyless", None, None)),
            "d4a2b20dad0b111839a4f972aa6a43832830079865b2c569da1f922e9c666b87"
        );
        let pkg = built("keyed", key, Some("sce_sys/extra.bin"));
        assert!(is_licence_only(&pkg) && pkg.len() < 0x21000);
        let len = pkg.len() as u64;
        let mut file = PkgFile::from_reader(Box::new(std::io::Cursor::new(pkg)), len);
        assert_eq!(read(&mut file, DEFAULT_PASSCODE).unwrap().key, [0x0b; 16]);
    }
}
