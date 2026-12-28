//! Which language the site is shown in.
//!
//! Every path starts with it, such as `/en` or `/de/mathematics`, so that one
//! address always shows the same page. It is fixed when the page is loaded, so
//! nothing else has to react to it.
//!
//! Only `/` has no language, and leads to the reader's own. That choice is
//! stored in the browser for now, and later belongs in the reader's profile.

use std::{fmt::Display, sync::LazyLock};

use leptos::prelude::*;

use crate::progress::storage;

const KEY: &str = "courses.language";

pub struct Language {
    pub code: &'static str,
    name: &'static str,
    /// Lines of `English = translation`, for everything outside the lessons.
    texts: &'static str,
}

/// The original comes first.
static LANGUAGES: [Language; 2] = [
    Language {
        code: "en",
        name: "English",
        texts: "",
    },
    Language {
        code: "de",
        name: "Deutsch",
        texts: include_str!("../../content/interface.de.txt"),
    },
];

fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

/// Split `/de/mathematics` into its language and `/mathematics`.
fn split(path: &str) -> Option<(&'static Language, &str)> {
    let path = path.strip_prefix('/')?;
    let end = path.find('/').unwrap_or(path.len());
    Some((find(&path[..end])?, &path[end..]))
}

fn path() -> String {
    window().location().pathname().unwrap_or_default()
}

/// What the reader chose, or else the first language of the browser we have.
fn preferred() -> &'static Language {
    let chosen = storage()
        .and_then(|s| s.get_item(KEY).ok().flatten())
        .and_then(|code| find(&code));
    let browser = || {
        window()
            .navigator()
            .languages()
            .iter()
            .filter_map(|l| l.as_string())
            .find_map(|l| find(l.split('-').next()?))
    };
    chosen.or_else(browser).unwrap_or(&LANGUAGES[0])
}

/// The language of the path. Broken paths without one still need some texts.
pub static LANGUAGE: LazyLock<&Language> = LazyLock::new(|| {
    if cfg!(not(target_arch = "wasm32")) {
        return &LANGUAGES[0]; // unit tests
    }
    split(&path()).map_or_else(preferred, |(language, _)| language)
});

/// Path of the start page in the current language.
pub fn root() -> String {
    format!("/{}", LANGUAGE.code)
}

/// Lead from `/` to the start page in the reader's language.
pub fn enter() {
    if path() == "/"
        && let Ok(history) = window().history()
    {
        let _ = history.replace_state_with_url(&"".into(), "", Some(&root()));
    }
}

fn lookup(texts: &'static str, english: &str) -> Option<&'static str> {
    texts
        .lines()
        .filter_map(|l| l.split_once(" = "))
        .find(|(e, _)| *e == english)
        .map(|(_, t)| t)
}

/// Translate a text of the interface.
pub fn t(english: &'static str) -> &'static str {
    lookup(LANGUAGE.texts, english).unwrap_or(english)
}

/// Translate a text and fill in each `{}`, in order.
pub fn tf(english: &'static str, values: &[&dyn Display]) -> String {
    values.iter().fold(t(english).to_owned(), |text, v| {
        text.replacen("{}", &v.to_string(), 1)
    })
}

/// Lets assistive technology and the browser know the language.
pub fn announce() {
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("lang", LANGUAGE.code);
    }
}

#[component]
pub fn LanguageChoice() -> impl IntoView {
    let choose = |e| {
        let code = event_target_value(&e);
        if let Some(storage) = storage() {
            let _ = storage.set_item(KEY, &code);
        }
        // The same page, loaded again.
        let path = path();
        let rest = split(&path).map_or("", |(_, rest)| rest);
        let _ = window().location().set_href(&format!("/{code}{rest}"));
    };
    view! {
        <select class="language" aria-label=t("Language") on:change=choose>
            {LANGUAGES.iter().map(|l| view! {
                <option value=l.code selected=l.code == LANGUAGE.code>{l.name}</option>
            }).collect_view()}
        </select>
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, fs, path::Path};

    use super::*;

    /// All literals passed to `t` and `tf`.
    fn used(dir: &Path, out: &mut BTreeSet<String>) {
        for path in fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if path.is_dir() {
                used(&path, out);
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            for call in ["t(\"", "tf(\""] {
                for (i, _) in source.match_indices(call) {
                    if !source[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        let rest = &source[i + call.len()..];
                        out.insert(rest[..rest.find('"').unwrap()].to_owned());
                    }
                }
            }
        }
    }

    #[test]
    fn interface_is_translated() {
        let mut texts = BTreeSet::new();
        used(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut texts,
        );
        texts.remove(""); // from this test
        texts.retain(|t| t != ", ");
        for l in &LANGUAGES[1..] {
            for text in &texts {
                let translated = lookup(l.texts, text)
                    .unwrap_or_else(|| panic!("{}: “{text}” is missing", l.code));
                assert_eq!(
                    text.matches("{}").count(),
                    translated.matches("{}").count(),
                    "{text}"
                );
            }
            for (english, _) in l.texts.lines().map(|l| l.split_once(" = ").expect(l)) {
                assert!(
                    texts.contains(english),
                    "{}: “{english}” isn't used",
                    l.code
                );
            }
        }
    }

    #[test]
    fn paths_start_with_a_language() {
        let parts = |path| split(path).map(|(l, rest)| (l.code, rest));
        assert_eq!(parts("/de/a/b"), Some(("de", "/a/b")));
        assert_eq!(parts("/en"), Some(("en", "")));
        for path in ["/", "/a/b", "/xx/a", "/entropy"] {
            assert!(parts(path).is_none(), "{path}");
        }
    }

    #[test]
    fn languages_match_the_catalog() {
        let codes: Vec<_> = LANGUAGES[1..].iter().map(|l| l.code).collect();
        assert_eq!(codes, common::catalog::TRANSLATIONS);
        assert_eq!(LANGUAGES[0].code, common::catalog::ORIGINAL);
    }
}
