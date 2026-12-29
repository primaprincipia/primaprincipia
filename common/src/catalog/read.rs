//! From files to a catalog, and its translations.

use std::collections::BTreeMap;

use super::{
    Catalog, Course, Entry, Lesson, Module, ORIGINAL, Problems, Subject, Topic, Written,
    place::{self, Folder, Place},
    settings::{
        CourseSettings, EntrySettings, Listed, ModuleSettings, SubjectSettings, TopicSettings,
        TranslatedModuleSettings, TranslatedSettings, describe,
    },
};

const NAMES: &str = "names can only have lowercase letters, digits and hyphens";

/// Whether something can be an id, and part of a path.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Catalog {
    /// Read the catalog from (path within `content`, text) pairs.
    pub fn read(files: &[(&str, &str)]) -> (Self, Problems) {
        let mut catalog = Self::default();
        let mut problems = Problems::default();
        let mut originals = Vec::new();
        for (path, text) in files {
            let (stem, language) = place::split(path);
            if language.is_some() {
                continue;
            }
            if !stem.split('/').all(is_name) {
                problems.errors.push(format!("{path}: {NAMES}"));
            }
            match Place::of(path) {
                Some(place) => originals.push((*path, place, *text)),
                None => problems.errors.push(format!("{path}: doesn't belong here")),
            }
        }
        for (path, place, text) in &originals {
            if let Place::Module(folder) = place
                && let Err(e) = Module::read(*folder, text).and_then(|m| catalog.add_module(m))
            {
                problems.errors.push(format!("{path}: {e}"));
            }
        }
        // Topics refer to modules, so they would only repeat these problems.
        if !problems.errors.is_empty() {
            return (catalog, problems);
        }
        let mut topics = BTreeMap::new();
        for (path, place, text) in &originals {
            let result = match *place {
                Place::Module(_) => Ok(()),
                Place::Lesson { module, lesson } => {
                    Lesson::read(path, text).map(|l| catalog.set_title(module, lesson, l))
                }
                Place::Subject { subject } => {
                    Subject::read(subject, text).map(|s| catalog.subjects.push(s))
                }
                Place::Topic { subject, topic } => {
                    Topic::read(subject, topic, text, &catalog).map(|t| {
                        topics.insert((subject.to_owned(), topic.to_owned()), t);
                    })
                }
                Place::Course { subject, course } => {
                    Course::read(subject, course, text).and_then(|c| catalog.add_course(c))
                }
            };
            if let Err(e) = result {
                problems.errors.push(format!("{path}: {e}"));
            }
        }
        // Subjects only have the ids of their topics so far, in the right order.
        for s in &mut catalog.subjects {
            for t in &mut s.topics {
                match topics.remove(&(s.id.clone(), t.id.clone())) {
                    Some(topic) => *t = topic,
                    None => problems
                        .errors
                        .push(format!("{}/subject.md: there is no topic “{}”", s.id, t.id)),
                }
            }
        }
        for (subject, topic) in topics.keys() {
            problems.errors.push(format!(
                "{subject}/topics/{topic}/topic.md: isn't listed in subject.md"
            ));
        }
        catalog.set_urls(ORIGINAL);
        // Only look at how things connect once all of them could be read.
        if problems.errors.is_empty() {
            catalog.check(files, &mut problems);
        }
        (catalog, problems)
    }

    fn add_module(&mut self, module: Module) -> Result<(), String> {
        if let Some(other) = self.modules.get(&module.id) {
            return Err(format!("{} has the id “{}” too", other.dir(), module.id));
        }
        self.modules.insert(module.id.clone(), module);
        Ok(())
    }

    fn add_course(&mut self, course: Course) -> Result<(), String> {
        if let Some(other) = self.courses.get(&course.id) {
            return Err(format!(
                "the subject “{}” has a course with this id too",
                other.subject
            ));
        }
        self.courses.insert(course.id.clone(), course);
        Ok(())
    }

    fn set_urls(&mut self, language: &str) {
        for s in &mut self.subjects {
            s.url = format!("/{language}/{}", s.id);
            for t in &mut s.topics {
                t.url = format!("{}/{}", s.url, t.id);
            }
        }
        for m in self.modules.values_mut() {
            m.url = format!("/{language}/{}/{}/{}", m.subject, m.topic, m.folder);
            for l in &mut m.lessons {
                if let Entry::Written(l) = l {
                    l.url = format!("{}/{}", m.url, l.id);
                }
            }
        }
        for c in self.courses.values_mut() {
            c.url = format!("/{language}/{}/courses/{}", c.subject, c.id);
        }
    }

    fn at_mut(&mut self, folder: Folder) -> Option<&mut Module> {
        self.modules.values_mut().find(|m| m.place() == folder)
    }

    /// Takes the title from the file of a lesson. Lessons that no module lists
    /// are reported later.
    fn set_title(&mut self, module: Folder, id: &str, lesson: Lesson) {
        let entries = self.at_mut(module).into_iter().flat_map(|m| &mut m.lessons);
        for entry in entries {
            if let Entry::Written(l) = entry
                && l.id == id
            {
                l.title.clone_from(&lesson.settings.title);
            }
        }
    }

    /// Use the translations into a language, where there are any.
    pub fn translate(&mut self, files: &[(&str, &str)], language: &str) -> Vec<String> {
        self.set_urls(language);
        let mut errors = Vec::new();
        for (path, text) in files {
            if place::split(path).1 == Some(language)
                && let Some(place) = Place::of(path)
                && let Err(e) = self.translate_file(place, path, text)
            {
                errors.push(format!("{path}: {e}"));
            }
        }
        errors
    }

    fn translate_file(&mut self, place: Place, path: &str, text: &str) -> Result<(), String> {
        let original = match place {
            Place::Lesson { module, lesson } => {
                self.set_title(module, lesson, Lesson::read(path, text)?);
                return Ok(());
            }
            Place::Module(folder) => {
                return self.at_mut(folder).map_or(Ok(()), |m| m.translate(text));
            }
            Place::Subject { subject } => self
                .subject_mut(subject)
                .map(|s| (&mut s.title, &mut s.about)),
            Place::Topic { subject, topic } => self
                .subject_mut(subject)
                .and_then(|s| s.topics.iter_mut().find(|t| t.id == topic))
                .map(|t| (&mut t.title, &mut t.about)),
            Place::Course { subject, course } => self
                .courses
                .get_mut(course)
                .filter(|c| c.subject == subject)
                .map(|c| (&mut c.title, &mut c.about)),
        };
        // If there is no original, `check` has complained already.
        if let Some((title, about)) = original {
            let settings: TranslatedSettings;
            (settings, *about) = describe(text)?;
            *title = settings.title;
        }
        Ok(())
    }

    fn subject_mut(&mut self, id: &str) -> Option<&mut Subject> {
        self.subjects.iter_mut().find(|s| s.id == id)
    }
}

