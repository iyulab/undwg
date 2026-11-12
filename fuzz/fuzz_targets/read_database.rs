#![no_main]

use libfuzzer_sys::fuzz_target;

// Whatever the bytes are, reading them ends with a drawing or with an error.
fuzz_target!(|data: &[u8]| {
    let _ = undwg::read_database(data);
});
