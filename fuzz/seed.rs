//! Writes seeds for the `entity` fuzz target (and, with `--classed`, for the `classed` target) from real files.
//!
//! `cargo run --bin seed -- <out dir> <dwg file or directory>...` opens every `.dwg` it finds and, for up to `PER_FILE` objects of each,
//! writes a seed: the version selector, the object's handle, an offset of zero and the object's bytes (a window of the section starting at
//! the object). The files are read, never written, and the seeds are local data -- keep them out of version control.

use std::fs;
use std::path::{Path, PathBuf};

use undwg::{
    read_dictionary, read_entity_with_classes, read_image_definition, read_layout,
    read_mleader_style, read_spatial_filter, read_table_style, read_xrecord, ClassDef, Drawing,
    ObjectEntry, Version,
};

/// How many objects of one file become seeds.
const PER_FILE: usize = 400;
/// How many bytes of the section follow the start of the object.
const WINDOW: usize = 4096;

fn dwg_files(path: &Path, into: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = fs::read_dir(path) else {
            return;
        };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            dwg_files(&p, into);
        }
    } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg")) {
        into.push(path.to_path_buf());
    }
}

fn selector(version: Version) -> u8 {
    match version {
        Version::R2000 => 0,
        Version::R2004 => 1,
        Version::R2007 => 2,
        Version::R2010 => 3,
        Version::R2013 => 4,
        Version::R2018 => 5,
        _ => 5,
    }
}

fn plain(out: &str, files: &[PathBuf]) {
    let mut written = 0usize;
    for (n, file) in files.iter().enumerate() {
        let Ok(bytes) = fs::read(file) else { continue };
        let Ok(drawing) = Drawing::open(&bytes) else { continue };
        let objects = drawing.objects();
        let step = (drawing.entries().len() / PER_FILE).max(1);
        for (i, entry) in drawing.entries().iter().enumerate().step_by(step) {
            let from = entry.offset as usize;
            if from >= objects.len() {
                continue;
            }
            let to = (from + WINDOW).min(objects.len());
            let mut seed = vec![selector(drawing.version())];
            seed.extend_from_slice(&entry.handle.to_le_bytes());
            seed.extend_from_slice(&0u64.to_le_bytes());
            seed.extend_from_slice(&objects[from..to]);
            fs::write(Path::new(&out).join(format!("f{n:03}-o{i:06}")), seed).expect("a seed");
            written += 1;
        }
    }
    println!("{written} seeds from {} files", files.len());
}

/// The class names the `classed` target knows, in its order. Keep this list the same as `NAMES` in `fuzz_targets/classed.rs`.
const NAMES: [&str; 12] = [
    "HATCH",
    "IMAGE",
    "WIPEOUT",
    "ARC_DIMENSION",
    "MULTILEADER",
    "ACAD_TABLE",
    "MLEADERSTYLE",
    "TABLESTYLE",
    "LAYOUT",
    "IMAGEDEF",
    "SPATIAL_FILTER",
    "OTHER",
];
/// The reader selectors of the `classed` target, by label.
const READERS: [&str; 8] = [
    "entity",
    "mleader-style",
    "table-style",
    "layout",
    "image-definition",
    "spatial-filter",
    "dictionary",
    "xrecord",
];
/// How many seeds of one reader (and, for entities, one geometry) one file may write.
const PER_KIND: usize = 24;

/// The first reader that reads the object into something, as its selector and a label for the count.
fn first_hit(
    objects: &[u8],
    entry: ObjectEntry,
    version: Version,
    classes: &[ClassDef],
) -> Option<(u8, String)> {
    if let Ok(Some(e)) = read_entity_with_classes(objects, entry, version, classes) {
        let g = format!("{:?}", e.geometry);
        let name = g.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string();
        return Some((0, format!("entity:{name}")));
    }
    if matches!(read_mleader_style(objects, entry, version, classes), Ok(Some(_))) {
        return Some((1, "mleader-style".into()));
    }
    if matches!(read_table_style(objects, entry, version, classes), Ok(Some(_))) {
        return Some((2, "table-style".into()));
    }
    if matches!(read_layout(objects, entry, version, classes), Ok(Some(_))) {
        return Some((3, "layout".into()));
    }
    if matches!(read_image_definition(objects, entry, version, classes), Ok(Some(_))) {
        return Some((4, "image-definition".into()));
    }
    if matches!(read_spatial_filter(objects, entry, version, classes), Ok(Some(_))) {
        return Some((5, "spatial-filter".into()));
    }
    if matches!(read_dictionary(objects, entry, version), Ok(Some(_))) {
        return Some((6, "dictionary".into()));
    }
    if matches!(read_xrecord(objects, entry, version, classes), Ok(Some(_))) {
        return Some((7, "xrecord".into()));
    }
    None
}

