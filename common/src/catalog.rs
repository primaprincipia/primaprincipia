//! How the content is organised: subjects, topics, modules and lessons.
//!
//! ```text
//! content/
//!   modules/<id>/module.md            title, needs, helps, lessons
//!   modules/<id>/<lesson>.md
//!   files/<module>/<file>             downloads for lessons
//!   subjects/<id>/subject.md          title, courses and topics in order
//!   subjects/<id>/topics/<id>.md      title, modules
//!   subjects/<id>/courses/<id>.md     title, modules, optional, featured
//! ```
//!
//! Each file has settings at the top and a description as its body. Lists only
//! show the first paragraph of it, as plain text.
//!
//! Any of these can have a translation next to it, such as `module.de.md`. It
//! only has texts: a title, a description, `planned:` with the titles of planned
//! lessons, and `helps:`. `original:` is the version that was translated. When
//! the original changes, the build warns about it, and names the new version.
//!
//! Module ids are unique across all subjects and should never change. If one
//! has to, list the old one under `formerly:`. A module has one home; other
//! topics list it as `- also: <id>`.
//!
//! A course lists the modules it is about, and what those need is added
//! automatically.
//!
//! Dependencies come in two kinds. A module `needs` another if it uses its
//! ideas without explaining them. Another `helps` if it only leads to a deeper
//! understanding, and says in what way.
//!
//! The frontend's build script uses this too, and refuses to build broken
//! content.

use std::collections::{BTreeMap, BTreeSet};

/// Languages that there can be translations for.
pub const TRANSLATIONS: &[&str] = &["de"];

#[derive(Default)]
pub struct Catalog {
    pub subjects: Vec<Subject>,
    pub modules: Vec<Module>,
    pub courses: Vec<Course>,
}

/// A description: its first paragraph for lists, and all of it as Markdown.
#[derive(Default)]
pub struct Text {
    pub summary: String,
    pub full: String,
}

#[derive(Default)]
pub struct Subject {
    pub id: String,
    pub title: String,
    pub about: Text,
    pub courses: Vec<String>,
    pub topics: Vec<Topic>,
}

#[derive(Default)]
pub struct Topic {
    /// Unique within its subject.
    pub id: String,
    pub title: String,
    pub about: Text,
    pub modules: Vec<Listing>,
}

pub struct Listing {
    pub id: String,
    /// False for modules that belong to another subject.
    pub home: bool,
}

#[derive(Default)]
pub struct Module {
    pub id: String,
    pub title: String,
    pub about: Text,
    pub needs: Vec<String>,
    /// Ids, and what they help with.
    pub helps: Vec<(String, String)>,
    pub formerly: Vec<String>,
    pub lessons: Vec<Entry>,
}

#[derive(PartialEq)]
pub enum Entry {
    /// Id of a lesson file in the module's folder.
    Written(String),
    /// Title of a lesson that doesn't exist yet.
    Planned(String),
}

pub struct Course {
    /// Unique across all subjects.
    pub id: String,
    pub subject: String,
    pub title: String,
    pub about: Text,
    pub goals: Vec<String>,
    pub optional: Vec<String>,
    /// Whether the landing page shows it: `featured: yes`.
    pub featured: bool,
}

/// A course with everything it needs, in an order that works.
pub struct Plan<'a> {
    pub required: Vec<&'a Module>,
    pub optional: Vec<&'a Module>,
}

