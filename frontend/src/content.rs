//! Lessons are Markdown files with two additions:
//!
//! - `::: figure <id>` … `:::` declares a figure: a code block, a table, or
//!   a `widget:` implemented in Rust. A `console` code block is a terminal, in
//!   which each command (after `$ `) is a step.
//! - `::: show <id> step=1-3 lines=8-9 watch="a = 1; b = 2"` starts a passage.
//!   Everything up to the next `show` is accompanied by that figure.
//! - `::: quiz` … `:::` is a question. It has either an `answer:` or a list of
//!   options (`- [ ]` and one `- [x]`), a `hint:` for wrong answers, a `why:`
//!   for right ones, and the heading to go back to in `see:`.
//!
//! Links use the ids of modules: `[text](lesson:cs-shell/pipes)`,
//! `[text](module:cs-shell)`, and `[text](file:cs-shell/server.log)` for a
//! download from the `files` folder of that module.
//!
//! A translation, such as `pipes.de.md`, has the same figures, passages and
//! questions in the same order. Anything it leaves out is taken from the
//! original: usually all code, terminals and widgets, and the licence.
//!
//! In practical lessons, quotes (`> `) are what the reader should do.

use common::catalog::{self, Catalog, Entry, Module};
use pulldown_cmark::{Options, Parser, html};

use crate::language::language;

/// All files in `content`, as (path, text). The build script has checked them.
static FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/content.rs"));

/// The catalog in the language of the page.
pub fn catalog() -> &'static Catalog {
    let language = language();
    language.catalog.get_or_init(|| {
        let (mut catalog, _) = catalog::read(FILES);
        catalog.translate(FILES, language.code);
        catalog
    })
}

/// All written lessons in the language of the page.
fn lessons() -> &'static [Lesson] {
    let language = language();
    let written = |m: &'static Module| {
        m.lessons.iter().filter_map(move |l| match l {
            Entry::Written(id) => Some(translated(m, id, language.code)),
            Entry::Planned(_) => None,
        })
    };
    language
        .lessons
        .get_or_init(|| catalog().modules.iter().flat_map(written).collect())
}

fn translated(module: &'static Module, id: &'static str, language: &'static str) -> Lesson {
    let file = |name: String| {
        let path = format!("{}/{name}.md", module.dir());
        FILES
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, text)| *text)
    };
    let source = file(id.to_owned()).expect("checked by the build");
    let original = parse(&module.id, id, source, None);
    match file(format!("{id}.{language}")) {
        Some(source) => Lesson {
            language,
            ..parse(&module.id, id, source, Some(&original))
        },
        None => original,
    }
}

pub fn lesson(module: &str, id: &str) -> Option<&'static Lesson> {
    lessons().iter().find(|l| l.module == module && l.id == id)
}

/// The current path of a module or lesson, for links that have to last.
/// Understands former ids.
pub fn permalink(module: &str, name: Option<&str>) -> Option<String> {
    let module = catalog().resolve(module)?;
    match name {
        None => Some(module.url.clone()),
        Some(name) => lesson(&module.id, name).map(Lesson::url),
    }
}

/// The lessons of a module that can be read, in order.
pub fn written(module: &Module) -> impl Iterator<Item = &'static Lesson> {
    module.lessons.iter().filter_map(|l| match l {
        Entry::Written(id) => lesson(&module.id, id),
        Entry::Planned(_) => None,
    })
}

pub struct Lesson {
    /// Id of its module.
    pub module: &'static str,
    pub id: &'static str,
    /// The original if there is no translation.
    pub language: &'static str,
    pub title: String,
    pub license: String,
    pub license_url: String,
    /// Name and link of the work this is adapted from, and what we changed.
    pub source: Option<(String, String, String)>,
    pub figures: Vec<Figure>,
    pub passages: Vec<Passage>,
    pub quiz: Vec<Question>,
}

impl Lesson {
    /// Identifies the lesson in saved progress.
    pub fn key(&self) -> String {
        format!("{}/{}", self.module, self.id)
    }

