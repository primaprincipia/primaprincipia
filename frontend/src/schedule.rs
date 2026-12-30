//! When the reader wants to study, and which lessons that will be. The server
//! works that out, see `schedule.rs` there.

use leptos::{ev::SubmitEvent, prelude::*, web_sys::js_sys};
use leptos_router::components::A;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

use crate::{
    account::{Account, login_page},
    activity::{full_day_name, weekday_name},
    content::{Link, Page},
    language::{root, t, tf},
    pages::Bar,
    plan::plan_page,
};

/// Days since 1970, which was a Thursday.
pub type Day = i64;

/// A time of the week, on the reader's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StudyTime {
    /// From 1 for Monday to 7 for Sunday.
    pub weekday: u8,
    /// In minutes after midnight.
    pub from: u32,
    pub to: u32,
}

impl StudyTime {
    pub fn is_on(&self, day: Day) -> bool {
        (day + 3).rem_euclid(7) + 1 == Day::from(self.weekday)
    }
}

/// What the reader chooses.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Such as "Europe/Berlin".
    pub time_zone: String,
    pub times: Vec<StudyTime>,
}

/// A lesson or an exam with its time, on the reader's clock.
#[derive(Clone, Serialize, Deserialize)]
pub struct Planned {
    pub day: Day,
    /// In minutes after midnight.
    pub from: u32,
    pub minutes: u32,
    pub link: Link,
    /// Title of the module.
    pub module: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Schedule {
    /// None until the reader has saved any times.
    pub time_zone: Option<String>,
    /// In the order of the week.
    pub times: Vec<StudyTime>,
    pub today: Day,
    /// For the next four weeks, in order.
    pub lessons: Vec<Planned>,
}

/// Why study times can't be saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Problem {
    /// One of them ends before it starts, or isn't part of a day.
    Order,
    /// Two of them are at the same time.
    Overlap,
}

/// Also checked by the server.
pub fn problem(times: &[StudyTime]) -> Option<Problem> {
    let good = |t: &StudyTime| (1..=7).contains(&t.weekday) && t.from < t.to && t.to <= 24 * 60;
    if !times.iter().all(good) {
        return Some(Problem::Order);
    }
    let mut sorted = times.to_vec();
    sorted.sort();
    let touch = |w: &[StudyTime]| w[0].weekday == w[1].weekday && w[1].from < w[0].to;
    sorted.windows(2).any(touch).then_some(Problem::Overlap)
}

/// Path of the page with all of it.
pub fn schedule_page() -> String {
    format!("{}/profile/schedule", root())
}