#[derive(Default)]
pub struct Problems {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Read the catalog from (path within `content`, text) pairs.
pub fn read(files: &[(&str, &str)]) -> (Catalog, Problems) {
    let mut catalog = Catalog::default();
    let mut problems = Problems::default();
    let mut topics = Vec::new();
    for (path, text) in files.iter().filter(|(p, _)| translation(p).is_none()) {
        let parts: Vec<_> = path.trim_end_matches(".md").split('/').collect();
        let result = match parts[..] {
            ["modules", id, "module"] => module(id, text).map(|m| catalog.modules.push(m)),
            ["modules", _, _] => Ok(()),
            ["subjects", id, "subject"] => subject(id, text).map(|s| catalog.subjects.push(s)),
            ["subjects", s, "topics", id] => topic(id, text).map(|t| topics.push((s, t))),
            ["subjects", s, "courses", id] => course(s, id, text).map(|c| catalog.courses.push(c)),
            _ => Err("doesn't belong here".to_owned()),
        };
        if let Err(e) = result {
            problems.errors.push(format!("{path}: {e}"));
        }
    }
    // Put topics in the order given by their subject.
    for s in &mut catalog.subjects {
        for t in &mut s.topics {
            match topics
                .iter()
                .position(|(subject, topic)| *subject == s.id && topic.id == t.id)
            {
                Some(i) => *t = topics.swap_remove(i).1,
                None => problems.errors.push(format!(
                    "subjects/{}/subject.md: there is no topic “{}”",
                    s.id, t.id
                )),
            }
        }
    }
    for (s, t) in topics {
        problems.errors.push(format!(
            "subjects/{s}/topics/{}.md: isn't listed in subject.md",
            t.id
        ));
    }
    // Only look at how things connect once all of them could be read.
    if problems.errors.is_empty() {
        catalog.check(files, &mut problems);
    }
    (catalog, problems)
}

/// For `a/b.de.md`, the original `a/b.md` and the language `de`.
fn translation(path: &str) -> Option<(String, &str)> {
    let name = path.rfind('/').map_or(0, |i| i + 1);
    let (stem, language) = path[name..].trim_end_matches(".md").split_once('.')?;
    Some((format!("{}{stem}.md", &path[..name]), language))
}

/// Short fingerprint of a text (FNV-1a), to notice when it changes.
fn version(text: &str) -> String {
    let hash = text.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    format!("{hash:08x}")
}

/// Settings at the top of a file, and the description below.
struct Source<'a> {
    fields: BTreeMap<&'a str, Field<'a>>,
    body: &'a str,
}

/// `key: value`, or a key followed by indented items.
#[derive(Default)]
struct Field<'a> {
    value: Option<&'a str>,
    items: Vec<&'a str>,
}

impl<'a> Source<'a> {
    fn new(text: &'a str) -> Result<Self, String> {
        let rest = text.strip_prefix("---\n").ok_or("should start with ---")?;
        let (head, body) = rest.split_once("\n---\n").ok_or("has no closing ---")?;
        let mut fields: BTreeMap<&str, Field> = BTreeMap::new();
        let mut last = "";
        for line in head.lines() {
            if let Some(item) = line.strip_prefix("  ") {
                let item = item.trim();
                let field = fields.get_mut(last).ok_or("starts with an indented line")?;
                field.items.push(item.strip_prefix("- ").unwrap_or(item));
            } else {
                let (key, value) = line
                    .split_once(':')
                    .ok_or(format!("cannot read “{line}”"))?;
                let value = Some(value.trim()).filter(|v| !v.is_empty());
                if fields
                    .insert(
                        key,
                        Field {
                            value,
                            items: Vec::new(),
                        },
                    )
                    .is_some()
                {
                    return Err(format!("has “{key}” twice"));
                }
                last = key;
            }
        }
        Ok(Self {
            fields,
            body: body.trim(),
        })
    }

    fn title(&mut self) -> Result<String, String> {
        let title = self.fields.remove("title").and_then(|f| f.value);
        title.map(str::to_owned).ok_or("has no title".to_owned())
    }

    /// A setting that is either `yes` or left out.
    fn yes(&mut self, key: &str) -> Result<bool, String> {
        match self.fields.remove(key).map(|f| f.value) {
            None => Ok(false),
            Some(Some("yes")) => Ok(true),
            Some(_) => Err(format!("“{key}” can only be “yes”, or left out")),
        }
    }

    /// Indented items, or a short list on one line, separated by commas.
    fn list(&mut self, key: &str) -> Vec<String> {
        let field = self.fields.remove(key).unwrap_or_default();
        let inline = field.value.into_iter().flat_map(|v| v.split(','));
        inline
            .chain(field.items)
            .map(|v| v.trim().to_owned())
            .collect()
    }

