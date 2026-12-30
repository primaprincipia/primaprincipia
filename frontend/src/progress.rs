//! What the reader has finished.
//!
//! It belongs to their account, so without one nothing is marked as done. This
//! is the only place that knows how it gets there.

use leptos::prelude::*;

use crate::{
    account::Account,
    content::Outline,
    exam::Score,
    language::t,
    plan::{Item, Selection, Unneeded},
};

/// The account has keys of finished lessons (`module/lesson`), of passed exams
/// (`module/exam`), and of whole modules that the reader skips (`module`).
#[derive(Clone, Copy)]
pub struct Progress {
    account: Account,
    /// The last change couldn't be saved.
    failed: RwSignal<bool>,
}

/// What a module is to the reader. If several apply, the first one counts.
#[derive(Clone, Copy, PartialEq)]
pub enum State {
    /// Passed the exam, or finished every lesson if there is none.
    Done,
    /// The reader doesn't want to take it. It may still be in their plan, so that
    /// it's back when they change their mind.
    Skipped,
    /// The reader is learning it now. Only they decide that.
    Active,
    /// Part of their plan.
    Enrolled,
    None,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Done => t("Done"),
            Self::Skipped => t("Skipped"),
            Self::Active => t("Active"),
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

    fn set(self, key: String, done: bool) {
        #[cfg(feature = "hydrate")]
        {
            let url = format!("/api/progress/{key}");
            let request = if done {
                gloo_net::http::Request::put(&url)
            } else {
                gloo_net::http::Request::delete(&url)
            };
            self.save(request.build(), key, done);
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (key, done);
    }

    /// By the id of the module and the key of its exam.
    pub fn pass_exam(self, module: &str, key: &str, score: Score) {
        #[cfg(feature = "hydrate")]
        {
            let request = gloo_net::http::Request::put(&format!("/api/exam/{module}"));
            self.save(request.json(&score), key.to_owned(), true);
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (module, key, score);
    }

    /// Only shows once the server has saved it.
    #[cfg(feature = "hydrate")]
    fn save(
        self,
        request: Result<gloo_net::http::Request, gloo_net::Error>,
        key: String,
        done: bool,
    ) {
        self.failed.set(false);
        leptos::task::spawn_local(async move {
            let Ok(request) = request else {
                return self.failed.set(true);
            };
            match request.send().await {
                Ok(response) if response.ok() => self.account.mark(key, done),
                // Logged out in the meantime
                Ok(response) if response.status() == 401 => self.account.load(),
                _ => self.failed.set(true),
            }
        });
    }

    /// By the key of a lesson, such as `cs-base-shell/pipes`.
    pub fn set_lesson(self, key: &str, done: bool) {
        self.set(key.to_owned(), done);
    }

    /// By the id of a module.
    pub fn set_skipped(self, module: &str, skipped: bool) {
        self.set(module.to_owned(), skipped);
    }

    /// Then does the rest, if that worked.
    pub fn enroll(self, item: Item, selection: Selection, then: impl FnOnce() + 'static) {
        #[cfg(feature = "hydrate")]
        {
            let request = gloo_net::http::Request::put(&item.api()).json(&selection);
            self.change_plan(request, then);
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (item, selection, then);
    }

    /// Together with these modules, by id.
    pub fn unenroll(self, item: Item, also: Vec<String>) {
        #[cfg(feature = "hydrate")]
        {
            let url = format!("{}/unenroll", item.api());
            let request = gloo_net::http::Request::post(&url).json(&also);
            self.change_plan(request, || {});
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (item, also);
    }

    /// Asks what is only in the plan because of this.
    pub fn unneeded(self, item: Item, then: impl FnOnce(Vec<Unneeded>) + 'static) {
        #[cfg(feature = "hydrate")]
        {
            let url = format!(
                "{}/unneeded/{}",
                item.api(),
                crate::language::language().code
            );
            self.ask(gloo_net::http::Request::get(&url).build(), then);
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (item, then);
    }

    /// By the id of a module in the plan.
    pub fn set_active(self, module: &str, active: bool) {
        #[cfg(feature = "hydrate")]
        {
            use gloo_net::http::Request;
            let url = format!("/api/plan/active/{module}");
            let request = if active {
                Request::put(&url)
            } else {
                Request::delete(&url)
            };
            self.change_plan(request.build(), || {});
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (module, active);
    }

    /// The server answers with the account as it is afterwards.
    #[cfg(feature = "hydrate")]
    fn change_plan(
        self,
        request: Result<gloo_net::http::Request, gloo_net::Error>,
        then: impl FnOnce() + 'static,
    ) {
        self.ask(request, move |me| {
            self.account.set_me(me);
            then();
        });
    }

    #[cfg(feature = "hydrate")]
    fn ask<T: serde::de::DeserializeOwned>(
        self,
        request: Result<gloo_net::http::Request, gloo_net::Error>,
        then: impl FnOnce(T) + 'static,
    ) {
        self.failed.set(false);
        leptos::task::spawn_local(async move {
            let Ok(request) = request else {
                return self.failed.set(true);
            };
            match request.send().await {
                Ok(response) if response.ok() => match response.json().await {
                    Ok(answer) => then(answer),
                    Err(_) => self.failed.set(true),
                },
                // Logged out in the meantime
                Ok(response) if response.status() == 401 => self.account.load(),
                _ => self.failed.set(true),
            }
        });
    }

    /// Whether the last change couldn't be saved.
    pub fn has_failed(self) -> bool {
        self.failed.get()
    }

    /// By the key of a lesson or an exam.
    pub fn lesson(self, key: &str) -> bool {
        self.account.has(key)
    }

    pub fn state(self, module: &Outline) -> State {
        let id = &module.id;
        let done = match &module.exam {
            Some(exam) => self.lesson(exam),
            // The same as in the catalog
            None => {
                let has_all = module.planned == 0 && !module.lessons.is_empty();
                has_all && module.lessons.iter().all(|l| self.lesson(l))
            }
        };
        if done {
            State::Done
        } else if self.account.has(id) {
            State::Skipped
        } else if self.account.plan(|p| p.active.contains(id)) == Some(true) {
            State::Active
        } else if self.account.plan(|p| p.modules.contains(id)) == Some(true) {
            State::Enrolled
        } else {
            State::None
        }
    }

    /// Whether there is a lesson left that is already written, or the exam.
    pub fn has_next(self, module: &Outline) -> bool {
        module.steps().any(|l| !self.lesson(l))
    }

    /// Whether it is done.
    pub fn module(self, module: &Outline) -> bool {
        self.state(module) == State::Done
    }

    /// Nothing left to do, because it's finished or skipped.
    pub fn settled(self, module: &Outline) -> bool {
        matches!(self.state(module), State::Done | State::Skipped)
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
