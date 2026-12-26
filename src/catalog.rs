//! How the content is organised: subjects, topics, modules and lessons.
//!
//! - `content/modules/<id>/module.md` describes a module. The folder name is
//!   its id, which is unique across all subjects and should never change. If it
//!   has to, list the old one under `formerly:`.
//! - `content/subjects/<id>.md` is a table of contents. Each topic starts with
//!   `# <id>: <title>` and a description, followed by its modules. A module has one home; elsewhere it is listed as `- also: <id>`.
//! - `content/paths.md` has suggested orders in the same format. They may cross
//!   subjects.
//!
//! Dependencies come in two kinds. A module `needs` another if it uses its
//! ideas without explaining them. Another `helps` if it only leads to a deeper
//! understanding, and says in what way.
//!
//! The build script uses this file too, and refuses to build broken content.
//! It can therefore only use the standard library.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Catalog {
    pub subjects: Vec<Subject>,
    pub modules: Vec<Module>,
    pub paths: Vec<Path>,
}

#[derive(Default)]
pub struct Subject {
    pub id: String,
    pub title: String,
    pub about: String,
    pub topics: Vec<Topic>,
}

#[derive(Default)]
pub struct Topic {
    /// Unique within its subject.
    pub id: String,
    pub title: String,
    pub about: String,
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
    pub about: String,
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

pub struct Path {
    pub id: String,
    pub title: String,
    pub about: String,
    pub modules: Vec<String>,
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
    for (path, text) in files {
        let parts: Vec<_> = path.trim_end_matches(".md").split('/').collect();
        let result = match parts[..] {
            ["modules", id, "module"] => module(id, text).map(|m| catalog.modules.push(m)),
            ["modules", _, _] => Ok(()),
            ["subjects", id] => subject(id, text).map(|s| catalog.subjects.push(s)),
            ["paths"] => paths(text).map(|p| catalog.paths = p),
            _ => Err("doesn't belong here".to_owned()),
        };
        if let Err(e) = result {
            problems.errors.push(format!("{path}: {e}"));
        }
    }
    // Only look at how things connect once all of them could be read.
    if problems.errors.is_empty() {
        catalog.check(files, &mut problems);
    }
    (catalog, problems)
}

/// Split front matter from the rest. Indented lines belong to the key above.
fn front_matter(text: &str) -> Result<(BTreeMap<&str, Vec<&str>>, &str), String> {
    let rest = text.strip_prefix("---\n").ok_or("should start with ---")?;
    let (head, body) = rest.split_once("\n---\n").ok_or("has no closing ---")?;
    let mut fields: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut last = "";
    for line in head.lines() {
        if let Some(item) = line.strip_prefix("  ") {
            fields.get_mut(last).ok_or("starts with an indented line")?.push(item.trim());
        } else {
            let (key, value) = line.split_once(':').ok_or(format!("cannot read “{line}”"))?;
            let values = if value.trim().is_empty() { Vec::new() } else { vec![value.trim()] };
            if fields.insert(key, values).is_some() {
                return Err(format!("has “{key}” twice"));
            }
            last = key;
        }
    }
    Ok((fields, body))
}

fn list(values: Option<Vec<&str>>) -> Vec<String> {
    let values = values.unwrap_or_default();
    values.iter().flat_map(|v| v.split(',')).map(|v| v.trim().to_owned()).collect()
}

fn text(fields: &mut BTreeMap<&str, Vec<&str>>, key: &str) -> Result<String, String> {
    let value = fields.remove(key).and_then(|v| v.first().map(|v| v.to_string()));
    value.ok_or(format!("has no “{key}”"))
}

fn nothing_left(fields: BTreeMap<&str, Vec<&str>>) -> Result<(), String> {
    fields.keys().next().map_or(Ok(()), |k| Err(format!("has an unknown field “{k}”")))
}

/// Lines of a list, without the blank ones.
fn lines(body: &str) -> impl Iterator<Item = &str> {
    body.lines().map(str::trim).filter(|l| !l.is_empty())
}

/// `<id>: <title>`
fn heading(line: &str) -> Result<(String, String), String> {
    let (id, title) = line.split_once(": ").ok_or(format!("“# {line}” should be “# id: Title”"))?;
    Ok((id.to_owned(), title.to_owned()))
}

/// The one line of text below a heading.
fn describe(about: &mut String, line: &str) -> Result<(), String> {
    if !about.is_empty() {
        return Err(format!("cannot read “{line}”"));
    }
    line.clone_into(about);
    Ok(())
}

fn module(id: &str, source: &str) -> Result<Module, String> {
    let (mut fields, body) = front_matter(source)?;
    let mut lessons = Vec::new();
    for line in lines(body) {
        let item = line.strip_prefix("- ").ok_or(format!("cannot read “{line}”"))?;
        lessons.push(match item.strip_prefix("planned: ") {
            Some(title) => Entry::Planned(title.to_owned()),
            None => Entry::Written(item.to_owned()),
        });
    }
    let mut helps = Vec::new();
    for line in fields.remove("helps").unwrap_or_default() {
        let (id, why) = line.split_once(": ").ok_or(format!("should say how “{line}” helps"))?;
        helps.push((id.to_owned(), why.to_owned()));
    }
    let module = Module {
        id: id.to_owned(),
        title: text(&mut fields, "title")?,
        about: text(&mut fields, "about")?,
        needs: list(fields.remove("needs")),
        helps,
        formerly: list(fields.remove("formerly")),
        lessons,
    };
    nothing_left(fields).map(|_| module)
}

fn subject(id: &str, source: &str) -> Result<Subject, String> {
    let (mut fields, body) = front_matter(source)?;
    let mut topics: Vec<Topic> = Vec::new();
    for line in lines(body) {
        if let Some(title) = line.strip_prefix("# ") {
            let (id, title) = heading(title)?;
            topics.push(Topic { id, title, ..Topic::default() });
            continue;
        }
        let topic = topics.last_mut().ok_or("has text before the first topic")?;
        if let Some(item) = line.strip_prefix("- ") {
            let also = item.strip_prefix("also: ");
            topic.modules.push(Listing { id: also.unwrap_or(item).to_owned(), home: also.is_none() });
        } else {
            describe(&mut topic.about, line)?;
        }
    }
    let subject = Subject {
        id: id.to_owned(),
        title: text(&mut fields, "title")?,
        about: text(&mut fields, "about")?,
        topics,
    };
    nothing_left(fields).map(|_| subject)
}

fn paths(source: &str) -> Result<Vec<Path>, String> {
    let mut paths: Vec<Path> = Vec::new();
    for line in lines(source) {
        if let Some(title) = line.strip_prefix("# ") {
            let (id, title) = heading(title)?;
            paths.push(Path { id, title, about: String::new(), modules: Vec::new() });
            continue;
        }
        let path = paths.last_mut().ok_or("has text before the first path")?;
        match line.strip_prefix("- ") {
            Some(id) => path.modules.push(id.to_owned()),
            None => describe(&mut path.about, line)?,
        }
    }
    Ok(paths)
}

impl Catalog {
    fn find(&self, id: &str) -> Option<&Module> {
        self.modules.iter().find(|m| m.id == id)
    }