/// Writes seeds for the `classed` target: every object a reader reads into something with the file's own class table, so each seed starts
/// on a path that gets past the type check. Prints how many objects each reader reached -- a reader with a count of zero is not reached.
fn classed(out: &str, files: &[PathBuf]) {
    let mut totals: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut written = 0usize;
    for (n, file) in files.iter().enumerate() {
        let Ok(bytes) = fs::read(file) else { continue };
        let Ok(drawing) = Drawing::open(&bytes) else { continue };
        let objects = drawing.objects();
        let classes = drawing.classes();
        // The classes a reader branches on first, then the rest, at most sixteen; the real class numbers stay with their names.
        let mut table: Vec<(i16, u8)> = Vec::new();
        for pass in 0..2 {
            for c in classes {
                let named = NAMES[..NAMES.len() - 1].iter().position(|nm| *nm == c.dxf_name);
                if (pass == 0) != named.is_some() || table.len() >= 16 {
                    continue;
                }
                let idx = named.unwrap_or(NAMES.len() - 1) as u8;
                table.push((c.number, idx | if c.item_class_id == 0x1F2 { 0x80 } else { 0 }));
            }
        }
        let mut per_file: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for (i, entry) in drawing.entries().iter().enumerate() {
            let from = entry.offset as usize;
            if from >= objects.len() {
                continue;
            }
            let Some((reader, label)) = first_hit(objects, *entry, drawing.version(), classes) else {
                continue;
            };
            // Plain entities and dictionaries are what the other targets already reach; keep a few, and every class-named kind.
            let cap = if label.starts_with("entity:") || label == "dictionary" {
                2
            } else if label == "xrecord" {
                8
            } else {
                PER_KIND
            };
            let kept = per_file.entry(label.clone()).or_insert(0);
            *totals.entry(label.clone()).or_insert(0) += 1;
            if *kept >= cap {
                continue;
            }
            *kept += 1;
            let to = (from + WINDOW).min(objects.len());
            let mut seed = vec![selector(drawing.version()), reader];
            seed.extend_from_slice(&entry.handle.to_le_bytes());
            seed.extend_from_slice(&0u64.to_le_bytes());
            seed.push(table.len() as u8);
            for (number, name) in &table {
                seed.extend_from_slice(&number.to_le_bytes());
                seed.push(*name);
            }
            seed.extend_from_slice(&objects[from..to]);
            fs::write(Path::new(out).join(format!("c{n:03}-o{i:06}")), seed).expect("a seed");
            written += 1;
        }
    }
    println!("{written} seeds from {} files; objects read into something, by reader:", files.len());
    for (label, count) in &totals {
        println!("  {label}: {count}");
    }
    for r in READERS {
        if !totals.keys().any(|k| k == r || k.starts_with(&format!("{r}:"))) {
            println!("  {r}: 0  <- not reached by this corpus");
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let classed_mode = args.peek().is_some_and(|a| a == "--classed");
    if classed_mode {
        args.next();
    }
    let Some(out) = args.next() else {
        eprintln!("usage: seed [--classed] <out dir> <dwg file or directory>...");
        std::process::exit(2);
    };
    fs::create_dir_all(&out).expect("the out directory");
    let mut files = Vec::new();
    for a in args {
        dwg_files(Path::new(&a), &mut files);
    }
    if classed_mode {
        classed(&out, &files);
    } else {
        plain(&out, &files);
    }
}
