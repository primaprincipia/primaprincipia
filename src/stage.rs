//! Draws a [`Machine`] as cards on a table. Movement is all CSS transitions.

use leptos::{ev, prelude::*};

use crate::{
    lesson::{GOAL, P, STEPS},
    machine::{SIZE, Var, glyph},
    player::Player,
};

const COLS: usize = 8;
const W: f64 = 84.0;
const H: f64 = 112.0;
const PITCH: f64 = 94.0;
const ROW: f64 = 204.0;
const TOP: f64 = 48.0;

/// Top left corner of a card.
fn corner(addr: usize) -> (f64, f64) {
    (6.0 + (addr % COLS) as f64 * PITCH, TOP + (addr / COLS) as f64 * ROW)
}

/// Curve from the pointer's card to the card it points at. Always one cubic
/// segment, so CSS can interpolate between any two of them.
fn arrow(from: usize, to: usize) -> String {
    let ((x0, y0), (x1, y1)) = (corner(from), corner(to));
    let (mut x0, mut x1) = (x0 + W / 2.0, x1 + W / 2.0);
    if from == to {
        x0 -= 24.0;
        x1 += 24.0;
    }
    // Arrows live in the gap between rows: up into row one, down into row two.
    let (y1, c1) = if to < COLS { (y1 + H + 8.0, y1 + H + 60.0) } else { (y1 - 8.0, y1 - 60.0) };
    format!("M {x0} {y0} C {x0} {} {x1} {c1} {x1} {y1}", y0 - 52.0)
}

#[component]
fn Card(addr: usize, player: Player) -> impl IntoView {
    let value = Memo::new(move |_| player.machine.with(|m| m.mem[addr]));
    // Alternate between two identical animations so that each change restarts it.
    let turns = Memo::new(move |prev: Option<&(u8, u32)>| {
        let v = value.get();
        match prev {
            Some(&(old, n)) if old == v => (v, n),
            Some(&(_, n)) => (v, n + 1),
            None => (v, 0),
        }
    });
    let playground = move || STEPS[player.step.get()].playground;
    let select = move || {
        if STEPS[player.step.get_untracked()].playground {
            player.selected.set(Some(addr));
        }
    };
    let owner = move || {
        player.machine.with(|m| {
            m.vars.iter().find(|v| (v.addr..v.addr + v.len).contains(&addr)).map(|v| v.name)
        })
    };
    let class = move || {
        let mut c = format!("card {}", owner().map(|n| format!("var-{n}")).unwrap_or_default());
        match turns.get().1 {
            0 => {}
            n if n % 2 == 1 => c.push_str(" turn-a"),
            _ => c.push_str(" turn-b"),
        }
        if player.selected.get() == Some(addr) {
            c.push_str(" selected");
        }
        if playground() {
            c.push_str(" live");
        }
        c
    };
    let (x, y) = corner(addr);

    view! {
        <g
            class=class
            transform=format!("translate({x} {y})")
            role=move || if playground() { "button" } else { "img" }
            tabindex=move || if playground() { "0" } else { "-1" }
            aria-label=move || {
                format!("Box {addr}{}, holds {}", owner().map(|n| format!(", {n}")).unwrap_or_default(), value.get())
            }
            on:click=move |_| select()
            on:keydown=move |e: ev::KeyboardEvent| {
                if e.key() == "Enter" || e.key() == " " {
                    e.prevent_default();
                    select();
                }
            }
        >
            <rect class="shadow" x="3" y="5" width=W height=H rx="5" />
            <g class="face">
                <rect class="paper" width=W height=H rx="5" />
                <line class="rule" x1="0" x2=W y1="31" y2="31" />
                <text class="addr" x=W / 2.0 y="23">{addr}</text>
                <text class="value" x=W / 2.0 y="70">{move || value.get()}</text>
                <text class="glyph" x=W / 2.0 y="98">
                    {move || glyph(value.get()).map(|c| format!("‘{c}’"))}
                </text>
            </g>
        </g>
    }
}

/// Name tag spanning a variable's boxes: above row one, below row two.
#[component]
fn Tag(var: Var) -> impl IntoView {
    let (x, y) = corner(var.addr);
    let width = W + (var.len - 1) as f64 * PITCH;
    let top = var.addr < COLS;
    let y = if top { y - 36.0 } else { y + H + 10.0 };
    view! {
        <g class=format!("tag var-{}", var.name) transform=format!("translate({x} {y})")>
            <rect width=width height="28" rx="5" />
            <text x=width / 2.0 y="21">{var.name}</text>
        </g>
    }
}

