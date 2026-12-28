//! Lines on their way through a pipeline.

use leptos::prelude::*;

use super::{arrow, playback::Playback};
use crate::{
    content::State,
    language::{t, tf},
    pipeline::{LAST, LOG, Place, counted, ended, place},
};

const WORDS: [&str; 3] = ["error", "network", "info"];

fn row(line: usize) -> f64 {
    34.0 + 25.0 * line as f64
}

#[component]
pub fn Pipeline(state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    let word = RwSignal::new(WORDS[0]);
    // The text is about errors, so go back to them when it continues.
    Effect::new(move |_| {
        state.track();
        word.set(WORDS[0]);
    });
    let step = move || playback.shown.get();
    let finished = move || step() >= LAST;
    let at = move |line| place(line, word.get(), step());
    let program = move |i: usize, y: f64, name: Signal<String>| {
        view! {
            <g class="field program" class:ended=move || ended(i, step())>
                <rect x="260" y=y width="300" height="44" />
                <text x="410" y=y + 27.0>{name}</text>
            </g>
        }
    };
    let line = move |i: usize| {
        let position = move || match at(i) {
            Place::File => (0.0, row(i)),
            Place::First => (305.0, 121.0),
            Place::Second => (305.0, 285.0),
            Place::Dropped | Place::Gone => (0.0, 203.0),
            Place::Counted => (305.0, 367.0),
        };
        view! {
            <g class="chip"
                class:on=move || matches!(at(i), Place::First | Place::Second | Place::Dropped)
                class:dropped=move || matches!(at(i), Place::Dropped | Place::Gone)
                style:transform=move || { let (x, y) = position(); format!("translate({x}px, {y}px)") }>
                <rect width="210" height="26" rx="3" />
                <text x="10" y="18" class="left">{LOG[i]}</text>
            </g>
        }
    };
    view! {
        <div class="terminal"><p class="command">{move || format!("cat app.log | grep {} | wc -l", word.get())}</p></div>
        <svg class="pipeline" viewBox="0 0 562 478" role="img" aria-label=move || {
            let (word, step) = (word.get(), step());
            tf("{} lines read, {} with “{}” counted", &[&step.min(LOG.len()), &counted(word, step), &word])
        }>
            <text class="label left" x="10" y="20">"app.log"</text>
            {(0..LOG.len()).map(|i| view! {
                <text class="left source" class:read=move || at(i) != Place::File x="10" y=row(i) + 18.0>{LOG[i]}</text>
            }).collect_view()}
            {arrow("M214 52 H256", "accent", || true)}
            {[74, 238].map(|y| view! {
                <rect class="pipe" x="295" y=y width="230" height="120" />
                <text class="label small" x="270" y=y + 65>{t("pipe")}</text>
            })}
            {(0..LOG.len()).map(line).collect_view()}
            {program(0, 30.0, Signal::derive(|| "cat app.log".to_owned()))}
            {program(1, 194.0, Signal::derive(move || format!("grep {}", word.get())))}
            {program(2, 358.0, Signal::derive(|| "wc -l".to_owned()))}
            <text class="label small left reveal" class:on=move || (0..LOG.len()).any(|i| at(i) == Place::Dropped) x="10" y="250">{t("not passed on")}</text>
            <text class="label small left" x="10" y="385">{move || tf("counted so far: {}", &[&counted(word.get(), step())])}</text>
            {arrow("M410 404 V432", "accent", finished)}
            <text class="label small left" x="10" y="460">{t("on the screen:")}</text>
            <text class="result" x="410" y="460">{move || if finished() { counted(word.get(), step()).to_string() } else { String::new() }}</text>
        </svg>
        <div class="controls">
            {WORDS.map(|w| view! {
                <button aria-pressed=move || (word.get() == w).to_string()
                    on:click=move |_| { word.set(w); playback.play(0, LAST, true) }>
                    <code>{format!("grep {w}")}</code>
                </button>
            })}
            <button class="quiet" disabled=finished
                on:click=move |_| { let next = (playback.shown.get_untracked() + 1).min(LAST); playback.play(next, next, false) }>{t("Next step")}</button>
            <button class="quiet" on:click=move |_| playback.play(0, LAST, true)>{t("Replay")}</button>
        </div>
    }
}
