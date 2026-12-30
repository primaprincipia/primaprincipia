//! What can be set at the top of each file, and reading it.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{Text, place};

/// The file of a lesson. The frontend reads its body.
#[derive(Serialize, Deserialize)]
pub struct Lesson {
    pub settings: LessonSettings,
    pub body: String,
}

/// A translation has a title and `original:`, and can have `changes:`. It takes
/// everything else from the original.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LessonSettings {
    pub title: String,
    pub original: Option<String>,
    /// How long it takes, including the quiz.
    pub minutes: Option<u32>,
    /// Ids of the concepts that it explains.
    #[serde(default)]
    pub introduces: Vec<String>,
    pub license: Option<String>,
    pub license_url: Option<String>,
    /// The work this is adapted from, and what we changed.
    pub source: Option<String>,
    pub source_url: Option<String>,
    pub changes: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SubjectSettings {
    pub title: String,
    #[serde(default)]
    pub courses: Vec<String>,
    #[serde(default)]
    pub topics: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TopicSettings {
    pub title: String,
    #[serde(default)]
    pub modules: Vec<Listed>,
}

/// A module in the list of a topic.
#[derive(Deserialize)]
#[serde(expecting = "a module is either the name of its folder, or “also:” and an id")]
pub(super) enum Listed {
    /// Id of a module from another topic.
    #[serde(rename = "also")]
    Also(String),
    /// Folder within this topic.
    #[serde(untagged)]
    Here(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ConceptSettings {
    pub title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ModuleSettings {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub helps: IndexMap<String, String>,
    #[serde(default)]
    pub formerly: Vec<String>,
    #[serde(default)]
    pub lessons: Vec<EntrySettings>,
}

/// `pipes`, or `planned: Connecting programs`.
#[derive(Deserialize)]
#[serde(expecting = "a lesson is either the name of its file, or “planned:” and a title")]
pub(super) enum EntrySettings {
    #[serde(rename = "planned")]
    Planned(String),
    #[serde(untagged)]
    Written(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CourseSettings {
    pub title: String,
    /// Ids of other courses.
    #[serde(default)]
    pub builds_on: Vec<String>,
    pub modules: Vec<CourseEntry>,
    #[serde(default)]
    pub featured: bool,
}

/// `cs-base-shell`, or `optional: cs-base-shell` with `why:` below it.
#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "a module is either its id, or “optional:” with an id and “why:” with a reason"
)]
pub(super) enum CourseEntry {
    Required(String),
    Optional(OptionalSettings),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OptionalSettings {
    pub optional: String,
    pub why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TranslatedCourseSettings {
    pub title: String,
    #[serde(rename = "original")]
    pub _original: Option<String>,
    /// Ids of the optional modules, and why to take them.
    #[serde(default)]
    pub optional: IndexMap<String, String>,
}

/// Translation of a subject, topic or concept.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TranslatedSettings {
    pub title: String,
    #[serde(rename = "original")]
    pub _original: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TranslatedModuleSettings {
    pub title: String,
    #[serde(rename = "original")]
    pub _original: Option<String>,
    #[serde(default)]
    pub helps: IndexMap<String, String>,
    /// Titles of the planned lessons, in the same order.
    #[serde(default)]
    pub planned: Vec<String>,
}

/// Read the settings at the top of a file, and return the body below as it is.
fn split<T: DeserializeOwned>(text: &str) -> Result<(T, &str), String> {
    if !text.starts_with("---\n") {
        return Err("should start with ---".to_owned());
    }
    let end = text[3..].find("\n---\n").ok_or("has no closing ---")? + 4;
    // Includes the first ---, so that errors name the right line.
    let settings = serde_saphyr::from_str(&text[..end])
        .map_err(|e| e.without_snippet().to_string().replace('\n', " "))?;
    Ok((settings, &text[end + 4..]))
}

/// Read the settings, and the description below.
pub(super) fn describe<T: DeserializeOwned>(text: &str) -> Result<(T, Text), String> {
    let (settings, body) = split(text)?;
    let full = body.trim();
    let first = full.split("\n\n").next().unwrap_or_default();
    if first.is_empty() {
        return Err("has no description".to_owned());
    }
    let about = Text {
        summary: first.replace('\n', " "),
        full: full.to_owned(),
    };
    Ok((settings, about))
}

impl Lesson {
    /// Read the file of a lesson, or a translation of one.
    pub fn read(path: &str, text: &str) -> Result<Self, String> {
        let (settings, body): (LessonSettings, _) = split(text)?;
        let s = &settings;
        if place::split(path).1.is_some() {
            if s.license.is_some()
                || s.license_url.is_some()
                || s.source.is_some()
                || s.source_url.is_some()
                || s.minutes.is_some()
                || !s.introduces.is_empty()
            {
                return Err(
                    "takes its minutes, concepts, licence and source from the original".to_owned(),
                );
            }
        } else {
            if s.license.is_none() || s.license_url.is_none() {
                return Err("needs “license” and “license_url”".to_owned());
            }
            if s.minutes.is_none_or(|m| m == 0) {
                return Err("needs “minutes”, for how long it takes".to_owned());
            }
            if s.source.is_some() != s.source_url.is_some()
                || s.source.is_some() != s.changes.is_some()
            {
                return Err("needs all of “source”, “source_url” and “changes”, or none".to_owned());
            }
        }
        Ok(Self {
            settings,
            body: body.to_owned(),
        })
    }
}

/// The version that a translation was made from.
pub(super) fn translated_version(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Settings {
        original: Option<String>,
    }
    split::<Settings>(text).ok()?.0.original
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Entry, Module, check::tests::error, place::Folder};

    #[test]
    fn reads_lists_and_descriptions() {
        let source = "---\nid: s-m\ntitle: T\nneeds: [a, b]\nlessons:\n  - planned: Fetch, decode\n---\n\nOne\ntwo.\n\nThree.\n";
        let folder = Folder {
            subject: "s",
            topic: "t",
            folder: "m",
        };
        let m = Module::read(folder, source).unwrap();
        assert_eq!((m.id.as_str(), m.dir().as_str()), ("s-m", "s/topics/t/m"));
        assert_eq!(m.needs, ["a", "b"]);
        assert!(matches!(&m.lessons[..], [Entry::Planned(t)] if t == "Fetch, decode"));
        assert_eq!(m.about.summary, "One two.");
        assert_eq!(m.about.full, "One\ntwo.\n\nThree.");
    }

    #[test]
    fn finds_broken_settings() {
        error(&[("a", "title: U\n")], &[], "duplicate mapping key: title");
        error(&[("a", "needs: a, b\n")], &[], "line 4, column 8");
        error(
            &[("a", "lessons:\n  - planed: One\n")],
            &[],
            "a lesson is either",
        );
    }

    #[test]
    fn finds_broken_lessons() {
        let bad = |settings: &str, expected: &str| {
            let text = format!("---\ntitle: L\n{settings}---\n");
            let file = ("s/topics/t/a/one.md", text.as_str());
            error(&[("a", "lessons: [one]\n")], &[file], expected);
        };
        bad("", "needs “license”");
        bad("licence: X\n", "unknown field `licence`");
        bad("license: X\nlicense_url: https://x\n", "needs “minutes”");
        bad(
            "minutes: 5\nlicense: X\nlicense_url: https://x\nsource: Y\n",
            "needs all of “source”",
        );
        let german = "---\ntitle: L\nlicense: X\n---\n";
        assert!(Lesson::read("s/topics/t/a/one.de.md", german).is_err());
    }
}
