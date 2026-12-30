//! Whether everything in the content fits together.

use std::collections::BTreeSet;

use super::{
    Catalog, Course, EXAM, Module, Problems, Subject, TRANSLATIONS,
    place::{self, Place},
    settings::translated_version,
};

/// Paths that a subject can't have, since the site uses them for other things.
/// They come after the language.
const RESERVED: &[&str] = &["login", "module", "plan", "profile", "settings"];

type Files<'a> = [(&'a str, &'a str)];

fn find<'a>(files: &Files<'a>, path: &str) -> Option<&'a str> {
    files
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, text)| *text)
}

impl Catalog {
    pub(super) fn check(&self, files: &Files, problems: &mut Problems) {
        for m in self.modules.values() {
            self.check_module(m, files, problems);
        }
        for s in &self.subjects {
            self.check_subject(s, problems);
        }
        for c in self.courses.values() {
            self.check_course(c, problems);
        }
        for c in self.concepts.values() {
            if !self.subjects.iter().any(|s| s.id == c.subject) {
                let at = format!("{}/concepts/{}.md", c.subject, c.id);
                let problem = format!("{at}: there is no subject “{}”", c.subject);
                problems.errors.push(problem);
            }
        }
        check_cards(files, &mut problems.errors);
        for (path, text) in files {
            match place::split(path) {
                (stem, Some(language)) => {
                    check_translation(path, text, (stem, language), files, problems);
                }
                (_, None) => self.check_listed(path, problems),
            }
            self.check_links(path, text, problems);
        }
    }

    fn check_module(&self, m: &Module, files: &Files, problems: &mut Problems) {
        let Problems { errors, warnings } = problems;
        let at = format!("{}/module.md", m.dir());
        let helps = || m.helps.iter().map(|h| &h.0);
        let known: Vec<_> = m.needs.iter().chain(helps()).collect();
        for (i, id) in known.iter().enumerate() {
            if !self.modules.contains_key(*id) {
                errors.push(format!("{at}: there is no module “{id}”"));
            } else if **id == m.id {
                errors.push(format!("{at}: depends on itself"));
            } else if known[..i].contains(id) {
                errors.push(format!("{at}: lists “{id}” twice"));
            }
        }
        if m.needs.iter().all(|n| *n != m.id) && self.foundations(&m.id).contains(m.id.as_str()) {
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
            let mut others = self.modules.values().filter(|o| o.id != m.id);
            let taken = self.modules.contains_key(old) || others.any(|o| o.formerly.contains(old));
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
            if l.id == EXAM {
                errors.push(format!(
                    "{at}: “{EXAM}” can't be a lesson, its path is taken"
                ));
            }
            let path = format!("{}/{}.md", m.dir(), l.id);
            if find(files, &path).is_none() {
                errors.push(format!("{at}: there is no lesson “{}”", l.id));
            }
            for (i, concept) in l.introduces.iter().enumerate() {
                if !self.concepts.contains_key(concept) {
                    errors.push(format!("{path}: there is no concept “{concept}”"));
                } else if l.introduces[..i].contains(concept) {
                    errors.push(format!("{path}: introduces “{concept}” twice"));
                }
            }
        }
    }

    fn check_subject(&self, s: &Subject, problems: &mut Problems) {
        let errors = &mut problems.errors;
        let at = format!("{}/subject.md", s.id);
        if RESERVED.contains(&s.id.as_str()) {
            errors.push(format!("{at}: the site uses the path “{}” itself", s.id));
        }
        for taken in ["courses", "concepts"] {
            if s.topics.iter().any(|t| t.id == taken) {
                errors.push(format!(
                    "{at}: “{taken}” can't be a topic, its path is taken"
                ));
            }
        }
        for c in &s.courses {
            if self.courses.get(c).is_none_or(|c| c.subject != s.id) {
                errors.push(format!("{at}: there is no course “{c}”"));
            }
        }
        for t in &s.topics {
            let at = format!("{}/topics/{}/topic.md", s.id, t.id);
            for (i, id) in t.modules.iter().enumerate() {
                if !self.modules.contains_key(id) {
                    errors.push(format!("{at}: lists “{id}”, which doesn't exist"));
                } else if t.modules[..i].contains(id) {
                    errors.push(format!("{at}: lists “{id}” twice"));
                }
            }
        }
    }

