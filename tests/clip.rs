//! The clip a block reference carries: a spatial filter object reached through
//! the reference's extension dictionary (its entry `ACAD_FILTER`, then
//! `SPATIAL`).
//!
//! Point `UNDWG_CORPUS` at one or more directories (separated like `PATH`)
//! holding `.dwg` files. Without it the tests say they skipped and pass -- the
//! files are not part of this repository.
//!
//! The layout of the two objects is the Open Design Specification's (20.4.44
//! and 20.4.94). The specification's worked example of a spatial filter is an
//! R14 object, which this reader does not read; decoded by hand with the
//! specification's R14 rules it shows the twelve numbers of each matrix in the
//! order a DXF file writes them -- a row of four, the translation last --
//! which is the order this reader keeps.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use undwg::{read_database, read_dictionary, Drawing};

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

fn corpus() -> Option<Vec<PathBuf>> {
    let roots = std::env::var_os("UNDWG_CORPUS")?;
    let mut files = Vec::new();
    for root in std::env::split_paths(&roots) {
        dwg_files(&root, &mut files);
    }
    assert!(!files.is_empty(), "UNDWG_CORPUS names no .dwg file");
    Some(files)
}

/// Every dictionary of every real file reads, and the objects its entries name
/// are objects the file holds -- a dictionary read wrongly would name handles
/// at random.
#[test]
fn every_dictionary_of_every_real_file_names_objects_the_file_holds() {
    let Some(files) = corpus() else {
        eprintln!("skipped: UNDWG_CORPUS is not set");
        return;
    };
    let (mut dictionaries, mut entries, mut dangling) = (0usize, 0usize, 0usize);
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let Ok(drawing) = Drawing::open(&bytes) else {
            continue; // before R2000: named, not read
        };
        let handles: BTreeSet<u64> = drawing.entries().iter().map(|e| e.handle).collect();
        for entry in drawing.entries() {
            let read = read_dictionary(drawing.objects(), *entry, drawing.version())
                .unwrap_or_else(|e| {
                    panic!("{}: dictionary {:#x}: {e:?}", path.display(), entry.handle)
                });
            let Some(dictionary) = read else { continue };
            dictionaries += 1;
            for (_, target) in &dictionary.entries {
                if let Some(target) = target {
                    entries += 1;
                    if !handles.contains(target) {
                        dangling += 1;
                    }
                }
            }
        }
    }
    eprintln!("{dictionaries} dictionaries, {entries} entries, {dangling} naming no object");
    assert!(dictionaries > 0);
    // A file may keep an entry whose object was deleted; a reader that
    // misreads the handles would leave most of them dangling.
    assert!(
        dangling * 100 <= entries,
        "{dangling} of {entries} dictionary entries name no object"
    );
}

/// Every reference of a real file that carries a clip reads it whole: at least
/// two vertices, finite numbers, and a clip for each spatial filter object the
/// file holds that a dictionary names.
#[test]
fn a_clipped_reference_of_a_real_file_carries_its_clip() {
    let Some(files) = corpus() else {
        eprintln!("skipped: UNDWG_CORPUS is not set");
        return;
    };
    let mut seen = 0usize;
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let Ok(db) = read_database(&bytes) else {
            continue;
        };
        let mut clipped = Vec::new();
        for block in db.tables.block_records.values() {
            for e in &block.entities {
                if let uncad_model::Entity::Insert(i) = e {
                    if let Some(c) = &i.clip {
                        clipped.push(c.clone());
                    }
                }
            }
        }
        for c in &clipped {
            seen += 1;
            assert!(c.boundary.len() >= 2, "{}", path.display());
            assert!(
                c.boundary
                    .iter()
                    .all(|p| p.x.is_finite() && p.y.is_finite())
                    && c.inverse_insert_matrix.iter().all(|v| v.is_finite())
                    && c.clip_matrix.iter().all(|v| v.is_finite()),
                "{}",
                path.display()
            );
        }
        assert!(
            db.read_diagnostics
                .warnings
                .iter()
                .all(|w| !w.contains("clip that could not be read")),
            "{}: {:?}",
            path.display(),
            db.read_diagnostics.warnings
        );
    }
    eprintln!("{seen} clipped references read");
}

/// The one file of the public corpus that holds a spatial filter: a drawing
/// whose second block reference is clipped to a six-cornered outline, placed
/// by an inverse transformation that undoes a translation along x.
#[test]
fn the_clip_of_the_one_real_file_that_has_one() {
    let Some(files) = corpus() else {
        eprintln!("skipped: UNDWG_CORPUS is not set");
        return;
    };
    let Some(path) = files
        .iter()
        .find(|p| p.file_name().is_some_and(|n| n == "gh44-error.dwg"))
    else {
        eprintln!("skipped: the file is not in the corpus");
        return;
    };
    let db = read_database(&std::fs::read(path).unwrap()).unwrap();
    let clipped: Vec<_> = db
        .entities
        .iter()
        .filter_map(|e| match e {
            uncad_model::Entity::Insert(i) if i.clip.is_some() => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(clipped.len(), 1, "one clipped reference in model space");
    let c = clipped[0].clip.as_ref().unwrap();
    assert_eq!(c.boundary.len(), 6);
    assert!(c.enabled);
    assert_eq!((c.front_distance, c.back_distance), (None, None));
    assert_eq!(c.extrusion.z, 1.0);
    // an L-shaped outline: its corners share x or y with a neighbour
    let xs: BTreeSet<i64> = c.boundary.iter().map(|p| p.x.round() as i64).collect();
    assert_eq!(xs.len(), 3, "{xs:?}");
    // the translation column of the inverse placement is the fourth value of a row
    assert_eq!(c.inverse_insert_matrix[0], 1.0);
    assert!((c.inverse_insert_matrix[3] + 22606.351755).abs() < 1e-5);
    assert_eq!(c.inverse_insert_matrix[7], 0.0);
}

/// A real file's clip says whether it is inverted: the filter's roundtrip record
/// (when it has one) is an XRECORD that splits into groups, so the answer is a
/// yes or a no, never "not known".
#[test]
fn a_real_clip_states_whether_it_is_inverted() {
    let Some(roots) = std::env::var_os("UNDWG_CORPUS") else {
        eprintln!("skipped: UNDWG_CORPUS is not set");
        return;
    };
    let mut files = Vec::new();
    for root in std::env::split_paths(&roots) {
        dwg_files(&root, &mut files);
    }
    let mut clips = 0usize;
    for file in &files {
        let Ok(bytes) = std::fs::read(file) else {
            continue;
        };
        let Ok(db) = read_database(&bytes) else {
            continue;
        };
        let inserts = db.entities.iter().chain(
            db.tables
                .block_records
                .values()
                .flat_map(|b| b.entities.iter()),
        );
        for e in inserts {
            if let uncad_model::model::Entity::Insert(i) = e {
                if let Some(clip) = &i.clip {
                    clips += 1;
                    assert!(
                        clip.inverted.is_some(),
                        "{}: a clip whose inversion is not known",
                        file.display()
                    );
                }
            }
        }
    }
    eprintln!("{clips} clips, each with an answer");
}
