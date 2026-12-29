//! The content of the site, and what a lesson consists of.
//!
//! The catalog is embedded, since every page needs it. Lessons stay on the
//! server, where `parse.rs` reads them. The first page comes with its lesson, and
//! the browser loads others when the reader opens them.

use std::{
    collections::BTreeMap,
    sync::{LazyLock, Mutex, PoisonError},
};

use common::catalog::{Catalog, Written};
use pulldown_cmark::{Options, Parser, html};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::language::language;

/// The catalog in each language, read and checked by the build script.
static CATALOGS: LazyLock<BTreeMap<String, Catalog>> = LazyLock::new(|| {
    let json = include_str!(concat!(env!("OUT_DIR"), "/catalogs.json"));
    serde_json::from_str(json).expect("written by the build script")
});

/// The catalog in the language of the page.
pub fn catalog() -> &'static Catalog {
    &CATALOGS[language().code]
}

/// The current path of a module or lesson, for links that have to last.
/// Understands former ids.
pub fn permalink(module: &str, name: Option<&str>) -> Option<String> {
    let module = catalog().resolve(module)?;
    match name {
        None => Some(module.url.clone()),
        Some(name) => module.lesson(name).map(|l| l.url.clone()),
    }
}

/// Lessons that have been loaded, for as long as the page is open.
static LOADED: Mutex<BTreeMap<String, &'static Lesson>> = Mutex::new(BTreeMap::new());

/// A lesson on its way to the page, which is then kept in [`LOADED`].
#[derive(Clone, Copy)]
pub struct Loaded(pub &'static Lesson);

impl Loaded {
    /// If the reader has opened it before. Never on the server.
    pub fn before(lesson: &Written) -> Option<Self> {
        let loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        loaded.get(&lesson.key).copied().map(Self)
    }
}

impl Serialize for Loaded {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Loaded {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lesson = Lesson::deserialize(deserializer)?;
        let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        // Each lesson is leaked once at most, so that pages can refer to it.
        let lesson = *loaded
            .entry(lesson.key.clone())
            .or_insert_with(|| Box::leak(Box::new(lesson)));
        Ok(Self(lesson))
    }
}

/// Get a lesson in the language of the page.
#[cfg(feature = "ssr")]
pub async fn load(lesson: &'static Written) -> Option<Loaded> {
    crate::parse::lesson(&lesson.key).map(Loaded)
}

/// Ask the server for a lesson. Everything it depends on is in the path, because
/// the CDN ignores the rest of the address.
#[cfg(not(feature = "ssr"))]
pub async fn load(lesson: &'static Written) -> Option<Loaded> {
    #[cfg(feature = "hydrate")]
    {
        let url = format!("/content/{}/{}", language().code, lesson.key);
        // Browsers have one thread, but resources don't know that.
        let request = async move {
            let response = gloo_net::http::Request::get(&url).send().await.ok()?;
            response.ok().then_some(response)?.json().await.ok()
        };
        send_wrapper::SendWrapper::new(request).await
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = lesson;
        None
    }
}

#[derive(Serialize, Deserialize)]
pub struct Lesson {
    /// The one that the catalog has for it.
    pub key: String,
    /// The original if there is no translation.
    pub language: String,
    pub license: String,
    pub license_url: String,
    /// Name and link of the work this is adapted from, and what we changed.
    pub source: Option<(String, String, String)>,
    pub figures: Vec<Figure>,
    pub passages: Vec<Passage>,
    pub quiz: Vec<Question>,
}

#[derive(Serialize, Deserialize)]
pub struct Question {
    pub text: String,
    pub answer: Answer,
    pub hint: String,
    pub why: String,
    /// Passage that explains it.
    pub see: usize,
}

#[derive(Serialize, Deserialize)]
pub enum Answer {
    Text(String),
    Choice { options: Vec<String>, right: usize },
}

#[derive(Serialize, Deserialize)]
pub struct Figure {
    pub id: String,
    pub caption: String,
    pub kind: Kind,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Kind {
    Code(Language, Vec<String>),
    Table(String),
    Terminal(Vec<Command>),
    Widget(String),
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Language {
    C,
    Shell,
}

/// A command in a terminal, and the lines it prints.
#[derive(Clone, Serialize, Deserialize)]
pub struct Command {
    pub input: String,
    pub output: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Passage {
    pub html: String,
    /// Index into [`Lesson::figures`].
    pub figure: usize,
    pub state: State,
}

/// What a figure should show for a passage.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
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
        let lesson = catalog().module(module).lesson(lesson);
        lesson.expect("checked by the build").url.clone()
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

#[cfg(test)]
mod tests {
    use super::*;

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
