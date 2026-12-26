//! Where the standard streams of a program lead.

use leptos::prelude::*;

use super::{arrow, field};
use crate::content::State;

struct Setup {
    command: &'static str,
    input: &'static str,
    output: &'static str,
    errors: &'static str,
}

const fn setup(command: &'static str, input: &'static str, output: &'static str, errors: &'static str) -> Setup {
    Setup { command, input, output, errors }
}

const SETUPS: [Setup; 5] = [
    setup("grep error", "keyboard", "screen", "screen"),
    setup("grep error < app.log", "app.log", "screen", "screen"),
    setup("grep error < app.log > errors.txt", "app.log", "errors.txt", "screen"),
    setup("grep error < app.log > errors.txt 2> problems.txt", "app.log", "errors.txt", "problems.txt"),
    setup("grep error < app.log > all.txt 2>&1", "app.log", "all.txt", "all.txt"),
];

#[cfg(test)]
pub const LAST: usize = SETUPS.len() - 1;

#[component]
pub fn Streams(state: Signal<State>) -> impl IntoView {
    let now = move || &SETUPS[state.with(|s| s.to)];
    let joined = move || now().output == now().errors;
    let label_x = move || if joined() { 372 } else { 352 };
    // A box on the right, visible while `on`.
    let target = move |y: f64, name: fn(&Setup) -> &'static str, on: fn(bool) -> bool| view! {
        <g class="field reveal" class:on=move || on(joined())>
            <rect x="420" y=y width="140" height="44" />
            <text x="490" y=y + 27.0>{move || name(now())}</text>
        </g>
    };
    view! {
        <div class="terminal"><p class="command">{move || now().command}</p></div>
        <svg class="streams" viewBox="0 0 560 250" role="img" aria-label=move || {
            let s = now();
            format!("Input from {}, output to {}, errors to {}", s.input, s.output, s.errors)
        }>
            <g class="field"><rect x="0" y="103" width="120" height="44" /><text x="60" y="130">{move || now().input}</text></g>
            {field((220.0, 65.0, 100.0, 120.0), "grep", "", || false)}
            {arrow("M124 125 H216", "page", || true)}
            {arrow("M324 95 C370 95 370 115 416 115", "page", joined)}
            {arrow("M324 155 C370 155 370 135 416 135", "off", joined)}
            {arrow("M324 95 C370 95 370 57 416 57", "page", move || !joined())}
            {arrow("M324 155 C370 155 370 193 416 193", "off", move || !joined())}
            {target(103.0, |s| s.output, |joined| joined)}
            {target(35.0, |s| s.output, |joined| !joined)}
            {target(171.0, |s| s.errors, |joined| !joined)}
            <text class="label small" x="170" y="112">"0: input"</text>
            <text class="label small" x=label_x y=move || if joined() { 88 } else { 56 }>"1: output"</text>
            <text class="label small" x=label_x y=move || if joined() { 172 } else { 208 }>"2: errors"</text>
        </svg>
    }
}