    fn helps(&mut self) -> Result<Vec<(String, String)>, String> {
        let items = self.fields.remove("helps").unwrap_or_default().items;
        let split = |line: &str| {
            let (id, why) = line
                .split_once(": ")
                .ok_or(format!("should say how “{line}” helps"))?;
            Ok((id.to_owned(), why.to_owned()))
        };
        items.into_iter().map(split).collect()
    }

    /// The description, once all settings have been taken out.
    fn finish(self) -> Result<Text, String> {
        if let Some(key) = self.fields.keys().next() {
            return Err(format!("has an unknown setting “{key}”"));
        }
        let first = self.body.split("\n\n").next().unwrap_or_default();
        if first.is_empty() {
            return Err("has no description".to_owned());
        }
        Ok(Text {
            summary: first.replace('\n', " "),
            full: self.body.to_owned(),
        })
    }
}

fn module(id: &str, source: &str) -> Result<Module, String> {
    let mut source = Source::new(source)?;
    let lessons = source
        .list("lessons")
        .into_iter()
        .map(|l| match l.strip_prefix("planned: ") {
            Some(title) => Entry::Planned(title.to_owned()),
            None => Entry::Written(l),
        });
    Ok(Module {
        id: id.to_owned(),
        lessons: lessons.collect(),
        title: source.title()?,
        needs: source.list("needs"),
        helps: source.helps()?,
        formerly: source.list("formerly"),
        about: source.finish()?,
    })
}

fn subject(id: &str, source: &str) -> Result<Subject, String> {
    let mut source = Source::new(source)?;
    // Filled in once all topics have been read.
    let topics = source.list("topics").into_iter().map(|id| Topic {
        id,
        ..Topic::default()
    });
    Ok(Subject {
        id: id.to_owned(),
        topics: topics.collect(),
        title: source.title()?,
        courses: source.list("courses"),
        about: source.finish()?,
    })
}

fn topic(id: &str, source: &str) -> Result<Topic, String> {
    let mut source = Source::new(source)?;
    let modules = source
        .list("modules")
        .into_iter()
        .map(|l| match l.strip_prefix("also: ") {
            Some(id) => Listing {
                id: id.to_owned(),
                home: false,
            },
            None => Listing { id: l, home: true },
        });
    Ok(Topic {
        id: id.to_owned(),
        modules: modules.collect(),
        title: source.title()?,
        about: source.finish()?,
    })
}

fn course(subject: &str, id: &str, source: &str) -> Result<Course, String> {
    let mut source = Source::new(source)?;
    Ok(Course {
        id: id.to_owned(),
        subject: subject.to_owned(),
        title: source.title()?,
        goals: source.list("modules"),
        optional: source.list("optional"),
        featured: source.yes("featured")?,
        about: source.finish()?,
    })
}

/// Read a translated title and description.
fn retitle(title: &mut String, about: &mut Text, mut source: Source) -> Result<(), String> {
    source.fields.remove("original");
    *title = source.title()?;
    *about = source.finish()?;
    Ok(())
}

impl Module {
    fn translate(&mut self, source: &str) -> Result<(), String> {
        let mut source = Source::new(source)?;
        let helps = source.helps()?;
        if !helps
            .iter()
            .map(|h| &h.0)
            .eq(self.helps.iter().map(|h| &h.0))
        {
            return Err("should have the same “helps” as the original".to_owned());
        }
        self.helps = helps;
        let titles = source.list("planned");
        let mut planned: Vec<_> = self
            .lessons
            .iter_mut()
            .filter(|l| matches!(l, Entry::Planned(_)))
            .collect();
        if titles.len() != planned.len() {
            return Err(format!(
                "has {} planned lessons, but the original has {}",
                titles.len(),
                planned.len()
            ));
        }
        for (entry, title) in planned.iter_mut().zip(titles) {
            **entry = Entry::Planned(title);
        }
        retitle(&mut self.title, &mut self.about, source)
    }
}

