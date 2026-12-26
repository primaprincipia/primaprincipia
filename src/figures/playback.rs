//! Moves a figure from step to step, one at a time.

use std::time::Duration;

use leptos::prelude::*;

use crate::content::State;

const STEP: Duration = Duration::from_millis(800);

#[derive(Clone, Copy)]
pub struct Playback {
    pub shown: RwSignal<usize>,
    last: StoredValue<(usize, usize)>,
    /// Bumped to cancel a running playback.
    epoch: StoredValue<u32>,
}

impl Playback {
    pub fn new(shown: usize) -> Self {
        Self {
            shown: RwSignal::new(shown),
            last: StoredValue::new((shown, shown)),
            epoch: StoredValue::new(0),
        }
    }

    /// Play each passage's range when the reader gets to it. Scrolling back
    /// shows the end result straight away, as do still figures.
    pub fn follow(state: Signal<State>, live: bool) -> Self {
        let this = Self::new(if live { 0 } else { state.get_untracked().to });
        if live {
            let range = Memo::new(move |_| state.with(|s| (s.from, s.to)));
            Effect::new(move |prev: Option<(usize, usize)>| {
                let (from, to) = range.get();
                let back = prev.is_some_and(|p| to < p.1);
                this.play(from, to, !back);
                (from, to)
            });
        }
        this
    }

    pub fn play(self, from: usize, to: usize, animate: bool) {
        self.last.set_value((from, to));
        self.epoch.update_value(|e| *e += 1);
        let still = window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        self.shown.set(if animate && !still { from } else { to });
        self.advance(to, self.epoch.get_value());
    }

    pub fn replay(self) {
        let (from, to) = self.last.get_value();
        self.play(from, to, true);
    }

    fn advance(self, to: usize, epoch: u32) {
        // The figure may be gone by the time a timer fires.
        if self.shown.try_get_untracked().is_none_or(|s| s >= to) {
            return;
        }
        set_timeout(
            move || {
                if self.epoch.try_get_value() == Some(epoch) {
                    self.shown.update(|s| *s += 1);
                    self.advance(to, epoch);
                }
            },
            STEP,
        );
    }
}
