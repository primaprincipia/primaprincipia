//! Shared lesson state: which step we are on, and playback of its snapshots.

use std::time::Duration;

use leptos::prelude::*;

use crate::{
    lesson::{self, P, STEPS},
    machine::{Machine, Op},
};

const FRAME: Duration = Duration::from_millis(650);

#[derive(Clone, Copy)]
pub struct Player {
    pub step: RwSignal<usize>,
    /// What the stage draws.
    pub machine: RwSignal<Machine>,
    pub selected: RwSignal<Option<usize>>,
    pub playing: RwSignal<bool>,
    timeline: StoredValue<Vec<Vec<Machine>>>,
    /// Bumped to cancel playback that is still running.
    epoch: StoredValue<u32>,
}

impl Player {
    pub fn new() -> Self {
        let timeline = lesson::timeline();
        Self {
            step: RwSignal::new(0),
            machine: RwSignal::new(timeline[0][0].clone()),
            selected: RwSignal::new(None),
            playing: RwSignal::new(false),
            timeline: StoredValue::new(timeline),
            epoch: StoredValue::new(0),
        }
    }

    /// Go to a step. Forwards plays it, backwards shows how it ended.
    pub fn go(self, step: usize) {
        let from = self.step.get_untracked();
        if step == from || step >= STEPS.len() {
            return;
        }
        self.step.set(step);
        self.selected.set(None);
        let mut frames = self.timeline.with_value(|t| t[step].clone());
        if step < from {
            frames.drain(..frames.len() - 1);
        }
        self.play(frames);
    }

    pub fn next(self) {
        self.go(self.step.get_untracked() + 1);
    }

    pub fn back(self) {
        if let Some(step) = self.step.get_untracked().checked_sub(1) {
            self.go(step);
        }
    }

    pub fn replay(self) {
        let step = self.step.get_untracked();
        self.selected.set(None);
        self.play(self.timeline.with_value(|t| t[step].clone()));
    }

    /// Playground: overwrite one box.
    pub fn poke(self, addr: usize, value: u8) {
        let frames = self.machine.with_untracked(|m| m.run(&Op::Store { addr, value }));
        self.play(frames);
    }

    /// Playground: print from `p`.
    pub fn puts(self) {
        let frames = self.machine.with_untracked(|m| m.run(&Op::Puts { ptr: P }));
        self.play(frames);
    }

    fn play(self, frames: Vec<Machine>) {
        self.epoch.update_value(|e| *e += 1);
        self.tick(frames.into(), self.epoch.get_value());
    }

    fn tick(self, mut frames: std::collections::VecDeque<Machine>, epoch: u32) {
        if self.epoch.get_value() != epoch {
            return;
        }
        if let Some(frame) = frames.pop_front() {
            self.machine.set(frame);
        }
        self.playing.set(!frames.is_empty());
        if !frames.is_empty() {
            set_timeout(move || self.tick(frames, epoch), FRAME);
        }
    }
}