    fn check_course(&self, c: &Course, problems: &mut Problems) {
        let Problems { errors, warnings } = problems;
        let at = format!("{}/courses/{}.md", c.subject, c.id);
        for (i, id) in c.builds_on.iter().enumerate() {
            let Some(other) = self.courses.get(id) else {
                errors.push(format!("{at}: there is no course “{id}”"));
                continue;
            };
            if *id == c.id || self.courses_before(other).iter().any(|o| o.id == c.id) {
                errors.push(format!("{at}: builds on itself, by way of “{id}”"));
                return;
            }
            if c.builds_on[..i].contains(id) {
                errors.push(format!("{at}: lists “{id}” twice"));
            }
            let mut others = c.builds_on.iter().filter_map(|o| self.courses.get(o));
            let via = others.find(|o| self.courses_before(o).iter().any(|b| b.id == *id));
            if let Some(via) = via {
                warnings.push(format!(
                    "{at}: “{id}” is redundant, since “{}” builds on it already",
                    via.id
                ));
            }
            let foundations = c.modules.iter().map(|m| self.foundations(&m.id));
            let foundations: BTreeSet<_> = foundations.flatten().collect();
            if !other.required().any(|m| foundations.contains(m)) {
                errors.push(format!(
                    "{at}: builds on “{id}”, but needs none of its modules"
                ));
            }
        }
        let before = self.courses_before(c);
        let from = |id: &str| before.iter().find(|o| o.required().any(|m| m == id));
        for (i, module) in c.modules.iter().enumerate() {
            let id = &module.id;
            let (before, after) = (&c.modules[..i], &c.modules[i + 1..]);
            let Some(needs) = self.modules.get(id).map(|m| &m.needs) else {
                errors.push(format!("{at}: there is no module “{id}”"));
                continue;
            };
            if before.iter().any(|m| m.id == *id) {
                errors.push(format!("{at}: lists “{id}” twice"));
            }
            if let Some(other) = from(id) {
                warnings.push(format!(
                    "{at}: repeats “{id}”, which is part of “{}”",
                    other.id
                ));
            }
            for need in needs {
                if !c.modules.iter().any(|m| m.id == *need) && from(need).is_none() {
                    errors.push(format!(
                        "{at}: “{id}” needs “{need}”, which isn't part of it or of a course that it builds on"
                    ));
                }
            }
            let foundations = self.foundations(id);
            for later in after.iter().filter(|m| foundations.contains(m.id.as_str())) {
                let later = &later.id;
                warnings.push(format!(
                    "{at}: “{id}” comes before “{later}”, which it needs"
                ));
            }
            for other in c.modules.iter().filter(|m| m.optional.is_some()) {
                let other = &other.id;
                if module.optional.is_none() && foundations.contains(other.as_str()) {
                    errors.push(format!(
                        "{at}: “{other}” can't be optional, since “{id}” needs it"
                    ));
                }
            }
        }
        if c.required().next().is_none() {
            errors.push(format!("{at}: has no required modules"));
        }
        if !self
            .subjects
            .iter()
            .any(|s| s.id == c.subject && s.courses.contains(&c.id))
        {
            errors.push(format!("{at}: isn't listed in subject.md"));
        }
    }

    fn check_listed(&self, path: &str, problems: &mut Problems) {
        let errors = &mut problems.errors;
        match Place::of(path) {
            Some(Place::Lesson { module, lesson })
                if self.at(module).is_none_or(|m| m.lesson(lesson).is_none()) =>
            {
                errors.push(format!("{path}: isn't listed in the module's module.md"));
            }
            Some(Place::Exam(module)) if self.at(module).is_none() => {
                errors.push(format!("{path}: there is no module.md for it"));
            }
            _ => {}
        }
    }

    fn check_links(&self, path: &str, text: &str, problems: &mut Problems) {
        let to_lesson = |link: &&str| {
            let (module, lesson) = link.split_once('/')?;
            self.modules.get(module)?.lesson(lesson)
        };
        let lessons = links(text, "lesson").filter(|l| to_lesson(l).is_none());
        let modules = links(text, "module").filter(|l| !self.modules.contains_key(*l));
        let concepts = links(text, "concept").filter(|l| !self.concepts.contains_key(*l));
        for link in lessons.chain(modules).chain(concepts) {
            problems
                .errors
                .push(format!("{path}: links to “{link}”, which doesn't exist"));
        }
    }
}

/// Answers are saved with the ids of cards, so these have to be unique, also
/// between subjects.
fn check_cards(files: &Files, errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for (path, text) in files {
        let is_lesson = matches!(Place::of(path), Some(Place::Lesson { .. }));
        let is_translated = place::split(path).1.is_some();
        for (kind, id) in cards(text) {
            let problem = match id {
                None if kind == "card" && is_lesson && !is_translated => {
                    "a card has no id, add one with `card:`".to_owned()
                }
                _ if kind == "card" && !is_lesson => "only lessons can have cards".to_owned(),
                None => continue,
                Some(id) if is_translated => {
                    format!("the card “{id}” takes its id from the original")
                }
                Some(id) if !is_lesson => format!("only lessons can have cards, such as “{id}”"),
                Some(id) if !is_card_id(id) => {
                    format!("“{id}” should only have small letters, digits and hyphens")
                }
                Some(id) if !seen.insert(id) => format!("there is another card “{id}”"),
                Some(_) => continue,
            };
            errors.push(format!("{path}: {problem}"));
        }
    }
}

