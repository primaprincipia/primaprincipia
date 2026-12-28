use leptos::prelude::*;

use super::playback::Playback;
use crate::{
    content::State,
    vm::{PROCESS_A, Tlb},
};

/// Accesses made while the text introduces the TLB.
pub const TRACE: [u32; 6] = [
    0x80001234, 0x80001238, 0x00400010, 0x80002000, 0xBFFFFF00, 0x00401000,
];

#[component]
pub fn TlbView(state: Signal<State>, live: bool) -> impl IntoView {
    let playback = Playback::follow(state, live);
    // Accesses made by the reader, on top of the trace.
    let extra = RwSignal::new(Vec::<u32>::new());
    Effect::new(move |_| {
        state.track();
        extra.set(Vec::new());
    });
    let tlb = Memo::new_with_compare(
        move |_| {
            Tlb::run(
                TRACE[..playback.shown.get()]
                    .iter()
                    .copied()
                    .chain(extra.get()),
            )
        },
        |_, _| true,
    );
    let slot = move |i: usize| tlb.with(|t| t.slots[i]);
    let used = move |i: usize| tlb.with(|t| t.last.is_some_and(|l| l.slot == i));
    let hit = move || tlb.with(|t| t.last.is_some_and(|l| l.hit));

    view! {
        <div class="tlb">
            <p class="status" aria-live="polite">
                {move || tlb.with(|t| match t.last {
                    None => "No accesses yet.".to_owned(),
                    Some(a) => format!(
                        "Access {:#010X}: {}{}", a.addr,
                        if a.hit { "hit" } else { "miss, page table consulted" },
                        a.evicted.map(|p| format!(", {p:#07X} evicted")).unwrap_or_default(),
                    ).replace("0X", "0x"),
                })}
            </p>
            <div class="table"><table>
                <thead><tr><th>"Page"</th><th>"Frame"</th><th>"Last used"</th></tr></thead>
                <tbody>
                    {(0..crate::vm::TLB_SIZE).map(|i| view! {
                        <tr class:hit=move || used(i) && hit() class:miss=move || used(i) && !hit()>
                            <td><code>{move || slot(i).map_or("empty".into(), |s| format!("0x{:05X}", s.0))}</code></td>
                            <td><code>{move || slot(i).map_or("–".into(), |s| format!("0x{:05X}", s.1))}</code></td>
                            <td>{move || slot(i).map_or("–".into(), |s| format!("access {}", s.2))}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table></div>
            <p class="status">{move || tlb.with(|t| format!("Hits: {}   Misses: {}", t.hits, t.misses))}</p>
            <div class="controls">
                {PROCESS_A.map(|(page, _, _)| view! {
                    <button on:click=move |_| extra.update(|e| e.push(page << 12))>
                        <code>{format!("0x{page:05X}")}</code>
                    </button>
                })}
                <button class="quiet" on:click=move |_| { extra.set(Vec::new()); playback.replay() }>"Replay"</button>
            </div>
        </div>
    }
}
