//! Which file is about what, going by its path within `content`.

use std::fmt;

use super::EXAM;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place<'a> {
    Subject { subject: &'a str },
    Topic { subject: &'a str, topic: &'a str },
    Course { subject: &'a str, course: &'a str },
    Concept { subject: &'a str, concept: &'a str },
    Module(Folder<'a>),
    Lesson { module: Folder<'a>, lesson: &'a str },
    Exam(Folder<'a>),
}

/// Where a module is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Folder<'a> {
    pub subject: &'a str,
    pub topic: &'a str,
    pub folder: &'a str,
}

impl<'a> Place<'a> {
    /// A translation has the same place as its original. There is none for files
    /// that don't belong into `content`.
    pub fn of(path: &'a str) -> Option<Self> {
        let (stem, _) = split(path);
        let parts: Vec<_> = stem.split('/').collect();
        Some(match parts[..] {
            [subject, "subject"] => Self::Subject { subject },
            [subject, "topics", topic, "topic"] => Self::Topic { subject, topic },
            [subject, "courses", course] => Self::Course { subject, course },
            [subject, "concepts", concept] => Self::Concept { subject, concept },
            [subject, "topics", topic, folder, file] => {
                let module = Folder {
                    subject,
                    topic,
                    folder,
                };
                match file {
                    "module" => Self::Module(module),
                    EXAM => Self::Exam(module),
                    lesson => Self::Lesson { module, lesson },
                }
            }
            _ => return None,
        })
    }
}

impl fmt::Display for Folder<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/topics/{}/{}", self.subject, self.topic, self.folder)
    }
}

/// `a/b.de.md` is `a/b` in the language `de`. Originals don't name theirs.
pub(super) fn split(path: &str) -> (&str, Option<&str>) {
    let path = path.strip_suffix(".md").unwrap_or(path);
    let name = path.rfind('/').map_or(0, |i| i + 1);
    match path[name..].find('.') {
        Some(dot) => (&path[..name + dot], Some(&path[name + dot + 1..])),
        None => (path, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_say_what_a_file_is_about() {
        let module = Folder {
            subject: "s",
            topic: "t",
            folder: "m",
        };
        assert_eq!(module.to_string(), "s/topics/t/m");
        for (path, place) in [
            ("s/subject.md", Place::Subject { subject: "s" }),
            (
                "s/courses/c.de.md",
                Place::Course {
                    subject: "s",
                    course: "c",
                },
            ),
            (
                "s/concepts/c.md",
                Place::Concept {
                    subject: "s",
                    concept: "c",
                },
            ),
            (
                "s/topics/t/topic.md",
                Place::Topic {
                    subject: "s",
                    topic: "t",
                },
            ),
            ("s/topics/t/m/module.de.md", Place::Module(module)),
            ("s/topics/t/m/exam.md", Place::Exam(module)),
            (
                "s/topics/t/m/one.md",
                Place::Lesson {
                    module,
                    lesson: "one",
                },
            ),
        ] {
            assert_eq!(Place::of(path), Some(place), "{path}");
        }
        for path in ["s.md", "s/other.md", "s/topics/t/m/files/a.md"] {
            assert_eq!(Place::of(path), None, "{path}");
        }
    }

    #[test]
    fn translations_name_their_language() {
        assert_eq!(split("a.b/c.de.md"), ("a.b/c", Some("de")));
        assert_eq!(split("a.b/c.md"), ("a.b/c", None));
    }
}
