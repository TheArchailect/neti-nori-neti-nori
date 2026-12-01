//! Gives the executable the run paths for the engine's shared libraries.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN/lib");
    let directories = std::env::var("DEP_ALTAR_GAME_KIT_LIBRARY_DIRECTORIES").unwrap_or_default();
    for directory in directories.split(';').filter(|held| !held.is_empty()) {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,{directory}");
    }
}
