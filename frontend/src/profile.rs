//! Where readers find everything that is theirs. Each part is a short version of
//! a page of its own.
//!
//! The page has all courses and modules, like the plan, and the browser only
//! shows what belongs to the reader.

use leptos::{prelude::*, web_sys::js_sys};
use leptos_router::components::A;
use wasm_bindgen::JsValue;

use crate::{
    account::{Account, login_page, settings},
    content::{CourseRow, Page, PlanPage},
    language::{language, root, t, tf},
    pages::{Bar, Courses, Rows},
    plan::{Learning, Plan, in_plan, plan_page},
    progress::{Progress, State, Unsaved},
};

/// Path of the reader's profile.
pub fn profile_page() -> String {
    format!("{}/profile", root())
}

#[component]
pub fn ProfileView(page: &'static Page, all: &'static PlanPage) -> impl IntoView {
    let account = expect_context::<Account>();
    // Only what this page is about, so that finishing a lesson doesn't redraw it.
    let reader = Memo::new(move |_| account.me(|me| (me.name.clone(), me.joined)));
    let plan = Memo::new(move |_| account.me(|me| me.plan.clone()));
    let body = move || match reader.get() {
        Some((name, joined)) => view! {
            <h1>{name}</h1>
            <p class="state">
                {(joined > 0).then(|| view! { {tf("Joined on {}", &[&date(joined)])} " · " })}
                <A href=settings()>{t("Settings")}</A>
            </p>
            <Numbers all />
            <h2 class="more">{t("Schedule")}</h2>
            <p class="soft">{t("You haven't scheduled any lessons yet.")}</p>
            {move || plan.get().map(|plan| view! { <Mine all plan /> })}
        }
        .into_any(),
        None if account.can_log_in() => view! {
            <h1>{page.title()}</h1>
            <p>{t("With an account, you can put together what you want to learn.")}</p>
            <p><A href=login_page(&profile_page())>{t("Log in")}</A></p>
        }
        .into_any(),
        None => view! { <h1>{page.title()}</h1> }.into_any(),
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet profile">
            {body}
            <Unsaved />
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

/// How much the reader has finished.
#[component]
fn Numbers(all: &'static PlanPage) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let modules = || all.modules.iter().map(|(r, _)| &r.module.outline);
    let lessons = move || {
        let lessons = modules().flat_map(|m| &m.lessons);
        lessons.filter(|l| progress.lesson(l)).count()
    };
    // Some modules can be skipped, but not all of them.
    let is_finished = move |course: &CourseRow| {
        course.modules.iter().all(|m| progress.settled(m))
            && course.modules.iter().any(|m| progress.module(m))
    };
    let courses = move || all.courses.iter().filter(|(c, _)| is_finished(c)).count();
    view! {
        <dl class="numbers">
            <div><dt>{t("Courses finished")}</dt><dd>{courses}</dd></div>
            <div><dt>{t("Modules finished")}</dt><dd>{move || modules().filter(|m| progress.module(m)).count()}</dd></div>
            <div><dt>{t("Lessons finished")}</dt><dd>{lessons}</dd></div>
        </dl>
    }
}

/// What the reader is learning now, and what they have enrolled in.
#[component]
fn Mine(all: &'static PlanPage, plan: Plan) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let (courses, modules) = in_plan(all, &plan);
    // Those that the reader picked, unless a course below has them anyway.
    let picked: Vec<_> = modules
        .iter()
        .map(|(row, _)| row)
        .filter(|r| {
            let id = &r.module.outline.id;
            let listed = |(_, modules): &&(CourseRow, Vec<String>)| modules.contains(id);
            plan.picked.contains(id) && !courses.iter().any(listed)
        })
        .collect();
    let courses: Vec<_> = courses.into_iter().map(|(c, _)| c).collect();
    let modules = StoredValue::new(modules);
    let active = move || {
        let mut active = modules.get_value();
        active.retain(|(r, _)| progress.state(&r.module.outline) == State::Active);
        active
    };
    view! {
        <h2 class="more">{State::Active.label()}</h2>
        {move || {
            let active = active();
            if active.is_empty() {
                view! { <p class="soft">{t("No modules currently active.")}</p> }.into_any()
            } else {
                view! {
                    <ul class="learning">
                        {active.into_iter().map(|(row, lessons)| view! { <Learning row lessons /> }).collect_view()}
                    </ul>
                }
                .into_any()
            }
        }}
        <h2 class="more"><A href=plan_page()>{State::Enrolled.label()}</A></h2>
        {(courses.is_empty() && picked.is_empty()).then(|| view! {
            <p class="soft">{t("You haven't enrolled in anything yet.")} " " <A href=root()>{t("Find something to learn")}</A></p>
        })}
        {(!courses.is_empty()).then(|| view! { <h3>{t("Courses")}</h3> <Courses courses /> })}
        {(!picked.is_empty()).then(|| view! { <h3>{t("Modules")}</h3> <Rows rows=picked /> })}
    }
}

/// A date in the language of the page and the time zone of the reader. Only works
/// in the browser. The time is in seconds since 1970.
fn date(time: i64) -> String {
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"dateStyle".into(), &"long".into());
    let date = js_sys::Date::new(&JsValue::from_f64(time as f64 * 1000.));
    date.to_locale_date_string(language().code, &options).into()
}
