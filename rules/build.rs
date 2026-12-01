//! Builds every puzzle set file in `puzzle_sets/` into the crate.

use std::path::{Path, PathBuf};

fn main() {
    let manifest_directory =
        std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let puzzle_sets_folder = Path::new(&manifest_directory).join("puzzle_sets");
    println!("cargo:rerun-if-changed={}", puzzle_sets_folder.display());
    let entries =
        std::fs::read_dir(&puzzle_sets_folder).expect("the puzzle sets folder can be read");
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.expect("a puzzle set file can be listed").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "puzzles")
        })
        .collect();
    files.sort();
    let includes: String = files
        .iter()
        .map(|path| format!("    include_bytes!({path:?}),\n"))
        .collect();
    let source = format!("const BUILT_IN_PUZZLE_SET_FILES: &[&[u8]] = &[\n{includes}];\n");
    let output_directory = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let output_path = Path::new(&output_directory).join("built_in_puzzle_set_files.rs");
    std::fs::write(output_path, source).expect("the list of puzzle set files can be written");
}
