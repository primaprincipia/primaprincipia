//! 16 bytes of memory with variables, pointers and a playground.

use leptos::{ev, prelude::*};

use super::playback::Playback;
use crate::{
    content::State,
    machine::{Machine, Op, SIZE, Var, glyph},
};

/// Address of the pointer `p`.
const P: usize = 13;

/// Code and operations of each step. Steps continue from one another.
pub const STEPS: &[(&str, &[Op])] = &[
    ("", &[]),
    (
        "char x = 72;",
        &[Op::Declare {
            name: "x",
            addr: 1,
            bytes: &[72],
            pointer: false,
        }],
    ),
    (
        "char *p = &x;",
        &[Op::Declare {
            name: "p",
            addr: P,
            bytes: &[1],
            pointer: true,
        }],
    ),
    ("char y = *p;  // y is 72", &[Op::LoadVia { ptr: P }]),
    ("*p = 74;", &[Op::StoreVia { ptr: P, value: 74 }]),
    (
        "char s[] = \"Hi!\";",
        &[Op::Declare {
            name: "s",
            addr: 4,
            bytes: b"Hi!\0",
            pointer: false,
        }],
    ),
    (
        "p = s;\nputs(p);",
        &[Op::Store { addr: P, value: 4 }, Op::Puts { ptr: P }],
    ),
    (
        "char pin[] = \"42\";\ns[3] = '?';\nputs(p);",
        &[
            Op::Declare {
                name: "pin",
                addr: 8,
                bytes: b"42\0",
                pointer: false,
            },
            Op::Store {
                addr: 7,
                value: b'?',
            },
            Op::Puts { ptr: P },
        ],
    ),
    ("", &[]),
];
const PLAYGROUND: usize = STEPS.len() - 1;

/// Every snapshot of every step.
fn timeline() -> Vec<Vec<Machine>> {
    let mut m = Machine::default();
    STEPS
        .iter()
        .map(|(_, ops)| {
            let mut frames = Vec::new();
            for op in *ops {
                frames.extend(m.run(op));
                m = frames.last().unwrap().clone();
            }
            if frames.is_empty() {
                m = m.at_rest();
                frames.push(m.clone());
            }
            frames
        })
        .collect()
}

const COLS: usize = 8;
const W: f64 = 58.0;
const H: f64 = 66.0;

fn corner(addr: usize) -> (f64, f64) {
    (
        8.0 + (addr % COLS) as f64 * W,
        34.0 + (addr / COLS) as f64 * 142.0,
    )
}

/// From the pointer's cell to the one it points at. Always one cubic segment,
/// so CSS can interpolate between any two of them.
fn curve(from: usize, to: usize) -> String {
    let ((x0, y0), (x1, y1)) = (corner(from), corner(to));
    let (mut x0, mut x1) = (x0 + W / 2.0, x1 + W / 2.0);
    if from == to {
        x0 -= 16.0;
        x1 += 16.0;
    }
    let (y1, c1) = if to < COLS {
        (y1 + H + 2.0, y1 + H + 42.0)
    } else {
        (y1 - 2.0, y1 - 42.0)
    };
    format!("M {x0} {y0} C {x0} {} {x1} {c1} {x1} {y1}", y0 - 40.0)
}

fn tag(var: Var) -> impl IntoView {
    let (x, y) = corner(var.addr);
    let w = var.len as f64 * W;
    let (line, text) = if var.addr < COLS {
        (y - 8.0, y - 14.0)
    } else {
        (y + H + 8.0, y + H + 26.0)
    };
    view! {
        <g class="tag">
            <line x1=x + 3.0 x2=x + w - 3.0 y1=line y2=line />
            <text x=x + w / 2.0 y=text>{var.name}</text>
        </g>
    }
}