    /// Look up an id that comes from the catalog itself.
    pub fn module(&self, id: &str) -> &Module {
        self.find(id).unwrap_or_else(|| panic!("no module {id}"))
    }

    /// Look up an id from outside, such as a URL. Understands former ids.
    pub fn resolve(&self, id: &str) -> Option<&Module> {
        self.find(id).or_else(|| self.modules.iter().find(|m| m.formerly.iter().any(|f| f == id)))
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
        self.modules.iter().filter(|m| m.needs.iter().any(|n| n == id)).collect()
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
            if m.needs.iter().all(|n| *n != m.id) && self.foundations(&m.id).contains(m.id.as_str()) {
                errors.push(format!("{at}: needs itself, by way of {}", m.needs.join(" or ")));
            }
            for id in &known {
                let via = m.needs.iter().find(|n| n != id && self.foundations(n).contains(id.as_str()));
                if let Some(via) = via {
                    warnings.push(format!("{at}: “{id}” is redundant, since “{via}” needs it already"));
                }
            }
            for old in &m.formerly {
                let taken = self.modules.iter().any(|o| o.id == *old || o.id != m.id && o.formerly.contains(old));
                if taken {
                    errors.push(format!("{at}: the former id “{old}” is in use"));
                }
            }
            let homes = self.subjects.iter().flat_map(Subject::modules).filter(|l| l.home && l.id == m.id);
            match homes.count() {
                0 => errors.push(format!("{at}: isn't listed in any subject")),
                1 => {}
                _ => errors.push(format!("{at}: has several homes, use “also:” for all but one")),
            }
            for l in &m.lessons {
                if let Entry::Written(id) = l
                    && !files.iter().any(|(p, _)| *p == format!("modules/{}/{id}.md", m.id))
                {
                    errors.push(format!("{at}: there is no lesson “{id}”"));
                }
            }
        }

