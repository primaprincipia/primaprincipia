//! The lesson page: text on the left, the matching figure on the right.
//!
//! Every figure is also rendered as a still within the text. CSS decides which
//! of the two is visible, so narrow screens and print need no extra logic.

use common::catalog::Entry;
use leptos::{ev, html, prelude::*};
use leptos_router::{
    NavigateOptions,
    components::A,
    hooks::{use_navigate, use_params_map, use_query_map},
};

use crate::{
    account::{Account, login_page},
    content::{Lesson, Passage, State, catalog, lesson as find_lesson, written},
    figures::{FigureView, Markers},
    language::{language, t, tf},
    pages::{Bar, NotFound, crumbs_to, module_at},
    progress::{Progress, Unsaved},
    quiz::Quiz,
};

/// Added to the address when someone passes the quiz and then logs in. The page
/// is loaded again, and would have forgotten it.
const PASSED: &str = "passed";

/// Whether the reader wants figures beside the text. Shared by all lessons.
#[derive(Clone, Copy)]
pub struct Beside(pub RwSignal<bool>);

#[component]
pub fn LessonPage() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| params.with(|p| Some((&*module_at(p)?.id, p.get("lesson")?))));
    let find = move || {
        let (module, lesson) = id.get()?;
        find_lesson(module, &lesson)
    };
    move || match find() {
        Some(lesson) => view! { <LessonView lesson=lesson /> }.into_any(),
        None => view! { <NotFound /> }.into_any(),
    }
}

/// Number figures in the order in which the text shows them.
fn number(lesson: &Lesson, figure: usize) -> usize {
    let mut seen = Vec::new();
    for p in &lesson.passages {
        if !seen.contains(&p.figure) {
            seen.push(p.figure);
        }
    }
    seen.iter().position(|f| *f == figure).map_or(0, |i| i + 1)
}

#[component]
fn LessonView(lesson: &'static Lesson) -> impl IntoView {
    let Beside(beside) = expect_context();
    let active = RwSignal::new(0_usize);
    let refs: Vec<NodeRef<html::Section>> =
        lesson.passages.iter().map(|_| NodeRef::new()).collect();
    let refs = StoredValue::new(refs);

    let height = || {
        window()
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(800.0)
    };
    // The active passage is the last one whose top has passed the reading line.
    let update = move || {
        // Near the top of the page the line is higher, so that a tall screen
        // doesn't skip the first passages.
        let scrolled = window().scroll_y().unwrap_or(0.0);
        let line = (height() * 0.45).min(180.0 + scrolled);
        let passed = refs.try_with_value(|r| {
            r.iter()
                .filter_map(|r| r.get_untracked())
                .take_while(|el| el.get_bounding_client_rect().top() < line)
                .count()
        });
        let now = passed.unwrap_or(0).saturating_sub(1);
        if active.try_get_untracked().is_some_and(|a| a != now) {
            active.set(now);
        }
    };
    // Only runs in the browser. After a reload, it may start further down.
    Effect::new(move |_| {
        update();
        let scroll = window_event_listener(ev::scroll, move |_| update());
        let resize = window_event_listener(ev::resize, move |_| update());
        on_cleanup(move || {
            scroll.remove();
            resize.remove();
        });
    });

    let go_to = Callback::new(move |i: usize| {
        if let Some(el) = refs.with_value(|r| r[i].get_untracked()) {
            let top = el.get_bounding_client_rect().top() + window().scroll_y().unwrap_or(0.0);
            // Just past the reading line, so that this passage is the active one.
            window().scroll_to_with_x_and_y(0.0, top - height() * 0.45 + 40.0);
        }
    });
    let passed = RwSignal::new(false);
    finish_once_passed(lesson, passed);

    let module = catalog().module(lesson.module);
    let this = Entry::Written(lesson.id.to_owned());
    let position = module
        .lessons
        .iter()
        .position(|l| *l == this)
        .map_or(0, |i| i + 1);

    let mut crumbs = crumbs_to(module);
    crumbs.push((&lesson.title, lesson.url()));

    let passage = move |(i, p): (usize, &'static Passage)| {
        let still = Signal::derive(move || p.state.clone());
        view! {
            <section node_ref=refs.with_value(|r| r[i]) class:active=move || active.get() == i>
                <div inner_html=p.html.as_str()></div>
                <div class="inline">
                    <FigureView figure=&lesson.figures[p.figure] number=number(lesson, p.figure) state=still live=false />
                </div>
            </section>
        }
    };
    let panel = move |(i, figure)| {
        // Figures keep their last state while others are shown.
        let state = Memo::new(move |prev: Option<&State>| {
            let p = &lesson.passages[active.get()];
            if p.figure == i {
                p.state.clone()
            } else {
                prev.cloned().unwrap_or_default()
            }
        });
        view! {
            <div class="slot" class:on=move || lesson.passages[active.get()].figure == i>
                <FigureView figure=figure number=number(lesson, i) state=state.into() live=true />
            </div>
        }
    };

    view! {
        <Markers />
        <Bar crumbs=crumbs>
            <nav aria-label=t("Figures") class="layout">
                <button aria-pressed=move || beside.get().to_string() on:click=move |_| beside.set(true)>{t("Figures beside text")}</button>
                <button aria-pressed=move || (!beside.get()).to_string() on:click=move |_| beside.set(false)>{t("In text")}</button>
            </nav>
        </Bar>
        <main class="lesson" class:beside=move || beside.get()>
            <article lang=lesson.language>
                <p class="crumb">{tf("Lesson {} of {}", &[&position, &module.lessons.len()])}</p>
                <h1>{lesson.title.as_str()}</h1>
                {(lesson.language != language().code).then(|| view! {
                    <p class="note" lang=language().code>{t("This lesson hasn't been translated yet, so you see the original.")}</p>
                })}
                {lesson.passages.iter().enumerate().map(passage).collect_view()}
                <Quiz lesson=lesson go_to=go_to passed=passed />
                <Finish lesson=lesson passed=passed />
                <footer>
                    {lesson.source.as_ref().map(|(name, url, changes)| view! {
                        <p>{t("Adapted from")} " " <a href=url.as_str()>{name.as_str()}</a> ". " {changes.as_str()}</p>
                    })}
                    <p>{t("This lesson is licensed under")} " " <a href=lesson.license_url.as_str()>{lesson.license.as_str()}</a> "."</p>
                </footer>
            </article>
            <aside aria-label=t("Figure for the current passage")>
                {lesson.figures.iter().enumerate().map(panel).collect_view()}
            </aside>
        </main>
    }
}

