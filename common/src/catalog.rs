//! How the content is organised: subjects, topics, modules and lessons.
//!
//! ```text
//! content/<subject>/
//!   subject.md                        title, courses and topics in order
//!   courses/<course>.md               title, modules, optional, featured
//!   topics/<topic>/topic.md           title, modules in order
//!   topics/<topic>/<module>/
//!     module.md                       id, title, needs, helps, lessons
//!     <lesson>.md
//!     files/                          downloads for lessons
//! ```
//!
//! Each file has settings at the top, in YAML, and a description as its body.
//! Lists only show the first paragraph of it, as plain text. The structs in
//! `settings.rs` say which settings there are.
//!
//! Any of these can have a translation next to it, such as `module.de.md`. It
//! only has texts: a title, a description, `planned:` with the titles of planned
//! lessons, and `helps:`. `original:` is the version that was translated. When
//! the original changes, the build warns about it, and names the new version. It
//! belongs in quotes, because YAML would take `4356e333` for a number.
//!
//! Three things are separate, so that each can change without the others. The
//! `id:` of a module is for the machine: dependencies, courses, links and saved
//! progress use it. It is unique across the site, such as `cs-shell`, and should
//! never change. If it has to, list the old one under `formerly:`. The folder is
//! for authors, and only has to be unique within its topic. The path is for
//! readers, and for now it follows from the folders.
//!
//! A topic lists the modules in its folder by folder name, and those of other
//! topics as `- also: <id>`.
//!
//! A course lists the modules it is about, and what those need is added
//! automatically.
//!
//! Dependencies come in two kinds. A module `needs` another if it uses its
//! ideas without explaining them. Another `helps` if it only leads to a deeper
//! understanding, and says in what way.
//!
//! The frontend's build script reads all of this, refuses to build broken
//! content, and embeds the result into the server as JSON.

mod check;
mod place;
mod read;
mod settings;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use place::Folder;
pub use settings::{Lesson, LessonSettings};

/// Language of everything without a translation.
pub const ORIGINAL: &str = "en";

/// Languages that there can be translations for.
pub const TRANSLATIONS: &[&str] = &["de"];

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub subjects: Vec<Subject>,
    /// By id, as are courses.
    pub modules: BTreeMap<String, Module>,
    pub courses: BTreeMap<String, Course>,
}