        for s in &self.subjects {
            for (i, t) in s.topics.iter().enumerate() {
                if s.topics[..i].iter().any(|o| o.id == t.id) {
                    errors.push(format!("subjects/{}.md: has the topic “{}” twice", s.id, t.id));
                }
            }
            let mut seen = BTreeSet::new();
            for l in s.modules() {
                if !exists(&l.id) {
                    errors.push(format!("subjects/{}.md: there is no module “{}”", s.id, l.id));
                } else if !seen.insert(&l.id) {
                    errors.push(format!("subjects/{}.md: lists “{}” twice", s.id, l.id));
                }
            }
        }

        for (i, p) in self.paths.iter().enumerate() {
            if self.paths[..i].iter().any(|o| o.id == p.id) {
                errors.push(format!("paths.md: has the path “{}” twice", p.id));
            }
            for (i, id) in p.modules.iter().enumerate() {
                match self.find(id) {
                    None => errors.push(format!("paths.md: there is no module “{id}”")),
                    Some(m) => errors.extend(
                        m.needs
                            .iter()
                            .filter(|n| !p.modules[..i].contains(n))
                            .map(|n| format!("paths.md: in “{}”, {id} should come after {n}", p.title)),
                    ),
                }
            }
        }

        for (path, text) in files {
            let ["modules", module, file] = path.split('/').collect::<Vec<_>>()[..] else { continue };
            let id = file.trim_end_matches(".md");
            if id == "module" {
                continue;
            }
            if !self.find(module).is_some_and(|m| m.lessons.contains(&Entry::Written(id.to_owned()))) {
                errors.push(format!("{path}: isn't listed in the module's module.md"));
            }
            for link in text.split("](lesson:").skip(1).filter_map(|l| l.split(')').next()) {
                if !files.iter().any(|(p, _)| *p == format!("modules/{link}.md")) {
                    errors.push(format!("{path}: links to “{link}”, which doesn't exist"));
                }
            }
            for link in text.split("](module:").skip(1).filter_map(|l| l.split(')').next()) {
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

impl Path {
    pub fn url(&self) -> String {
        format!("/path/{}", self.id)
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

    /// Modules as (id, extra front matter, body), all at home in one subject.
    fn problems(modules: &[(&str, &str, &str)], extra: &[(&str, &str)]) -> Problems {
        let mut files: Vec<(String, String)> = modules
            .iter()
            .map(|(id, head, body)| {
                (format!("modules/{id}/module.md"), format!("---\ntitle: T\nabout: A\n{head}---\n{body}"))
            })
            .collect();
        let ids: String = modules.iter().map(|m| format!("- {}\n", m.0)).collect();
        files.push(("subjects/s.md".into(), format!("---\ntitle: S\nabout: A\n---\n# t: Topic\nAbout\n{ids}")));
        files.extend(extra.iter().map(|(p, t)| (p.to_string(), t.to_string())));
        let files: Vec<_> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        read(&files).1
    }

    #[track_caller]
    fn error(modules: &[(&str, &str, &str)], extra: &[(&str, &str)], expected: &str) {
        let errors = problems(modules, extra).errors;
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    }

    #[test]
    fn accepts_good_content() {
        let p = problems(
            &[("a", "", ""), ("b", "needs: a\nhelps:\n  c: for fun\n", "- one\n- planned: Two"), ("c", "helps:\n  b: too\n", "")],
            &[("modules/b/one.md", "[x](lesson:b/one)"), ("paths.md", "# p: P\n- a\n- b\n")],
        );
        assert!(p.errors.is_empty() && p.warnings.is_empty(), "{:?} {:?}", p.errors, p.warnings);
    }

    #[test]
    fn finds_broken_dependencies() {
        error(&[("a", "needs: x\n", "")], &[], "no module “x”");
        error(&[("a", "helps:\n  x: why\n", "")], &[], "no module “x”");
        error(&[("a", "helps:\n  a\n", "")], &[], "should say how");
        error(&[("a", "needs: b\n", ""), ("b", "needs: c\n", ""), ("c", "needs: a\n", "")], &[], "needs itself");
        error(&[("a", "", ""), ("b", "needs: a\nhelps:\n  a: why\n", "")], &[], "twice");
    }

    #[test]
    fn finds_broken_structure() {
        error(&[("a", "", ""), ("b", "formerly: a\n", "")], &[], "former id “a” is in use");
        error(&[("a", "nedes: b\n", "")], &[], "unknown field “nedes”");
        error(&[("a", "", "- gone")], &[], "no lesson “gone”");
        error(&[("a", "", "")], &[("modules/a/stray.md", "")], "isn't listed in the module");
        error(&[("a", "", "")], &[("modules/b/module.md", "---\ntitle: T\nabout: A\n---\n")], "isn't listed in any subject");
        error(&[("a", "", "")], &[("subjects/t.md", "---\ntitle: S\nabout: A\n---\n# t: T\n- a\n")], "several homes");
        error(&[("a", "", "- one")], &[("modules/a/one.md", "[x](lesson:a/two)")], "links to “a/two”");
        error(&[("a", "", "- one")], &[("modules/a/one.md", "[x](module:b)")], "links to “b”");
        error(&[("a", "", "")], &[("subjects/t.md", "---\ntitle: S\nabout: A\n---\n# T\n")], "should be “# id: Title”");
        error(&[("a", "", "")], &[("subjects/t.md", "---\ntitle: S\nabout: A\n---\n# t: T\n# t: U\n")], "topic “t” twice");
        error(&[("a", "", "")], &[("paths.md", "# p: P\n# p: Q\n")], "path “p” twice");
        error(&[("a", "", ""), ("b", "needs: a\n", "")], &[("paths.md", "# p: P\n- b\n- a\n")], "b should come after a");
    }

    #[test]
    fn warns_about_redundant_dependencies() {
        let p = problems(&[("a", "", ""), ("b", "needs: a\n", ""), ("c", "needs: a, b\n", "")], &[]);
        assert!(p.errors.is_empty());
        assert_eq!(p.warnings.len(), 1);
        assert!(p.warnings[0].contains("“a” is redundant, since “b” needs it"));
    }

    #[test]
    fn former_ids_still_resolve() {
        let source = "---\ntitle: T\nabout: A\nformerly: cpu\n---\n";
        let (catalog, _) = read(&[("modules/processor/module.md", source)]);
        assert_eq!(catalog.resolve("cpu").unwrap().id, "processor");
    }
}