#[component]
pub fn Stage(player: Player) -> impl IntoView {
    let pointer = Memo::new(move |_| {
        player.machine.with(|m| {
            let p = m.vars.iter().find(|v| v.pointer)?;
            let to = m.mem[p.addr] as usize;
            (to < SIZE).then(|| arrow(p.addr, to))
        })
    });
    let cursor = Memo::new(move |_| player.machine.with(|m| m.cursor));
    let vars = Memo::new(move |_| player.machine.with(|m| m.vars.clone()));
    // Keep the ring where it was while it fades out.
    let ring = Memo::new(move |prev: Option<&usize>| {
        cursor.get().unwrap_or_else(|| prev.copied().unwrap_or(0))
    });
    let step = move || &STEPS[player.step.get()];
    let fault = move || player.machine.with(|m| m.fault);
    let output = move || player.machine.with(|m| m.output.clone());

    view! {
        <div class="stage">
            <svg viewBox="0 0 754 412" role="group" aria-label="Memory: 16 numbered boxes">
                <defs>
                    <marker id="tip" viewBox="0 0 10 10" refX="8" refY="5"
                        markerWidth="4.5" markerHeight="4.5" orient="auto">
                        <path d="M0 0 L10 5 L0 10 z" />
                    </marker>
                </defs>
                <For each=move || vars.get() key=|v| v.name let:var><Tag var=var /></For>
                {(0..SIZE).map(|addr| view! { <Card addr=addr player=player /> }).collect_view()}
                <path
                    class="arrow"
                    class:hidden=move || pointer.get().is_none()
                    d=move || pointer.get().unwrap_or_else(|| arrow(P, P))
                    style=move || {
                        format!("d: path('{}')", pointer.get().unwrap_or_else(|| arrow(P, P)))
                    }
                    marker-end="url(#tip)"
                />
                <rect
                    class="ring"
                    class:hidden=move || cursor.get().is_none()
                    x="-5" y="-5" width=W + 10.0 height=H + 10.0 rx="9"
                    style=move || {
                        let (x, y) = corner(ring.get());
                        format!("transform: translate({x}px, {y}px)")
                    }
                />
            </svg>

            <div class="below">
                <div class="code-row" class:gone=move || step().playground>
                    <pre class="code">{move || step().code.unwrap_or(" ")}</pre>
                    <Show when=move || { step().ops.len() > 0 }>
                        <button class="quiet" on:click=move |_| player.replay()>"Replay"</button>
                    </Show>
                </div>
                <Show when=move || step().playground><Playground player=player /></Show>
                <p class="output" aria-live="polite">
                    {move || match (fault(), output()) {
                        (Some(a), _) => format!("Crash! There is no box {a}."),
                        (_, o) if !o.is_empty() => format!("Printed: {o}"),
                        _ => String::new(),
                    }}
                    <Show when=move || {
                        step().playground && !player.playing.get() && fault().is_none() && output() == GOAL
                    }>
                        <strong>" You did it! The 0 ends the text early."</strong>
                    </Show>
                </p>
            </div>
        </div>
    }
}

#[component]
fn Playground(player: Player) -> impl IntoView {
    view! {
        <div class="controls">
            {move || match player.selected.get() {
                None => view! { <span>"Select a card to change it."</span> }.into_any(),
                Some(addr) => view! {
                    <label>
                        {format!("Box {addr} holds ")}
                        <input
                            type="number" min="0" max="255"
                            prop:value=move || player.machine.with(|m| m.mem[addr]).to_string()
                            on:change=move |e| {
                                if let Ok(v) = event_target_value(&e).parse::<i64>() {
                                    player.poke(addr, v.clamp(0, 255) as u8);
                                }
                            }
                        />
                    </label>
                    <button on:click=move |_| player.poke(P, addr as u8)>"Point p here"</button>
                }.into_any(),
            }}
            <button class="primary" on:click=move |_| player.puts()>"Print from p"</button>
            <button class="quiet" on:click=move |_| player.replay()>"Start over"</button>
        </div>
    }
}