#[component]
pub fn Memory(state: Signal<State>, live: bool) -> impl IntoView {
    let timeline = StoredValue::new(timeline());
    let step = Memo::new(move |_| state.with(|s| s.to));
    let first = timeline.with_value(|t| t[step.get_untracked()].clone());
    let playback = Playback::new(first.len() - 1);
    let clip = RwSignal::new(first);
    let selected = RwSignal::new(None::<usize>);
    let play = move |frames: Vec<Machine>, animate| {
        let last = frames.len() - 1;
        clip.set(frames);
        playback.play(0, last, animate);
    };
    let load = move |animate| {
        selected.set(None);
        play(timeline.with_value(|t| t[step.get()].clone()), animate);
    };
    if live {
        Effect::new(move |prev: Option<usize>| {
            let now = step.get();
            load(prev.is_none_or(|p| now > p));
            now
        });
    }

    let machine =
        Memo::new(move |_| clip.with(|c| c[playback.shown.get().min(c.len() - 1)].clone()));
    let run = move |op: Op| play(machine.with_untracked(|m| m.run(&op)), true);
    let playground = move || step.get() == PLAYGROUND;
    let select = move |addr| {
        if step.get_untracked() == PLAYGROUND {
            selected.set(Some(addr))
        }
    };
    let vars = Memo::new(move |_| machine.with(|m| m.vars.clone()));
    let pointer = Memo::new(move |_| {
        machine.with(|m| {
            let p = m.vars.iter().find(|v| v.pointer)?;
            let to = m.mem[p.addr] as usize;
            (to < SIZE).then(|| curve(p.addr, to))
        })
    });

    let cell = move |addr: usize| {
        let (x, y) = corner(addr);
        let value = Memo::new(move |_| machine.with(|m| m.mem[addr]));
        view! {
            <g
                class="cell"
                class:look=move || machine.with(|m| m.cursor == Some(addr))
                class:selected=move || selected.get() == Some(addr)
                class:named=move || machine.with(|m| m.vars.iter().any(|v| (v.addr..v.addr + v.len).contains(&addr)))
                class:live=playground
                transform=format!("translate({x} {y})")
                role=move || if playground() { "button" } else { "img" }
                tabindex=move || if playground() { "0" } else { "-1" }
                aria-label=move || format!("Address {addr} holds {}", value.get())
                on:click=move |_| select(addr)
                on:keydown=move |e: ev::KeyboardEvent| {
                    if e.key() == "Enter" || e.key() == " " {
                        e.prevent_default();
                        select(addr);
                    }
                }
            >
                <rect width=W height=H />
                <text class="addr" x="6" y="17">{addr}</text>
                <text class="value" x=W / 2.0 y="41">{move || value.get()}</text>
                <text class="glyph" x=W / 2.0 y="60">{move || glyph(value.get()).map(|c| format!("‘{c}’"))}</text>
            </g>
        }
    };

    view! {
        <div class="memory">
            <svg viewBox="0 0 480 278" role="group" aria-label="16 bytes of memory">
                {(0..SIZE).map(cell).collect_view()}
                <For each=move || vars.get() key=|v| v.name let:var>{tag(var)}</For>
                <path class="arrow accent moving" class:on=move || pointer.get().is_some()
                    d=move || pointer.get().unwrap_or_else(|| curve(P, P))
                    style=move || format!("d: path('{}')", pointer.get().unwrap_or_else(|| curve(P, P)))
                    marker-end="url(#tip-accent)" />
            </svg>
            <pre class="snippet" class:hidden=move || STEPS[step.get()].0.is_empty()>
                <code>{move || STEPS[step.get()].0}</code>
            </pre>
            <Show when=playground>
                <div class="controls">
                    {move || selected.get().map(|addr| view! {
                        <label>{format!("Byte {addr} ")}
                            <input type="number" min="0" max="255"
                                prop:value=move || machine.with(|m| m.mem[addr]).to_string()
                                on:change=move |e| {
                                    if let Ok(v) = event_target_value(&e).parse::<i64>() {
                                        run(Op::Store { addr, value: v.clamp(0, 255) as u8 });
                                    }
                                }
                            />
                        </label>
                        <button on:click=move |_| run(Op::Store { addr: P, value: addr as u8 })>"Point p here"</button>
                    })}
                    <button class="primary" on:click=move |_| run(Op::Puts { ptr: P })><code>"puts(p)"</code></button>
                    <button class="quiet" on:click=move |_| load(false)>"Reset"</button>
                </div>
            </Show>
            <p class="status" aria-live="polite">
                {move || machine.with(|m| match m.fault {
                    Some(a) => format!("Address {a} does not exist. A real program would crash here."),
                    None if !m.output.is_empty() => format!("Output: {}", m.output),
                    None if playground() && selected.get().is_none() => "Select a byte to change it.".into(),
                    None => String::new(),
                })}
                <Show when=move || live && !playground() && !STEPS[step.get()].1.is_empty()>
                    <button class="quiet" on:click=move |_| load(true)>"Replay"</button>
                </Show>
            </p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(step: usize) -> Machine {
        timeline()[step].last().unwrap().clone()
    }

    #[test]
    fn steps_do_what_the_text_says() {
        assert_eq!(end(3).cursor, Some(1));
        assert_eq!(end(4).mem[1], 74);
        assert_eq!(end(6).output, "Hi!");
        assert_eq!(end(7).output, "Hi!?42");
    }

    #[test]
    fn hi_takes_a_single_change() {
        let mut m = end(PLAYGROUND);
        m.mem[6] = 0;
        assert_eq!(m.run(&Op::Puts { ptr: P }).pop().unwrap().output, "Hi");
    }
}
