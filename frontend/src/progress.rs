//! What the reader has finished.
//!
//! It belongs to their account, so without one nothing is marked as done. This
//! is the only place that knows how it gets there.

use common::catalog::{Entry, Module};
use leptos::prelude::*;

use crate::{
    account::Account,
    content::{Lesson, catalog, written},
    language::t,
};

/// The account has keys of finished lessons (`module/lesson`), and of whole
/// modules that the reader says they already know (`module`).
#[derive(Clone, Copy)]
pub struct Progress {
    account: Account,
    /// The last change couldn't be saved.
    failed: RwSignal<bool>,
}

/// Update a key that was saved before its module got a new id.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn current(key: &str) -> String {
    let (module, lesson) = key
        .split_once('/')
        .map_or((key, None), |(m, l)| (m, Some(l)));
    let module = catalog().resolve(module).map_or(module, |m| &m.id);
    lesson.map_or(module.to_owned(), |l| format!("{module}/{l}"))
}

impl Progress {
    pub fn new(account: Account) -> Self {
        Self {
            account,
            failed: RwSignal::new(false),
        }
    }

    /// Only shows once the server has saved it.
    fn set(self, key: String, done: bool) {
        self.failed.set(false);
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            let url = format!("/api/progress/{key}");
            let request = if done {
                gloo_net::http::Request::put(&url)
            } else {
                gloo_net::http::Request::delete(&url)
            };
            match request.send().await {
                Ok(response) if response.ok() => self.account.mark(key, done),
                // Logged out in the meantime
                Ok(response) if response.status() == 401 => self.account.load(),
                _ => self.failed.set(true),
            }
        });
        #[cfg(not(feature = "hydrate"))]
        let _ = (key, done);
    }

    pub fn set_lesson(self, lesson: &Lesson, done: bool) {
        self.set(lesson.key(), done);
    }

    pub fn set_known(self, module: &Module, known: bool) {
        self.set(module.id.clone(), known);
    }

    pub fn lesson(self, lesson: &Lesson) -> bool {
        self.account.has(&lesson.key())
    }

    pub fn known(self, module: &Module) -> bool {
        self.account.has(&module.id)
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

/// Says so if the last change couldn't be saved.
#[component]
pub fn Unsaved() -> impl IntoView {
    let failed = expect_context::<Progress>().failed;
    // Not about the page that the reader goes to next.
    on_cleanup(move || {
        let _ = failed.try_set(false);
    });
    move || {
        failed.get().then(|| {
            view! { <span class="unsaved" role="alert">{t("That couldn't be saved. Please try again.")}</span> }
        })
    }
}
