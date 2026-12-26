//! All modules, grouped by topic, with their dependencies and progress.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::components::A;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::{
    catalog::{CATALOG, Entry, Module},
    progress::Progress,
};

/// The module selected in the overview. Kept while reading a lesson.
#[derive(Clone, Copy)]
pub struct Selected(pub RwSignal<&'static str>);

#[component]
pub fn Overview() -> impl IntoView {
    let Selected(selected) = expect_context();
    let path = RwSignal::new(None::<usize>);
    let foundations = Memo::new(move |_| CATALOG.foundations(selected.get()));

    view! {
        <header class="bar"><strong>"Courses"</strong></header>
        <main class="overview">
            <div class="intro">
                <h1>"Start anywhere. Go as deep as you like."</h1>
                <p>"Most of these are still placeholders. “Pointers” and “Virtual memory” have lessons you can open."</p>
                <div class="paths" role="group" aria-label="Suggested paths">
                    <span>"Suggested paths"</span>
                    {CATALOG.paths.iter().enumerate().map(|(i, p)| view! {
                        <button
                            aria-pressed=move || (path.get() == Some(i)).to_string()
                            on:click=move |_| path.update(|p| *p = if *p == Some(i) { None } else { Some(i) })
                        >{p.title.as_str()}</button>
                    }).collect_view()}
                </div>
            </div>
            <div class="topics">
                {CATALOG.topics.iter().map(|topic| view! {
                    <section>
                        <h2>{topic.title.as_str()}</h2>
                        {topic.modules.iter().map(|m| view! {
                            <Row module=m selected=selected path=path foundations=foundations />
                        }).collect_view()}
                    </section>
                }).collect_view()}
            </div>
            <aside aria-label="How the selected module connects to others">
                {move || view! { <Neighbours module=CATALOG.module(selected.get()) selected=selected /> }}
            </aside>
        </main>
    }
}

#[component]
fn Row(
    module: &'static Module,
    selected: RwSignal<&'static str>,
    path: RwSignal<Option<usize>>,
    foundations: Memo<BTreeSet<&'static str>>,
) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let id = module.id.as_str();
    let open = move || selected.get() == id;
    // Position on the chosen path, if any.
    let stop = move || path.get().map(|p| CATALOG.paths[p].modules.iter().position(|m| m == id));
    let finished = move || module.written().filter(|l| progress.lesson(l)).count();
    let status = move || {
        let missing = progress.missing(module);
        if progress.module(module) {
            "Done".to_owned()
        } else if finished() > 0 {
            format!("{} of {} lessons", finished(), module.lessons.len())
        } else if missing.is_empty() {
            "Ready to start".to_owned()
        } else {
            format!("After {}", missing.join(", "))
        }
    };

    view! {
        <div
            id=format!("module-{id}")
            class="module"
            class:open=open
            class:foundation=move || path.get().is_none() && foundations.with(|f| f.contains(id))
            class:off=move || stop() == Some(None)
            class:done=move || progress.module(module)
        >
            <button class="head" aria-expanded=move || open().to_string() on:click=move |_| selected.set(id)>
                <span class="mark" aria-hidden="true">
                    {move || match stop().flatten() {
                        Some(n) => (n + 1).to_string(),
                        None if progress.module(module) => "✓".to_owned(),
                        None => String::new(),
                    }}
                </span>
                <b>{module.title.as_str()}</b>
                <span class="state">{status}</span>
            </button>
            <Show when=open>
                <div class="body">
                    <p>{module.about.as_str()}</p>
                    <ol>
                        {module.lessons.iter().map(|entry| match entry {
                            Entry::Written(l) => view! {
                                <li class:done=move || progress.lesson(l)>
                                    <A href=l.url()>{l.title.as_str()}</A>
                                    <span class="state">{move || if progress.lesson(l) { "Done" } else { "" }}</span>
                                </li>
                            }.into_any(),
                            Entry::Planned(title) => view! {
                                <li class="planned">{title.as_str()}<span class="state">"Planned"</span></li>
                            }.into_any(),
                        }).collect_view()}
                    </ol>
                    <button class="link" on:click=move |_| progress.set_known(module, !progress.known(module))>
                        {move || if progress.known(module) { "I don't know this after all" } else { "I already know this" }}
                    </button>
                </div>
            </Show>
        </div>
    }
}

