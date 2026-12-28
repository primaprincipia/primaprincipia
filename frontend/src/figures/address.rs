use leptos::prelude::*;

use crate::content::State;

#[component]
pub fn Address(state: Signal<State>) -> impl IntoView {
    let addr = RwSignal::new(0x80001234_u32);
    let step = move || state.with(|s| s.to);
    // Which part bit `n` (31 is the highest) belongs to.
    let part = move |n: u32| match (step(), n) {
        (0, _) => "bit",
        (_, 0..12) => "bit contrast",
        (2, 12..22) => "bit tint",
        _ => "bit accent",
    };
    let input = move |e| {
        let text = event_target_value(&e);
        let digits = text
            .trim()
            .trim_start_matches("0x")
            .trim_start_matches("0X");
        if let Ok(v) = u32::from_str_radix(digits, 16) {
            addr.set(v);
        }
    };
    view! {
        <div class="address">
            <label>"Virtual address "
                <input type="text" spellcheck="false" autocomplete="off" maxlength="10"
                    prop:value=move || format!("0x{:08X}", addr.get()) on:change=input />
            </label>
            <div class="nibbles">
                {(0..8).rev().map(|d| view! {
                    <div>
                        <b class=move || part(d * 4)>{move || format!("{:X}", addr.get() >> (d * 4) & 0xF)}</b>
                        <span>{(0..4).rev().map(|b| view! {
                            <i class=move || part(d * 4 + b)>{move || addr.get() >> (d * 4 + b) & 1}</i>
                        }).collect_view()}</span>
                    </div>
                }).collect_view()}
            </div>
            <dl class="watch" class:hidden=move || step() == 0>
                <div class="accent"><dt>"page number"</dt><dd>{move || format!("0x{:05X} = {}", addr.get() >> 12, addr.get() >> 12)}</dd></div>
                <div class="contrast"><dt>"offset"</dt><dd>{move || format!("0x{:03X} = {}", addr.get() & 0xFFF, addr.get() & 0xFFF)}</dd></div>
            </dl>
        </div>
    }
}
