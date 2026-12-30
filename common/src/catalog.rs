//! How the content is organised: subjects, topics, modules and lessons.
//!
//! ```text
//! content/<subject>/
//!   subject.md                        title, courses and topics in order
//!   courses/<course>.md               title, modules in order, featured
//!   concepts/<concept>.md             title
//!   topics/<topic>/topic.md           title, modules in order
//!   topics/<topic>/<module>/
//!     module.md                       id, title, needs, helps, lessons
//!     <lesson>.md
//!     exam.md                         questions about all lessons, optional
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
//! progress use it. It is unique across the site, such as `cs-base-shell`, and should
//! never change. It starts with its subject and topic, but keeps its id if it moves
//! to another topic. If it has to, list the old one under `formerly:`. The folder is
//! for authors, and only has to be unique within its topic. The path is for
//! readers, and for now it follows from the folders.
//!
//! A topic lists the modules in its folder by folder name, and those of other
//! topics as `- also: <id>`.
//!
//! A course lists its modules in the order in which to learn them, and the build
//! warns if one comes before another that it needs. It can build on other courses,
//! and then doesn't repeat what is required there. Everything else that its modules
//! need has to be part of it. An optional module says what it is good for:
//!
//! ```yaml
//! builds_on: [learn-to-program]
//! modules:
//!   - cs-prog-python
//!   - optional: cs-swe-testing
//!     why: Tests tell you when a change breaks something.
//! ```
//!
//! A concept is one idea, which any text can link to with `[text](concept:<id>)`. Its
//! first paragraph has to make sense on its own, because a box beside such links
//! shows it. Lessons say at `introduces:` which concepts they explain. Several can
//! explain the same one, each in its own depth.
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

/// Name of the file with the exam of a module, which no lesson can have.
pub const EXAM: &str = "exam";

/// Languages that there can be translations for.
pub const TRANSLATIONS: &[&str] = &["de"];

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub subjects: Vec<Subject>,
    /// By id, as are courses.
    pub modules: BTreeMap<String, Module>,
    pub courses: BTreeMap<String, Course>,
    pub concepts: BTreeMap<String, Concept>,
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
    /// Passing it finishes the module. It has a key and a file like a lesson.
    pub exam: Option<Written>,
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
    /// Identifies it across the site, such as `cs-base-shell/pipes`. Saved progress
    /// uses it.
    pub key: String,
    pub url: String,
    pub title: String,
    pub minutes: u32,
    /// Ids of the concepts that it explains.
    pub introduces: Vec<String>,
}

/// One idea, which any text can link to.
#[derive(Clone, Serialize, Deserialize)]
pub struct Concept {
    /// Unique across all subjects.
    pub id: String,
    pub url: String,
    pub subject: String,
    pub title: String,
    pub about: Text,
    /// What links to it, except for itself.
    pub mentions: Vec<Mention>,
}

/// Something with a text, by its ids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mention {
    Subject(String),
    Topic { subject: String, topic: String },
    Course(String),
    Concept(String),
    Module(String),
    Lesson { module: String, lesson: String },
    Exam(String),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Course {
    /// Unique across all subjects.
    pub id: String,
    pub url: String,
    pub subject: String,
    pub title: String,
    pub about: Text,
    /// Ids of the courses to take before this one.
    pub builds_on: Vec<String>,
    /// In the order in which to learn them.
    pub modules: Vec<CourseModule>,
    /// Whether the landing page shows it.
    pub featured: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CourseModule {
    pub id: String,
    /// Why to take it, if the course works without it.
    pub optional: Option<String>,
}

/// What a module needs, and what helps with it, in an order that works.
pub struct Preparation<'a> {
    pub required: Vec<&'a Module>,
    pub optional: Vec<&'a Module>,
}

