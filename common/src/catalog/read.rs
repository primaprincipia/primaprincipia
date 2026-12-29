//! From files to a catalog, and its translations.

use super::{
    Catalog, Course, Entry, Module, ORIGINAL, Problems, Subject, Text, Topic, Written,
    settings::{
        CourseSettings, EntrySettings, Listed, ModuleSettings, SubjectSettings, TopicSettings,
        TranslatedModuleSettings, TranslatedSettings, describe, lesson,
    },
};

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

pub(super) const NAMES: &str = "names can only have lowercase letters, digits and hyphens";

/// Whether something can be an id, and part of a path.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// For `a/b.de.md`, the original `a/b.md` and the language `de`.
pub(super) fn translation(path: &str) -> Option<(String, &str)> {
    let name = path.rfind('/').map_or(0, |i| i + 1);
    let (stem, language) = path[name..].trim_end_matches(".md").split_once('.')?;
    Some((format!("{}{stem}.md", &path[..name]), language))
}

pub(super) fn module([subject, topic, folder]: [&str; 3], source: &str) -> Result<Module, String> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
