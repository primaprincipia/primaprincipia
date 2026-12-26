//! What the reader has finished.
//!
//! This is the only place that knows where progress is stored. For now that is
//! the browser; later it can become an account on a server.

use std::collections::BTreeSet;

use leptos::prelude::*;

use crate::{
    catalog::{CATALOG, Entry, Module},
    content::Lesson,
};

const KEY: &str = "courses.progress";

/// Holds keys of finished lessons (`module/lesson`), and of whole modules that
/// the reader says they already know (`module`).
#[derive(Clone, Copy)]
pub struct Progress(RwSignal<BTreeSet<String>>);

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

impl Progress {
    pub fn load() -> Self {
        let saved = storage().and_then(|s| s.get_item(KEY).ok().flatten()).unwrap_or_default();
        Self(RwSignal::new(saved.lines().map(str::to_owned).collect()))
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
            || module.lessons.iter().all(|l| match l {
                Entry::Written(l) => self.lesson(l),
                Entry::Planned(_) => false,
            })
    }

    /// Titles of the modules this one directly builds on that aren't finished.
    pub fn missing(self, module: &Module) -> Vec<&'static str> {
        module
            .needs
            .iter()
            .map(|n| CATALOG.module(n))
            .filter(|n| !self.module(n))
            .map(|n| n.title.as_str())
            .collect()
    }
}
