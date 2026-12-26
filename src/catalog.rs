//! Topics, modules and their order, read from `content/catalog.md`.

use std::{collections::BTreeSet, sync::LazyLock};

use crate::content::{LESSONS, Lesson};

pub static CATALOG: LazyLock<Catalog> =
    LazyLock::new(|| parse(include_str!("../content/catalog.md")));

#[derive(Default)]
pub struct Catalog {
    pub topics: Vec<Topic>,
    pub paths: Vec<Path>,
}

pub struct Topic {
    pub title: String,
    pub modules: Vec<Module>,
}

pub struct Path {
    pub title: String,
    pub modules: Vec<String>,
}

#[derive(Default)]
pub struct Module {
    pub id: String,
    pub title: String,
    pub about: String,
    pub needs: Vec<String>,
    pub lessons: Vec<Entry>,
}

pub enum Entry {
    Written(&'static Lesson),
    Planned(String),
}

impl Catalog {
    pub fn modules(&self) -> impl Iterator<Item = &Module> {
        self.topics.iter().flat_map(|t| &t.modules)
    }

    pub fn module(&self, id: &str) -> &Module {
        self.modules().find(|m| m.id == id).unwrap_or_else(|| panic!("no module {id}"))
    }

    /// Everything a module builds on, directly or not.
    pub fn foundations(&self, id: &str) -> BTreeSet<&str> {
        let mut out = BTreeSet::new();
        let mut todo: Vec<&str> = self.module(id).needs.iter().map(String::as_str).collect();
        while let Some(next) = todo.pop() {
            if out.insert(next) {
                todo.extend(self.module(next).needs.iter().map(String::as_str));
            }
        }
        out
    }

    /// Modules that build directly on this one.
    pub fn leads_to(&self, id: &str) -> Vec<&Module> {
        self.modules().filter(|m| m.needs.iter().any(|n| n == id)).collect()
    }
}

impl Module {
    pub fn written(&self) -> impl Iterator<Item = &'static Lesson> {
        self.lessons.iter().filter_map(|l| match l {
            Entry::Written(l) => Some(*l),
            Entry::Planned(_) => None,
        })
    }
}

fn list(s: &str) -> Vec<String> {
    s.split(',').map(|s| s.trim().to_owned()).collect()
}

fn parse(source: &str) -> Catalog {
    let mut catalog = Catalog::default();
    let (_, body) = source.split_once("-->").expect("comment at the top");
    for line in body.lines().filter(|l| !l.is_empty()) {
        if let Some(path) = line.strip_prefix("path: ") {
            let (title, modules) = path.split_once(" = ").expect("path");
            catalog.paths.push(Path { title: title.to_owned(), modules: list(modules) });
        } else if let Some(title) = line.strip_prefix("# ") {
            catalog.topics.push(Topic { title: title.to_owned(), modules: Vec::new() });
        } else if let Some(module) = line.strip_prefix("## ") {
            let (id, title) = module.split_once(": ").expect("module");
            let module = Module { id: id.to_owned(), title: title.to_owned(), ..Module::default() };
            catalog.topics.last_mut().expect("topic").modules.push(module);
        } else {
            let module = catalog.topics.last_mut().and_then(|t| t.modules.last_mut());
            let module = module.expect("module");
            if let Some(about) = line.strip_prefix("about: ") {
                module.about = about.to_owned();
            } else if let Some(needs) = line.strip_prefix("needs: ") {
                module.needs = list(needs);
            } else if let Some(title) = line.strip_prefix("- planned: ") {
                module.lessons.push(Entry::Planned(title.to_owned()));
            } else if let Some(id) = line.strip_prefix("- ") {
                let lesson = LESSONS.iter().find(|l| l.module == module.id && l.id == id);
                let lesson = lesson.unwrap_or_else(|| panic!("no lesson {}/{id}", module.id));
                module.lessons.push(Entry::Written(lesson));
            } else {
                panic!("cannot read catalog line: {line}");
            }
        }
    }
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependencies_exist_and_have_no_cycles() {
        for m in CATALOG.modules() {
            assert!(!CATALOG.foundations(&m.id).contains(m.id.as_str()), "{} needs itself", m.id);
        }
    }

    #[test]
    fn paths_list_modules_after_what_they_need() {
        for p in &CATALOG.paths {
            for (i, id) in p.modules.iter().enumerate() {
                for need in &CATALOG.module(id).needs {
                    assert!(p.modules[..i].contains(need), "{}: {id} needs {need}", p.title);
                }
            }
        }
    }

    #[test]
    fn every_lesson_file_is_listed() {
        for l in LESSONS.iter() {
            let listed = CATALOG.module(l.module).written().any(|w| w.id == l.id);
            assert!(listed, "{} is not in the catalog", l.key());
        }
    }
}
