//! Reads lessons, which only the server does. They are Markdown files with two
//! additions:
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
//! The build script has read the settings at the top of all files already, see
//! `catalog.rs`.
//!
//! In practical lessons, quotes (`> `) are what the reader should do.

use std::{collections::BTreeMap, sync::LazyLock};

use common::catalog::{self, Module, Written};

use crate::{
    content::{
        Answer, Command, Figure, Kind, Language, Lesson, Passage, Question, State, catalog,
        markdown,
    },
    language::language,
};

/// The files of all lessons by path, read and checked by the build script.
static FILES: LazyLock<BTreeMap<String, catalog::Lesson>> = LazyLock::new(|| {
    let json = include_str!(concat!(env!("OUT_DIR"), "/lessons.json"));
    serde_json::from_str(json).expect("written by the build script")
});

/// All written lessons in the language of the page.
fn lessons() -> &'static [Lesson] {
    let language = language();
    let written = |m| Module::written(m).map(move |l| translated(m, l, language.code));
    language
        .lessons
        .get_or_init(|| catalog().modules.iter().flat_map(written).collect())
}

fn translated(module: &Module, lesson: &Written, language: &str) -> Lesson {
    let file = |name: String| FILES.get(&format!("{}/{name}.md", module.dir()));
    let original = file(lesson.id.clone()).expect("checked by the build");
    let original = parse(lesson, catalog::ORIGINAL, original, None);
    match file(format!("{}.{language}", lesson.id)) {
        Some(file) => parse(lesson, language, file, Some(&original)),
        None => original,
    }
}

/// Find a lesson by its key, such as `cs-shell/pipes`.
pub fn lesson(key: &str) -> Option<&'static Lesson> {
    lessons().iter().find(|l| l.key == key)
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
    lesson: &Written,
    language: &str,
    file: &catalog::Lesson,
    original: Option<&Lesson>,
) -> Lesson {
    let catalog::Lesson { settings, body } = file;
    let settings = settings.clone();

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
        key: lesson.key.clone(),
        language: language.to_owned(),
        license: settings
            .license
            .or(original.map(|o| o.license.clone()))
            .expect("license"),
        license_url: settings
            .license_url
            .or(original.map(|o| o.license_url.clone()))
            .expect("license_url"),
        source: match original.and_then(|o| o.source.clone()) {
            Some((name, url, changes)) => Some((name, url, settings.changes.unwrap_or(changes))),
            None => settings.source.map(|name| {
                (
                    name,
                    settings.source_url.expect("source_url"),
                    settings.changes.expect("changes"),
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
                let (module, id) = original.key.split_once('/').unwrap();
                let module = catalog().module(module);
                let new = translated(module, module.lesson(id).unwrap(), language);
                let key = format!("{} ({language})", original.key);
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
}
