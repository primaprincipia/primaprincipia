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
    content::{
        Choice, CourseRow, EnrollPage, Link, ModuleLink, ModuleRow, Outline, Page, PlanPage,
    },
    language::{root, t, tf},
    pages::{Action, Bar, Courses, Mark, Rows, how_far},
    progress::{Progress, State, Unsaved},
};

/// Ids of courses and modules.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub courses: BTreeSet<String>,
    /// Including those that a course or another module needs.
    pub modules: BTreeSet<String>,
    /// Those of them that the reader picked.
    pub picked: BTreeSet<String>,
    /// Those of them that the reader is learning now.
    pub active: BTreeSet<String>,
}

/// What the reader selects when they enroll in something. Both are ids of modules.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Selection {
    /// To add as well
    pub modules: Vec<String>,
    pub skip: Vec<String>,
}

/// A module that is only in the plan because of what the reader wants to leave.
#[derive(Clone, Serialize, Deserialize)]
pub struct Unneeded {
    pub module: ModuleLink,
    /// Ids of others in the same list that it builds on, directly or not.
    pub needs: BTreeSet<String>,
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
            Self::Module(module) => {
                matches!(progress.state(module), State::Active | State::Enrolled)
            }
        }
    }

    /// Where the server changes this part of the plan.
    #[cfg(feature = "hydrate")]
    pub fn api(self) -> String {
        match self {
            Self::Course(id) => format!("/api/plan/course/{id}"),
            Self::Module(module) => format!("/api/plan/module/{}", module.id),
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
            view! { <Unenroll item /> }.into_any()
        } else if nothing_to_choose.get() {
            let add = move |_| progress.enroll(item, Selection::default(), || {});
            view! { <button on:click=add>{t("Enroll")}</button> }.into_any()
        } else {
            view! { <A href=item.url() attr:class="action second">{t("Enroll")}</A> }.into_any()
        }
    }
}

/// Removes something from the plan. If other modules are only there because of
/// it, it asks first which of them to remove too.
#[component]
fn Unenroll(item: Item) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let asked = RwSignal::new(None::<Vec<Unneeded>>);
    let removed = RwSignal::new(BTreeSet::<String>::new());
    let form = NodeRef::<leptos::html::Form>::new();
    // The button that was pressed is gone, so the keyboard continues here.
    Effect::new(move |_| {
        if let Some(form) = form.get() {
            let _ = form.focus();
        }
    });

    let ask = move |_| {
        progress.unneeded(item, move |all| {
            let is_active = |u: &&Unneeded| progress.state(&u.module.outline) == State::Active;
            // What the reader is learning now stays, unless they say otherwise.
            let kept: BTreeSet<_> = untrack(|| {
                let active = all.iter().filter(is_active);
                active
                    .flat_map(|u| u.needs.iter().chain([&u.module.outline.id]))
                    .collect()
            });
            let ids = all.iter().map(|u| &u.module.outline.id);
            let gone: BTreeSet<_> = ids.filter(|id| !kept.contains(id)).cloned().collect();
            // Those that are finished or skipped aren't worth a question.
            let open = all
                .iter()
                .filter(|u| untrack(|| !progress.settled(&u.module.outline)));
            let open: Vec<_> = open.cloned().collect();
            if open.is_empty() {
                progress.unenroll(item, ids_of(&all));
            } else {
                // The reader may have left the page in the meantime.
                removed.try_set(gone);
                asked.try_set(Some(open));
            }
        });
    };
    // A module that stays keeps what it builds on, and one that goes takes along
    // what builds on it.
    let choose = move |chosen: &Unneeded, remove: bool| {
        let id = &chosen.module.outline.id;
        let all = asked.get_untracked().unwrap_or_default();
        removed.update(|removed| {
            if remove {
                let built_on = all.iter().filter(|u| u.needs.contains(id));
                removed.extend(built_on.map(|u| u.module.outline.id.clone()));
                removed.insert(id.clone());
            } else {
                removed.retain(|r| r != id && !chosen.needs.contains(r));
            }
        });
    };
    let choice = move |unneeded: Unneeded| {
        let ModuleLink { link, outline } = unneeded.module.clone();
        let id = outline.id.clone();
        let active =
            move || (progress.state(&outline) == State::Active).then(|| State::Active.label());
        view! {
            <label>
                <input
                    type="checkbox"
                    prop:checked=move || removed.with(|r| r.contains(&id))
                    on:change=move |e| choose(&unneeded, event_target_checked(&e))
                />
                {link.title}
                <span class="state">{active}</span>
            </label>
        }
    };
    move || {
        match asked.get() {
        None => view! { <button on:click=ask>{t("Unenroll")}</button> }.into_any(),
        Some(open) => view! {
            <form
                class="leaving" tabindex="-1" node_ref=form
                on:submit=move |e| {
                    e.prevent_default();
                    progress.unenroll(item, removed.get_untracked().into_iter().collect());
                }
            >
                <fieldset>
                    <legend>
                        {match item {
                            Item::Course(_) => t("These modules are only in your plan because of this course. Which ones do you want to remove too?"),
                            Item::Module(_) => t("These modules are only in your plan because of this one. Which ones do you want to remove too?"),
                        }}
                    </legend>
                    {open.into_iter().map(choice).collect_view()}
                </fieldset>
                <div class="note">{t("What you have finished stays finished.")}</div>
                <button type="submit">{t("Unenroll")}</button>
                <button type="button" class="quiet" on:click=move |_| asked.set(None)>{t("Cancel")}</button>
            </form>
        }
        .into_any(),
    }
    }
}