impl Catalog {
    /// Use the translations into a language, where there are any.
    pub fn translate(&mut self, files: &[(&str, &str)], language: &str) -> Vec<String> {
        let mut errors = Vec::new();
        for (path, text) in files {
            let Some(stem) = path.strip_suffix(&format!(".{language}.md")) else {
                continue;
            };
            let parts: Vec<_> = stem.split('/').collect();
            let result = Source::new(text).and_then(|source| {
                match parts[..] {
                    ["modules", id, "module"] => {
                        if let Some(m) = self.modules.iter_mut().find(|m| m.id == id) {
                            return m.translate(text);
                        }
                    }
                    ["subjects", id, "subject"] => {
                        if let Some(s) = self.subjects.iter_mut().find(|s| s.id == id) {
                            return retitle(&mut s.title, &mut s.about, source);
                        }
                    }
                    ["subjects", s, "topics", id] => {
                        let subject = self.subjects.iter_mut().find(|o| o.id == s);
                        if let Some(t) =
                            subject.and_then(|s| s.topics.iter_mut().find(|t| t.id == id))
                        {
                            return retitle(&mut t.title, &mut t.about, source);
                        }
                    }
                    ["subjects", s, "courses", id] => {
                        if let Some(c) = self
                            .courses
                            .iter_mut()
                            .find(|c| c.id == id && c.subject == s)
                        {
                            return retitle(&mut c.title, &mut c.about, source);
                        }
                    }
                    // Lessons are read elsewhere.
                    _ => {}
                }
                Ok(())
            });
            if let Err(e) = result {
                errors.push(format!("{path}: {e}"));
            }
        }
        errors
    }

    fn find(&self, id: &str) -> Option<&Module> {
        self.modules.iter().find(|m| m.id == id)
    }

    /// Look up an id that comes from the catalog itself.
    pub fn module(&self, id: &str) -> &Module {
        self.find(id).unwrap_or_else(|| panic!("no module {id}"))
    }

    /// Look up an id from outside, such as a URL. Understands former ids.
    pub fn resolve(&self, id: &str) -> Option<&Module> {
        self.find(id).or_else(|| {
            self.modules
                .iter()
                .find(|m| m.formerly.iter().any(|f| f == id))
        })
    }

    /// The subject and topic a module belongs to.
    pub fn home(&self, id: &str) -> (&Subject, &Topic) {
        self.subjects
            .iter()
            .flat_map(|s| s.topics.iter().map(move |t| (s, t)))
            .find(|(_, t)| t.modules.iter().any(|l| l.home && l.id == id))
            .unwrap_or_else(|| panic!("{id} has no home"))
    }

    /// Everything a module needs, directly or not.
    pub fn foundations(&self, id: &str) -> BTreeSet<&str> {
        let mut out = BTreeSet::new();
        let mut todo: Vec<&Module> = self.find(id).into_iter().collect();
        while let Some(module) = todo.pop() {
            for need in &module.needs {
                if out.insert(need.as_str()) {
                    todo.extend(self.find(need));
                }
            }
        }
        out
    }

    /// Modules that need this one directly.
    pub fn leads_to(&self, id: &str) -> Vec<&Module> {
        self.modules
            .iter()
            .filter(|m| m.needs.iter().any(|n| n == id))
            .collect()
    }

