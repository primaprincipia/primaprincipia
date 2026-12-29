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
//! Lists only show the first paragraph of it, as plain text. The structs called
//! `…Settings` say which settings there are.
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
//! content, and embeds the result as JSON. Browsers never see any YAML, as a
//! parser for it would add a lot to what they download.

use std::collections::BTreeSet;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// Language of everything without a translation.
pub const ORIGINAL: &str = "en";

/// Languages that there can be translations for.
pub const TRANSLATIONS: &[&str] = &["de"];

/// Paths that a subject can't have, since the site uses them for other things.
/// They come after the language.
const RESERVED: &[&str] = &["login", "module", "profile", "settings"];

/// The file of a lesson. The frontend reads its body.
#[derive(Serialize, Deserialize)]
pub struct Lesson {
    pub settings: LessonSettings,
    pub body: String,
}

/// A translation has a title and `original:`, and can have `changes:`. It takes
/// everything else from the original.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LessonSettings {
    pub title: String,
    pub original: Option<String>,
    pub license: Option<String>,
    pub license_url: Option<String>,
    /// The work this is adapted from, and what we changed.
    pub source: Option<String>,
    pub source_url: Option<String>,
    pub changes: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub subjects: Vec<Subject>,
    pub modules: Vec<Module>,
    pub courses: Vec<Course>,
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
    let originals: Vec<(&str, Vec<&str>, &str)> = files
        .iter()
        .filter(|(p, _)| translation(p).is_none())
        .map(|(p, t)| (*p, p.trim_end_matches(".md").split('/').collect(), *t))
        .collect();
    for (path, parts, text) in &originals {
        if !parts.iter().all(|p| is_name(p)) {
            problems.errors.push(format!("{path}: {NAMES}"));
        }
        if let [s, "topics", t, folder, "module"] = parts[..] {
            match module([s, t, folder], text) {
                Ok(m) => catalog.modules.push(m),
                Err(e) => problems.errors.push(format!("{path}: {e}")),
            }
        }
    }
    // Topics refer to modules, so they would only repeat these problems.
    if !problems.errors.is_empty() {
        return (catalog, problems);
    }
    let mut topics = Vec::new();
    for (path, parts, text) in &originals {
        let result = match parts[..] {
            [_, "topics", _, _, "module"] => Ok(()),
            [s, "topics", t, folder, id] => {
                lesson(path, text).map(|l| catalog.set_title([s, t, folder, id], l.settings.title))
            }
            [id, "subject"] => subject(id, text).map(|s| catalog.subjects.push(s)),
            [s, "topics", id, "topic"] => {
                topic(s, id, text, &catalog.modules).map(|t| topics.push((s, t)))
            }
            [s, "courses", id] => course(s, id, text).map(|c| catalog.courses.push(c)),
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
                None => problems
                    .errors
                    .push(format!("{}/subject.md: there is no topic “{}”", s.id, t.id)),
            }
        }
    }
    for (s, t) in topics {
        problems.errors.push(format!(
            "{s}/topics/{}/topic.md: isn't listed in subject.md",
            t.id
        ));
    }
    catalog.set_urls(ORIGINAL);
    // Only look at how things connect once all of them could be read.
    if problems.errors.is_empty() {
        catalog.check(files, &mut problems);
    }
    (catalog, problems)
}

const NAMES: &str = "names can only have lowercase letters, digits and hyphens";

/// Whether something can be an id, and part of a path.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SubjectSettings {
    title: String,
    #[serde(default)]
    courses: Vec<String>,
    #[serde(default)]
    topics: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicSettings {
    title: String,
    #[serde(default)]
    modules: Vec<Listed>,
}