fn ids_of(modules: &[Unneeded]) -> Vec<String> {
    let ids = modules.iter().map(|u| u.module.outline.id.clone());
    ids.collect()
}

/// Makes a module of the plan active, or pauses it. An active one can build on
/// others that the reader hasn't finished, so it offers to make them active too.
#[component]
pub fn Activate(module: &'static Outline, needs: &'static [ModuleLink]) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let state = Memo::new(move |_| progress.state(module));
    // Without a lesson to read, there is nothing to do yet.
    let waiting = move |m: &Outline| progress.state(m) == State::Enrolled && progress.has_next(m);
    let can_start = Memo::new(move |_| waiting(module));
    let offers = move || {
        let missing = needs.iter().filter(|n| waiting(&n.outline));
        missing
            .map(|need| {
                let title = &need.link.title;
                let start = move |_| progress.set_active(&need.outline.id, true);
                view! {
                    <p class="offer">
                        {tf("This module builds on “{}”, which you haven't finished.", &[title])} " "
                        <button class="link" on:click=start>{t("Make that active too")}</button>
                    </p>
                }
            })
            .collect_view()
    };
    move || {
        match state.get() {
        State::Active => view! {
            <button on:click=move |_| progress.set_active(&module.id, false)>{t("Pause")}</button>
            {offers}
        }
        .into_any(),
        _ if can_start.get() => view! {
            <button on:click=move |_| progress.set_active(&module.id, true)>{t("Make active")}</button>
        }
        .into_any(),
        _ => ().into_any(),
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

    /// Whether it is part of the course, and not of one that this builds on.
    fn is_in_course(self, choice: &Choice) -> bool {
        let mut own = self.all.modules.iter().skip(self.all.earlier);
        let id = &choice.module.outline.id;
        self.all.course.is_some() && own.any(|c| c.module.outline.id == *id)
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
        progress.enroll(item, selection, move || {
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
    let (earlier, own) = this.modules.split_at(this.earlier);
    let list = move |choices: &'static [Choice]| {
        let row = |(i, choice)| view! { <ChoiceRow choosing choice number=i + 1 /> };
        view! { <ol>{choices.iter().enumerate().map(row).collect_view()}</ol> }
    };
    let titles: Vec<_> = this.builds_on.iter().map(|t| tf("“{}”", &[t])).collect();
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet enrolling">
            <h1>{tf("Enroll in “{}”", &[&this.title])}</h1>
            {(!earlier.is_empty()).then(|| view! {
                <p>{tf("The course builds on {}, and needs these modules from there:", &[&titles.join(", ")])}</p>
                {list(earlier)}
            })}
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
            {list(own)}
            <div class="confirm">{confirm}</div>
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

/// "5 lessons, 2 of them ready · 40 min", or that there is nothing yet
fn extent(choice: &Choice) -> String {
    let ready = choice.module.outline.lessons.len();
    let all = ready + choice.module.outline.planned;
    let lessons = match all {
        0 => return t("Planned").to_owned(),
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
            view! {
                <div class="warning" role="alert">
                    <p>
                        {if choosing.is_in_course(choice) {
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

type Rowed<T, U> = Vec<&'static (T, Vec<U>)>;

/// The courses and modules of a plan. Modules are in the order that the courses
/// recommend, and then the others.
pub fn in_plan(
    all: &'static PlanPage,
    plan: &Plan,
) -> (Rowed<CourseRow, String>, Rowed<ModuleRow, Link>) {
    let courses = all.courses.iter();
    let courses: Vec<_> = courses
        .filter(|(c, _)| plan.courses.contains(&c.id))
        .collect();
    let order: Vec<_> = courses.iter().flat_map(|(_, order)| order).collect();
    let modules = all.modules.iter();
    let mut modules: Vec<_> = modules
        .filter(|(r, _)| plan.modules.contains(&r.module.outline.id))
        .collect();
    modules.sort_by_key(|(r, _)| {
        let place = order.iter().position(|id| **id == r.module.outline.id);
        place.unwrap_or(order.len())
    });
    (courses, modules)
}

#[component]
fn Planned(all: &'static PlanPage, plan: Plan) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let (courses, modules) = in_plan(all, &plan);
    let courses: Vec<_> = courses.into_iter().map(|(c, _)| c).collect();
    let modules = StoredValue::new(modules);
    let rows = move |state| {
        let modules = modules.get_value().into_iter();
        let same = modules.filter(|(r, _)| progress.state(&r.module.outline) == state);
        same.collect::<Vec<_>>()
    };
    let list = move |state| rows(state).into_iter().map(|(r, _)| r).collect::<Vec<_>>();
    // What to do first, as long as the reader hasn't decided that.
    let next = move || {
        let mut enrolled = list(State::Enrolled).into_iter();
        enrolled.find(|r| progress.has_next(&r.module.outline))
    };
    view! {
        {move || {
            let active = rows(State::Active);
            if active.is_empty() {
                next().map(|row| {
                    let lessons = &row.module.outline.lessons;
                    let started = lessons.iter().any(|l| progress.lesson(l));
                    view! {
                        <Action link=&row.module.link started />
                        <p class="soft">{t("When you start learning a module, make it active. Then you'll find its next lesson here.")}</p>
                    }
                }).into_any()
            } else {
                view! {
                    <h2 class="more">{State::Active.label()}</h2>
                    <ul class="learning">
                        {active.into_iter().map(|(row, lessons)| view! { <Learning row lessons /> }).collect_view()}
                    </ul>
                }.into_any()
            }
        }}
        {(!courses.is_empty()).then(|| view! {
            <h2 class="more">{t("Courses")}</h2>
            <Courses courses />
        })}
        {move || {
            let enrolled = list(State::Enrolled);
            if !enrolled.is_empty() {
                Some(Either::Right(view! { <h2 class="more">{t("Modules")}</h2> <Rows rows=enrolled /> }))
            } else if rows(State::Active).is_empty() {
                Some(Either::Left(view! { <p><b>{t("You have finished everything in your plan.")}</b></p> }))
            } else {
                None
            }
        }}
        {[State::Done, State::Skipped].map(|state| move || {
            let rows = list(state);
            (!rows.is_empty()).then(|| view! { <h2 class="more">{state.label()}</h2> <Rows rows /> })
        }).into_iter().collect_view()}
    }
}

/// An active module with its next lesson, or its exam.
#[component]
pub fn Learning(row: &'static ModuleRow, lessons: &'static [Link]) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let ModuleLink { link, outline } = &row.module;
    let next = move || {
        let mut all = outline.steps().zip(lessons);
        all.find(|(key, _)| !progress.lesson(key)).map(|(_, l)| l)
    };
    let started = move || outline.lessons.iter().any(|l| progress.lesson(l));
    view! {
        <li>
            <Mark module=outline />
            <div class="about">
                <h3><A href=link.url.as_str()>{link.title.as_str()}</A></h3>
                <span class="state">{how_far(outline, &row.needs)}</span>
            </div>
            {move || next().map(|link| view! { <Action link started=started() /> })}
            <button
                on:click=move |_| progress.set_active(&outline.id, false)
                aria-label=tf("Pause {}", &[&link.title])
            >
                {t("Pause")}
            </button>
        </li>
    }
}
