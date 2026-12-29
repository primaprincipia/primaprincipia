//! What the reader has enrolled in.
//!
//! The page lists all modules and courses in an order that works, the same for
//! everyone, and the browser only shows those in the reader's plan.

use std::collections::{BTreeMap, BTreeSet};

use leptos::{either::Either, prelude::*};
use leptos_router::{components::A, hooks::use_navigate};
use serde::{Deserialize, Serialize};

use crate::{
    account::{Account, login_page},
    content::{Choice, EnrollPage, Outline, Page, PlanPage},
    language::{root, t, tf},
    pages::{Action, Bar, Courses, Mark, Rows},
    progress::{Progress, State, Unsaved},
};

/// Ids of courses and modules.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub courses: BTreeSet<String>,
    /// Including those that a course or another module needs.
    pub modules: BTreeSet<String>,
}

/// What the reader selects when they enroll in something. Both are ids of modules.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Selection {
    /// To add as well
    pub modules: Vec<String>,
    pub skip: Vec<String>,
}

/// What readers can enroll in. Courses only have their id.
#[derive(Clone, Copy)]
pub enum Item {
    Course(&'static str),
    Module(&'static Outline),
}

impl Item {
    /// Whether the reader is enrolled in it. Not if they skip it.
    fn is_planned(self, account: Account, progress: Progress) -> bool {
        match self {
            Self::Course(id) => account.plan(|p| p.courses.contains(id)) == Some(true),
            Self::Module(module) => progress.state(module) == State::Enrolled,
        }
    }

    fn url(self) -> String {
        match self {
            Self::Course(id) => enroll_in("course", id),
            Self::Module(module) => enroll_in("module", &module.id),
        }
    }
}

/// Path of the reader's plan.
pub fn plan_page() -> String {
    format!("{}/profile/plan", root())
}

/// Path of the page to enroll in something. Courses and modules could have the
/// same id, so it says which one it is.
pub fn enroll_in(kind: &str, id: &str) -> String {
    format!("{}/profile/enroll/{kind}/{id}", root())
}

/// Leads to the page to enroll in something, or removes it from the plan.
#[component]
pub fn Enroll(
    item: Item,
    /// What the reader could take before a module.
    #[prop(optional)]
    preparation: &'static [Outline],
) -> impl IntoView {
    let account = expect_context::<Account>();
    let progress = expect_context::<Progress>();
    let shown = Memo::new(move |_| {
        // Not for a module that is done.
        (account.is_logged_in() || account.can_log_in())
            && !matches!(item, Item::Module(m) if progress.module(m))
    });
    let planned = Memo::new(move |_| item.is_planned(account, progress));
    // Then there is no need to ask.
    let nothing_to_choose = Memo::new(move |_| {
        let open = |m| matches!(progress.state(m), State::None | State::Skipped);
        account.is_logged_in() && matches!(item, Item::Module(_)) && !preparation.iter().any(open)
    });
    move || {
        if !shown.get() {
            ().into_any()
        } else if planned.get() {
            let remove = move |_| progress.set_planned(item, None, || {});
            view! { <button on:click=remove>{t("Unenroll")}</button> }.into_any()
        } else if nothing_to_choose.get() {
            let add = move |_| progress.set_planned(item, Some(Selection::default()), || {});
            view! { <button on:click=add>{t("Enroll")}</button> }.into_any()
        } else {
            view! { <A href=item.url() attr:class="action second">{t("Enroll")}</A> }.into_any()
        }
    }
}

/// What the reader does with each module while they are on the page to enroll.
/// Nothing is saved before they confirm it.
#[derive(Clone, Copy)]
struct Choosing {
    all: &'static EnrollPage,
    progress: Progress,
    /// Changes to what we suggest, by id: whether to take a module.
    changed: RwSignal<BTreeMap<&'static str, bool>>,
    /// The module that the reader wants to skip, until they have read why not.
    asked: RwSignal<Option<&'static str>>,
}

impl Choosing {
    /// Whether the page is about this module itself.
    fn is_this(self, choice: &Choice) -> bool {
        let last = self.all.modules.last();
        self.all.course.is_none()
            && last.is_some_and(|l| l.module.outline.id == choice.module.outline.id)
    }

    /// Modules that are done or in the plan stay what they are.
    fn is_open(self, choice: &Choice) -> bool {
        let state = self.progress.state(&choice.module.outline);
        !self.is_this(choice) && matches!(state, State::None | State::Skipped)
    }

    /// Whether the reader is going to take a module that is open.
    fn takes(self, choice: &Choice) -> bool {
        let outline = &choice.module.outline;
        let changed = self.changed.with(|c| c.get(outline.id.as_str()).copied());
        changed
            .unwrap_or_else(|| !choice.optional && self.progress.state(outline) != State::Skipped)
    }

    fn skip(self, id: &'static str) {
        self.asked.set(None);
        self.changed.update(|c| {
            c.insert(id, false);
        });
    }

    /// Together with other optional modules that it needs.
    fn take(self, id: &'static str) {
        self.changed.update(|changed| {
            let mut todo = vec![id];
            while let Some(id) = todo.pop() {
                let found = |c: &&Choice| c.module.outline.id == id;
                let Some(choice) = self.all.modules.iter().find(found) else {
                    continue;
                };
                if changed.insert(id, true) != Some(true) {
                    let optional = |n: &&String| {
                        let mut all = self.all.modules.iter();
                        all.any(|c| c.optional && c.module.outline.id == **n)
                    };
                    let needs = choice.needs.iter().filter(optional);
                    todo.extend(needs.map(String::as_str));
                }
            }
        });
    }

    /// Titles of modules that the reader takes and that need this one.
    fn built_on(self, id: &str) -> Vec<&'static str> {
        let modules = self.all.modules.iter();
        let affected = modules
            .filter(|c| c.needs.iter().any(|n| n == id) && (!self.is_open(c) || self.takes(c)));
        affected.map(|c| c.module.link.title.as_str()).collect()
    }

    fn selection(self) -> Selection {
        let mut selection = Selection::default();
        for choice in self.all.modules.iter().filter(|c| self.is_open(c)) {
            let id = choice.module.outline.id.clone();
            if self.takes(choice) {
                selection.modules.push(id);
            } else if !choice.optional {
                selection.skip.push(id);
            }
        }
        selection
    }
}

#[component]
pub fn EnrollView(page: &'static Page, this: &'static EnrollPage) -> impl IntoView {
    let account = expect_context::<Account>();
    let progress = expect_context::<Progress>();
    let navigate = StoredValue::new(use_navigate());
    let item = match (&this.course, this.modules.last()) {
        (Some(id), _) => Item::Course(id),
        (None, Some(last)) => Item::Module(&last.module.outline),
        (None, None) => unreachable!("the module itself is part of the list"),
    };
    let choosing = Choosing {
        all: this,
        progress,
        changed: RwSignal::default(),
        asked: RwSignal::default(),
    };
    let enroll = move |_| {
        let selection = untrack(|| choosing.selection());
        progress.set_planned(item, Some(selection), move || {
            navigate.with_value(|n| n(&plan_page(), Default::default()));
        });
    };
    let (is_course, only) = (this.course.is_some(), this.modules.len() == 1);
    let confirm = move || {
        if item.is_planned(account, progress) {
            view! {
                <p>{t("You are enrolled.")} " " <A href=plan_page()>{t("Go to your plan")}</A></p>
            }
            .into_any()
        } else if account.is_logged_in() {
            let label = if is_course {
                t("Enroll in this course")
            } else {
                t("Enroll in this module")
            };
            view! { <button class="primary" on:click=enroll>{label}</button> " " <Unsaved /> }
                .into_any()
        } else if account.can_log_in() {
            view! {
                <p>{t("You need an account to enroll, so that we can save your plan.")}</p>
                <A href=login_page(&item.url()) attr:class="action">{t("Log in")}</A>
            }
            .into_any()
        } else {
            ().into_any()
        }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet enrolling">
            <h1>{tf("Enroll in “{}”", &[&this.title])}</h1>
            {if is_course {
                Some(t("The course consists of the following modules, in the order in which we recommend learning them. You can look through them, and skip individual ones."))
            } else if only {
                None
            } else {
                Some(t("The module builds on others. This is the order in which we recommend learning them. You can look through them, and skip individual ones."))
            }.map(|text| view! { <p>{text}</p> })}
            {this.modules.iter().any(|c| c.optional).then(|| view! {
                <p>{t("Modules marked as optional aren't required, but we recommend them.")}</p>
            })}
            <ol>
                {this.modules.iter().enumerate().map(|(i, choice)| view! {
                    <ChoiceRow choosing choice number=i + 1 />
                }).collect_view()}
            </ol>
            <div class="confirm">{confirm}</div>
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

/// "5 lessons, 2 of them ready · 40 min"
fn extent(choice: &Choice) -> String {
    let ready = choice.module.outline.lessons.len();
    let all = ready + choice.module.outline.planned;
    let lessons = match all {
        1 => t("1 lesson").to_owned(),
        _ => tf("{} lessons", &[&all]),
    };
    let time = tf("{} min", &[&choice.minutes]);
    match ready {
        0 => format!("{lessons} · {}", t("Planned")),
        _ if ready == all => format!("{lessons} · {time}"),
        _ => format!(
            "{} · {time}",
            tf("{}, {} of them ready", &[&lessons, &ready])
        ),
    }
}

#[component]
fn ChoiceRow(choosing: Choosing, choice: &'static Choice, number: usize) -> impl IntoView {
    let account = expect_context::<Account>();
    let link = &choice.module.link;
    let outline = &choice.module.outline;
    let id = outline.id.as_str();
    let left_out = move || choosing.is_open(choice) && !choosing.takes(choice);
    let asked = move || choosing.asked.get() == Some(id);

    let buttons = move || {
        if choosing.is_this(choice) {
            return view! { <span class="state">{t("This module")}</span> }.into_any();
        }
        if !choosing.is_open(choice) {
            let state = choosing.progress.state(outline);
            return view! { <span class="state">{state.label()}</span> }.into_any();
        }
        if !account.is_logged_in() {
            return ().into_any();
        }
        let take = move |_| choosing.take(id);
        match (choice.optional, choosing.takes(choice)) {
            (true, false) => view! {
                <button on:click=take aria-label=tf("Add {}", &[&link.title])>{t("Add")}</button>
            }
            .into_any(),
            (true, true) => view! {
                <span class="state">{t("Added")}</span>
                <button on:click=move |_| choosing.skip(id) aria-label=tf("Remove {}", &[&link.title])>
                    {t("Remove")}
                </button>
            }
            .into_any(),
            (false, false) => view! {
                <span class="state">{t("Skipped")}</span>
                <button on:click=take aria-label=tf("Don't skip {}", &[&link.title])>{t("Don't skip")}</button>
            }
            .into_any(),
            (false, true) => view! {
                <button
                    on:click=move |_| choosing.asked.set(Some(id))
                    aria-expanded=move || asked().to_string()
                    aria-label=tf("Skip {}", &[&link.title])
                >
                    {t("Skip")}
                </button>
            }
            .into_any(),
        }
    };
    let warning = move || {
        asked().then(|| {
            let others = choosing.built_on(id);
            let is_course = choosing.all.course.is_some();
            view! {
                <div class="warning" role="alert">
                    <p>
                        {if is_course {
                            t("This module is part of the course, and we don't recommend skipping it.")
                        } else {
                            t("We don't recommend skipping this module.")
                        }}
                        {(!others.is_empty()).then(|| format!(" {}", tf("These build on it: {}.", &[&others.join(", ")])))}
                        " " {t("If you know it already, you can just answer the quizzes.")}
                    </p>
                    <button on:click=move |_| choosing.skip(id)>{t("Skip anyway")}</button>
                    <button class="quiet" on:click=move |_| choosing.asked.set(None)>{t("Keep it")}</button>
                </div>
            }
        })
    };
    view! {
        <li class:out=left_out>
            <Mark module=outline number=Some(number) />
            <div class="about">
                <h2><A href=link.url.as_str()>{link.title.as_str()}</A></h2>
                <p class="state">
                    {choice.optional.then(|| format!("{} · ", t("Optional")))}
                    {extent(choice)}
                </p>
                <p>{choice.summary.as_str()}</p>
                {choice.why.as_deref().map(|why| view! { <p class="why">{why}</p> })}
            </div>
            <div class="buttons">{buttons}</div>
            {warning}
        </li>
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
            <p>{t("Your plan is empty. Open a course or a module that interests you, and enroll in it.")}</p>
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
    let enrolled = || {
        let courses = all.courses.iter();
        courses.filter(|(c, _)| plan.courses.contains(&c.id))
    };
    let courses: Vec<_> = enrolled().map(|(c, _)| c).collect();
    // As the courses recommend it, and then the others.
    let order: Vec<_> = enrolled().flat_map(|(_, order)| order).collect();
    let mut modules: Vec<_> = all
        .modules
        .iter()
        .filter(|r| plan.modules.contains(&r.module.outline.id))
        .collect();
    modules.sort_by_key(|r| {
        let place = order.iter().position(|id| **id == r.module.outline.id);
        place.unwrap_or(order.len())
    });
    let modules = StoredValue::new(modules);
    let rows = move |state| {
        let mut rows = modules.get_value();
        rows.retain(|r| progress.state(&r.module.outline) == state);
        rows
    };
    let next = move || {
        rows(State::Enrolled)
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
            let rows = rows(State::Enrolled);
            if rows.is_empty() {
                Either::Left(view! { <p><b>{t("You have finished everything in your plan.")}</b></p> })
            } else {
                Either::Right(view! { <h2 class="more">{t("Modules")}</h2> <Rows rows /> })
            }
        }}
        {[State::Done, State::Skipped].map(|state| move || {
            let rows = rows(state);
            (!rows.is_empty()).then(|| view! { <h2 class="more">{state.label()}</h2> <Rows rows /> })
        }).into_iter().collect_view()}
    }
}