/// A module that a course needs, from one that it builds on.
pub struct Earlier<'a> {
    pub module: &'a Module,
    /// Whether only optional modules of the course need it.
    pub optional: bool,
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

    /// All courses that this one builds on, directly or not, each after those that
    /// it builds on itself.
    pub fn courses_before(&self, course: &Course) -> Vec<&Course> {
        fn add<'a>(
            catalog: &'a Catalog,
            ids: &[String],
            seen: &mut BTreeSet<String>,
            out: &mut Vec<&'a Course>,
        ) {
            for course in ids.iter().filter_map(|id| catalog.courses.get(id)) {
                if seen.insert(course.id.clone()) {
                    add(catalog, &course.builds_on, seen, out);
                    out.push(course);
                }
            }
        }
        let mut out = Vec::new();
        add(self, &course.builds_on, &mut BTreeSet::new(), &mut out);
        out
    }

    /// Everything that the required modules of a course need, and these modules.
    pub fn needed_for(&self, course: &Course) -> BTreeSet<&str> {
        let modules = course.required().filter_map(|id| self.modules.get(id));
        modules
            .flat_map(|m| {
                let mut all = self.foundations(&m.id);
                all.insert(&m.id);
                all
            })
            .collect()
    }

    /// What a course needs from those that it builds on, in the order in which to
    /// learn it.
    pub fn earlier(&self, course: &Course) -> Vec<Earlier<'_>> {
        let needed = self.needed_for(course);
        let all = course.modules.iter().map(|m| self.foundations(&m.id));
        let all: BTreeSet<_> = all.flatten().collect();
        let mut out: Vec<Earlier> = Vec::new();
        let before = self.courses_before(course);
        for id in before.iter().flat_map(|c| c.required()) {
            let known = course.modules.iter().any(|m| m.id == id);
            if all.contains(id) && !known && !out.iter().any(|e| e.module.id == id) {
                out.push(Earlier {
                    module: self.module(id),
                    optional: !needed.contains(id),
                });
            }
        }
        out
    }

    /// The lessons that explain a concept, in the order in which to learn them.
    pub fn introducing(&self, concept: &str) -> Vec<(&Module, &Written)> {
        let lessons = self.in_order().into_iter();
        lessons
            .flat_map(|m| m.written().map(move |l| (m, l)))
            .filter(|(_, l)| l.introduces.iter().any(|c| c == concept))
            .collect()
    }

    /// Modules that need this one directly.
    pub fn leads_to(&self, id: &str) -> Vec<&Module> {
        self.modules
            .values()
            .filter(|m| m.needs.iter().any(|n| n == id))
            .collect()
    }

    /// Everything a module needs, and then what helps with it and what that
    /// needs, both in an order that works.
    pub fn preparation(&self, module: &Module) -> Preparation<'_> {
        let required = self.with_needs(&module.needs, &[]);
        let mut done = required.clone();
        done.push(self.module(&module.id));
        let optional = self.with_needs(module.helps.iter().map(|h| &h.0), &done);
        Preparation { required, optional }
    }

    /// All modules, each after those that it needs, and otherwise in the order
    /// of the subjects and topics.
    pub fn in_order(&self) -> Vec<&Module> {
        self.with_needs(self.subjects.iter().flat_map(Subject::modules), &[])
    }

    /// These modules and everything they need, without those in `done`. Modules
    /// come right before the first one that needs them, and otherwise in the order
    /// given.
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

    /// Whether someone has passed the exam, or finished all lessons if there is
    /// none. `done` has the keys of both.
    pub fn is_done(&self, done: &BTreeSet<String>) -> bool {
        if let Some(exam) = &self.exam {
            return done.contains(&exam.key);
        }
        let finished = |entry: &Entry| match entry {
            Entry::Written(lesson) => done.contains(&lesson.key),
            Entry::Planned(_) => false,
        };
        // Those without any aren't written yet.
        !self.lessons.is_empty() && self.lessons.iter().all(finished)
    }

    pub fn lesson(&self, id: &str) -> Option<&Written> {
        self.written().find(|l| l.id == id)
    }
}

impl Course {
    /// Ids of the modules that aren't optional.
    pub fn required(&self) -> impl Iterator<Item = &str> {
        let required = self.modules.iter().filter(|m| m.optional.is_none());
        required.map(|m| m.id.as_str())
    }
}