    pub fn url(&self) -> String {
        lesson_url(self.module, self.id)
    }
}

pub struct Question {
    pub text: String,
    pub answer: Answer,
    pub hint: String,
    pub why: String,
    /// Passage that explains it.
    pub see: usize,
}

pub enum Answer {
    Text(String),
    Choice { options: Vec<String>, right: usize },
}

pub struct Figure {
    pub id: String,
    pub caption: String,
    pub kind: Kind,
}

#[derive(Clone)]
pub enum Kind {
    Code(Language, Vec<String>),
    Table(String),
    Terminal(Vec<Command>),
    Widget(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Language {
    C,
    Shell,
}

/// A command in a terminal, and the lines it prints.
#[derive(Clone)]
pub struct Command {
    pub input: String,
    pub output: Vec<String>,
}

pub struct Passage {
    pub html: String,
    /// Index into [`Lesson::figures`].
    pub figure: usize,
    pub state: State,
}

/// What a figure should show for a passage.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// Play from this step…
    pub from: usize,
    /// …to this one.
    pub to: usize,
    /// Highlighted lines of code, counted from 1.
    pub lines: Option<(usize, usize)>,
    /// Values to show below the code.
    pub watch: Vec<String>,
}

fn lesson_url(module: &str, lesson: &str) -> String {
    format!("{}/{lesson}", catalog().module(module).url)
}

/// Replace each `](kind:target)` with a link to `url(target)`.
fn link(text: &str, kind: &str, url: impl Fn(&str) -> String) -> String {
    let start = format!("]({kind}:");
    let mut parts = text.split(&start);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (target, rest) = part.split_once(')').expect("closed link");
        out.push_str(&format!("]({}){rest}", url(target)));
    }
    out
}

/// Point `lesson:`, `module:` and `file:` links to the right place.
fn links(text: &str) -> String {
    let text = link(text, "lesson", |target| {
        let (module, lesson) = target.split_once('/').expect("module/lesson");
        lesson_url(module, lesson)
    });
    let text = link(&text, "module", |id| catalog().module(id).url.clone());
    link(&text, "file", |file| format!("/files/{file}"))
}

pub fn markdown(text: &str) -> String {
    let text = links(text);
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(&text, Options::ENABLE_TABLES));
    // Without `download`, the router would look for a page.
    superscript(&out.replace("<a href=\"/files/", "<a download href=\"/files/"))
}

/// `2^12` becomes 2¹² in text. Lessons need it often and Markdown lacks it.
fn superscript(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(i) = rest.find('^') {
        let digits = rest[i + 1..].bytes().take_while(u8::is_ascii_digit).count();
        out.push_str(&rest[..i]);
        if digits == 0 {
            out.push('^');
        } else {
            out.push_str(&format!("<sup>{}</sup>", &rest[i + 1..i + 1 + digits]));
        }
        rest = &rest[i + 1 + digits..];
    }
    out + rest
}

fn range(s: &str) -> (usize, usize) {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    (a.parse().expect("range"), b.parse().expect("range"))
}

fn state(mut args: &str) -> State {
    let mut state = State::default();
    if let Some((before, after)) = args.split_once("watch=\"") {
        let values = after.trim_end().trim_end_matches('"');
        state.watch = values.split("; ").map(str::to_owned).collect();
        args = before;
    }
    for arg in args.split_whitespace() {
        match arg.split_once('=') {
            Some(("step", v)) => (state.from, state.to) = range(v),
            Some(("lines", v)) => state.lines = Some(range(v)),
            _ => panic!("unknown argument {arg}"),
        }
    }
    state
}

fn session<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Command> {
    let mut commands: Vec<Command> = Vec::new();
    for line in lines {
        if let Some(input) = line.strip_prefix("$ ") {
            commands.push(Command {
                input: input.to_owned(),
                output: Vec::new(),
            });
        } else {
            commands
                .last_mut()
                .expect("a command first")
                .output
                .push(line.to_owned());
        }
    }
    commands
}

