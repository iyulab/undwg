#![no_main]

use libfuzzer_sys::fuzz_target;
use undwg::{read_classes, read_header, read_header_variables, read_object_map, Version};

// The readers of one section each, reached without the container's checksums in the way. The input is a version selector (1 byte), a reader
// selector (1 byte) and the section's bytes.
fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }
    let version = match data[0] % 6 {
        0 => Version::R2000,
        1 => Version::R2004,
        2 => Version::R2007,
        3 => Version::R2010,
        4 => Version::R2013,
        _ => Version::R2018,
    };
    let bytes = &data[2..];
    match data[1] % 4 {
        0 => {
            let _ = read_classes(bytes, version);
        }
        1 => {
            let _ = read_header_variables(bytes, version);
        }
        2 => {
            let _ = read_object_map(bytes);
        }
        _ => {
            let _ = read_header(bytes);
        }
    }
});