/// All questions, as their kind (`quiz` or `card`) and the id at `card:`.
fn cards(text: &str) -> Vec<(&str, Option<&str>)> {
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some(kind) = line.strip_prefix("::: ")
            && matches!(kind, "quiz" | "card")
        {
            let body: Vec<_> = lines.by_ref().take_while(|l| *l != ":::").collect();
            let id = body.iter().find_map(|l| l.strip_prefix("card:"));
            found.push((kind, id.map(str::trim)));
        }
    }
    found
}

fn is_card_id(id: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    !id.is_empty() && id.chars().all(allowed)
}

fn check_translation(
    path: &str,
    text: &str,
    (stem, language): (&str, &str),
    files: &Files,
    problems: &mut Problems,
) {
    if !TRANSLATIONS.contains(&language) {
        problems
            .errors
            .push(format!("{path}: “{language}” isn't one of our languages"));
    }
    let original = format!("{stem}.md");
    let Some(current) = find(files, &original).map(version) else {
        problems
            .errors
            .push(format!("{path}: there is no {original} to translate"));
        return;
    };
    if translated_version(text).as_ref() != Some(&current) {
        problems.warnings.push(format!(
            "{path}: the original has changed. Update the translation, then set `original: \"{current}\"`"
        ));
    }
}

/// Targets of all links such as `[text](lesson:cs-base-shell/pipes)`.
pub(super) fn links<'a>(text: &'a str, kind: &str) -> impl Iterator<Item = &'a str> {
    let parts: Vec<_> = text.split(&format!("]({kind}:")).skip(1).collect();
    parts.into_iter().filter_map(|l| l.split(')').next())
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
        Catalog::read(&files).1
    }

    #[track_caller]
    pub fn error(modules: &[(&str, &str)], extra: &[(&str, &str)], expected: &str) {
        let errors = problems(modules, extra).errors;
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    }

    /// A lesson with this text.
    pub fn lesson_file(text: &str) -> String {
        format!("---\ntitle: L\nminutes: 5\nlicense: X\nlicense_url: https://x\n---\n{text}")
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
                (
                    COURSE_B.0,
                    "---\ntitle: K\nmodules:\n  - a\n  - b\n  - optional: c\n    why: fun\n---\nText",
                ),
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
    fn finds_broken_cards() {
        let listed = &[("a", "lessons: [one, two]\n")];
        let (one, two) = ("s/topics/t/a/one.md", "s/topics/t/a/two.md");
        let file = |kind: &str, id: &str| lesson_file(&format!("::: {kind}\nWhy?\n{id}\n:::\n"));
        let good = (one, &*file("quiz", "card: x-1"));

        let p = problems(listed, &[good, (two, &file("card", "card: x-2"))]);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        let twice = (two, &*file("card", "card: x-1"));
        error(
            listed,
            &[good, twice],
            "two.md: there is another card “x-1”",
        );
        let without = (two, &*file("card", "see: X"));
        error(listed, &[good, without], "a card has no id");
        let spaces = (two, &*file("quiz", "card: X 1"));
        error(
            listed,
            &[good, spaces],
            "“X 1” should only have small letters",
        );
        let exam = ("s/topics/t/a/exam.md", &*file("quiz", "card: x-2"));
        error(listed, &[good, exam], "only lessons can have cards");
        let german = "---\ntitle: L\noriginal: \"0\"\n---\n::: quiz\nWarum?\ncard: x-1\n:::\n";
        error(
            listed,
            &[good, ("s/topics/t/a/one.de.md", german)],
            "takes its id from the original",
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
            &[("a", "lessons: [exam]\n")],
            &[],
            "“exam” can't be a lesson",
        );
        error(
            &[("a", "")],
            &[("s/topics/t/b/exam.md", &lesson_file(""))],
            "there is no module.md for it",
        );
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
            "topic.md: lists “a” twice",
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
        let other = ("z/courses/k.md", COURSE_B.1);
        error(
            &[("b", "")],
            &[WITH_COURSE, COURSE_B, other],
            "“s” has a course with this id too",
        );
        let modules = [("a", ""), ("b", "needs: [a]\n")];
        let course = |list: &str| format!("---\ntitle: K\nmodules:\n{list}---\nText");
        let optional = course("  - optional: a\n    why: fun\n  - b\n");
        error(
            &modules,
            &[WITH_COURSE, (COURSE_B.0, &optional)],
            "“a” can't be optional, since “b” needs it",
        );
        error(
            &modules,
            &[WITH_COURSE, (COURSE_B.0, &course("  - optional: a\n"))],
            "a module is either its id",
        );
        let warning = |list: &str, expected: &str| {
            let p = problems(&modules, &[WITH_COURSE, (COURSE_B.0, &course(list))]);
            assert!(p.errors.is_empty(), "{:?}", p.errors);
            assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
            assert!(p.warnings[0].contains(expected), "{:?}", p.warnings);
        };
        warning("  - b\n  - a\n", "“b” comes before “a”, which it needs");
        error(
            &modules,
            &[WITH_COURSE, (COURSE_B.0, &course("  - b\n"))],
            "“b” needs “a”, which isn't part of it",
        );
        let featured = "---\ntitle: K\nmodules: [b]\nfeatured: maybe\n---\nText";
        error(
            &[("b", "")],
            &[WITH_COURSE, (COURSE_B.0, featured)],
            "line 4, column 11",
        );
    }

    #[test]
    fn finds_broken_concepts() {
        let modules = [("a", "lessons: [one]\n")];
        let concept = ("s/concepts/c.md", "---\ntitle: C\n---\nText");
        let lesson = |settings: &str, body: &str| {
            lesson_file(body).replace("minutes: 5\n", &format!("minutes: 5\n{settings}"))
        };
        let with = |settings: &str, body: &str, expected: &str| {
            let one = ("s/topics/t/a/one.md", &*lesson(settings, body));
            error(&modules, &[concept, one], expected);
        };
        with("", "[x](concept:d)", "links to “d”, which doesn't exist");
        with("introduces: [d]\n", "", "one.md: there is no concept “d”");
        with("introduces: [c, c]\n", "", "introduces “c” twice");
        let one = ("s/topics/t/a/one.md", &*lesson("introduces: [c]\n", ""));
        let exam = ("s/topics/t/a/exam.md", one.1);
        error(&modules, &[concept, one, exam], "can't introduce concepts");
        let other = ("z/concepts/c.md", concept.1);
        error(&modules, &[concept, one, other], "has a concept with this");
        let other = ("z/concepts/d.md", concept.1);
        error(&modules, &[concept, one, other], "there is no subject “z”");
        let good = lesson("introduces: [c]\n", "[x](concept:c)");
        let p = problems(&modules, &[concept, (one.0, &good)]);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
    }

    #[test]
    fn courses_build_on_each_other() {
        let modules = [
            ("a", ""),
            ("b", "needs: [a]\n"),
            ("c", "needs: [b]\n"),
            ("d", ""),
            ("e", "needs: [d]\n"),
        ];
        let subject = "---\ntitle: S\ncourses: [k, l, m]\ntopics: [t]\n---\nText";
        let read = |k: &str, l: &str, m: &str| {
            let course = |settings: &str| format!("---\ntitle: K\n{settings}---\nText");
            let (k, l, m) = (course(k), course(l), course(m));
            let files = [
                ("s/subject.md", subject),
                ("s/courses/k.md", &*k),
                ("s/courses/l.md", &*l),
                ("s/courses/m.md", &*m),
            ];
            problems(&modules, &files)
        };
        let k = "modules: [a, {optional: d, why: fun}]\n";
        let l = "builds_on: [k]\nmodules: [b]\n";
        let m = "builds_on: [l]\nmodules: [c]\n";
        let p = read(k, l, m);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);

        let error = |k: &str, l: &str, m: &str, expected: &str| {
            let errors = read(k, l, m).errors;
            assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
        };
        error(k, "builds_on: [x]\nmodules: [a]\n", m, "no course “x”");
        let circle = "builds_on: [m]\nmodules: [a]\n";
        error(circle, l, m, "k.md: builds on itself, by way of “m”");
        let useless = "builds_on: [k]\nmodules: [d]\n";
        error(k, useless, "modules: [a]\n", "needs none of its modules");
        // Nobody has to take what is optional there.
        let optional = "builds_on: [k]\nmodules: [b, e]\n";
        error(k, optional, m, "“e” needs “d”, which isn't part of it");

        let warning = |l: &str, m: &str, expected: &str| {
            let p = read(k, l, m);
            assert!(p.errors.is_empty(), "{:?}", p.errors);
            assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
            assert!(p.warnings[0].contains(expected), "{:?}", p.warnings);
        };
        let both = "builds_on: [k, l]\nmodules: [c]\n";
        warning(l, both, "“k” is redundant, since “l” builds on it");
        let again = "builds_on: [k]\nmodules: [a, b]\n";
        warning(again, m, "l.md: repeats “a”, which is part of “k”");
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