fn figure(id: &str, body: &str, original: Option<&Lesson>) -> Figure {
    let field = |name: &str| {
        body.lines()
            .find_map(|l| l.strip_prefix(name))
            .map(|v| v.trim().to_owned())
    };
    let kind = if let Some(widget) = field("widget:") {
        Kind::Widget(widget)
    } else if body.contains("```") {
        let code = body.split("```").nth(1).expect("code block");
        let mut lines = code.lines();
        let language = lines.next().expect("language");
        let mut code = |language| Kind::Code(language, lines.by_ref().map(str::to_owned).collect());
        match language {
            "c" => code(Language::C),
            "bash" => code(Language::Shell),
            "console" => Kind::Terminal(session(lines)),
            _ => panic!("unknown language {language}"),
        }
    } else if let Some(original) = original.filter(|_| !body.contains("\n|")) {
        let figure = original.figures.iter().find(|f| f.id == id);
        figure
            .unwrap_or_else(|| panic!("no figure {id} in the original"))
            .kind
            .clone()
    } else {
        let table: String = body
            .lines()
            .filter(|l| l.starts_with('|'))
            .map(|l| format!("{l}\n"))
            .collect();
        Kind::Table(markdown(&table))
    };
    Figure {
        id: id.to_owned(),
        caption: field("caption:").expect("caption"),
        kind,
    }
}

/// Markdown without the surrounding paragraph.
fn inline(text: &str) -> String {
    markdown(text)
        .trim()
        .trim_start_matches("<p>")
        .trim_end_matches("</p>")
        .to_owned()
}

fn question(body: &str, passages: &[(Passage, String)]) -> Question {
    let field = |name: &str| {
        body.lines()
            .find_map(|l| l.strip_prefix(name))
            .map(str::trim)
    };
    let options: Vec<_> = body
        .lines()
        .filter_map(|l| {
            let wrong = l.strip_prefix("- [ ] ").map(|t| (false, t));
            wrong.or_else(|| l.strip_prefix("- [x] ").map(|t| (true, t)))
        })
        .collect();
    let answer = match field("answer:") {
        Some(text) => Answer::Text(text.to_owned()),
        None => {
            assert_eq!(
                options.iter().filter(|o| o.0).count(),
                1,
                "one right option: {body}"
            );
            Answer::Choice {
                right: options.iter().position(|o| o.0).unwrap(),
                options: options.iter().map(|o| inline(o.1)).collect(),
            }
        }
    };
    let see = field("see:").expect("see");
    let heading = format!("## {see}\n");
    Question {
        text: markdown(body.lines().next().expect("question")),
        answer,
        hint: inline(field("hint:").expect("hint")),
        why: inline(field("why:").expect("why")),
        see: passages
            .iter()
            .position(|(_, text)| text.contains(&heading))
            .unwrap_or_else(|| panic!("no heading {see}")),
    }
}