impl Subject {
    fn read(id: &str, text: &str) -> Result<Self, String> {
        let (settings, about): (SubjectSettings, _) = describe(text)?;
        // Filled in once all topics have been read.
        let topics = settings.topics.into_iter().map(|id| Topic {
            id,
            ..Topic::default()
        });
        Ok(Self {
            id: id.to_owned(),
            url: String::new(),
            title: settings.title,
            about,
            courses: settings.courses,
            topics: topics.collect(),
        })
    }
}

impl Topic {
    /// Finds the modules in its folder by their names.
    fn read(subject: &str, id: &str, text: &str, catalog: &Catalog) -> Result<Self, String> {
        let (settings, about): (TopicSettings, _) = describe(text)?;
        let modules = settings.modules.into_iter().map(|listed| match listed {
            Listed::Also(id) => Ok(id),
            Listed::Here(name) => catalog
                .at(Folder { subject, topic: id, folder: &name })
                .map(|m| m.id.clone())
                .ok_or(format!(
                    "there is no folder “{name}” with a module, use “also:” for those of other topics"
                )),
        });
        Ok(Self {
            id: id.to_owned(),
            url: String::new(),
            title: settings.title,
            about,
            modules: modules.collect::<Result<_, _>>()?,
        })
    }
}

impl Module {
    pub(super) fn read(folder: Folder, text: &str) -> Result<Self, String> {
        let (settings, about): (ModuleSettings, _) = describe(text)?;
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
        Ok(Self {
            lessons: lessons.collect(),
            id,
            subject: folder.subject.to_owned(),
            topic: folder.topic.to_owned(),
            folder: folder.folder.to_owned(),
            url: String::new(),
            title: settings.title,
            about,
            needs: settings.needs,
            helps: settings.helps.into_iter().collect(),
            formerly: settings.formerly,
        })
    }

    fn translate(&mut self, text: &str) -> Result<(), String> {
        let (settings, about): (TranslatedModuleSettings, _) = describe(text)?;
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

impl Course {
    fn read(subject: &str, id: &str, text: &str) -> Result<Self, String> {
        let (settings, about): (CourseSettings, _) = describe(text)?;
        Ok(Self {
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
        let (mut catalog, problems) = Catalog::read(&files);
        assert!(problems.errors.is_empty(), "{:?}", problems.errors);
        assert_eq!(catalog.subjects[0].topics[1].modules, ["two"]);
        assert_eq!(catalog.module("two").dir(), "s/topics/u/m");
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
        let (mut catalog, _) = Catalog::read(&files);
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
        assert!(Catalog::read(&bad).0.translate(&bad, "de")[0].contains("has 0 planned lessons"));
    }
}