/// Marks the lesson as done after the quiz, or after logging in, whichever comes
/// last.
fn finish_once_passed(lesson: &'static Lesson, passed: RwSignal<bool>) {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let logged_in = Memo::new(move |_| account.is_logged_in());
    let query = use_query_map();
    let navigate = use_navigate();
    Effect::new(move |_| {
        if query.with_untracked(|q| q.get(PASSED).is_some()) {
            passed.set(true);
            // Or else reloading the page would mark it again.
            let options = NavigateOptions {
                replace: true,
                scroll: false,
                ..Default::default()
            };
            navigate(&lesson.url(), options);
        }
    });
    Effect::new(move |_| {
        if passed.get() && logged_in.get() {
            progress.set_lesson(lesson, true);
        }
    });
}

/// Where to go from here, and a way to finish without the quiz.
#[component]
fn Finish(lesson: &'static Lesson, passed: RwSignal<bool>) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let done = move || progress.lesson(lesson);
    let next = written(catalog().module(lesson.module))
        .skip_while(|l| l.id != lesson.id)
        .nth(1);
    view! {
        <div class="finish" class:done=done>
            <p aria-live="polite">
                {move || if done() {
                    format!("✓ {}", t("You have finished this lesson."))
                } else if passed.get() && !account.is_logged_in() {
                    t("You have answered all questions.").to_owned()
                } else {
                    t("Answer all questions to finish this lesson.").to_owned()
                }}
                " "
                {move || account.is_logged_in().then(|| view! {
                    <button class="link" on:click=move |_| progress.set_lesson(lesson, !untrack(|| progress.lesson(lesson)))>
                        {move || if done() { t("Mark as not done") } else { t("Mark as done without the quiz") }}
                    </button>
                })}
                {move || account.can_log_in().then(|| {
                    let query = if passed.get() { format!("?{PASSED}=1") } else { String::new() };
                    let to = format!("{}{query}", lesson.url());
                    view! { <A href=login_page(&to)>{t("Log in to save your progress")}</A> }
                })}
                " "
                <Unsaved />
            </p>
            {match next {
                Some(l) => view! { <A href=l.url()>{tf("Next: {}", &[&l.title])}</A> }.into_any(),
                None => {
                    let module = catalog().module(lesson.module);
                    view! { <A href=module.url.as_str()>{tf("Back to {}", &[&module.title])}</A> }.into_any()
                },
            }}
        </div>
    }
}
