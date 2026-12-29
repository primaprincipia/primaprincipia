//! What the reader has signed up for.
//!
//! The page lists all modules and courses in an order that works, the same for
//! everyone, and the browser only shows those in the reader's plan.

use std::collections::BTreeSet;

use leptos::{either::Either, html, prelude::*};
use leptos_router::components::A;
use serde::{Deserialize, Serialize};

use crate::{
    account::{Account, login_page},
    content::{Choice, Outline, Page, PlanPage},
    language::{root, t, tf},
    pages::{Action, Bar, Courses, Rows},
    progress::{Progress, State, Unsaved},
};

/// Ids of courses and modules.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub courses: BTreeSet<String>,
    /// Including those that a course or another module needs.
    pub modules: BTreeSet<String>,
}

/// What readers can sign up for. Courses only have their id.
#[derive(Clone, Copy)]
pub enum Item {
    Course(&'static str),
    Module(&'static Outline),
}

impl Item {
    fn is_in(self, plan: &Plan) -> bool {
        match self {
            Self::Course(id) => plan.courses.contains(id),
            Self::Module(module) => plan.modules.contains(&module.id),
        }
    }
}

/// Path of the reader's plan.
pub fn plan_page() -> String {
    format!("{}/plan", root())
}

/// Adds something to the plan or removes it, for readers with an account. Asks
/// what else to add, if there is anything to choose.
#[component]
pub fn SignUp(item: Item, title: &'static str, choices: &'static [Choice]) -> impl IntoView {
    let account = expect_context::<Account>();
    let progress = expect_context::<Progress>();
    let dialog = NodeRef::<html::Dialog>::new();
    let chosen = RwSignal::new(BTreeSet::new());
    // Nothing without an account, or for a module that is done.
    let shown = Memo::new(move |_| {
        account.is_logged_in() && !matches!(item, Item::Module(m) if progress.module(m))
    });
    let planned = Memo::new(move |_| account.plan(|plan| item.is_in(plan)) == Some(true));
    let is_free = move |c: &Choice| progress.state(&c.module.outline) == State::None;
    let click = move |_| {
        if planned.get_untracked() {
            progress.set_planned(item, None);
        } else if !untrack(|| choices.iter().any(is_free)) {
            progress.set_planned(item, Some(Vec::new()));
        } else if let Some(dialog) = dialog.get_untracked() {
            let needed = choices
                .iter()
                .filter(|c| c.needed && untrack(|| is_free(c)));
            chosen.set(needed.map(|c| c.module.outline.id.as_str()).collect());
            let _ = dialog.show_modal();
        }
    };
    move || {
        shown.get().then(|| {
            view! {
                <button on:click=click>
                    {move || if planned.get() { t("Remove from your plan") } else { t("Add to your plan") }}
                </button>
                <dialog node_ref=dialog class="choose" aria-labelledby="choose-title">
                    <Choose item title choices chosen dialog />
                </dialog>
            }
            .into_any()
        })
    }
}

/// What the dialog shows.
#[component]
fn Choose(
    item: Item,
    title: &'static str,
    choices: &'static [Choice],
    /// Ids of modules
    chosen: RwSignal<BTreeSet<&'static str>>,
    dialog: NodeRef<html::Dialog>,
) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let close = move || {
        if let Some(dialog) = dialog.get_untracked() {
            dialog.close();
        }
    };
    let add = move |_| {
        let with = chosen.get_untracked().into_iter().map(str::to_owned);
        progress.set_planned(item, Some(with.collect()));
        close();
    };
    let tick = move |id, on| {
        chosen.update(|chosen| {
            if !on {
                chosen.remove(id);
                return;
            }
            // Together with what it needs, as far as that can be chosen.
            let mut todo = vec![id];
            while let Some(id) = todo.pop() {
                let Some(choice) = choices.iter().find(|c| c.module.outline.id == id) else {
                    continue;
                };
                let free = untrack(|| progress.state(&choice.module.outline)) == State::None;
                if free && chosen.insert(id) {
                    todo.extend(choice.needs.iter().map(String::as_str));
                }
            }
        });
    };
    let row = move |choice: &'static Choice| {
        let outline = &choice.module.outline;
        let id = outline.id.as_str();
        // Only what is nothing yet can be chosen.
        let state = move || progress.state(outline);
        view! {
            <li>
                <label>
                    <input
                        type="checkbox"
                        disabled=move || state() != State::None
                        prop:checked=move || state() != State::None || chosen.with(|c| c.contains(id))
                        on:change=move |e| tick(id, event_target_checked(&e))
                    />
                    <span>
                        {choice.module.link.title.as_str()}
                        {choice.why.as_deref().map(|why| view! { <span class="why">{why}</span> })}
                    </span>
                    <span class="state">{move || state().label()}</span>
                </label>
            </li>
        }
    };
    let group = move |title: &'static str, needed: bool| {
        let rows: Vec<_> = choices.iter().filter(|c| c.needed == needed).collect();
        (!rows.is_empty()).then(|| {
            view! {
                <h3>{title}</h3>
                <ul>{rows.into_iter().map(row).collect_view()}</ul>
            }
        })
    };
    let (needed, only) = match item {
        Item::Course(_) => (t("Modules"), false),
        Item::Module(_) => (t("Builds on"), true),
    };
    let optional = match item {
        Item::Course(_) => t("Optional"),
        Item::Module(_) => t("Not required, but helpful"),
    };
    view! {
        <h2 id="choose-title">{tf("Add “{}”", &[&title])}</h2>
        <p>{t("Choose which modules to add.")}</p>
        {group(needed, true)}
        {group(optional, false)}
        <div class="buttons">
            <button class="primary" on:click=add>{t("Add to your plan")}</button>
            {only.then(|| view! {
                <button on:click=move |_| chosen.update(BTreeSet::clear)>{t("Only this module")}</button>
            })}
            <button class="quiet" on:click=move |_| close()>{t("Cancel")}</button>
        </div>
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
