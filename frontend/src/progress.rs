//! What the reader has finished.
//!
//! It belongs to their account, so without one nothing is marked as done. This
//! is the only place that knows how it gets there.

use leptos::prelude::*;

use crate::{account::Account, content::Outline, language::t, plan::Item};

/// The account has keys of finished lessons (`module/lesson`), and of whole
/// modules that the reader says they already know (`module`).
#[derive(Clone, Copy)]
pub struct Progress {
    account: Account,
    /// The last change couldn't be saved.
    failed: RwSignal<bool>,
}

/// What a module is to the reader. If several apply, the first one counts.
#[derive(Clone, Copy, PartialEq)]
pub enum State {
    /// Finished every lesson.
    Done,
    /// The reader skips it, because they already know it.
    Known,
    /// Part of their plan.
    Enrolled,
    None,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Done => t("Done"),
            Self::Known => t("Known"),
            Self::Enrolled => t("Enrolled"),
            Self::None => "",
        }
    }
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

    /// By the key of a lesson, such as `cs-shell/pipes`.
    pub fn set_lesson(self, key: &str, done: bool) {
        self.set(key.to_owned(), done);
    }

    /// By the id of a module.
    pub fn set_known(self, module: &str, known: bool) {
        self.set(module.to_owned(), known);
    }

    /// Adds something to the plan of the reader together with these modules, or
    /// removes it without a list.
    pub fn set_planned(self, item: Item, with: Option<Vec<String>>) {
        self.failed.set(false);
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            let url = match item {
                Item::Course(id) => format!("/api/plan/course/{id}"),
                Item::Module(module) => format!("/api/plan/module/{}", module.id),
            };
            let request = match with {
                Some(modules) => gloo_net::http::Request::put(&url).json(&modules),
                None => gloo_net::http::Request::delete(&url).build(),
            };
            let Ok(request) = request else {
                return self.failed.set(true);
            };
            match request.send().await {
                Ok(response) if response.ok() => match response.json().await {
                    Ok(plan) => self.account.set_plan(plan),
                    Err(_) => self.failed.set(true),
                },
                // Logged out in the meantime
                Ok(response) if response.status() == 401 => self.account.load(),
                _ => self.failed.set(true),
            }
        });
        #[cfg(not(feature = "hydrate"))]
        let _ = (item, with);
    }

    pub fn lesson(self, key: &str) -> bool {
        self.account.has(key)
    }

    pub fn known(self, module: &str) -> bool {
        self.account.has(module)
    }

    pub fn state(self, module: &Outline) -> State {
        let id = &module.id;
        if module.planned == 0 && module.lessons.iter().all(|l| self.lesson(l)) {
            State::Done
        } else if self.known(id) {
            State::Known
        } else if self.account.plan(|p| p.modules.contains(id)) == Some(true) {
            State::Enrolled
        } else {
            State::None
        }
    }

    /// Finished every lesson, or known already.
    pub fn module(self, module: &Outline) -> bool {
        matches!(self.state(module), State::Done | State::Known)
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
