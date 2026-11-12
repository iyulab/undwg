#![no_main]

use libfuzzer_sys::fuzz_target;
use undwg::{read_entity_links, read_entity_with_classes, ObjectEntry, Version};

// One object at a time. The input is a version selector (1 byte), the handle the object map names (8 bytes, little endian), the object's
// offset in the section (8 bytes) and the section's bytes. A seed is what `seed` writes from a real file.
fuzz_target!(|data: &[u8]| {
    if data.len() < 17 {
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
    let entry = ObjectEntry {
        handle: u64::from_le_bytes(data[1..9].try_into().unwrap()),
        offset: u64::from_le_bytes(data[9..17].try_into().unwrap()),
    };
    let objects = &data[17..];
    let _ = read_entity_with_classes(objects, entry, version, &[]);
    let _ = read_entity_links(objects, entry, version);
});