impl Subject {
    /// Each only once, even if several topics list it.
    pub fn modules(&self) -> impl Iterator<Item = &String> {
        let mut seen = BTreeSet::new();
        let all = self.topics.iter().flat_map(|t| &t.modules);
        all.filter(move |id| seen.insert(*id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concepts_know_their_lessons() {
        let module = |id: &str, more: &str| format!("---\nid: {id}\ntitle: T\n{more}---\nText");
        let lesson = |settings: &str, text: &str| {
            format!(
                "---\ntitle: L\nminutes: 5\n{settings}license: X\nlicense_url: https://x\n---\n{text}"
            )
        };
        let introduces = "introduces: [c]\n";
        let files = [
            (
                "s/subject.md",
                "---\ntitle: S\ntopics: [t]\n---\n[x](concept:c)".to_owned(),
            ),
            (
                "s/topics/t/topic.md",
                "---\ntitle: T\nmodules: [b, a]\n---\nText".to_owned(),
            ),
            (
                "s/topics/t/a/module.md",
                module("a", "lessons: [one, two]\n"),
            ),
            (
                "s/topics/t/a/one.md",
                lesson("", "[x](concept:c) [x](concept:c)"),
            ),
            ("s/topics/t/a/two.md", lesson(introduces, "")),
            (
                "s/topics/t/b/module.md",
                module("b", "needs: [a]\nlessons: [three]\n"),
            ),
            ("s/topics/t/b/three.md", lesson(introduces, "")),
            (
                "s/concepts/c.md",
                "---\ntitle: C\n---\nText [x](concept:c)".to_owned(),
            ),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let (catalog, problems) = Catalog::read(&files);
        assert!(problems.errors.is_empty(), "{:?}", problems.errors);
        // `b` is listed first, but needs the other one.
        let lessons = catalog.introducing("c").into_iter();
        let lessons: Vec<_> = lessons.map(|(_, l)| l.key.as_str()).collect();
        assert_eq!(lessons, ["a/two", "b/three"]);
        let lesson = Mention::Lesson {
            module: "a".to_owned(),
            lesson: "one".to_owned(),
        };
        let subject = Mention::Subject("s".to_owned());
        assert_eq!(catalog.concepts["c"].mentions, [subject, lesson]);
    }

    #[test]
    fn subjects_count_modules_once() {
        let module = |id: &str| format!("---\nid: {id}\ntitle: T\n---\nText");
        let topic = |list: &str| format!("---\ntitle: T\nmodules: [{list}]\n---\nText");
        let subject = "---\ntitle: S\ntopics: [t, u]\n---\nText".to_owned();
        let files = [
            ("s/subject.md", subject),
            ("s/topics/t/topic.md", topic("a, also: b")),
            ("s/topics/t/a/module.md", module("a")),
            ("s/topics/u/topic.md", topic("b")),
            ("s/topics/u/b/module.md", module("b")),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let (catalog, problems) = Catalog::read(&files);
        assert!(problems.errors.is_empty(), "{:?}", problems.errors);
        assert_eq!(Vec::from_iter(catalog.subjects[0].modules()), ["a", "b"]);
        let home = catalog.home(catalog.module("b")).1;
        assert_eq!(home.id, "u");
    }

    #[test]
    fn courses_need_modules_of_others() {
        let module = |id: &str, more: &str| format!("---\nid: {id}\ntitle: T\n{more}---\nText");
        let course = |settings: &str| format!("---\ntitle: K\n{settings}---\nText");
        let files = [
            ("s/topics/t/a/module.md", module("a", "")),
            ("s/topics/t/b/module.md", module("b", "needs: [a]\n")),
            ("s/topics/t/c/module.md", module("c", "")),
            ("s/topics/t/d/module.md", module("d", "")),
            ("s/topics/t/e/module.md", module("e", "needs: [b]\n")),
            ("s/topics/t/f/module.md", module("f", "needs: [c]\n")),
            // `d` isn't needed for anything.
            ("s/courses/z.md", course("modules: [d, c, a]\n")),
            ("s/courses/y.md", course("builds_on: [z]\nmodules: [b]\n")),
            (
                "s/courses/x.md",
                course("builds_on: [y]\nmodules: [e, {optional: f, why: fun}]\n"),
            ),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let catalog = Catalog::read(&files).0;
        let x = &catalog.courses["x"];
        let before = catalog.courses_before(x).into_iter();
        assert_eq!(before.map(|c| &*c.id).collect::<String>(), "zy");
        let earlier = catalog.earlier(x).into_iter();
        let earlier: Vec<_> = earlier.map(|e| (&*e.module.id, e.optional)).collect();
        assert_eq!(earlier, [("c", true), ("a", false), ("b", false)]);
        assert_eq!(Vec::from_iter(catalog.needed_for(x)), ["a", "b", "e"]);
    }

    #[test]
    fn preparation_is_in_order() {
        let module = |id: &str, more: &str| format!("---\nid: {id}\ntitle: T\n{more}---\nText");
        let files = [
            ("s/topics/t/a/module.md", module("a", "")),
            ("s/topics/t/b/module.md", module("b", "needs: [a]\n")),
            ("s/topics/t/c/module.md", module("c", "")),
            (
                "s/topics/t/d/module.md",
                module("d", "needs: [b, c]\nhelps:\n  e: why\n"),
            ),
            ("s/topics/t/e/module.md", module("e", "needs: [a, x]\n")),
            ("s/topics/t/x/module.md", module("x", "")),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let (catalog, _) = Catalog::read(&files);
        let found = catalog.preparation(catalog.module("d"));
        let ids = |m: &[&Module]| m.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&found.required), ["a", "b", "c"]);
        assert_eq!(ids(&found.optional), ["x", "e"]);
    }

    #[test]
    fn an_exam_decides_when_a_module_is_done() {
        let module = "---\nid: m\ntitle: T\nlessons: [one, planned: Two]\n---\nText";
        let lesson = "---\ntitle: L\nminutes: 5\nlicense: X\nlicense_url: https://x\n---\n";
        let files = [
            ("s/topics/t/m/module.md", module),
            ("s/topics/t/m/one.md", lesson),
            ("s/topics/t/m/exam.md", lesson),
        ];
        let done = |keys: &[&str], files| {
            let keys = keys.iter().map(|k| (*k).to_owned()).collect();
            Catalog::read(files).0.module("m").is_done(&keys)
        };
        assert!(!done(&["m/one"], &files));
        assert!(done(&["m/exam"], &files));
        assert!(!done(&["m/one", "m/exam"], &files[..2]));
        // Nothing is written yet, so nobody can be done.
        let empty = [("s/topics/t/m/module.md", "---\nid: m\ntitle: T\n---\nText")];
        assert!(!done(&[], &empty));
    }

    #[test]
    fn former_ids_still_resolve() {
        let source = "---\nid: processor\ntitle: T\nformerly: [cpu]\n---\nText";
        let (catalog, _) = Catalog::read(&[("s/topics/t/processor/module.md", source)]);
        assert_eq!(catalog.resolve("cpu").unwrap().id, "processor");
    }
}