    /// Work out what a course consists of. Modules come right before the first
    /// one that needs them, and otherwise in the order in which they are listed.
    pub fn plan(&self, course: &Course) -> Plan<'_> {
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
        let (mut required, mut optional) = (Vec::new(), Vec::new());
        for id in &course.goals {
            add(self, id, &[], &mut required);
        }
        for id in &course.optional {
            add(self, id, &required, &mut optional);
        }
        Plan { required, optional }
    }

    fn check(&self, files: &[(&str, &str)], problems: &mut Problems) {
        let Problems { errors, warnings } = problems;
        let exists = |id: &str| self.find(id).is_some();

        for m in &self.modules {
            let at = format!("modules/{}/module.md", m.id);
            let helps = || m.helps.iter().map(|h| &h.0);
            let known: Vec<_> = m.needs.iter().chain(helps()).collect();
            for (i, id) in known.iter().enumerate() {
                if !exists(id) {
                    errors.push(format!("{at}: there is no module “{id}”"));
                } else if **id == m.id {
                    errors.push(format!("{at}: depends on itself"));
                } else if known[..i].contains(id) {
                    errors.push(format!("{at}: lists “{id}” twice"));
                }
            }
            if m.needs.iter().all(|n| *n != m.id) && self.foundations(&m.id).contains(m.id.as_str())
            {
                errors.push(format!(
                    "{at}: needs itself, by way of {}",
                    m.needs.join(" or ")
                ));
            }
            for id in &known {
                let via = m
                    .needs
                    .iter()
                    .find(|n| n != id && self.foundations(n).contains(id.as_str()));
                if let Some(via) = via {
                    warnings.push(format!(
                        "{at}: “{id}” is redundant, since “{via}” needs it already"
                    ));
                }
            }
            for old in &m.formerly {
                let taken = self
                    .modules
                    .iter()
                    .any(|o| o.id == *old || o.id != m.id && o.formerly.contains(old));
                if taken {
                    errors.push(format!("{at}: the former id “{old}” is in use"));
                }
            }
            let homes = self
                .subjects
                .iter()
                .flat_map(Subject::modules)
                .filter(|l| l.home && l.id == m.id);
            match homes.count() {
                0 => errors.push(format!("{at}: isn't listed in any subject")),
                1 => {}
                _ => errors.push(format!(
                    "{at}: has several homes, use “also:” for all but one"
                )),
            }
            for l in &m.lessons {
                if let Entry::Written(id) = l
                    && !files
                        .iter()
                        .any(|(p, _)| *p == format!("modules/{}/{id}.md", m.id))
                {
                    errors.push(format!("{at}: there is no lesson “{id}”"));
                }
            }
        }

        for s in &self.subjects {
            let at = format!("subjects/{}/subject.md", s.id);
            for c in &s.courses {
                if !self.courses.iter().any(|o| o.id == *c && o.subject == s.id) {
                    errors.push(format!("{at}: there is no course “{c}”"));
                }
            }
            let mut seen = BTreeSet::new();
            for l in s.modules() {
                if !exists(&l.id) {
                    errors.push(format!(
                        "{at}: a topic lists “{}”, which doesn't exist",
                        l.id
                    ));
                } else if !seen.insert(&l.id) {
                    errors.push(format!("{at}: “{}” is in several topics", l.id));
                }
            }
        }

        for (i, c) in self.courses.iter().enumerate() {
            let at = format!("subjects/{}/courses/{}.md", c.subject, c.id);
            let listed: Vec<_> = c.goals.iter().chain(&c.optional).collect();
            for (i, id) in listed.iter().enumerate() {
                if !exists(id) {
                    errors.push(format!("{at}: there is no module “{id}”"));
                } else if listed[..i].contains(id) {
                    errors.push(format!("{at}: lists “{id}” twice"));
                }
            }
            if c.goals.is_empty() {
                errors.push(format!("{at}: has no required modules"));
            }
            for id in &c.optional {
                if let Some(goal) = c
                    .goals
                    .iter()
                    .find(|g| self.foundations(g).contains(id.as_str()))
                {
                    warnings.push(format!(
                        "{at}: “{id}” can't be optional, since “{goal}” needs it"
                    ));
                }
            }
            if !self
                .subjects
                .iter()
                .any(|s| s.id == c.subject && s.courses.contains(&c.id))
            {
                errors.push(format!("{at}: isn't listed in subject.md"));
            }
            if self.courses[..i].iter().any(|o| o.id == c.id) {
                errors.push(format!("{at}: another subject has a course with this id"));
            }
        }

        for (path, text) in files {
            if let Some((original, language)) = translation(path) {
                if !TRANSLATIONS.contains(&language) {
                    errors.push(format!("{path}: “{language}” isn't one of our languages"));
                }
                match files.iter().find(|(p, _)| *p == original) {
                    None => errors.push(format!("{path}: there is no {original} to translate")),
                    Some((_, original)) => {
                        let now = version(original);
                        if !text.lines().any(|l| l == format!("original: {now}")) {
                            warnings.push(format!(
                                "{path}: the original has changed. Update the translation, then set “original: {now}”"
                            ));
                        }
                    }
                }
            } else if let ["modules", module, file] = path.split('/').collect::<Vec<_>>()[..] {
                let id = file.trim_end_matches(".md");
                let listed = |m: &Module| m.lessons.contains(&Entry::Written(id.to_owned()));
                if id != "module" && !self.find(module).is_some_and(listed) {
                    errors.push(format!("{path}: isn't listed in the module's module.md"));
                }
            }
            for link in text
                .split("](lesson:")
                .skip(1)
                .filter_map(|l| l.split(')').next())
            {
                if !files
                    .iter()
                    .any(|(p, _)| *p == format!("modules/{link}.md"))
                {
                    errors.push(format!("{path}: links to “{link}”, which doesn't exist"));
                }
            }
            for link in text
                .split("](module:")
                .skip(1)
                .filter_map(|l| l.split(')').next())
            {
                if !exists(link) {
                    errors.push(format!("{path}: links to “{link}”, which doesn't exist"));
                }
            }
        }
    }
}

