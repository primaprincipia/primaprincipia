//! Which language the site is shown in.
//!
//! Every path starts with it, such as `/en` or `/de/mathematics`, so that one
//! address always shows the same page. The server renders all languages at
//! once, so there it depends on the request. In the browser it is fixed when the
//! page is loaded, and nothing else has to react to it.
//!
//! Only `/` has no language, and the server leads from there to the reader's
//! own. A cookie remembers that choice, and so does the account of readers who
//! have one. Logging in brings it to the next browser.

use std::fmt::Display;
#[cfg(feature = "ssr")]
use std::{collections::BTreeMap, sync::OnceLock};

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::account::Account;
#[cfg(feature = "ssr")]
use crate::content::Page;

/// Cookie with the language that the reader chose.
pub const COOKIE: &str = "language";

pub struct Language {
    pub code: &'static str,
    name: &'static str,
    /// Lines of `English = translation`, for everything outside the lessons.
    texts: &'static str,
    /// All pages in this language by path, put together when first needed.
    #[cfg(feature = "ssr")]
    pub pages: OnceLock<BTreeMap<String, Page>>,
}

impl Language {
    const fn new(code: &'static str, name: &'static str, texts: &'static str) -> Self {
        Self {
            code,
            name,
            texts,
            #[cfg(feature = "ssr")]
            pages: OnceLock::new(),
        }
    }
}

/// The original comes first.
static LANGUAGES: [Language; 2] = [
    Language::new("en", "English", ""),
    Language::new(
        "de",
        "Deutsch",
        include_str!("../../content/interface.de.txt"),
    ),
];

pub fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

/// Split `/de/mathematics` into its language and `/mathematics`.
fn split(path: &str) -> Option<(&'static Language, &str)> {
    let path = path.strip_prefix('/')?;
    let end = path.find('/').unwrap_or(path.len());
    Some((find(&path[..end])?, &path[end..]))
}

/// The same page in another language. Paths without a language stay the same.
pub fn switch(path: &str, to: &Language) -> String {
    match split(path) {
        Some((_, rest)) => format!("/{}{rest}", to.code),
        None => path.to_owned(),
    }
}

/// The language of a path. Broken paths without one get the original, so that
/// they are the same for everyone too.
pub fn of(path: &str) -> &'static Language {
    split(path).map_or(&LANGUAGES[0], |(language, _)| language)
}

/// What the reader chose, or else the first language of the browser we have.
/// `accepted` looks like `de-AT,de;q=0.9,en;q=0.8`, in order of preference.
pub fn preferred(chosen: Option<&str>, accepted: &str) -> &'static Language {
    let browser = || {
        accepted
            .split(',')
            .find_map(|l| find(l.trim().split(['-', ';']).next()?))
    };
    chosen
        .and_then(find)
        .or_else(browser)
        .unwrap_or(&LANGUAGES[0])
}

/// Language of the request that is being rendered.
#[cfg(feature = "ssr")]
#[derive(Clone, Copy)]
pub struct Requested(pub &'static Language);

/// The language of the page.
#[cfg(feature = "ssr")]
pub fn language() -> &'static Language {
    match use_context::<Requested>() {
        Some(Requested(language)) => language,
        None if cfg!(test) => &LANGUAGES[0],
        None => panic!("a text outside of a request"),
    }
}

/// The language of the page.
#[cfg(not(feature = "ssr"))]
pub fn language() -> &'static Language {
    static LANGUAGE: std::sync::LazyLock<&Language> = std::sync::LazyLock::new(|| of(&path()));
    *LANGUAGE
}

fn path() -> String {
    window().location().pathname().unwrap_or_default()
}

/// Path of the start page in the current language.
pub fn root() -> String {
    format!("/{}", language().code)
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
    lookup(language().texts, english).unwrap_or(english)
}

/// Translate a text and fill in each `{}`, in order.
pub fn tf(english: &'static str, values: &[&dyn Display]) -> String {
    values.iter().fold(t(english).to_owned(), |text, v| {
        text.replacen("{}", &v.to_string(), 1)
    })
}

#[component]
pub fn LanguageChoice() -> impl IntoView {
    let account: Account = expect_context();
    let choose = move |e| {
        let Some(chosen) = find(&event_target_value(&e)) else {
            return;
        };
        let code = chosen.code;
        account.save_language(code);
        let cookie = format!("{COOKIE}={code}; Path=/; Max-Age=31536000; SameSite=Lax");
        let _ = document()
            .unchecked_into::<web_sys::HtmlDocument>()
            .set_cookie(&cookie);
        // The same page, loaded again.
        let _ = window().location().set_href(&switch(&path(), chosen));
    };
    view! {
        <select class="language" aria-label=t("Language") on:change=choose>
            {LANGUAGES.iter().map(|l| view! {
                <option value=l.code selected=l.code == language().code>{l.name}</option>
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
            for call in ["t", "tf"].map(|name| format!("{name}(")) {
                for (i, _) in source.match_indices(&call) {
                    let part = source[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    // The text may be on a line of its own.
                    let text = source[i + call.len()..].trim_start().strip_prefix('"');
                    if let Some(text) = text.filter(|_| !part) {
                        out.insert(text[..text.find('"').unwrap()].to_owned());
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
        assert_eq!(switch("/de/a/b", &LANGUAGES[0]), "/en/a/b");
        assert_eq!(switch("/api/x", &LANGUAGES[1]), "/api/x");
    }

    #[test]
    fn readers_get_their_language() {
        let code = |chosen, accepted| preferred(chosen, accepted).code;
        assert_eq!(code(None, "fr-FR, de-AT;q=0.9,en;q=0.8"), "de");
        assert_eq!(code(Some("en"), "de"), "en");
        assert_eq!(code(Some("xx"), "de"), "de");
        assert_eq!(code(None, ""), "en");
    }

    #[test]
    fn languages_match_the_catalog() {
        let codes: Vec<_> = LANGUAGES[1..].iter().map(|l| l.code).collect();
        assert_eq!(codes, common::catalog::TRANSLATIONS);
        assert_eq!(LANGUAGES[0].code, common::catalog::ORIGINAL);
    }
}
