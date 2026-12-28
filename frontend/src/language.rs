//! Which language the site is shown in.
//!
//! It is fixed when the page is loaded, so nothing else has to react to it.
//! Links don't contain it: everyone sees them in their own language. The choice
//! is stored in the browser for now, and later belongs in the reader's profile.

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

/// What the reader chose, or else the first language of the browser we have.
pub static LANGUAGE: LazyLock<&Language> = LazyLock::new(|| {
    if cfg!(not(target_arch = "wasm32")) {
        return &LANGUAGES[0]; // unit tests
    }
    let find = |code: String| {
        LANGUAGES
            .iter()
            .find(|l| code.split('-').next() == Some(l.code))
    };
    let chosen = storage()
        .and_then(|s| s.get_item(KEY).ok().flatten())
        .and_then(find);
    let preferred = || {
        window()
            .navigator()
            .languages()
            .iter()
            .filter_map(|l| l.as_string())
            .find_map(find)
    };
    chosen.or_else(preferred).unwrap_or(&LANGUAGES[0])
});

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
        if let Some(storage) = storage() {
            let _ = storage.set_item(KEY, &event_target_value(&e));
        }
        let _ = window().location().reload();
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
    fn languages_match_the_catalog() {
        let codes: Vec<_> = LANGUAGES[1..].iter().map(|l| l.code).collect();
        assert_eq!(codes, common::catalog::TRANSLATIONS);
    }
}
