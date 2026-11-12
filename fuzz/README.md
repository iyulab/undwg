# Fuzzing undwg

The reader's contract is that whatever the bytes are, reading them ends with a drawing or with an error -- never with a panic, never by running on, never by reserving memory the input does not justify. These [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) targets try to break that.

| Target | What it feeds | Why |
|---|---|---|
| `read_database` | whole files, through the one call a consumer makes | the container, the sections, the object map and every entity |
| `entity` | one object at a time: version selector (1 byte), handle (8), offset (8), then the section's bytes | reaches the entity readers without the container's checksums in the way |
| `stages` | version selector (1), reader selector (1), then one section's bytes | the class, header-variable, object-map and file-header readers on their own |
| `classed` | version selector (1), reader selector (1), handle (8), offset (8), a class table (count, then number and name per class), then the section's bytes | the kinds a class names (hatch, image, wipeout, arc dimension, multileader, table) and the style, layout, image-definition, clip-filter, dictionary and XRECORD readers, which the `entity` target cannot reach without a class table |

## Running

```sh
rustup toolchain install nightly --profile minimal
cargo install cargo-fuzz
cargo fuzz run read_database -- -max_total_time=300 -rss_limit_mb=2048
```

On Windows the sanitizer runtime (`clang_rt.asan_dynamic-x86_64.dll`, from the Visual Studio "C++ AddressSanitizer" component) has to be on `PATH`, and the nightly toolchain has to be the MSVC one.

## Seeds

Seeds are real `.dwg` files; they are not part of this repository. Put whole files in `fuzz/corpus/read_database/`. For the `entity` target, `cargo run --bin seed -- fuzz/corpus/entity <dir of .dwg files>` writes one seed per object (a window of the section starting at the object). The `entity` target reads classes as none; for the `classed` target, `cargo run --release --bin seed -- --classed fuzz/corpus/classed <dir of .dwg files>` writes one seed per object that a reader reads into something, each carrying the file's own class table, and prints how many objects each reader reached (a reader with a count of zero is not exercised by that corpus).

## A crash

`cargo fuzz run` writes the failing input to `fuzz/artifacts/<target>/`. Reproduce it with `cargo fuzz run <target> fuzz/artifacts/<target>/<file>`, then turn it into a test in `tests/` before fixing it.
