use leptos::prelude::*;

use super::{arrow, field, playback::Playback};
use crate::{
    content::State,
    vm::{PROCESS_A, PROCESS_B},
};

const W: f64 = 98.0;
const H: f64 = 32.0;
const FRAMES: std::ops::RangeInclusive<u32> = 0x40..=0x48;

/// Vertical position of a page. Gaps stand for unused address space.
fn page_y(page: u32) -> f64 {
    match page {
        0x00400 => 44.0,
        0x00401 => 76.0,
        0x80001 => 162.0,
        0x80002 => 194.0,
        _ => 290.0,
    }
}

fn frame_y(frame: u32) -> f64 {
    40.0 + (frame - FRAMES.start()) as f64 * H
}

#[component]
pub fn Spaces(state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    let at = move |n: usize| move || playback.shown.get() >= n;
    let owner = |frame: u32| {
        let of = |pages: &[(u32, u32, &str)]| pages.iter().any(|p| p.1 == frame);
        (of(&PROCESS_A), of(&PROCESS_B))
    };
    let pages =
        |pages: &'static [(u32, u32, &'static str)], x: f64, class: &'static str, n: usize| {
            pages
                .iter()
                .map(move |&(page, _, _)| {
                    field(
                        (x, page_y(page), W, H),
                        format!("0x{page:05X}"),
                        class,
                        at(n),
                    )
                })
                .collect_view()
        };
    view! {
        <svg viewBox="0 0 480 345" role="img"
            aria-label="Pages of process A and process B, with arrows to separate physical frames">
            <text class="label" x="57" y="24">"Process A"</text>
            <rect class="space" x="8" y="34" width=W height="298" />
            {pages(&PROCESS_A, 8.0, "accent", 0)}
            <text class="label small" x="57" y="140">"unused"</text>
            <text class="label small" x="57" y="263">"unused"</text>

            <g class="reveal" class:on=at(1)>
                <text class="label" x="240" y="24">"Physical memory"</text>
                {FRAMES.map(|f| {
                    let (a, b) = owner(f);
                    let class = if a { "accent" } else if b { "contrast" } else { "" };
                    field((191.0, frame_y(f), W, H), format!("0x{f:05X}"), class, move || {
                        (a && at(2)()) || (b && at(3)())
                    })
                }).collect_view()}
            </g>
            <g class="reveal" class:on=at(3)>
                <text class="label" x="423" y="24">"Process B"</text>
                <rect class="space" x="374" y="34" width=W height="298" />
                {pages(&PROCESS_B, 374.0, "contrast", 3)}
                <text class="label small" x="423" y="124">"unused"</text>
                <text class="label small" x="423" y="247">"unused"</text>
            </g>
            {PROCESS_A.map(|(page, frame, _)| {
                let (y0, y1) = (page_y(page) + H / 2.0, frame_y(frame) + H / 2.0);
                arrow(format!("M 106 {y0} C 145 {y0} 152 {y1} 189 {y1}"), "accent", at(2))
            })}
            {PROCESS_B.map(|(page, frame, _)| {
                let (y0, y1) = (page_y(page) + H / 2.0, frame_y(frame) + H / 2.0);
                arrow(format!("M 374 {y0} C 335 {y0} 328 {y1} 291 {y1}"), "contrast", at(3))
            })}
        </svg>
    }
}
