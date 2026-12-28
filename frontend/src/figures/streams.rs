//! Where the standard streams of a program lead.

use std::sync::LazyLock;

use leptos::prelude::*;

use super::{arrow, field};
use crate::{
    content::State,
    language::{t, tf},
};

struct Setup {
    command: &'static str,
    input: &'static str,
    output: &'static str,
    errors: &'static str,
}

fn setup(
    command: &'static str,
    input: &'static str,
    output: &'static str,
    errors: &'static str,
) -> Setup {
    Setup {
        command,
        input,
        output,
        errors,
    }
}

static SETUPS: LazyLock<[Setup; 5]> = LazyLock::new(|| {
    [
        setup("grep error", t("keyboard"), t("screen"), t("screen")),
        setup("grep error < app.log", "app.log", t("screen"), t("screen")),
        setup(
            "grep error < app.log > errors.txt",
            "app.log",
            "errors.txt",
            t("screen"),
        ),
        setup(
            "grep error < app.log > errors.txt 2> problems.txt",
            "app.log",
            "errors.txt",
            "problems.txt",
        ),
        setup(
            "grep error < app.log > all.txt 2>&1",
            "app.log",
            "all.txt",
            "all.txt",
        ),
    ]
});

#[cfg(test)]
pub const LAST: usize = 4;

#[component]
pub fn Streams(state: Signal<State>) -> impl IntoView {
    let now = move || &SETUPS[state.with(|s| s.to)];
    let joined = move || now().output == now().errors;
    let label_x = move || if joined() { 372 } else { 352 };
    // A box on the right, visible while `on`.
    let target = move |y: f64, name: fn(&Setup) -> &'static str, on: fn(bool) -> bool| {
        view! {
            <g class="field reveal" class:on=move || on(joined())>
                <rect x="420" y=y width="140" height="44" />
                <text x="490" y=y + 27.0>{move || name(now())}</text>
            </g>
        }
    };
    view! {
        <div class="terminal"><p class="command">{move || now().command}</p></div>
        <svg class="streams" viewBox="0 0 560 250" role="img" aria-label=move || {
            let s = now();
            tf("Input from {}, output to {}, errors to {}", &[&s.input, &s.output, &s.errors])
        }>
            <g class="field"><rect x="0" y="103" width="120" height="44" /><text x="60" y="130">{move || now().input}</text></g>
            {field((220.0, 65.0, 100.0, 120.0), "grep", "", || false)}
            {arrow("M124 125 H216", "accent", || true)}
            {arrow("M324 95 C370 95 370 115 416 115", "accent", joined)}
            {arrow("M324 155 C370 155 370 135 416 135", "contrast", joined)}
            {arrow("M324 95 C370 95 370 57 416 57", "accent", move || !joined())}
            {arrow("M324 155 C370 155 370 193 416 193", "contrast", move || !joined())}
            {target(103.0, |s| s.output, |joined| joined)}
            {target(35.0, |s| s.output, |joined| !joined)}
            {target(171.0, |s| s.errors, |joined| !joined)}
            <text class="label small" x="170" y="112">{t("0: input")}</text>
            <text class="label small" x=label_x y=move || if joined() { 88 } else { 56 }>{t("1: output")}</text>
            <text class="label small" x=label_x y=move || if joined() { 172 } else { 208 }>{t("2: errors")}</text>
        </svg>
    }
}
