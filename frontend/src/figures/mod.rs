//! Everything that can appear beside the text.

mod address;
mod code;
mod memory;
mod pipeline;
mod playback;
mod spaces;
mod streams;
mod tables;
mod terminal;
mod tlb;

#[cfg(test)]
pub use tlb::TRACE;

use leptos::prelude::*;

use crate::{
    content::{Figure, Kind, State},
    language::tf,
};

/// Highest step a widget understands. Panics for unknown widgets.
#[cfg(test)]
pub fn last_step(widget: &str) -> usize {
    match widget {
        "memory" => memory::STEPS.len() - 1,
        "spaces" => 3,
        "address" => 2,
        "walk" => 4,
        "levels" => 3,
        "tlb" => tlb::TRACE.len(),
        "streams" => streams::LAST,
        "pipeline" => crate::pipeline::LAST,
        _ => panic!("unknown widget {widget}"),
    }
}

/// `live` figures sit beside the text and animate. The others are the still
/// versions shown within the text.
#[component]
pub fn FigureView(
    figure: &'static Figure,
    number: usize,
    state: Signal<State>,
    live: bool,
) -> impl IntoView {
    let body = match &figure.kind {
        Kind::Code(language, lines) => {
            view! { <code::Code language=*language lines=lines state=state live=live /> }.into_any()
        }
        Kind::Table(html) => {
            view! { <div class="table" inner_html=html.as_str()></div> }.into_any()
        }
        Kind::Terminal(commands) => {
            view! { <terminal::Terminal commands=commands state=state live=live /> }.into_any()
        }
        Kind::Widget(name) => match name.as_str() {
            "memory" => view! { <memory::Memory state=state live=live /> }.into_any(),
            "spaces" => view! { <spaces::Spaces state=state live=live /> }.into_any(),
            "address" => view! { <address::Address state=state /> }.into_any(),
            "walk" => view! { <tables::Walk state=state live=live /> }.into_any(),
            "levels" => view! { <tables::Levels state=state live=live /> }.into_any(),
            "tlb" => view! { <tlb::TlbView state=state live=live /> }.into_any(),
            "streams" => view! { <streams::Streams state=state /> }.into_any(),
            "pipeline" => view! { <pipeline::Pipeline state=state live=live /> }.into_any(),
            other => panic!("unknown widget {other}"),
        },
    };
    view! {
        <figure>
            {body}
            <figcaption><b>{tf("Figure {}.", &[&number])} " "</b>{figure.caption.as_str()}</figcaption>
        </figure>
    }
}

/// Arrowheads, shared by all drawings on the page.
#[component]
pub fn Markers() -> impl IntoView {
    view! {
        <svg class="defs" width="0" height="0" aria-hidden="true">
            <defs>
                {["accent", "contrast"].map(|c| view! {
                    <marker id=format!("tip-{c}") class=c viewBox="0 0 10 10" refX="9" refY="5"
                        markerWidth="8" markerHeight="8" markerUnits="userSpaceOnUse" orient="auto">
                        <path d="M0 0 L10 5 L0 10 z" />
                    </marker>
                })}
            </defs>
        </svg>
    }
}

/// An arrow that draws itself when `on` becomes true.
fn arrow(
    d: impl Into<String>,
    class: &'static str,
    on: impl Fn() -> bool + Send + 'static,
) -> impl IntoView {
    view! {
        <path class=format!("arrow {class}") class:on=on d=d.into() pathLength="1"
            marker-end=format!("url(#tip-{class})") />
    }
}

/// A labelled box, highlighted when `on`.
fn field(
    (x, y, w, h): (f64, f64, f64, f64),
    text: impl Into<String>,
    class: &'static str,
    on: impl Fn() -> bool + Send + 'static,
) -> impl IntoView {
    view! {
        <g class=format!("field {class}") class:on=on>
            <rect x=x y=y width=w height=h />
            <text x=x + w / 2.0 y=y + h / 2.0 + 5.5>{text.into()}</text>
        </g>
    }
}