/// Asks for the schedule, or changes it first. None if that didn't work.
fn send(settings: Option<Settings>, then: impl FnOnce(Option<Schedule>) + 'static) {
    #[cfg(feature = "hydrate")]
    leptos::task::spawn_local(async move {
        use gloo_net::http::Request;
        let url = format!("/api/schedule/{}", crate::language::language().code);
        let request = match settings {
            Some(settings) => Request::put(&url).json(&settings),
            None => Request::get(&url).build(),
        };
        let Ok(request) = request else {
            return then(None);
        };
        then(match request.send().await {
            Ok(response) if response.ok() => response.json().await.ok(),
            _ => None,
        });
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = (settings, then);
}

/// The time zone of the browser.
fn browser_zone() -> String {
    let format = js_sys::Intl::DateTimeFormat::default().resolved_options();
    let zone = js_sys::Reflect::get(&format, &JsValue::from_str("timeZone"));
    let zone = zone.ok().and_then(|z| z.as_string());
    zone.unwrap_or_else(|| "UTC".to_owned())
}

/// Minutes after midnight as "18:05". A day ends at "00:00".
fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The other way around, as browsers write it in a field for a time.
fn minutes(clock: &str) -> Option<u32> {
    let (hours, minutes) = clock.split_once(':')?;
    Some(hours.parse::<u32>().ok()? * 60 + minutes.get(..2)?.parse::<u32>().ok()?)
}

#[component]
pub fn ScheduleView(page: &'static Page) -> impl IntoView {
    let account = expect_context::<Account>();
    let logged_in = Memo::new(move |_| account.is_logged_in());
    let can_log_in = Memo::new(move |_| account.can_log_in());
    let body = move || {
        if logged_in.get() {
            view! { <Mine /> }.into_any()
        } else if can_log_in.get() {
            view! {
                <p>{t("With an account, you can choose when you want to study, and we plan your lessons for these times.")}</p>
                <p><A href=login_page(&schedule_page())>{t("Log in")}</A></p>
            }
            .into_any()
        } else {
            ().into_any()
        }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet schedule">
            <h1>{page.title()}</h1>
            {body}
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

#[component]
fn Unavailable() -> impl IntoView {
    view! { <p role="alert">{t("Your schedule couldn't be loaded. Please try again later.")}</p> }
}

#[component]
fn Mine() -> impl IntoView {
    let schedule = RwSignal::new(None::<Option<Schedule>>);
    send(None, move |answer| {
        // The reader may have left the page in the meantime.
        schedule.try_set(Some(answer));
    });
    let is_there = Memo::new(move |_| schedule.with(|s| s.as_ref().map(Option::is_some)));
    let current = Signal::derive(move || schedule.get().flatten());
    let change = Callback::new(move |new| schedule.set(Some(Some(new))));
    // Doesn't draw the form again after a change, so that it keeps its fields.
    move || match is_there.get() {
        None => ().into_any(),
        Some(false) => view! { <Unavailable /> }.into_any(),
        Some(true) => view! {
            <Times current change />
            <h2 class="more">{t("The next four weeks")}</h2>
            {move || current.get().map(|s| view! { <Lessons schedule=s /> })}
        }
        .into_any(),
    }
}

/// The study times, and a form to add one. Every change is saved right away.
#[component]
fn Times(
    current: Signal<Option<Schedule>>,
    /// Gets the schedule after a change.
    change: Callback<Schedule>,
) -> impl IntoView {
    let weekday = RwSignal::new(1_u8);
    let from = RwSignal::new("18:00".to_owned());
    let to = RwSignal::new("19:00".to_owned());
    let error = RwSignal::new(None::<&'static str>);
    let times = move || current.get().map(|s| s.times).unwrap_or_default();
    let zone = move || current.get().and_then(|s| s.time_zone);
    let save = move |times: Vec<StudyTime>, time_zone: String| {
        error.set(None);
        send(
            Some(Settings { time_zone, times }),
            move |answer| match answer {
                Some(new) => change.run(new),
                None => {
                    error.try_set(Some(t("That couldn't be saved. Please try again.")));
                }
            },
        );
    };
    let same_zone = move || untrack(zone).unwrap_or_else(browser_zone);
    let add = move |event: SubmitEvent| {
        event.prevent_default();
        let read = |field: RwSignal<String>| field.with_untracked(|f| minutes(f));
        let (Some(from), Some(to)) = (read(from), read(to)) else {
            return error.set(Some(t("Please enter both times.")));
        };
        let mut new = untrack(times);
        new.push(StudyTime {
            weekday: weekday.get_untracked(),
            from,
            to: if to == 0 { 24 * 60 } else { to },
        });
        match problem(&new) {
            None => save(new, same_zone()),
            Some(Problem::Order) => error.set(Some(t("The end has to be after the start."))),
            Some(Problem::Overlap) => {
                error.set(Some(t("You already have a study time then.")));
            }
        }
    };
    let row = move |time: StudyTime| {
        let label = tf(
            "{}, {} to {}",
            &[
                &weekday_name(time.weekday),
                &clock(time.from),
                &clock(time.to),
            ],
        );
        let remove = move |_| {
            let mut left = untrack(times);
            left.retain(|t| *t != time);
            save(left, same_zone());
        };
        view! {
            <li>
                <span>{label.clone()}</span>
                <button class="link" aria-label=tf("Remove {}", &[&label]) on:click=remove>{t("Remove")}</button>
            </li>
        }
    };
    view! {
        <p>{t("Choose when you want to study each week. We fill these times with the lessons of your active modules, and lessons that you miss move to the next time.")}</p>
        <ul class="times">{move || times().into_iter().map(row).collect_view()}</ul>
        <form class="add" on:submit=add>
            <label>
                {t("Day")}
                <select on:change=move |e| weekday.set(event_target_value(&e).parse().unwrap_or(1))>
                    {(1..=7_u8).map(|d| view! { <option value=d.to_string()>{weekday_name(d)}</option> }).collect_view()}
                </select>
            </label>
            <label>
                {t("From")}
                <input type="time" prop:value=from on:input=move |e| from.set(event_target_value(&e)) />
            </label>
            <label>
                {t("To")}
                <input type="time" prop:value=to on:input=move |e| to.set(event_target_value(&e)) />
            </label>
            <button type="submit">{t("Add time")}</button>
        </form>
        {move || error.get().map(|text| view! { <p role="alert">{text}</p> })}
        {move || zone().map(|saved| {
            let here = browser_zone();
            let differs = here != saved;
            view! {
                <p class="state">
                    {tf("Your time zone is {}.", &[&saved])}
                    {differs.then(|| {
                        let label = tf("Change it to {}", &[&here]);
                        view! {
                            " "
                            <button class="link" on:click=move |_| save(untrack(times), here.clone())>{label}</button>
                        }
                    })}
                </p>
            }
        })}
    }
}

/// The planned lessons by day, or why there are none.
#[component]
fn Lessons(
    schedule: Schedule,
    /// Only the next seven days, for the profile.
    #[prop(optional)]
    short: bool,
) -> impl IntoView {
    let Schedule {
        times,
        today,
        mut lessons,
        ..
    } = schedule;
    if times.is_empty() {
        return view! {
            <p class="soft">
                {t("You haven't scheduled any lessons yet.")}
                {short.then(|| view! { " " <A href=schedule_page()>{t("Choose when to study")}</A> })}
            </p>
        }
        .into_any();
    }
    if lessons.is_empty() {
        return view! {
            <p class="soft">
                {t("There is nothing to schedule, because no active module has any lessons left.")}
                " "
                <A href=plan_page()>{t("Go to your plan")}</A>
            </p>
        }
        .into_any();
    }
    if short {
        lessons.retain(|l| l.day < today + 7);
    }
    if lessons.is_empty() {
        return view! { <p class="soft">{t("Nothing in the next seven days.")}</p> }.into_any();
    }
    let days = lessons.chunk_by(|a, b| a.day == b.day).map(|lessons| {
        let name = match lessons[0].day - today {
            0 => t("Today").to_owned(),
            1 => t("Tomorrow").to_owned(),
            _ => full_day_name(lessons[0].day),
        };
        let lessons = lessons.iter().map(|lesson| {
            let Link { title, url } = lesson.link.clone();
            view! {
                <li>
                    <time>{clock(lesson.from)}</time>
                    <span>
                        <A href=url>{title}</A>
                        <span class="state">{format!("{} · {}", lesson.module, tf("{} min", &[&lesson.minutes]))}</span>
                    </span>
                </li>
            }
        });
        view! { <li><h3>{name}</h3> <ol>{lessons.collect_view()}</ol></li> }
    });
    let days = days.collect_view();
    view! { <ol class="planned">{days}</ol> }.into_any()
}

/// The next seven days, for the profile.
#[component]
pub fn Week() -> impl IntoView {
    let schedule = RwSignal::new(None::<Option<Schedule>>);
    send(None, move |answer| {
        schedule.try_set(Some(answer));
    });
    move || match schedule.get() {
        None => ().into_any(),
        Some(None) => view! { <Unavailable /> }.into_any(),
        Some(Some(schedule)) => view! { <Lessons schedule short=true /> }.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn study_times_have_to_make_sense() {
        let time = |weekday, from, to| StudyTime { weekday, from, to };
        assert_eq!(problem(&[]), None);
        // One after the other is fine, in any order.
        let good = [time(1, 600, 660), time(1, 540, 600), time(2, 570, 1440)];
        assert_eq!(problem(&good), None);
        assert_eq!(problem(&[time(1, 660, 600)]), Some(Problem::Order));
        assert_eq!(problem(&[time(0, 1, 2)]), Some(Problem::Order));
        assert_eq!(problem(&[time(1, 0, 1441)]), Some(Problem::Order));
        let same = [time(1, 600, 660), time(1, 500, 601)];
        assert_eq!(problem(&same), Some(Problem::Overlap));
    }

    #[test]
    fn times_are_read_and_written() {
        for (text, number) in [("00:00", 0), ("18:05", 1085), ("23:59", 1439)] {
            assert_eq!(minutes(text), Some(number));
            assert_eq!(clock(number), text);
        }
        assert_eq!(clock(24 * 60), "00:00");
        assert_eq!(minutes(""), None);
    }

    #[test]
    fn weeks_start_on_monday() {
        let monday = StudyTime {
            weekday: 1,
            from: 0,
            to: 1,
        };
        // 2024-01-01
        let days: Vec<_> = (19_723..19_735).filter(|d| monday.is_on(*d)).collect();
        assert_eq!(days, [19_723, 19_730]);
    }
}