impl Module {
    pub fn url(&self) -> String {
        format!("/module/{}", self.id)
    }
}

impl Course {
    pub fn url(&self) -> String {
        format!("/course/{}", self.id)
    }
}

impl Subject {
    pub fn url(&self) -> String {
        format!("/subject/{}", self.id)
    }

    pub fn topic_url(&self, topic: &Topic) -> String {
        format!("/subject/{}/topic/{}", self.id, topic.id)
    }

    pub fn modules(&self) -> impl Iterator<Item = &Listing> {
        self.topics.iter().flat_map(|t| &t.modules)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Modules as (id, settings), all in one topic, plus other files.
    fn problems(modules: &[(&str, &str)], extra: &[(&str, &str)]) -> Problems {
        let mut files: Vec<(String, String)> = modules
            .iter()
            .map(|(id, head)| {
                (
                    format!("modules/{id}/module.md"),
                    format!("---\ntitle: T\n{head}---\nText"),
                )
            })
            .collect();
        let ids: String = modules.iter().map(|m| format!("  - {}\n", m.0)).collect();
        files.push((
            "subjects/s/subject.md".into(),
            "---\ntitle: S\ntopics:\n  - t\n---\nText".into(),
        ));
        files.push((
            "subjects/s/topics/t.md".into(),
            format!("---\ntitle: T\nmodules:\n{ids}---\nText"),
        ));
        for (path, text) in extra {
            files.retain(|(p, _)| p != path);
            files.push((path.to_string(), text.to_string()));
        }
        let files: Vec<_> = files
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        read(&files).1
    }

    #[track_caller]
    fn error(modules: &[(&str, &str)], extra: &[(&str, &str)], expected: &str) {
        let errors = problems(modules, extra).errors;
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    }

    const WITH_COURSE: (&str, &str) = (
        "subjects/s/subject.md",
        "---\ntitle: S\ncourses:\n  - k\ntopics:\n  - t\n---\nText",
    );
    const COURSE_B: (&str, &str) = (
        "subjects/s/courses/k.md",
        "---\ntitle: K\nmodules: b\n---\nText",
    );

    #[test]
    fn accepts_good_content() {
        let p = problems(
            &[
                ("a", ""),
                (
                    "b",
                    "needs: a\nhelps:\n  c: for fun\nlessons:\n  - one\n  - planned: Two, three\n",
                ),
                ("c", "helps:\n  b: too\n"),
            ],
            &[
                ("modules/b/one.md", "[x](lesson:b/one)"),
                WITH_COURSE,
                COURSE_B,
            ],
        );
        assert!(
            p.errors.is_empty() && p.warnings.is_empty(),
            "{:?} {:?}",
            p.errors,
            p.warnings
        );
    }

    #[test]
    fn reads_lists_and_descriptions() {
        let source = "---\ntitle: T\nneeds: a, b\nlessons:\n  - planned: Fetch, decode\n---\n\nOne\ntwo.\n\nThree.\n";
        let m = module("m", source).unwrap();
        assert_eq!(m.needs, ["a", "b"]);
        assert!(m.lessons == [Entry::Planned("Fetch, decode".into())]);
        assert_eq!(m.about.summary, "One two.");
        assert_eq!(m.about.full, "One\ntwo.\n\nThree.");
    }

    #[test]
    fn finds_broken_dependencies() {
        error(&[("a", "needs: x\n")], &[], "no module “x”");
        error(&[("a", "helps:\n  x: why\n")], &[], "no module “x”");
        error(&[("a", "helps:\n  a\n")], &[], "should say how");
        error(
            &[
                ("a", "needs: b\n"),
                ("b", "needs: c\n"),
                ("c", "needs: a\n"),
            ],
            &[],
            "needs itself",
        );
        error(
            &[("a", ""), ("b", "needs: a\nhelps:\n  a: why\n")],
            &[],
            "twice",
        );
    }

    #[test]
    fn finds_broken_structure() {
        let topic = "---\ntitle: T\nmodules: a\n---\nText";
        error(
            &[("a", ""), ("b", "formerly: a\n")],
            &[],
            "former id “a” is in use",
        );
        error(&[("a", "nedes: b\n")], &[], "unknown setting “nedes”");
        error(&[("a", "lessons: gone\n")], &[], "no lesson “gone”");
        error(
            &[("a", "")],
            &[("modules/a/stray.md", "")],
            "isn't listed in the module",
        );
        error(
            &[("a", "")],
            &[("modules/a/module.md", "---\ntitle: T\n---\n")],
            "has no description",
        );
        error(
            &[("a", "")],
            &[("modules/b/module.md", "---\ntitle: T\n---\nText")],
            "isn't listed in any subject",
        );
        error(
            &[("a", "")],
            &[("subjects/s/topics/u.md", topic)],
            "u.md: isn't listed in subject.md",
        );
        error(
            &[("a", "")],
            &[("subjects/s/topics/t.md", &topic.replace(": a", ": a, x"))],
            "lists “x”, which doesn't exist",
        );
        error(
            &[("a", "")],
            &[(
                "subjects/s/subject.md",
                "---\ntitle: S\ntopics: t, u\n---\nText",
            )],
            "no topic “u”",
        );
        error(
            &[("a", "")],
            &[
                (
                    "subjects/z/subject.md",
                    "---\ntitle: Z\ntopics: t\n---\nText",
                ),
                ("subjects/z/topics/t.md", topic),
            ],
            "several homes",
        );
        error(
            &[("a", "")],
            &[("subjects/s.md", "")],
            "doesn't belong here",
        );
    }

    #[test]
    fn finds_broken_links() {
        error(
            &[("a", "lessons: one\n")],
            &[("modules/a/one.md", "[x](lesson:a/two)")],
            "links to “a/two”",
        );
        error(
            &[("a", "lessons: one\n")],
            &[("modules/a/one.md", "[x](module:b)")],
            "links to “b”",
        );
        let topic = "---\ntitle: T\nmodules: a\n---\n[x](module:b)";
        error(
            &[("a", "")],
            &[("subjects/s/topics/t.md", topic)],
            "links to “b”",
        );
    }

    #[test]
    fn finds_broken_courses() {
        error(&[("a", "")], &[WITH_COURSE, COURSE_B], "no module “b”");
        error(&[("b", "")], &[COURSE_B], "isn't listed in subject.md");
        error(&[("b", "")], &[WITH_COURSE], "no course “k”");
        let p = problems(
            &[("a", ""), ("b", "needs: a\n")],
            &[
                WITH_COURSE,
                (
                    COURSE_B.0,
                    "---\ntitle: K\nmodules: b\noptional: a\n---\nText",
                ),
            ],
        );
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        assert!(p.warnings[0].contains("“a” can't be optional"));
        let featured = "---\ntitle: K\nmodules: b\nfeatured: no\n---\nText";
        error(
            &[("b", "")],
            &[WITH_COURSE, (COURSE_B.0, featured)],
            "“featured” can only be “yes”",
        );
    }

    #[test]
    fn plans_add_what_is_needed_in_order() {
        let module = |needs: &str| format!("---\ntitle: T\n{needs}---\nText");
        let files = [
            ("modules/a/module.md", module("")),
            ("modules/b/module.md", module("needs: a\n")),
            ("modules/c/module.md", module("")),
            ("modules/d/module.md", module("needs: b, c\n")),
            ("modules/e/module.md", module("needs: a, x\n")),
            ("modules/x/module.md", module("")),
            (
                "subjects/s/courses/k.md",
                "---\ntitle: K\nmodules: d\noptional: e\n---\nText".to_owned(),
            ),
        ];
        let files: Vec<_> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let (catalog, _) = read(&files);
        let plan = catalog.plan(&catalog.courses[0]);
        let ids = |m: &[&Module]| m.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&plan.required), ["a", "b", "c", "d"]);
        assert_eq!(ids(&plan.optional), ["x", "e"]);
    }

    #[test]
    fn warns_about_redundant_dependencies() {
        let p = problems(
            &[("a", ""), ("b", "needs: a\n"), ("c", "needs: a, b\n")],
            &[],
        );
        assert!(p.errors.is_empty());
        assert_eq!(p.warnings.len(), 1);
        assert!(p.warnings[0].contains("“a” is redundant, since “b” needs it"));
    }

    #[test]
    fn checks_translations() {
        let a = "---\ntitle: T\n---\nText";
        let german =
            |head: &str| format!("---\ntitle: D\noriginal: {}\n{head}---\nText", version(a));
        error(
            &[("a", "")],
            &[("modules/a/module.xx.md", &german(""))],
            "isn't one of our languages",
        );
        error(
            &[("a", "")],
            &[("modules/a/one.de.md", &german(""))],
            "no modules/a/one.md to translate",
        );
        assert!(
            problems(&[("a", "")], &[("modules/a/module.de.md", &german(""))])
                .warnings
                .is_empty()
        );
        let old = problems(
            &[("a", "")],
            &[(
                "modules/a/module.de.md",
                "---\ntitle: D\noriginal: 123\n---\nText",
            )],
        );
        assert!(
            old.warnings[0].contains("the original has changed"),
            "{:?}",
            old.warnings
        );
    }

    #[test]
    fn translates_texts_only() {
        let files = [
            (
                "modules/m/module.md",
                "---\ntitle: T\nhelps:\n  x: why\nlessons:\n  - one\n  - planned: Two\n---\nText",
            ),
            (
                "modules/m/module.de.md",
                "---\ntitle: D\nhelps:\n  x: warum\nplanned:\n  - Zwei\n---\nDeutsch",
            ),
        ];
        let (mut catalog, _) = read(&files);
        assert!(catalog.translate(&files, "de").is_empty());
        let m = catalog.module("m");
        assert_eq!(
            (
                m.title.as_str(),
                m.about.summary.as_str(),
                m.helps[0].1.as_str()
            ),
            ("D", "Deutsch", "warum")
        );
        assert!(m.lessons == [Entry::Written("one".into()), Entry::Planned("Zwei".into())]);
        let bad = [
            files[0],
            (
                "modules/m/module.de.md",
                "---\ntitle: D\nhelps:\n  x: warum\n---\nDeutsch",
            ),
        ];
        assert!(read(&bad).0.translate(&bad, "de")[0].contains("has 0 planned lessons"));
    }

    #[test]
    fn former_ids_still_resolve() {
        let source = "---\ntitle: T\nformerly: cpu\n---\nText";
        let (catalog, _) = read(&[("modules/processor/module.md", source)]);
        assert_eq!(catalog.resolve("cpu").unwrap().id, "processor");
    }
}