/// The selected module between what it builds on and what it leads to.
#[component]
fn Neighbours(module: &'static Module, selected: RwSignal<&'static str>) -> impl IntoView {
    const H: usize = 38;
    const PITCH: usize = 48;
    let progress = expect_context::<Progress>();
    let needs: Vec<&'static Module> = module.needs.iter().map(|n| CATALOG.module(n)).collect();
    let next = CATALOG.leads_to(&module.id);

    let mut y = 0;
    let mut heading = |text: &'static str| {
        y += 18;
        let view = view! { <text class="heading" x="36" y=y>{text}</text> };
        y += 12;
        (view, y)
    };
    let (needs_heading, needs_y) = if needs.is_empty() { (None, 0) } else {
        let (v, y) = heading("Builds on");
        (Some(v), y)
    };
    let main_y = needs_y + needs.len() * PITCH + if needs.is_empty() { 2 } else { 22 };
    let next_y = main_y + H + 22 + 30;
    let height = if next.is_empty() { main_y + H + 2 } else { next_y + next.len() * PITCH };

    // The list may be scrolled elsewhere.
    let show = move |id: &'static str| {
        selected.set(id);
        request_animation_frame(move || {
            if let Some(row) = document().get_element_by_id(&format!("module-{id}")) {
                let options = ScrollIntoViewOptions::new();
                options.set_block(ScrollLogicalPosition::Nearest);
                options.set_behavior(ScrollBehavior::Smooth);
                row.scroll_into_view_with_scroll_into_view_options(&options);
            }
        });
    };
    let node = move |m: &'static Module, y: usize, main: bool| view! {
        <g
            class="node" class:main=main class:done=move || progress.module(m)
            role="button" tabindex="0" aria-label=m.title.as_str()
            on:click=move |_| show(&m.id)
            on:keydown=move |e| {
                if e.key() == "Enter" || e.key() == " " {
                    e.prevent_default();
                    show(&m.id);
                }
            }
        >
            <rect x="36" y=y width="248" height=H rx="5" />
            <text x="50" y=y + 24>{m.title.as_str()}</text>
            <text class="tick" x="262" y=y + 24>{move || if progress.module(m) { "✓" } else { "" }}</text>
        </g>
    };
    // Brackets: prerequisites enter on the left, what follows leaves on the right.
    let into = (0..needs.len()).map(|i| {
        let from = needs_y + i * PITCH + H / 2;
        format!("M 36 {from} H 14 V {} H 33", main_y + H / 2)
    });
    let out = (0..next.len()).map(|i| {
        let to = next_y + i * PITCH + H / 2;
        format!("M 284 {} H 306 V {to} H 287", main_y + H / 2)
    });

    view! {
        <svg class="neighbours" viewBox=format!("0 0 320 {height}") role="group">
            <defs>
                <marker id="tip-next" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8"
                    markerHeight="8" markerUnits="userSpaceOnUse" orient="auto">
                    <path d="M0 0 L10 5 L0 10 z" />
                </marker>
            </defs>
            {into.chain(out).map(|d| view! { <path class="edge" d=d marker-end="url(#tip-next)" /> }).collect_view()}
            {needs_heading}
            {needs.iter().enumerate().map(|(i, m)| node(m, needs_y + i * PITCH, false)).collect_view()}
            {node(module, main_y, true)}
            {(!next.is_empty()).then(|| view! { <text class="heading" x="36" y=next_y - 12>"Leads to"</text> })}
            {next.iter().enumerate().map(|(i, m)| node(m, next_y + i * PITCH, false)).collect_view()}
        </svg>
    }
}
