//! Checks the content and embeds it, so that adding to it involves no Rust.

use std::{collections::BTreeMap, env, fs, path::Path, process::exit};

use common::catalog::{self, Content};

fn collect(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    for path in fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if path.is_dir() {
            // Downloads may be Markdown too, but aren't lessons.
            if !path.ends_with("files") {
                collect(&path, root, out);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=../content");
    let frontend = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&frontend).parent().unwrap().join("content");
    let mut files = Vec::new();
    collect(&root, &root, &mut files);
    files.sort();

    let borrowed: Vec<_> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let (catalog, mut problems) = catalog::read(&borrowed);
    let mut catalogs = BTreeMap::from([(catalog::ORIGINAL.to_owned(), catalog.clone())]);
    if problems.errors.is_empty() {
        for language in catalog::TRANSLATIONS {
            let mut translated = catalog.clone();
            let errors = translated.translate(&borrowed, language);
            problems.errors.extend(errors);
            catalogs.insert((*language).to_owned(), translated);
        }
    }
    for (path, text) in &borrowed {
        for link in text.split("](file:").skip(1) {
            let link = link.split(')').next().unwrap();
            let exists = link.split_once('/').is_some_and(|(id, file)| {
                let module = catalog.modules.iter().find(|m| m.id == id);
                module.is_some_and(|m| root.join(m.dir()).join("files").join(file).is_file())
            });
            if !exists {
                problems.errors.push(format!(
                    "{path}: links to the file “{link}”, which doesn't exist"
                ));
            }
        }
    }
    for warning in &problems.warnings {
        println!("cargo::warning=content/{warning}");
    }
    for error in &problems.errors {
        println!("cargo::error=content/{error}");
    }
    if !problems.errors.is_empty() {
        exit(1);
    }

    let lessons = borrowed.iter().filter(|(path, _)| {
        let parts: Vec<_> = path.split('/').collect();
        matches!(parts[..], [_, "topics", _, _, file] if !file.starts_with("module."))
    });
    let content = Content {
        catalogs,
        lessons: lessons
            .map(|(path, text)| {
                let lesson = catalog::lesson(path, text).expect("checked above");
                ((*path).to_owned(), lesson)
            })
            .collect(),
    };
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let json = serde_json::to_string(&content).unwrap();
    fs::write(out.join("content.json"), json).unwrap();

    // Downloads are named after the id of their module, so that links to them
    // stay the same when it moves.
    let mut downloads = String::new();
    for module in &catalog.modules {
        let Ok(folder) = fs::read_dir(root.join(module.dir()).join("files")) else {
            continue;
        };
        for path in folder.map(|e| e.unwrap().path()) {
            let name = path.file_name().unwrap().to_str().unwrap();
            downloads += &format!(
                "({:?}, include_bytes!({path:?})),\n",
                format!("{}/{name}", module.id)
            );
        }
    }
    fs::write(out.join("downloads.rs"), format!("&[\n{downloads}]")).unwrap();
}
