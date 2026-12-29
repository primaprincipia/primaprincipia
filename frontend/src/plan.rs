//! What the reader has signed up for.
//!
//! The page lists all modules and courses in an order that works, the same for
//! everyone, and the browser only shows those in the reader's plan.

use std::collections::BTreeSet;

use leptos::{either::Either, prelude::*};
use leptos_router::components::A;
use serde::{Deserialize, Serialize};

use crate::{
    account::{Account, login_page},
    content::{Page, PlanPage},
    language::{root, t},
    pages::{Action, Bar, Courses, Rows},
    progress::{Progress, Unsaved},
};

/// Ids of courses and modules.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub courses: BTreeSet<String>,
    /// Including those that a course or another module needs.
    pub modules: BTreeSet<String>,
}

/// What readers can sign up for, with its id.
#[derive(Clone, Copy)]
pub enum Item {
    Course(&'static str),
    Module(&'static str),
}

impl Item {
    fn is_in(self, plan: &Plan) -> bool {
        match self {
            Self::Course(id) => plan.courses.contains(id),
            Self::Module(id) => plan.modules.contains(id),
        }
    }
}

/// Path of the reader's plan.
pub fn plan_page() -> String {
    format!("{}/plan", root())
}

/// Adds something to the plan or removes it, for readers with an account.
#[component]
pub fn SignUp(item: Item) -> impl IntoView {
    let account = expect_context::<Account>();
    let progress = expect_context::<Progress>();
    // Nothing without an account
    let planned = Memo::new(move |_| account.plan(|plan| item.is_in(plan)));
    move || {
        planned.get().map(|planned| {
            let label = if planned {
                t("Remove from your plan")
            } else {
                t("Add to your plan")
            };
            view! { <button on:click=move |_| progress.set_planned(item, !planned)>{label}</button> }
        })
    }
}

#[component]
pub fn PlanView(page: &'static Page, all: &'static PlanPage) -> impl IntoView {
    let account = expect_context::<Account>();
    // Only what this page is about, so that finishing a lesson doesn't redraw it.
    let plan = Memo::new(move |_| account.plan(Plan::clone));
    let body = move || {
        match plan.get() {
        Some(plan) if plan == Plan::default() => view! {
            <p>{t("Your plan is empty. Open a course or a module that interests you, and add it.")}</p>
            <p><A href=root()>{t("Find something to learn")}</A></p>
        }
        .into_any(),
        Some(plan) => view! { <Planned all plan /> }.into_any(),
        None if account.can_log_in() => view! {
            <p>{t("With an account, you can put together what you want to learn.")}</p>
            <p><A href=login_page(&plan_page())>{t("Log in")}</A></p>
        }
        .into_any(),
        None => ().into_any(),
    }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet">
            <h1>{page.title()}</h1>
            {body}
            <Unsaved />
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

#[component]
fn Planned(all: &'static PlanPage, plan: Plan) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let courses: Vec<_> = all
        .courses
        .iter()
        .filter(|c| plan.courses.contains(&c.id))
        .collect();
    let modules = StoredValue::new(
        all.modules
            .iter()
            .filter(|r| plan.modules.contains(&r.module.outline.id))
            .collect::<Vec<_>>(),
    );
    let rows = move |done| {
        let mut rows = modules.get_value();
        rows.retain(|r| progress.module(&r.module.outline) == done);
        rows
    };
    let next = move || {
        rows(false)
            .into_iter()
            .find(|r| !r.module.outline.lessons.is_empty())
    };
    view! {
        {move || next().map(|row| {
            let lessons = &row.module.outline.lessons;
            let started = lessons.iter().any(|l| progress.lesson(l));
            view! { <Action link=&row.module.link started /> }
        })}
        {(!courses.is_empty()).then(|| view! {
            <h2 class="more">{t("Courses")}</h2>
            <Courses courses />
        })}
        {move || {
            let rows = rows(false);
            if rows.is_empty() {
                Either::Left(view! { <p><b>{t("You have finished everything in your plan.")}</b></p> })
            } else {
                Either::Right(view! { <h2 class="more">{t("Modules")}</h2> <Rows rows /> })
            }
        }}
        {move || {
            let rows = rows(true);
            (!rows.is_empty()).then(|| view! { <h2 class="more">{t("Done")}</h2> <Rows rows /> })
        }}
    }
}
