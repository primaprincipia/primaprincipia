//! A terminal session, one command per step.

use leptos::prelude::*;

use super::playback::Playback;
use crate::content::{Command, State};

#[component]
pub fn Terminal(commands: &'static [Command], state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    // The commands that the passage is about.
    let current =
        move |i: usize| state.with(|s| (s.from.min(s.to.saturating_sub(1))..s.to).contains(&i));
    // Within the text, only those are shown.
    let shown = commands
        .iter()
        .enumerate()
        .filter(|(i, _)| live || untrack(|| current(*i)));
    view! {
        <div class="terminal">
            {shown.map(|(i, c)| view! {
                <div class:hidden=move || playback.shown.get() <= i class:on=move || live && current(i)>
                    <p class="command">{c.input.as_str()}</p>
                    {(!c.output.is_empty()).then(|| view! { <pre>{c.output.join("\n")}</pre> })}
                </div>
            }).collect_view()}
        </div>
    }
}