/// A module in the list of a topic.
#[derive(Deserialize)]
#[serde(expecting = "a module is either the name of its folder, or “also:” and an id")]
enum Listed {
    /// Id of a module from another topic.
    #[serde(rename = "also")]
    Also(String),
    /// Folder within this topic.
    #[serde(untagged)]
    Here(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModuleSettings {
    id: String,
    title: String,
    #[serde(default)]
    needs: Vec<String>,
    #[serde(default)]
    helps: IndexMap<String, String>,
    #[serde(default)]
    formerly: Vec<String>,
    #[serde(default)]
    lessons: Vec<EntrySettings>,
}

/// `pipes`, or `planned: Connecting programs`.
#[derive(Deserialize)]
#[serde(expecting = "a lesson is either the name of its file, or “planned:” and a title")]
enum EntrySettings {
    #[serde(rename = "planned")]
    Planned(String),
    #[serde(untagged)]
    Written(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseSettings {
    title: String,
    modules: Vec<String>,
    #[serde(default)]
    optional: Vec<String>,
    #[serde(default)]
    featured: bool,
}

/// Translation of a subject, topic or course.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TranslatedSettings {
    title: String,
    #[serde(rename = "original")]
    _original: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TranslatedModuleSettings {
    title: String,
    #[serde(rename = "original")]
    _original: Option<String>,
    #[serde(default)]
    helps: IndexMap<String, String>,
    /// Titles of the planned lessons, in the same order.
    #[serde(default)]
    planned: Vec<String>,
}

/// Read the settings at the top of a file, and return the body below as it is.
fn split<T: DeserializeOwned>(text: &str) -> Result<(T, &str), String> {
    if !text.starts_with("---\n") {
        return Err("should start with ---".to_owned());
    }
    let end = text[3..].find("\n---\n").ok_or("has no closing ---")? + 4;
    // Includes the first ---, so that errors name the right line.
    let settings = serde_saphyr::from_str(&text[..end])
        .map_err(|e| e.without_snippet().to_string().replace('\n', " "))?;
    Ok((settings, &text[end + 4..]))
}

/// Read the settings, and the description below.
fn describe<T: DeserializeOwned>(text: &str) -> Result<(T, Text), String> {
    let (settings, body) = split(text)?;
    let full = body.trim();
    let first = full.split("\n\n").next().unwrap_or_default();
    if first.is_empty() {
        return Err("has no description".to_owned());
    }
    let about = Text {
        summary: first.replace('\n', " "),
        full: full.to_owned(),
    };
    Ok((settings, about))
}

/// Read the file of a lesson, or a translation of one.
pub fn lesson(path: &str, text: &str) -> Result<Lesson, String> {
    let (settings, body): (LessonSettings, _) = split(text)?;
    let s = &settings;
    if translation(path).is_some() {
        if s.license.is_some()
            || s.license_url.is_some()
            || s.source.is_some()
            || s.source_url.is_some()
        {
            return Err("takes its licence and source from the original".to_owned());
        }
    } else {
        if s.license.is_none() || s.license_url.is_none() {
            return Err("needs “license” and “license_url”".to_owned());
        }
        if s.source.is_some() != s.source_url.is_some() || s.source.is_some() != s.changes.is_some()
        {
            return Err("needs all of “source”, “source_url” and “changes”, or none".to_owned());
        }
    }
    Ok(Lesson {
        settings,
        body: body.to_owned(),
    })
}

/// The version that a translation was made from.
fn translated_version(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Settings {
        original: Option<String>,
    }
    split::<Settings>(text).ok()?.0.original
}

fn module([subject, topic, folder]: [&str; 3], source: &str) -> Result<Module, String> {
    let (settings, about): (ModuleSettings, _) = describe(source)?;
    if !is_name(&settings.id) {
        return Err(format!("the id is “{}”, but {NAMES}", settings.id));
    }
    let id = settings.id;
    let lessons = settings.lessons.into_iter().map(|entry| match entry {
        EntrySettings::Planned(title) => Entry::Planned(title),
        // The title is filled in once the lesson has been read.
        EntrySettings::Written(lesson) => Entry::Written(Written {
            key: format!("{id}/{lesson}"),
            id: lesson,
            ..Written::default()
        }),
    });
    Ok(Module {
        lessons: lessons.collect(),
        id,
        subject: subject.to_owned(),
        topic: topic.to_owned(),
        folder: folder.to_owned(),
        url: String::new(),
        title: settings.title,
        about,
        needs: settings.needs,
        helps: settings.helps.into_iter().collect(),
        formerly: settings.formerly,
    })
}

fn subject(id: &str, source: &str) -> Result<Subject, String> {
    let (settings, about): (SubjectSettings, _) = describe(source)?;
    // Filled in once all topics have been read.
    let topics = settings.topics.into_iter().map(|id| Topic {
        id,
        ..Topic::default()
    });
    Ok(Subject {
        id: id.to_owned(),
        url: String::new(),
        title: settings.title,
        about,
        courses: settings.courses,
        topics: topics.collect(),
    })
}

fn topic(subject: &str, id: &str, source: &str, known: &[Module]) -> Result<Topic, String> {
    let (settings, about): (TopicSettings, _) = describe(source)?;
    let modules = settings.modules.into_iter().map(|listed| match listed {
        Listed::Also(id) => Ok(id),
        Listed::Here(name) => known
            .iter()
            .find(|m| m.is_at(subject, id, &name))
            .map(|m| m.id.clone())
            .ok_or(format!(
                "there is no folder “{name}” with a module, use “also:” for those of other topics"
            )),
    });
    Ok(Topic {
        id: id.to_owned(),
        url: String::new(),
        title: settings.title,
        about,
        modules: modules.collect::<Result<_, _>>()?,
    })
}

fn course(subject: &str, id: &str, source: &str) -> Result<Course, String> {
    let (settings, about): (CourseSettings, _) = describe(source)?;
    Ok(Course {
        id: id.to_owned(),
        url: String::new(),
        subject: subject.to_owned(),
        title: settings.title,
        about,
        goals: settings.modules,
        optional: settings.optional,
        featured: settings.featured,
    })
}

/// Read a translated title and description.
fn retitle(title: &mut String, about: &mut Text, source: &str) -> Result<(), String> {
    let (settings, text): (TranslatedSettings, _) = describe(source)?;
    *title = settings.title;
    *about = text;
    Ok(())
}

impl Module {
    fn translate(&mut self, source: &str) -> Result<(), String> {
        let (settings, about): (TranslatedModuleSettings, _) = describe(source)?;
        if !settings.helps.keys().eq(self.helps.iter().map(|h| &h.0)) {
            return Err("should have the same “helps” as the original".to_owned());
        }
        self.helps = settings.helps.into_iter().collect();
        let titles = settings.planned;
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
        self.title = settings.title;
        self.about = about;
        Ok(())
    }
}

impl Catalog {
    fn set_urls(&mut self, language: &str) {
        for s in &mut self.subjects {
            s.url = format!("/{language}/{}", s.id);
            for t in &mut s.topics {
                t.url = format!("{}/{}", s.url, t.id);
            }
        }
        for m in &mut self.modules {
            m.url = format!("/{language}/{}/{}/{}", m.subject, m.topic, m.folder);
            for l in &mut m.lessons {
                if let Entry::Written(l) = l {
                    l.url = format!("{}/{}", m.url, l.id);
                }
            }
        }
        for c in &mut self.courses {
            c.url = format!("/{language}/{}/courses/{}", c.subject, c.id);
        }
    }

    /// Lessons that no module lists are reported later.
    fn set_title(&mut self, [subject, topic, folder, id]: [&str; 4], title: String) {
        let module = self
            .modules
            .iter_mut()
            .find(|m| m.is_at(subject, topic, folder));
        for entry in module.into_iter().flat_map(|m| &mut m.lessons) {
            if let Entry::Written(l) = entry
                && l.id == id
            {
                l.title.clone_from(&title);
            }
        }
    }

    /// Use the translations into a language, where there are any.
    pub fn translate(&mut self, files: &[(&str, &str)], language: &str) -> Vec<String> {
        self.set_urls(language);
        let mut errors = Vec::new();
        for (path, text) in files {
            let Some(stem) = path.strip_suffix(&format!(".{language}.md")) else {
                continue;
            };
            let parts: Vec<_> = stem.split('/').collect();
            // If there is no original, `read` has complained already.
            let result = match parts[..] {
                [s, "topics", t, folder, "module"] => self
                    .modules
                    .iter_mut()
                    .find(|m| m.is_at(s, t, folder))
                    .map(|m| m.translate(text)),
                [s, "topics", t, folder, id] => Some(
                    lesson(path, text)
                        .map(|l| self.set_title([s, t, folder, id], l.settings.title)),
                ),
                [id, "subject"] => self
                    .subjects
                    .iter_mut()
                    .find(|s| s.id == id)
                    .map(|s| retitle(&mut s.title, &mut s.about, text)),
                [s, "topics", id, "topic"] => self
                    .subjects
                    .iter_mut()
                    .find(|o| o.id == s)
                    .and_then(|s| s.topics.iter_mut().find(|t| t.id == id))
                    .map(|t| retitle(&mut t.title, &mut t.about, text)),
                [s, "courses", id] => self
                    .courses
                    .iter_mut()
                    .find(|c| c.id == id && c.subject == s)
                    .map(|c| retitle(&mut c.title, &mut c.about, text)),
                _ => None,
            };
            if let Some(Err(e)) = result {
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

    /// Look up a module by its path.
    pub fn at(&self, subject: &str, topic: &str, folder: &str) -> Option<&Module> {
        self.modules
            .iter()
            .find(|m| m.is_at(subject, topic, folder))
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

        for (i, m) in self.modules.iter().enumerate() {
            let at = format!("{}/module.md", m.dir());
            if let Some(other) = self.modules[..i].iter().find(|o| o.id == m.id) {
                errors.push(format!("{at}: {} has the id “{}” too", other.dir(), m.id));
            }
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
            match self.find_home(m) {
                None => errors.push(format!("{at}: there is no topic.md for it")),
                Some((_, topic)) if !topic.modules.contains(&m.id) => {
                    errors.push(format!("{at}: isn't listed in topic.md"));
                }
                Some(_) => {}
            }
            for l in m.written() {
                let path = format!("{}/{}.md", m.dir(), l.id);
                if !files.iter().any(|(p, _)| *p == path) {
                    errors.push(format!("{at}: there is no lesson “{}”", l.id));
                }
            }
        }

        for s in &self.subjects {
            let at = format!("{}/subject.md", s.id);
            if RESERVED.contains(&s.id.as_str()) {
                errors.push(format!("{at}: the site uses the path “{}” itself", s.id));
            }
            if s.topics.iter().any(|t| t.id == "courses") {
                errors.push(format!(
                    "{at}: “courses” can't be a topic, its path is taken"
                ));
            }
            for c in &s.courses {
                if !self.courses.iter().any(|o| o.id == *c && o.subject == s.id) {
                    errors.push(format!("{at}: there is no course “{c}”"));
                }
            }
            let mut seen = BTreeSet::new();
            for id in s.modules() {
                if !exists(id) {
                    errors.push(format!("{at}: a topic lists “{id}”, which doesn't exist"));
                } else if !seen.insert(id) {
                    errors.push(format!("{at}: “{id}” is in several topics"));
                }
            }
        }

        for (i, c) in self.courses.iter().enumerate() {
            let at = format!("{}/courses/{}.md", c.subject, c.id);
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
                        if translated_version(text).as_ref() != Some(&now) {
                            warnings.push(format!(
                                "{path}: the original has changed. Update the translation, then set `original: \"{now}\"`"
                            ));
                        }
                    }
                }
            } else if let [s, "topics", t, folder, file] = path.split('/').collect::<Vec<_>>()[..] {
                let id = file.trim_end_matches(".md");
                let listed = |m: &Module| m.lesson(id).is_some();
                if id != "module" && !self.at(s, t, folder).is_some_and(listed) {
                    errors.push(format!("{path}: isn't listed in the module's module.md"));
                }
            }
            for link in text
                .split("](lesson:")
                .skip(1)
                .filter_map(|l| l.split(')').next())
            {
                let written = link.split_once('/').is_some_and(|(module, lesson)| {
                    self.find(module)
                        .is_some_and(|m| m.lesson(lesson).is_some())
                });
                if !written {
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
    /// Its folder within `content`.
    pub fn dir(&self) -> String {
        format!("{}/topics/{}/{}", self.subject, self.topic, self.folder)
    }

    /// The lessons that can be read, in order.
    pub fn written(&self) -> impl Iterator<Item = &Written> {
        self.lessons.iter().filter_map(|l| match l {
            Entry::Written(l) => Some(l),
            Entry::Planned(_) => None,
        })
    }

    pub fn lesson(&self, id: &str) -> Option<&Written> {
        self.written().find(|l| l.id == id)
    }

    fn is_at(&self, subject: &str, topic: &str, folder: &str) -> bool {
        self.subject == subject && self.topic == topic && self.folder == folder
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

    /// Modules as (id, settings), all in one topic, plus other files.
    fn problems(modules: &[(&str, &str)], extra: &[(&str, &str)]) -> Problems {
        let mut files: Vec<(String, String)> = modules
            .iter()
            .map(|(id, head)| {
                (
                    format!("s/topics/t/{id}/module.md"),
                    format!("---\nid: {id}\ntitle: T\n{head}---\nText"),
                )
            })
            .collect();
        let ids: String = modules.iter().map(|m| format!("  - {}\n", m.0)).collect();
        files.push((
            "s/subject.md".into(),
            "---\ntitle: S\ntopics:\n  - t\n---\nText".into(),
        ));
        files.push((
            "s/topics/t/topic.md".into(),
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

    /// A lesson with this text.
    fn lesson_file(text: &str) -> String {
        format!("---\ntitle: L\nlicense: X\nlicense_url: https://x\n---\n{text}")
    }

    const WITH_COURSE: (&str, &str) = (
        "s/subject.md",
        "---\ntitle: S\ncourses:\n  - k\ntopics:\n  - t\n---\nText",
    );
    const COURSE_B: (&str, &str) = ("s/courses/k.md", "---\ntitle: K\nmodules: [b]\n---\nText");

    #[test]
    fn accepts_good_content() {
        let p = problems(
            &[
                ("a", ""),
                (
                    "b",
                    "needs: [a]\nhelps:\n  c: for fun\nlessons:\n  - one\n  - planned: Two, three\n",
                ),
                ("c", "helps:\n  b: too\n"),
            ],
            &[
                ("s/topics/t/b/one.md", &lesson_file("[x](lesson:b/one)")),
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
        let source = "---\nid: s-m\ntitle: T\nneeds: [a, b]\nlessons:\n  - planned: Fetch, decode\n---\n\nOne\ntwo.\n\nThree.\n";
        let m = module(["s", "t", "m"], source).unwrap();
        assert_eq!((m.id.as_str(), m.dir().as_str()), ("s-m", "s/topics/t/m"));
        assert_eq!(m.needs, ["a", "b"]);
        assert!(matches!(&m.lessons[..], [Entry::Planned(t)] if t == "Fetch, decode"));
        assert_eq!(m.about.summary, "One two.");
        assert_eq!(m.about.full, "One\ntwo.\n\nThree.");
    }

    #[test]
    fn finds_broken_dependencies() {
        error(&[("a", "needs: [x]\n")], &[], "no module “x”");
        error(&[("a", "helps:\n  x: why\n")], &[], "no module “x”");
        error(&[("a", "helps:\n  a\n")], &[], "line 5, column 3");
        error(
            &[
                ("a", "needs: [b]\n"),
                ("b", "needs: [c]\n"),
                ("c", "needs: [a]\n"),
            ],
            &[],
            "needs itself",
        );
        error(
            &[("a", ""), ("b", "needs: [a]\nhelps:\n  a: why\n")],
            &[],
            "twice",
        );
    }

    #[test]
    fn finds_broken_structure() {
        let topic = "---\ntitle: T\nmodules: [a]\n---\nText";
        error(
            &[("a", ""), ("b", "formerly: [a]\n")],
            &[],
            "former id “a” is in use",
        );
        error(&[("a", "nedes: b\n")], &[], "unknown field `nedes`");
        error(&[("a", "lessons: [gone]\n")], &[], "no lesson “gone”");
        error(
            &[("a", "")],
            &[("s/topics/t/a/stray.md", &lesson_file(""))],
            "isn't listed in the module",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/a/module.md", "---\nid: a\ntitle: T\n---\n")],
            "has no description",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/b/module.md", "---\nid: b\ntitle: T\n---\nText")],
            "isn't listed in topic.md",
        );
        error(
            &[("a", "")],
            &[("s/topics/u/topic.md", &topic.replace("[a]", "[]"))],
            "u/topic.md: isn't listed in subject.md",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/topic.md", &topic.replace("[a]", "[a, x]"))],
            "there is no folder “x”",
        );
        error(
            &[("a", "")],
            &[("s/subject.md", "---\ntitle: S\ntopics: [t, u]\n---\nText")],
            "no topic “u”",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/topic.md", &topic.replace("[a]", "[a, also: x]"))],
            "lists “x”, which doesn't exist",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/topic.md", &topic.replace("[a]", "[a, also: a]"))],
            "“a” is in several topics",
        );
        error(&[("a", "")], &[("s.md", "")], "doesn't belong here");
    }

    #[test]
    fn finds_broken_ids_and_paths() {
        let module = |id: &str| format!("---\nid: {id}\ntitle: T\n---\nText");
        error(
            &[("a", "")],
            &[("s/topics/t/a/module.md", "---\ntitle: T\n---\nText")],
            "missing field `id`",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/a/module.md", &module("s-A"))],
            "the id is “s-A”, but names can only",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/A b/module.md", &module("b"))],
            "names can only",
        );
        error(
            &[("a", ""), ("b", "")],
            &[("s/topics/t/b/module.md", &module("a"))],
            "s/topics/t/a has the id “a” too",
        );
        error(
            &[("a", "")],
            &[("s/topics/u/b/module.md", &module("b"))],
            "there is no topic.md for it",
        );
        let subject = "---\ntitle: S\n---\nText";
        error(
            &[("a", "")],
            &[("profile/subject.md", subject)],
            "uses the path “profile” itself",
        );
        let topic = "---\ntitle: T\nmodules: []\n---\nText";
        error(
            &[("a", "")],
            &[
                (
                    "z/subject.md",
                    "---\ntitle: Z\ntopics: [courses]\n---\nText",
                ),
                ("z/topics/courses/topic.md", topic),
            ],
            "“courses” can't be a topic",
        );
    }

    /// Two topics can have folders with the same name, as ids tell them apart.
    #[test]
    fn folders_and_ids_are_separate() {
        let files = [
            ("s/subject.md", "---\ntitle: S\ntopics: [t, u]\n---\nText"),
            (
                "s/topics/t/topic.md",
                "---\ntitle: T\nmodules: [m]\n---\nText",
            ),
            (
                "s/topics/u/topic.md",
                "---\ntitle: U\nmodules:\n  - m\n---\nText",
            ),
            (
                "s/topics/t/m/module.md",
                "---\nid: one\ntitle: 1\n---\nText",
            ),
            (
                "s/topics/u/m/module.md",
                "---\nid: two\ntitle: 2\nneeds: [one]\n---\nText",
            ),
        ];
        let (mut catalog, problems) = read(&files);
        assert!(problems.errors.is_empty(), "{:?}", problems.errors);
        assert_eq!(catalog.subjects[0].topics[1].modules, ["two"]);
        assert_eq!(catalog.at("s", "u", "m").unwrap().id, "two");
        assert_eq!(catalog.module("two").url, "/en/s/u/m");
        catalog.translate(&files, "de");
        assert_eq!(catalog.module("two").url, "/de/s/u/m");
        assert_eq!(catalog.home(catalog.module("two")).1.title, "U");
    }

    #[test]
    fn finds_broken_links() {
        error(
            &[("a", "lessons: [one]\n")],
            &[("s/topics/t/a/one.md", &lesson_file("[x](lesson:a/two)"))],
            "links to “a/two”",
        );
        error(
            &[("a", "lessons: [one]\n")],
            &[("s/topics/t/a/one.md", &lesson_file("[x](module:b)"))],
            "links to “b”",
        );
        let topic = "---\ntitle: T\nmodules: [a]\n---\n[x](module:b)";
        error(
            &[("a", "")],
            &[("s/topics/t/topic.md", topic)],
            "links to “b”",
        );
    }

    #[test]
    fn finds_broken_settings() {
        error(&[("a", "title: U\n")], &[], "duplicate mapping key: title");
        error(&[("a", "needs: a, b\n")], &[], "line 4, column 8");
        error(
            &[("a", "lessons:\n  - planed: One\n")],
            &[],
            "a lesson is either",
        );
    }

    #[test]
    fn finds_broken_lessons() {
        let bad = |settings: &str, expected: &str| {
            let text = format!("---\ntitle: L\n{settings}---\n");
            let file = ("s/topics/t/a/one.md", text.as_str());
            error(&[("a", "lessons: [one]\n")], &[file], expected);
        };
        bad("", "needs “license”");
        bad("licence: X\n", "unknown field `licence`");
        bad(
            "license: X\nlicense_url: https://x\nsource: Y\n",
            "needs all of “source”",
        );
        let german = "---\ntitle: L\nlicense: X\n---\n";
        assert!(lesson("s/topics/t/a/one.de.md", german).is_err());
    }

    #[test]
    fn finds_broken_courses() {
        error(&[("a", "")], &[WITH_COURSE, COURSE_B], "no module “b”");
        error(&[("b", "")], &[COURSE_B], "isn't listed in subject.md");
        error(&[("b", "")], &[WITH_COURSE], "no course “k”");
        let p = problems(
            &[("a", ""), ("b", "needs: [a]\n")],
            &[
                WITH_COURSE,
                (
                    COURSE_B.0,
                    "---\ntitle: K\nmodules: [b]\noptional: [a]\n---\nText",
                ),
            ],
        );
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        assert!(p.warnings[0].contains("“a” can't be optional"));
        let featured = "---\ntitle: K\nmodules: [b]\nfeatured: maybe\n---\nText";
        error(
            &[("b", "")],
            &[WITH_COURSE, (COURSE_B.0, featured)],
            "line 4, column 11",
        );
    }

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
        let (catalog, _) = read(&files);
        let plan = catalog.plan(&catalog.courses[0]);
        let ids = |m: &[&Module]| m.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&plan.required), ["a", "b", "c", "d"]);
        assert_eq!(ids(&plan.optional), ["x", "e"]);
    }

    #[test]
    fn warns_about_redundant_dependencies() {
        let p = problems(
            &[("a", ""), ("b", "needs: [a]\n"), ("c", "needs: [a, b]\n")],
            &[],
        );
        assert!(p.errors.is_empty());
        assert_eq!(p.warnings.len(), 1);
        assert!(p.warnings[0].contains("“a” is redundant, since “b” needs it"));
    }

    #[test]
    fn checks_translations() {
        let a = "---\nid: a\ntitle: T\n---\nText";
        let german = |head: &str| {
            format!(
                "---\ntitle: D\noriginal: \"{}\"\n{head}---\nText",
                version(a)
            )
        };
        error(
            &[("a", "")],
            &[("s/topics/t/a/module.xx.md", &german(""))],
            "isn't one of our languages",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/a/one.de.md", &german(""))],
            "no s/topics/t/a/one.md to translate",
        );
        assert!(
            problems(&[("a", "")], &[("s/topics/t/a/module.de.md", &german(""))])
                .warnings
                .is_empty()
        );
        let old = problems(
            &[("a", "")],
            &[(
                "s/topics/t/a/module.de.md",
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
                "s/topics/t/m/module.md",
                "---\nid: m\ntitle: T\nhelps:\n  x: why\nlessons:\n  - one\n  - planned: Two\n---\nText",
            ),
            (
                "s/topics/t/m/module.de.md",
                "---\ntitle: D\nhelps:\n  x: warum\nplanned:\n  - Zwei\n---\nDeutsch",
            ),
            ("s/topics/t/m/one.de.md", "---\ntitle: Eins\n---\n"),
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
        let [Entry::Written(one), Entry::Planned(two)] = &m.lessons[..] else {
            panic!("one written and one planned lesson")
        };
        assert_eq!((one.title.as_str(), two.as_str()), ("Eins", "Zwei"));
        assert_eq!(
            (one.key.as_str(), one.url.as_str()),
            ("m/one", "/de/s/t/m/one")
        );
        let bad = [
            files[0],
            (
                "s/topics/t/m/module.de.md",
                "---\ntitle: D\nhelps:\n  x: warum\n---\nDeutsch",
            ),
        ];
        assert!(read(&bad).0.translate(&bad, "de")[0].contains("has 0 planned lessons"));
    }

    #[test]
    fn former_ids_still_resolve() {
        let source = "---\nid: processor\ntitle: T\nformerly: [cpu]\n---\nText";
        let (catalog, _) = read(&[("s/topics/t/processor/module.md", source)]);
        assert_eq!(catalog.resolve("cpu").unwrap().id, "processor");
    }
}