fn parse(
    module: &'static str,
    id: &'static str,
    source: &str,
    original: Option<&Lesson>,
) -> Lesson {
    let (_, rest) = source.split_once("---\n").expect("front matter");
    let (meta, body) = rest.split_once("\n---\n").expect("front matter end");
    let meta = |key: &str| {
        meta.lines()
            .filter_map(|l| l.split_once(": "))
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_owned())
    };

    let mut figures: Vec<Figure> = Vec::new();
    let mut passages: Vec<(Passage, String)> = Vec::new();
    let mut quiz = Vec::new();
    let mut lines = body.lines();
    while let Some(line) = lines.next() {
        if let Some(id) = line.strip_prefix("::: figure ") {
            let body: Vec<_> = lines.by_ref().take_while(|l| *l != ":::").collect();
            figures.push(figure(id.trim(), &body.join("\n"), original));
        } else if let Some(show) = line.strip_prefix("::: show ") {
            let (id, args) = show.split_once(' ').unwrap_or((show, ""));
            let figure = figures.iter().position(|f| f.id == id);
            let figure = figure.unwrap_or_else(|| panic!("no figure named {id}"));
            passages.push((
                Passage {
                    html: String::new(),
                    figure,
                    state: state(args),
                },
                String::new(),
            ));
        } else if line == "::: quiz" {
            let body: Vec<_> = lines.by_ref().take_while(|l| *l != ":::").collect();
            quiz.push(question(&body.join("\n"), &passages));
        } else if let Some((_, text)) = passages.last_mut() {
            text.push_str(line);
            text.push('\n');
        } else {
            assert!(line.is_empty(), "text before the first show: {line}");
        }
    }

    Lesson {
        module,
        id,
        language: "en",
        title: meta("title").expect("title"),
        license: meta("license")
            .or(original.map(|o| o.license.clone()))
            .expect("license"),
        license_url: meta("license_url")
            .or(original.map(|o| o.license_url.clone()))
            .expect("license_url"),
        source: match original.and_then(|o| o.source.clone()) {
            Some((name, url, changes)) => Some((name, url, meta("changes").unwrap_or(changes))),
            None => meta("source").map(|name| {
                (
                    name,
                    meta("source_url").expect("source_url"),
                    meta("changes").expect("changes"),
                )
            }),
        },
        figures,
        passages: passages
            .into_iter()
            .map(|(p, text)| Passage {
                html: markdown(&text),
                ..p
            })
            .collect(),
        quiz,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figures::last_step;

    #[test]
    fn cues_fit_their_figures() {
        for lesson in lessons().iter() {
            for p in &lesson.passages {
                let f = &lesson.figures[p.figure];
                match &f.kind {
                    Kind::Code(_, code) => {
                        let (a, b) = p.state.lines.unwrap_or((1, code.len()));
                        assert!(1 <= a && a <= b && b <= code.len(), "{}: {a}-{b}", f.id);
                    }
                    Kind::Widget(w) => assert!(
                        p.state.from <= p.state.to && p.state.to <= last_step(w),
                        "{}: step {}",
                        f.id,
                        p.state.to
                    ),
                    Kind::Terminal(commands) => assert!(
                        p.state.from <= p.state.to && (1..=commands.len()).contains(&p.state.to),
                        "{}: step {}",
                        f.id,
                        p.state.to
                    ),
                    Kind::Table(html) => assert!(html.contains("<table>")),
                }
            }
        }
    }

    #[test]
    fn translations_match_their_originals() {
        for original in lessons().iter() {
            for language in catalog::TRANSLATIONS {
                let new = translated(catalog().module(original.module), original.id, language);
                let key = format!("{} ({language})", original.key());
                let ids = |l: &Lesson| l.figures.iter().map(|f| f.id.clone()).collect::<Vec<_>>();
                assert_eq!(ids(original), ids(&new), "{key}");
                let shows = |l: &Lesson| {
                    l.passages
                        .iter()
                        .map(|p| (p.figure, p.state.clone()))
                        .collect::<Vec<_>>()
                };
                assert_eq!(shows(original), shows(&new), "{key}");
                let answers = |l: &Lesson| {
                    l.quiz
                        .iter()
                        .map(|q| match &q.answer {
                            Answer::Text(a) => (q.see, a.clone(), 0),
                            Answer::Choice { options, right } => {
                                (q.see, right.to_string(), options.len())
                            }
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(answers(original), answers(&new), "{key}");
            }
        }
    }

    #[test]
    fn every_figure_is_shown() {
        for lesson in lessons().iter() {
            for (i, f) in lesson.figures.iter().enumerate() {
                assert!(
                    lesson.passages.iter().any(|p| p.figure == i),
                    "{} is unused",
                    f.id
                );
            }
        }
    }

    #[test]
    fn links_point_to_pages() {
        assert_eq!(
            links(
                "a [b](lesson:cs-shell/pipes) [c](module:math-logic) [d](file:cs-shell/e) [f](https://g)"
            ),
            "a [b](/en/computer-science/programming/shell/pipes) [c](/en/mathematics/logic/logic) [d](/files/cs-shell/e) [f](https://g)"
        );
    }

    #[test]
    fn powers_become_superscript() {
        assert_eq!(superscript("2^12 a^b"), "2<sup>12</sup> a^b");
    }
}
