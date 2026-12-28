//! What the reader has finished.
//!
//! This is the only place that knows where progress is stored. For now that is
//! the browser; later it can become an account on a server.

use std::collections::BTreeSet;

use common::catalog::{Entry, Module};
use leptos::prelude::*;

use crate::content::{Lesson, catalog, written};

const KEY: &str = "courses.progress";

/// Holds keys of finished lessons (`module/lesson`), and of whole modules that
/// the reader says they already know (`module`).
#[derive(Clone, Copy)]
pub struct Progress(RwSignal<BTreeSet<String>>);

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Update a key that was saved before its module got a new id.
fn current(key: &str) -> String {
    let (module, lesson) = key
        .split_once('/')
        .map_or((key, None), |(m, l)| (m, Some(l)));
    let module = catalog().resolve(module).map_or(module, |m| &m.id);
    lesson.map_or(module.to_owned(), |l| format!("{module}/{l}"))
}

impl Progress {
    /// Starts out empty, since the server renders the same page for everyone.
    /// The browser adds what it has stored once the page is there.
    pub fn new() -> Self {
        let progress = RwSignal::new(BTreeSet::new());
        Effect::new(move |_| {
            let saved = storage().and_then(|s| s.get_item(KEY).ok().flatten());
            if let Some(saved) = saved {
                progress.update(|p| p.extend(saved.lines().map(current)));
            }
        });
        Self(progress)
    }

    fn set(self, key: String, done: bool) {
        self.0.update(|p| {
            if done {
                p.insert(key);
            } else {
                p.remove(&key);
            }
        });
        if let Some(storage) = storage() {
            let all: Vec<_> = self.0.get_untracked().into_iter().collect();
            // Private windows may refuse; progress then lasts until reload.
            let _ = storage.set_item(KEY, &all.join("\n"));
        }
    }

    pub fn set_lesson(self, lesson: &Lesson, done: bool) {
        self.set(lesson.key(), done);
    }

    pub fn set_known(self, module: &Module, known: bool) {
        self.set(module.id.clone(), known);
    }

    pub fn lesson(self, lesson: &Lesson) -> bool {
        self.0.with(|p| p.contains(&lesson.key()))
    }

    pub fn known(self, module: &Module) -> bool {
        self.0.with(|p| p.contains(&module.id))
    }

    /// Finished every lesson, or known already.
    pub fn module(self, module: &Module) -> bool {
        self.known(module)
            || !module
                .lessons
                .iter()
                .any(|l| matches!(l, Entry::Planned(_)))
                && written(module).all(|l| self.lesson(l))
    }

    /// Titles of the modules this one directly builds on that aren't finished.
    pub fn missing(self, module: &Module) -> Vec<&'static str> {
        module
            .needs
            .iter()
            .map(|n| catalog().module(n))
            .filter(|n| !self.module(n))
            .map(|n| n.title.as_str())
            .collect()
    }
}