/// A description: its first paragraph for lists, and all of it as Markdown.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Text {
    pub summary: String,
    pub full: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Subject {
    pub id: String,
    /// Path of its page, starting with the language. The others have one too.
    pub url: String,
    pub title: String,
    pub about: Text,
    pub courses: Vec<String>,
    pub topics: Vec<Topic>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Topic {
    /// Unique within its subject.
    pub id: String,
    pub url: String,
    pub title: String,
    pub about: Text,
    /// Ids, including those of modules from other topics.
    pub modules: Vec<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Module {
    pub id: String,
    /// Where it belongs: the ids of its subject and topic, and its folder.
    pub subject: String,
    pub topic: String,
    pub folder: String,
    pub url: String,
    pub title: String,
    pub about: Text,
    pub needs: Vec<String>,
    /// Ids, and what they help with.
    pub helps: Vec<(String, String)>,
    pub formerly: Vec<String>,
    pub lessons: Vec<Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Entry {
    Written(Written),
    /// Title of a lesson that doesn't exist yet.
    Planned(String),
}

/// What there is to know about a lesson without reading it.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Written {
    /// Name of its file in the module's folder.
    pub id: String,
    /// Identifies it across the site, such as `cs-shell/pipes`. Saved progress
    /// uses it.
    pub key: String,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Course {
    /// Unique across all subjects.
    pub id: String,
    pub url: String,
    pub subject: String,
    pub title: String,
    pub about: Text,
    pub goals: Vec<String>,
    pub optional: Vec<String>,
    /// Whether the landing page shows it.
    pub featured: bool,
}

/// What something consists of or needs, in an order that works.
pub struct Plan<'a> {
    pub required: Vec<&'a Module>,
    pub optional: Vec<&'a Module>,
}

#[derive(Default)]
pub struct Problems {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Catalog {
    /// Look up an id that comes from the catalog itself.
    pub fn module(&self, id: &str) -> &Module {
        self.modules
            .get(id)
            .unwrap_or_else(|| panic!("no module {id}"))
    }

    /// Look up an id from outside, such as a URL. Understands former ids.
    pub fn resolve(&self, id: &str) -> Option<&Module> {
        self.modules.get(id).or_else(|| {
            self.modules
                .values()
                .find(|m| m.formerly.iter().any(|f| f == id))
        })
    }

    fn at(&self, folder: Folder) -> Option<&Module> {
        self.modules.values().find(|m| m.place() == folder)
    }

    fn find_home(&self, module: &Module) -> Option<(&Subject, &Topic)> {
        let subject = self.subjects.iter().find(|s| s.id == module.subject)?;
        let topic = subject.topics.iter().find(|t| t.id == module.topic)?;
        Some((subject, topic))
    }

    /// The subject and topic a module belongs to.
    pub fn home(&self, module: &Module) -> (&Subject, &Topic) {
        self.find_home(module)
            .unwrap_or_else(|| panic!("{} has no home", module.id))
    }

    /// Everything a module needs, directly or not.
    pub fn foundations(&self, id: &str) -> BTreeSet<&str> {
        let mut out = BTreeSet::new();
        let mut todo: Vec<&Module> = self.modules.get(id).into_iter().collect();
        while let Some(module) = todo.pop() {
            for need in &module.needs {
                if out.insert(need.as_str()) {
                    todo.extend(self.modules.get(need));
                }
            }
        }
        out
    }

    /// Modules that need this one directly.
    pub fn leads_to(&self, id: &str) -> Vec<&Module> {
        self.modules
            .values()
            .filter(|m| m.needs.iter().any(|n| n == id))
            .collect()
    }

    /// Work out what a course consists of. Modules come right before the first
    /// one that needs them, and otherwise in the order in which they are listed.
    pub fn plan(&self, course: &Course) -> Plan<'_> {
        let required = self.with_needs(&course.goals, &[]);
        let optional = self.with_needs(&course.optional, &required);
        Plan { required, optional }
    }

    /// Everything a module needs, and then what helps with it and what that
    /// needs, both in an order that works.
    pub fn preparation(&self, module: &Module) -> Plan<'_> {
        let required = self.with_needs(&module.needs, &[]);
        let mut done = required.clone();
        done.push(self.module(&module.id));
        let optional = self.with_needs(module.helps.iter().map(|h| &h.0), &done);
        Plan { required, optional }
    }

    /// All modules, each after those that it needs, and otherwise in the order
    /// of the subjects and topics.
    pub fn in_order(&self) -> Vec<&Module> {
        self.with_needs(self.subjects.iter().flat_map(Subject::modules), &[])
    }

    /// These modules and everything they need, without those in `done`.
    fn with_needs<'a, 'b>(
        &'a self,
        ids: impl IntoIterator<Item = &'b String>,
        done: &[&'a Module],
    ) -> Vec<&'a Module> {
        fn add<'a>(catalog: &'a Catalog, id: &str, done: &[&'a Module], out: &mut Vec<&'a Module>) {
            let module = catalog.module(id);
            if done.iter().chain(out.iter()).any(|m| m.id == id) {
                return;
            }
            for need in &module.needs {
                add(catalog, need, done, out);
            }
            out.push(module);
        }
        let mut out = Vec::new();
        for id in ids {
            add(self, id, done, &mut out);
        }
        out
    }
}

impl Module {
    /// Its folder within `content`.
    pub fn dir(&self) -> String {
        self.place().to_string()
    }

    fn place(&self) -> Folder<'_> {
        Folder {
            subject: &self.subject,
            topic: &self.topic,
            folder: &self.folder,
        }
    }

    /// The lessons that can be read, in order.
    pub fn written(&self) -> impl Iterator<Item = &Written> {
        self.lessons.iter().filter_map(|l| match l {
            Entry::Written(l) => Some(l),
            Entry::Planned(_) => None,
        })
    }

    /// Whether someone knows it, or has finished all lessons. `done` has ids of
    /// modules and keys of lessons.
    pub fn is_done(&self, done: &BTreeSet<String>) -> bool {
        let finished = |entry: &Entry| match entry {
            Entry::Written(lesson) => done.contains(&lesson.key),
            Entry::Planned(_) => false,
        };
        done.contains(&self.id) || self.lessons.iter().all(finished)
    }

    pub fn lesson(&self, id: &str) -> Option<&Written> {
        self.written().find(|l| l.id == id)
    }
}

impl Subject {
    pub fn modules(&self) -> impl Iterator<Item = &String> {
        self.topics.iter().flat_map(|t| &t.modules)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_add_what_is_needed_in_order() {
        let module = |id: &str, needs: &str| format!("---\nid: {id}\ntitle: T\n{needs}---\nText");
        let files = [
            ("s/topics/t/a/module.md", module("a", "")),
            ("s/topics/t/b/module.md", module("b", "needs: [a]\n")),
            ("s/topics/t/c/module.md", module("c", "")),
            ("s/topics/t/d/module.md", module("d", "needs: [b, c]\n")),
            ("s/topics/t/e/module.md", module("e", "needs: [a, x]\n")),
            ("s/topics/t/x/module.md", module("x", "")),
            (
                "s/courses/k.md",
                "---\ntitle: K\nmodules: [d]\noptional: [e]\n---\nText".to_owned(),
            ),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let (catalog, _) = Catalog::read(&files);
        let plan = catalog.plan(&catalog.courses["k"]);
        let ids = |m: &[&Module]| m.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&plan.required), ["a", "b", "c", "d"]);
        assert_eq!(ids(&plan.optional), ["x", "e"]);
    }

    #[test]
    fn former_ids_still_resolve() {
        let source = "---\nid: processor\ntitle: T\nformerly: [cpu]\n---\nText";
        let (catalog, _) = Catalog::read(&[("s/topics/t/processor/module.md", source)]);
        assert_eq!(catalog.resolve("cpu").unwrap().id, "processor");
    }
}
