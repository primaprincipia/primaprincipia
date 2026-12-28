//! Page table lookups, with a linear table and with two levels.

use leptos::prelude::*;

use super::{arrow, field, playback::Playback};
use crate::content::State;

/// Rows of (index, content). `hot` is the row used by the lookup.
fn table(
    (x, y, w0, w1): (f64, f64, f64, f64),
    rows: &'static [(&'static str, &'static str)],
    hot: usize,
    on: impl Fn() -> bool + Copy + Send + 'static,
) -> impl IntoView {
    const H: f64 = 27.0;
    rows.iter()
        .enumerate()
        .map(move |(i, &(index, content))| {
            let y = y + i as f64 * H;
            view! {
                <text class="index" x=x + w0 - 8.0 y=y + 19.0>{index}</text>
                {field((x + w0, y, w1, H), content, "accent", move || i == hot && on())}
            }
        })
        .collect_view()
}

#[component]
pub fn Walk(state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    let at = move |n: usize| move || playback.shown.get() >= n;
    view! {
        <svg viewBox="0 0 480 386" role="img"
            aria-label="Page number 0x80001 selects a page table entry holding frame 0x00042. Frame and offset 0x234 form the physical address.">
            <text class="label left" x="40" y="24">"Virtual address"</text>
            {field((40.0, 34.0, 130.0, 34.0), "0x80001", "accent", at(1))}
            {field((170.0, 34.0, 80.0, 34.0), "0x234", "contrast", at(1))}
            <text class="label left" x="170" y="118">"Page table"</text>
            {table((90.0, 128.0, 80.0, 120.0), &[
                ("0x7FFFF", "not present"), ("0x80000", "not present"), ("0x80001", "0x00042"),
                ("0x80002", "0x00046"), ("0x80003", "not present"),
            ], 2, at(2))}
            <g class="reveal" class:on=at(3)>
                <text class="label left" x="180" y="378">"Physical address"</text>
                {field((180.0, 324.0, 130.0, 34.0), "0x00042", "accent", at(3))}
            </g>
            <g class="reveal" class:on=at(4)>{field((310.0, 324.0, 80.0, 34.0), "0x234", "contrast", at(4))}</g>
            {arrow("M 62 68 V 195 H 92", "accent", at(2))}
            {arrow("M 290 195 H 306 V 292 H 296 V 322", "accent", at(3))}
            {arrow("M 250 51 H 350 V 322", "contrast", at(4))}
        </svg>
    }
}

#[component]
pub fn Levels(state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    let at = move |n: usize| move || playback.shown.get() >= n;
    view! {
        <svg viewBox="0 0 480 386" role="img"
            aria-label="The first 10 bits select a top-level entry, which leads to a second table. The next 10 bits select the entry there, holding frame 0x00042.">
            <text class="label left" x="10" y="24">"Virtual address"</text>
            {field((10.0, 34.0, 80.0, 34.0), "0x200", "accent", at(1))}
            {field((90.0, 34.0, 80.0, 34.0), "0x001", "tint", at(2))}
            {field((170.0, 34.0, 80.0, 34.0), "0x234", "contrast", at(3))}
            <text class="label left" x="82" y="118">"Top level"</text>
            {table((26.0, 128.0, 56.0, 100.0), &[
                ("0x001", "table"), ("…", "not present"), ("0x200", "table"),
                ("…", "not present"), ("0x2FF", "table"),
            ], 2, at(1))}
            <text class="label left" x="286" y="118">"Second level"</text>
            {table((230.0, 128.0, 56.0, 110.0), &[
                ("0x000", "not present"), ("0x001", "0x00042"), ("0x002", "0x00046"),
                ("0x003", "not present"), ("…", "not present"),
            ], 1, at(2))}
            <g class="reveal" class:on=at(3)>
                <text class="label left" x="230" y="378">"Physical address"</text>
                {field((230.0, 324.0, 130.0, 34.0), "0x00042", "accent", at(3))}
                {field((360.0, 324.0, 100.0, 34.0), "0x234", "contrast", at(3))}
            </g>
            {arrow("M 20 68 V 195 H 30", "accent", at(1))}
            {arrow("M 182 195 H 206 V 141 H 232", "accent", at(1))}
            {arrow("M 130 68 V 92 H 418 V 163 H 398", "accent", at(2))}
            {arrow("M 396 175 H 410 V 290 H 330 V 322", "accent", at(3))}
            {arrow("M 250 51 H 440 V 322", "contrast", at(3))}
        </svg>
    }
}
