//! What the reader has done and when, as a map of the last year and as a list.
//!
//! The server only sends dates and ids. The browser sorts them into days, because
//! it knows the reader's time zone.

use std::collections::{BTreeMap, BTreeSet};

use leptos::{ev::KeyboardEvent, prelude::*, web_sys::js_sys};
use leptos_router::components::A;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

use crate::{
    account::{Account, login_page},
    content::{Link, Page, PlanPage},
    language::{language, root, t, tf},
    pages::Bar,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// In seconds since 1970.
    pub at: i64,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum What {
    /// Finished a lesson, by its key.
    Lesson(String),
    /// Enrolled in a course or a module, by its id.
    Course(String),
    Module(String),
    /// Passed the exam of a module, by the id of that.
    Exam(String),
}

/// Days since 1970, which was a Thursday.
type Day = i64;

const WEEKS: i64 = 53;
/// How many entries the profile shows.
const FEW: usize = 10;

/// Path of the page with everything.
pub fn activity_page() -> String {
    format!("{}/profile/activity", root())
}

#[component]
pub fn ActivityView(page: &'static Page, all: &'static PlanPage) -> impl IntoView {
    let account = expect_context::<Account>();
    let logged_in = Memo::new(move |_| account.is_logged_in());
    let can_log_in = Memo::new(move |_| account.can_log_in());
    let body = move || {
        if logged_in.get() {
            view! { <Activity all /> }.into_any()
        } else if can_log_in.get() {
            view! {
                <p>{t("With an account, we save what you have finished, and you see it on all your devices.")}</p>
                <p><A href=login_page(&activity_page())>{t("Log in")}</A></p>
            }
            .into_any()
        } else {
            ().into_any()
        }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet">
            <h1>{page.title()}</h1>
            {body}
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

/// An event with what it is about, as far as that still exists.
#[derive(Clone)]
struct Entry {
    at: i64,
    day: Day,
    is_lesson: bool,
    link: &'static Link,
    /// What happened, and where.
    about: String,
}

/// The map and the list, only for readers who are logged in.
#[component]
pub fn Activity(
    all: &'static PlanPage,
    /// Only the newest entries, unless the reader selects a day.
    #[prop(optional)]
    short: bool,
) -> impl IntoView {
    let events = RwSignal::new(None::<Result<Vec<Event>, ()>>);
    #[cfg(feature = "hydrate")]
    leptos::task::spawn_local(async move {
        let request = gloo_net::http::Request::get("/api/account/activity");
        let answer = match request.send().await {
            Ok(response) if response.ok() => response.json().await.map_err(|_| ()),
            _ => Err(()),
        };
        // The reader may have left the page in the meantime.
        events.try_set(Some(answer));
    });
    move || match events.get() {
        None => ().into_any(),
        Some(Err(())) => view! {
            <p role="alert">{t("Your activity couldn't be loaded. Please try again later.")}</p>
        }
        .into_any(),
        Some(Ok(events)) => {
            let entries = describe(all, events);
            view! { <Days entries short /> }.into_any()
        }
    }
}

fn describe(all: &'static PlanPage, events: Vec<Event>) -> Vec<Entry> {
    let mut lessons = BTreeMap::new();
    let mut modules = BTreeMap::new();
    let mut exams = BTreeMap::new();
    for (row, links) in &all.modules {
        let outline = &row.module.outline;
        modules.insert(outline.id.as_str(), &row.module.link);
        for (key, link) in outline.lessons.iter().zip(links) {
            lessons.insert(key.as_str(), (link, &row.module.link));
        }
        if outline.exam.is_some()
            && let Some(link) = links.last()
        {
            exams.insert(outline.id.as_str(), (link, &row.module.link));
        }
    }
    let courses = all.courses.iter().map(|(c, _)| (c.id.as_str(), &c.link));
    let courses: BTreeMap<_, _> = courses.collect();
    let entry = |event: Event| {
        let (link, about) = match &event.what {
            What::Lesson(key) => {
                let (link, module) = lessons.get(key.as_str())?;
                let about = format!("{} · {}", t("Finished a lesson"), module.title);
                (*link, about)
            }
            What::Exam(id) => {
                let (link, module) = exams.get(id.as_str())?;
                (
                    *link,
                    format!("{} · {}", t("Passed the exam"), module.title),
                )
            }
            What::Course(id) => (
                *courses.get(id.as_str())?,
                t("Enrolled in a course").to_owned(),
            ),
            What::Module(id) => (
                *modules.get(id.as_str())?,
                t("Enrolled in a module").to_owned(),
            ),
        };
        Some(Entry {
            at: event.at,
            day: day(event.at),
            is_lesson: matches!(event.what, What::Lesson(_)),
            link,
            about,
        })
    };
    events.into_iter().filter_map(entry).collect()
}

#[component]
fn Days(entries: Vec<Entry>, short: bool) -> impl IntoView {
    let selected = RwSignal::new(None::<Day>);
    let mut counts = BTreeMap::new();
    for entry in entries.iter().filter(|e| e.is_lesson) {
        *counts.entry(entry.day).or_insert(0) += 1;
    }
    let nothing = entries.is_empty();
    let entries = StoredValue::new(entries);
    let shown = move || {
        let mut shown = entries.get_value();
        match selected.get() {
            Some(day) => shown.retain(|e| e.day == day),
            None if short => shown.truncate(FEW),
            None => {}
        }
        shown
    };
    view! {
        <Heatmap counts selected />
        {nothing.then(|| view! {
            <p class="soft">{t("Nothing here yet. Once you finish a lesson, you'll see it here.")}</p>
        })}
        {move || selected.get().map(|day| view! {
            <p class="selected" role="status">
                <b>{day_name(day)}</b>
                <button class="link" on:click=move |_| selected.set(None)>{t("Show all days")}</button>
            </p>
        })}
        <ul class="feed">
            {move || shown().into_iter().map(|entry| view! {
                <li>
                    <span>
                        <A href=entry.link.url.as_str()>{entry.link.title.as_str()}</A>
                        <span class="state">{entry.about}</span>
                    </span>
                    <span class="state">{date(entry.at)}</span>
                </li>
            }).collect_view()}
        </ul>
    }
}

/// One square per day, and one column per week. Selecting a day only shows what
/// happened then.
#[component]
fn Heatmap(counts: BTreeMap<Day, usize>, selected: RwSignal<Option<Day>>) -> impl IntoView {
    let today = day(now());
    let first = first_day(today);
    let counts: BTreeMap<_, _> = counts.range(first..=today).map(|(d, n)| (*d, *n)).collect();
    let total: usize = counts.values().sum();
    // One stop for the tab key, and the arrows lead to the other days.
    let days = StoredValue::new(counts.keys().copied().collect::<BTreeSet<Day>>());
    let current = RwSignal::new(counts.keys().next_back().copied());
    let on_key = move |event: KeyboardEvent| {
        let Some(from) = current.get_untracked() else {
            return;
        };
        let to = days.with_value(|days| match event.key().as_str() {
            "ArrowLeft" | "ArrowUp" => days.range(..from).next_back().copied(),
            "ArrowRight" | "ArrowDown" => days.range(from + 1..).next().copied(),
            "Home" => days.first().copied(),
            "End" => days.last().copied(),
            _ => None,
        });
        if let Some(to) = to {
            event.prevent_default();
            current.set(Some(to));
            let square = document().get_element_by_id(&format!("day-{to}"));
            if let Some(square) = square.and_then(|s| s.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = square.focus();
            }
        }
    };

    let mut before = None;
    let months = (0..WEEKS).filter_map(|week| {
        let start = first + 7 * week;
        let month = format(start * DAY, "month", "short", true);
        let is_new = before.replace(month.clone()) != Some(month.clone());
        // The first one may be about to end, and would touch the next.
        let next = format((start + 14) * DAY, "month", "short", true);
        (is_new && (week > 0 || next == month)).then(|| {
            view! { <span style:grid-column=format!("{} / span 3", week + 1)>{month}</span> }
        })
    });
    let months = months.collect_view();
    let squares = (first..=today).map(|day| {
        let place = format!("{} / {}", (day - first) % 7 + 1, (day - first) / 7 + 1);
        let Some(count) = counts.get(&day).copied() else {
            return view! { <i style:grid-area=place></i> }.into_any();
        };
        let label = format!("{}: {}", day_name(day), finished(count));
        view! {
            <button
                id=format!("day-{day}")
                style:grid-area=place
                data-level=level(count).to_string()
                title=label.clone()
                aria-label=label
                aria-pressed=move || (selected.get() == Some(day)).to_string()
                tabindex=move || if current.get() == Some(day) { "0" } else { "-1" }
                on:click=move |_| {
                    current.set(Some(day));
                    selected.update(|s| *s = (*s != Some(day)).then_some(day));
                }
            ></button>
        }
        .into_any()
    });
    view! {
        <div class="heatmap">
            <div class="year">
                <div>
                    <div class="months" aria-hidden="true">{months}</div>
                    <div
                        class="days" role="group" aria-label=t("Days with finished lessons")
                        on:keydown=on_key
                    >
                        {squares.collect_view()}
                    </div>
                </div>
            </div>
            <p class="state">{tf("{} in the last 12 months", &[&finished(total)])}</p>
        </div>
    }
}

fn finished(count: usize) -> String {
    match count {
        1 => t("1 lesson finished").to_owned(),
        _ => tf("{} lessons finished", &[&count]),
    }
}

/// How strongly to colour a day, from 1 to 4.
fn level(count: usize) -> usize {
    count.clamp(1, 4)
}

/// The Monday of the first week on the map.
fn first_day(today: Day) -> Day {
    let monday = today - (today + 3).rem_euclid(7);
    monday - 7 * (WEEKS - 1)
}

const DAY: i64 = 24 * 60 * 60;

// The rest only works in the browser. All times are in seconds since 1970.

fn js_date(time: i64) -> js_sys::Date {
    js_sys::Date::new(&JsValue::from_f64(time as f64 * 1000.))
}

fn now() -> i64 {
    (js_sys::Date::now() / 1000.) as i64
}

/// The day in the reader's time zone, which can differ between summer and winter.
fn day(time: i64) -> Day {
    let offset = js_date(time).get_timezone_offset() * 60.;
    (time - offset as i64).div_euclid(DAY)
}

pub fn day_name(day: Day) -> String {
    format(day * DAY, "dateStyle", "long", true)
}

/// With the weekday.
pub fn full_day_name(day: Day) -> String {
    format(day * DAY, "dateStyle", "full", true)
}

/// From 1 for Monday to 7 for Sunday.
pub fn weekday_name(weekday: u8) -> String {
    // The first Sunday of 1970 was the fourth of January.
    format((3 + i64::from(weekday)) * DAY, "weekday", "long", true)
}

/// A date in the language of the page and the reader's time zone.
pub fn date(time: i64) -> String {
    format(time, "dateStyle", "long", false)
}

fn format(time: i64, option: &str, value: &str, utc: bool) -> String {
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &option.into(), &value.into());
    if utc {
        let _ = js_sys::Reflect::set(&options, &"timeZone".into(), &"UTC".into());
    }
    let text = js_date(time).to_locale_date_string(language().code, &options);
    text.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_ends_with_this_week() {
        // 2024-01-01 was a Monday.
        let monday = 19_723;
        for today in monday..monday + 7 {
            let first = first_day(today);
            assert_eq!(first, monday - 52 * 7);
            assert!((today - first) / 7 < WEEKS);
        }
        assert_eq!(first_day(monday + 7), monday - 51 * 7);
    }
}
