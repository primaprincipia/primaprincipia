//! The lesson page: text on the left, the matching figure on the right.
//!
//! Every figure is also rendered as a still within the text. CSS decides which
//! of the two is visible, so narrow screens and print need no extra logic.

use leptos::{ev, html, prelude::*};
use leptos_router::{components::A, hooks::use_params_map};

use crate::{
    content::{LESSONS, Lesson, Passage, State},
    figures::{FigureView, Markers},
};

/// Whether the reader wants figures beside the text. Shared by all lessons.
#[derive(Clone, Copy)]
pub struct Beside(pub RwSignal<bool>);

#[component]
pub fn LessonPage() -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| params.with(|p| p.get("id")));
    move || match LESSONS.iter().find(|l| Some(l.id) == id.get().as_deref()) {
        Some(lesson) => view! { <LessonView lesson=lesson /> }.into_any(),
        None => view! { <main class="missing"><p>"There is no such lesson. " <A href="/">"All modules"</A></p></main> }.into_any(),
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
    let refs: Vec<NodeRef<html::Section>> = lesson.passages.iter().map(|_| NodeRef::new()).collect();
    let refs = StoredValue::new(refs);

    // The active passage is the last one whose top has passed the reading line.
    let update = move || {
        let height = window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(800.0);
        // Near the top of the page the line is higher, so that a tall screen
        // doesn't skip the first passages.
        let scrolled = window().scroll_y().unwrap_or(0.0);
        let line = (height * 0.45).min(180.0 + scrolled);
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
    let scroll = window_event_listener(ev::scroll, move |_| update());
    let resize = window_event_listener(ev::resize, move |_| update());
    on_cleanup(move || {
        scroll.remove();
        resize.remove();
    });
    window().scroll_to_with_x_and_y(0.0, 0.0);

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
            if p.figure == i { p.state.clone() } else { prev.cloned().unwrap_or_default() }
        });
        view! {
            <div class="slot" class:on=move || lesson.passages[active.get()].figure == i>
                <FigureView figure=figure number=number(lesson, i) state=state.into() live=true />
            </div>
        }
    };

    view! {
        <Markers />
        <header class="bar">
            <A href="/">"All modules"</A>
            <span class="lesson-name">{lesson.title.as_str()}</span>
            <nav aria-label="Figures" class="layout">
                <button aria-pressed=move || beside.get().to_string() on:click=move |_| beside.set(true)>"Figures beside text"</button>
                <button aria-pressed=move || (!beside.get()).to_string() on:click=move |_| beside.set(false)>"In text"</button>
            </nav>
        </header>
        <main class="lesson" class:beside=move || beside.get()>
            <article>
                <h1>{lesson.title.as_str()}</h1>
                {lesson.passages.iter().enumerate().map(passage).collect_view()}
                <footer>
                    {lesson.source.as_ref().map(|(name, url, changes)| view! {
                        <p>"Adapted from " <a href=url.as_str()>{name.as_str()}</a> ". " {changes.as_str()}</p>
                    })}
                    <p>"This lesson is licensed under " <a href=lesson.license_url.as_str()>{lesson.license.as_str()}</a> "."</p>
                </footer>
            </article>
            <aside aria-label="Figure for the current passage">
                {lesson.figures.iter().enumerate().map(panel).collect_view()}
            </aside>
        </main>
    }
}
