//! Embeds every `content/<module>/<lesson>.md`, so that adding a lesson
//! doesn't involve any Rust.

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=content");
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("content");
    let mut entries = Vec::new();
    for module in fs::read_dir(root).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()) {
        for file in fs::read_dir(&module).unwrap().map(|e| e.unwrap().path()) {
            if file.extension().is_some_and(|e| e == "md") {
                let name = |p: &Path| p.file_stem().unwrap().to_str().unwrap().to_owned();
                entries.push(format!("({:?}, {:?}, include_str!({file:?})),\n", name(&module), name(&file)));
            }
        }
    }
    entries.sort();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("lessons.rs");
    fs::write(out, format!("&[\n{}]", entries.concat())).unwrap();
}
