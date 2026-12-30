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
//!   for right ones, and the heading to go back to in `see:`. With an id in
//!   `card:`, it is also a card, which readers see again in their reviews.
//! - `::: card` … `:::` is a question that only appears in reviews. It has the
//!   same parts, but no `hint:`.
//!
//! The id of a card never changes, because answers are saved with it, also when
//! the card is reworded or moves to another lesson. A card that asks something
//! else needs a new id.
//!
//! An exam, `exam.md`, only has questions. They have no `hint:`, and `see:` is the
//! name of a lesson in the same module.
//!
//! Links use the ids of modules: `[text](lesson:cs-base-shell/pipes)`,
//! `[text](module:cs-base-shell)`, and `[text](file:cs-base-shell/server.log)` for a
//! download from the `files` folder of that module. `[text](concept:pipe)` leads to a
//! concept, and shows a short version of it in a box.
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

use common::catalog::{self, EXAM, Module, Written};
use pulldown_cmark::{Options, Parser, html};

use crate::{
    assemble::catalog,
    content::{Answer, Command, Figure, Kind, Language, Lesson, Passage, Question, State},
    language::language,
};

/// The files of all lessons by path, read and checked by the build script.
static FILES: LazyLock<BTreeMap<String, catalog::Lesson>> = LazyLock::new(|| {
    let json = include_str!(concat!(env!("OUT_DIR"), "/lessons.json"));
    serde_json::from_str(json).expect("written by the build script")
});

/// Read a lesson in the language of the request.
pub fn lesson(module: &Module, lesson: &Written) -> Lesson {
    translated(module, lesson, language().code)
}

fn translated(module: &Module, lesson: &Written, language: &str) -> Lesson {
    let file = |name: String| FILES.get(&format!("{}/{name}.md", module.dir()));
    let original = file(lesson.id.clone()).expect("checked by the build");
    let original = parse(module, lesson, catalog::ORIGINAL, original, None);
    match file(format!("{}.{language}", lesson.id)) {
        Some(file) => parse(module, lesson, language, file, Some(&original)),
        None => original,
    }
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

/// Point `lesson:`, `module:`, `concept:` and `file:` links to the right place.
fn links(text: &str) -> String {
    let text = link(text, "lesson", |target| {
        let (module, lesson) = target.split_once('/').expect("module/lesson");
        let lesson = catalog().module(module).lesson(lesson);
        lesson.expect("checked by the build").url.clone()
    });
    let text = link(&text, "module", |id| catalog().module(id).url.clone());
    let text = link(&text, "concept", |id| {
        let concept = catalog().concepts.get(id);
        concept.expect("checked by the build").url.clone()
    });
    link(&text, "file", |file| format!("/files/{file}"))
}

pub fn markdown(text: &str) -> String {
    let text = links(text);
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(&text, Options::ENABLE_TABLES));
    // Without `download`, the router would look for a page.
    superscript(&out.replace("<a href=\"/files/", "<a download href=\"/files/"))
}

/// HTML with only the text of its links, for where nobody can follow them, and
/// without the paragraph around it.
pub fn without_links(html: &str) -> String {
    let mut parts = html.split("<a ");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out += part.split_once('>').map_or(part, |(_, text)| text);
    }
    let text = out.replace("</a>", "");
    let text = text.trim();
    let text = text.strip_prefix("<p>").unwrap_or(text);
    text.strip_suffix("</p>").unwrap_or(text).to_owned()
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

/// `find` looks up what it says at `see:`.
fn question(body: &str, find: impl Fn(&str) -> Option<usize>) -> Question {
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
    Question {
        text: markdown(body.lines().next().expect("question")),
        answer,
        hint: inline(field("hint:").unwrap_or_default()),
        why: inline(field("why:").expect("why")),
        see: find(see).unwrap_or_else(|| panic!("there is no “{see}”")),
        card: field("card:").map(str::to_owned),
    }
}

fn parse(
    module: &Module,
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
    let mut cards = Vec::new();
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
        } else if let "::: quiz" | "::: card" = line {
            let is_card = line == "::: card";
            let body: Vec<_> = lines.by_ref().take_while(|l| *l != ":::").collect();
            let body = body.join("\n");
            let mut question = if lesson.id == EXAM {
                question(&body, |see| module.written().position(|l| l.id == see))
            } else {
                let question = question(&body, |see| {
                    let heading = format!("## {see}\n");
                    passages.iter().position(|(_, t)| t.contains(&heading))
                });
                assert_eq!(question.hint.is_empty(), is_card, "hint: {body}");
                question
            };
            let (list, same) = if is_card {
                (&mut cards, original.map(|o| &o.cards))
            } else {
                (&mut quiz, original.map(|o| &o.quiz))
            };
            if let Some(same) = same {
                let same = same.get(list.len());
                question.card = same.and_then(|q| q.card.clone());
            }
            list.push(question);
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
        cards,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figures::last_step;

    fn lessons() -> Vec<Lesson> {
        let read = |m: &'static Module| m.written().chain(&m.exam).map(|l| lesson(m, l));
        catalog().modules.values().flat_map(read).collect()
    }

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
                let found = module.written().chain(&module.exam).find(|l| l.id == id);
                let new = translated(module, found.unwrap(), language);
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
                        .chain(&l.cards)
                        .map(|q| match &q.answer {
                            Answer::Text(a) => (q.see, a.clone(), 0),
                            Answer::Choice { options, right } => {
                                (q.see, right.to_string(), options.len())
                            }
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(answers(original), answers(&new), "{key}");
                let cards =
                    |l: &Lesson| -> Vec<_> { l.all_cards().map(|(id, _)| id.to_owned()).collect() };
                assert_eq!(cards(original), cards(&new), "{key}");
            }
        }
    }

    #[test]
    fn exams_have_enough_questions() {
        for exam in lessons().iter().filter(|l| l.key.ends_with("/exam")) {
            assert!(exam.passages.is_empty() && exam.figures.is_empty());
            // So that the next attempt has some that are new.
            assert!(
                exam.quiz.len() > crate::exam::QUESTIONS as usize,
                "{}",
                exam.key
            );
            assert!(exam.quiz.iter().all(|q| q.hint.is_empty()), "{}", exam.key);
        }
    }

    #[test]
    fn lessons_have_cards() {
        let all = lessons();
        let pipes = all.iter().find(|l| l.key == "cs-base-shell/pipes").unwrap();
        let ids: Vec<_> = pipes.all_cards().map(|(id, _)| id).collect();
        // One from the quiz, and one that only appears in reviews
        assert!(ids.contains(&"shell-redirect-order") && ids.contains(&"shell-wc"));
        // The lesson doesn't give away what it doesn't show.
        let sent = serde_json::to_string(pipes).unwrap();
        assert!(!sent.contains("shell-") && !sent.contains(&pipes.cards[0].text));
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
                "a [b](lesson:cs-base-shell/pipes) [c](module:math-logic) [d](file:cs-base-shell/e) [e](concept:pipe) [f](https://g)"
            ),
            "a [b](/en/computer-science/foundations/shell/pipes) [c](/en/mathematics/logic/logic) [d](/files/cs-base-shell/e) [e](/en/computer-science/concepts/pipe) [f](https://g)"
        );
    }

    #[test]
    fn links_can_be_removed() {
        assert_eq!(
            without_links("<p>a <a href=\"/x\"><code>b</code></a>, <a href=\"/y\">c</a></p>\n"),
            "a <code>b</code>, c"
        );
    }

    #[test]
    fn powers_become_superscript() {
        assert_eq!(superscript("2^12 a^b"), "2<sup>12</sup> a^b");
    }
}
