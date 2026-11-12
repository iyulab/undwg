//! Writes seeds for the `entity` fuzz target from real files.
//!
//! `cargo run --bin seed -- <out dir> <dwg file or directory>...` opens every `.dwg` it finds and, for up to `PER_FILE` objects of each,
//! writes a seed: the version selector, the object's handle, an offset of zero and the object's bytes (a window of the section starting at
//! the object). The files are read, never written, and the seeds are local data -- keep them out of version control.

use std::fs;
use std::path::{Path, PathBuf};

use undwg::{Drawing, Version};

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

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(out) = args.next() else {
        eprintln!("usage: seed <out dir> <dwg file or directory>...");
        std::process::exit(2);
    };
    fs::create_dir_all(&out).expect("the out directory");
    let mut files = Vec::new();
    for a in args {
        dwg_files(Path::new(&a), &mut files);
    }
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
