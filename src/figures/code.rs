//! A listing that stays put while the text walks through it.

use leptos::prelude::*;

use crate::content::{Language, State};

const KEYWORDS: &[&str] = &[
    "bool", "char", "const", "else", "for", "if", "int", "return", "sizeof", "static", "struct",
    "uint32_t", "uint64_t", "unsigned", "void", "while", "#define", "#include",
];

const SHELL_KEYWORDS: &[&str] = &[
    "do", "done", "elif", "else", "exit", "fi", "for", "if", "in", "then", "while",
];

/// Split a line into (class, text). Enough for listings, not a lexer.
fn tokens(language: Language, line: &str) -> Vec<(&'static str, String)> {
    let (keywords, comment) = match language {
        Language::C => (KEYWORDS, line.find("//")),
        // Only whole lines. Elsewhere, `#` can mean something else.
        Language::Shell => (SHELL_KEYWORDS, line.starts_with('#').then_some(0)),
    };
    let (code, comment) = line.split_at(comment.unwrap_or(line.len()));
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut Vec<_>| {
        if !word.is_empty() {
            let class = if keywords.contains(&word.as_str()) {
                "kw"
            } else if word.starts_with(|c: char| c.is_ascii_digit() || c == '$') {
                "num"
            } else {
                ""
            };
            out.push((class, std::mem::take(word)));
        }
    };
    for c in code.chars() {
        if c.is_alphanumeric() || matches!(c, '_' | '#' | '$') {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(("", c.to_string()));
        }
    }
    flush(&mut word, &mut out);
    if !comment.is_empty() {
        out.push(("com", comment.to_owned()));
    }
    out
}

#[component]
pub fn Code(
    language: Language,
    lines: &'static [String],
    state: Signal<State>,
    live: bool,
) -> impl IntoView {
    let marked = move |n: usize| state.with(|s| s.lines.is_some_and(|(a, b)| (a..=b).contains(&n)));
    // Within the text, show only the lines that the passage is about.
    let shown = lines
        .iter()
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .filter(|(n, _)| {
            live || state.with_untracked(|s| s.lines.is_none()) || untrack(|| marked(*n))
        })
        .collect::<Vec<_>>();
    // Excerpts from inside a function don't need its indentation.
    let indent = shown
        .iter()
        .filter(|(_, l)| !l.is_empty())
        .map(|(_, l)| l.len() - l.trim_start().len())
        .min();
    let indent = indent.unwrap_or(0);
    view! {
        <div class="listing" class:focus=move || live && state.with(|s| s.lines.is_some())>
            <pre><code>{shown.into_iter().map(|(n, line)| view! {
                <span class="line" class:on=move || marked(n)>
                    <span class="n" aria-hidden="true">{n}</span>
                    {tokens(language, line.get(indent..).unwrap_or("")).into_iter().map(|(class, text)| view! { <span class=class>{text}</span> }).collect_view()}
                    "\n"
                </span>
            }).collect_view()}</code></pre>
            // Has a fixed height, so leave it out where no lesson needs it.
            {(language == Language::C).then(|| view! { <dl class="watch">
                {move || state.with(|s| s.watch.iter().map(|w| {
                    let (name, value) = w.split_once(" = ").unwrap_or((w, ""));
                    view! { <div><dt>{name.to_owned()}</dt><dd>{value.to_owned()}</dd></div> }
                }).collect_view())}
            </dl> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_keep_the_text() {
        let line = "    if (!(entry & 0x1)) // why";
        let tokens = tokens(Language::C, line);
        assert_eq!(
            tokens.iter().map(|t| t.1.as_str()).collect::<String>(),
            line
        );
        assert!(tokens.contains(&("kw", "if".into())));
        assert!(tokens.contains(&("num", "0x1".into())));
        assert_eq!(tokens.last().unwrap(), &("com", "// why".into()));
    }

    #[test]
    fn shell_variables_are_not_comments() {
        assert_eq!(
            tokens(Language::Shell, "#!/bin/sh"),
            [("com", "#!/bin/sh".into())]
        );
        assert!(tokens(Language::Shell, "if [ $# -lt 1 ]").contains(&("num", "$#".into())));
    }
}
