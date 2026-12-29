//! Whether everything in the content fits together.

use std::collections::BTreeSet;

use super::{
    Catalog, Module, Problems, TRANSLATIONS, read::translation, settings::translated_version,
};

/// Paths that a subject can't have, since the site uses them for other things.
/// They come after the language.
const RESERVED: &[&str] = &["login", "module", "profile", "settings"];

impl Catalog {
    pub(super) fn check(&self, files: &[(&str, &str)], problems: &mut Problems) {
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

/// Short fingerprint of a text (FNV-1a), to notice when it changes.
fn version(text: &str) -> String {
    let hash = text.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    format!("{hash:08x}")
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::catalog::read;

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
    pub fn error(modules: &[(&str, &str)], extra: &[(&str, &str)], expected: &str) {
        let errors = problems(modules, extra).errors;
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    }

    /// A lesson with this text.
    pub fn lesson_file(text: &str) -> String {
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
}
