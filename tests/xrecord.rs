//! XRECORD objects: a list of data groups, each a group code and a value of the
//! kind the code names.
//!
//! The synthetic tests use the byte patterns real files hold (a text of the
//! code page before R2007 and of UTF-16 from it, a long, a handle, a chunk of
//! bytes). The corpus test needs `UNDWG_CORPUS`: point it at one or more
//! directories (separated like `PATH`) holding `.dwg` files; without it the
//! test says it skipped and passes -- the files are not part of this
//! repository.

use std::path::{Path, PathBuf};

use undwg::{read_xrecord, Drawing, TextValue, Version, Xrecord, XrecordValue};

fn xrecord(data: &[u8]) -> Xrecord {
    Xrecord {
        handle: 1,
        owner: None,
        data: data.to_vec(),
    }
}

/// A text group: code 102, the string ACAD_INVERTEDCLIP_ROUNDTRIP.
fn section_group(version: Version, name: &str) -> Vec<u8> {
    let mut g = 102u16.to_le_bytes().to_vec();
    g.extend((name.len() as u16).to_le_bytes());
    if version >= Version::R2007 {
        for unit in name.encode_utf16() {
            g.extend(unit.to_le_bytes());
        }
    } else {
        g.push(0x1e); // the code page byte
        g.extend(name.bytes());
    }
    g
}

#[test]
fn a_text_group_is_a_length_then_code_page_bytes_before_r2007_and_utf16_from_it() {
    for (version, expected_len) in [(Version::R2000, 2 + 2 + 1 + 3), (Version::R2018, 2 + 2 + 6)] {
        let g = section_group(version, "ACD");
        assert_eq!(g.len(), expected_len);
        let groups = xrecord(&g).groups(version).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].0, 102);
        match &groups[0].1 {
            XrecordValue::Text(t) => assert_eq!(t.plain().as_deref(), Some("ACD")),
            other => panic!("a text expected: {other:?}"),
        }
    }
}

#[test]
fn the_kinds_of_value_a_roundtrip_record_holds_split_exactly() {
    // 90 (a long) = 1, 330 (a handle) = 0x87, 280 (a byte) = 1, 10 (a point), 310 (a chunk of 3 bytes)
    let mut d = Vec::new();
    d.extend(90u16.to_le_bytes());
    d.extend(1i32.to_le_bytes());
    d.extend(330u16.to_le_bytes());
    d.extend(0x87u64.to_le_bytes());
    d.extend(280u16.to_le_bytes());
    d.push(1);
    d.extend(10u16.to_le_bytes());
    for v in [399.5f64, 233.25, 0.0] {
        d.extend(v.to_le_bytes());
    }
    d.extend(310u16.to_le_bytes());
    d.extend([3, 0xAA, 0xBB, 0xCC]);
    let groups = xrecord(&d).groups(Version::R2010).unwrap();
    assert_eq!(
        groups,
        vec![
            (90, XrecordValue::Integer(1)),
            (330, XrecordValue::Handle(0x87)),
            (280, XrecordValue::Integer(1)),
            (10, XrecordValue::Point([399.5, 233.25, 0.0])),
            (310, XrecordValue::Bytes(vec![0xAA, 0xBB, 0xCC])),
        ]
    );
}

#[test]
fn a_section_is_found_by_its_name_in_every_version() {
    for version in [
        Version::R2000,
        Version::R2004,
        Version::R2007,
        Version::R2018,
    ] {
        let mut d = 280u16.to_le_bytes().to_vec();
        d.push(1);
        d.extend(section_group(version, "ACAD_INVERTEDCLIP_ROUNDTRIP"));
        let x = xrecord(&d);
        assert!(x
            .has_section(version, "ACAD_INVERTEDCLIP_ROUNDTRIP")
            .unwrap());
        assert!(!x
            .has_section(version, "ACAD_INVERTEDCLIP_ROUNDTRIP_COMPARE")
            .unwrap());
    }
}

#[test]
fn data_that_cannot_be_told_apart_is_an_error_not_a_guess() {
    // a code this reader has no kind for
    assert!(xrecord(&5000u16.to_le_bytes())
        .groups(Version::R2000)
        .is_err());
    // a long cut short
    let mut d = 90u16.to_le_bytes().to_vec();
    d.extend([1, 0]);
    assert!(xrecord(&d).groups(Version::R2000).is_err());
    // a text that claims more characters than the data holds
    let mut d = 1u16.to_le_bytes().to_vec();
    d.extend(200u16.to_le_bytes());
    d.push(0x1e);
    assert!(xrecord(&d).groups(Version::R2000).is_err());
    // no data is no groups
    assert_eq!(xrecord(&[]).groups(Version::R2000).unwrap(), vec![]);
    let _ = TextValue::Ansi(Vec::new());
}

fn dwg_files(dir: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            dwg_files(&path, into);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dwg"))
        {
            into.push(path);
        }
    }
}

#[test]
fn every_real_xrecord_splits_into_groups_that_use_all_its_bytes() {
    let Some(roots) = std::env::var_os("UNDWG_CORPUS") else {
        eprintln!("skipped: UNDWG_CORPUS is not set");
        return;
    };
    let mut files = Vec::new();
    for root in std::env::split_paths(&roots) {
        dwg_files(&root, &mut files);
    }
    let (mut read, mut files_with) = (0usize, 0usize);
    for file in &files {
        let Ok(bytes) = std::fs::read(file) else {
            continue;
        };
        let Ok(drawing) = Drawing::open(&bytes) else {
            continue;
        };
        let before = read;
        for entry in drawing.entries() {
            let objects = drawing.objects();
            let version = drawing.version();
            let Some(x) = read_xrecord(objects, *entry, version, drawing.classes())
                .unwrap_or_else(|e| panic!("{}: handle {}: {e:?}", file.display(), entry.handle))
            else {
                continue;
            };
            x.groups(version)
                .unwrap_or_else(|e| panic!("{}: xrecord {}: {e:?}", file.display(), x.handle));
            read += 1;
        }
        if read > before {
            files_with += 1;
        }
    }
    eprintln!("{read} xrecords in {files_with} of {} files", files.len());
    if !files.is_empty() {
        assert!(
            read > 0,
            "a corpus of R2000 and later files holds XRECORD objects"
        );
    }
}
