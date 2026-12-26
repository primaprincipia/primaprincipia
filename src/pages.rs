//! The two lesson layouts. Same text, same stage, different arrangement.

use leptos::{ev, html, prelude::*};
use leptos_router::components::A;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::{
    lesson::{STEPS, Step},
    player::Player,
    stage::Stage,
};

/// Turn `backticks` into <code>.
fn inline(text: &'static str) -> impl IntoView {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 { view! { <code>{part}</code> }.into_any() } else { part.into_any() }
        })
        .collect_view()
}

fn body(step: &'static Step) -> impl IntoView {
    step.text.iter().map(|p| view! { <p>{inline(p)}</p> }).collect_view()
}

#[component]
fn LessonHeader() -> impl IntoView {
    view! {
        <header class="bar">
            <A href="/">"All modules"</A>
            <span class="lesson-name">"What is a pointer?"</span>
            <nav aria-label="Layout">
                <A href="/pointers/split">"Split"</A>
                <A href="/pointers/center">"Center stage"</A>
            </nav>
        </header>
    }
}

#[component]
pub fn Split() -> impl IntoView {
    let player = expect_context::<Player>();
    let refs: Vec<NodeRef<html::Section>> = STEPS.iter().map(|_| NodeRef::new()).collect();
    let refs = StoredValue::new(refs);

    let scroll_to = move |i: usize, behavior| {
        if let Some(el) = refs.with_value(|r| r[i].get_untracked()) {
            let options = ScrollIntoViewOptions::new();
            options.set_behavior(behavior);
            options.set_block(ScrollLogicalPosition::Center);
            el.scroll_into_view_with_scroll_into_view_options(&options);
        }
    };

    // Arriving from the other layout: keep the reader's place.
    let start = player.step.get_untracked();
    let ready = StoredValue::new(start == 0);
    Effect::new(move |_| {
        request_animation_frame(move || {
            if start > 0 {
                scroll_to(start, ScrollBehavior::Instant);
            }
            ready.try_set_value(true);
        });
    });

    // The active step is the last one whose top has passed the reading line.
    let handle = window_event_listener(ev::scroll, move |_| {
        if !ready.try_get_value().unwrap_or(false) {
            return;
        }
        let height = window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(800.0);
        let width = window().inner_width().ok().and_then(|w| w.as_f64()).unwrap_or(1200.0);
        let line = height * if width < 860.0 { 0.78 } else { 0.55 };
        let active = refs.with_value(|r| {
            r.iter()
                .filter_map(|r| r.get_untracked())
                .take_while(|el| el.get_bounding_client_rect().top() < line)
                .count()
        });
        player.go(active.saturating_sub(1));
    });
    on_cleanup(move || handle.remove());

    view! {
        <LessonHeader />
        <main class="split">
            <article>
                {STEPS.iter().enumerate().map(|(i, step)| view! {
                    <section
                        node_ref=refs.with_value(|r| r[i])
                        class:active=move || player.step.get() == i
                        on:click=move |_| scroll_to(i, ScrollBehavior::Smooth)
                    >
                        <h2>{step.title}</h2>
                        {body(step)}
                    </section>
                }).collect_view()}
            </article>
            <aside><Stage player=player /></aside>
        </main>
    }
}

#[component]
pub fn Center() -> impl IntoView {
    let player = expect_context::<Player>();
    let last = STEPS.len() - 1;
    let handle = window_event_listener(ev::keydown, move |e| {
        let typing = document().active_element().is_some_and(|el| el.tag_name() == "INPUT");
        match e.key().as_str() {
            "ArrowRight" if !typing => player.next(),
            "ArrowLeft" if !typing => player.back(),
            _ => {}
        }
    });
    on_cleanup(move || handle.remove());

    view! {
        <LessonHeader />
        <main class="center">
            <Stage player=player />
            <div class="caption">
                <button on:click=move |_| player.back() disabled=move || player.step.get() == 0>"Back"</button>
                <div class="words" aria-live="polite">
                    {move || {
                        let step = &STEPS[player.step.get()];
                        view! { <h2>{step.title}</h2> {body(step)} }
                    }}
                    <div class="dots">
                        {STEPS.iter().enumerate().map(|(i, s)| view! {
                            <button
                                aria-label=s.title
                                title=s.title
                                class:on=move || player.step.get() == i
                                on:click=move |_| player.go(i)
                            ></button>
                        }).collect_view()}
                    </div>
                </div>
                <button class="primary" on:click=move |_| player.next()
                    disabled=move || player.step.get() == last>"Next"</button>
            </div>
        </main>
    }
}
