#![no_main]

use libfuzzer_sys::fuzz_target;
use undwg::{
    read_dictionary, read_entity_with_classes, read_image_definition, read_layout,
    read_mleader_style, read_spatial_filter, read_table_style, read_xrecord, ClassDef, ObjectEntry,
    Version,
};

/// The class names the readers branch on, in the order the seed tool writes them. The last entry is a name no reader knows.
/// Keep this list the same as `NAMES` in `seed.rs`.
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

// One object at a time, with the class table the object's kind needs: entities and objects whose type is named by a class (hatches,
// images, tables, multileaders ...) and the style, layout, image-definition and clip-filter objects. The input is a version selector (1
// byte), a reader selector (1), the handle (8, little endian), the offset (8), the number of classes (1, at most 16), then three bytes per
// class (the class number, little endian, and one byte: the low bits pick a name from `NAMES`, the top bit says "entity class"), then
// the section's bytes. A seed is what `seed --classed` writes from a real file.
fuzz_target!(|data: &[u8]| {
    if data.len() < 19 {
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
    let reader = data[1] % 8;
    let entry = ObjectEntry {
        handle: u64::from_le_bytes(data[2..10].try_into().unwrap()),
        offset: u64::from_le_bytes(data[10..18].try_into().unwrap()),
    };
    let count = (data[18] % 17) as usize;
    let table_end = 19 + count * 3;
    if data.len() < table_end {
        return;
    }
    let classes: Vec<ClassDef> = data[19..table_end]
        .chunks_exact(3)
        .map(|c| ClassDef {
            number: i16::from_le_bytes([c[0], c[1]]),
            proxy_flags: 0,
            app_name: String::new(),
            cplusplus_name: String::new(),
            dxf_name: NAMES[(c[2] & 0x7f) as usize % NAMES.len()].to_string(),
            was_a_zombie: false,
            item_class_id: if c[2] & 0x80 != 0 { 0x1F2 } else { 0x1F3 },
            instance_count: None,
            dwg_version: None,
            maintenance_version: None,
        })
        .collect();
    let objects = &data[table_end..];
    match reader {
        0 => {
            let _ = read_entity_with_classes(objects, entry, version, &classes);
        }
        1 => {
            let _ = read_mleader_style(objects, entry, version, &classes);
        }
        2 => {
            let _ = read_table_style(objects, entry, version, &classes);
        }
        3 => {
            let _ = read_layout(objects, entry, version, &classes);
        }
        4 => {
            let _ = read_image_definition(objects, entry, version, &classes);
        }
        5 => {
            let _ = read_spatial_filter(objects, entry, version, &classes);
        }
        6 => {
            let _ = read_dictionary(objects, entry, version);
        }
        _ => {
            if let Ok(Some(x)) = read_xrecord(objects, entry, version, &classes) {
                let _ = x.groups(version);
                let _ = x.has_section(version, "ACAD_INVERTEDCLIP_ROUNDTRIP");
            }
        }
    }
});
