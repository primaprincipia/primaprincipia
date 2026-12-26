# Courses

Idea: online courses, mainly scoped to computer science. Mix of theory and hands-on
content, optimized for visual learners. Opinionated.

## See also

- [OSTEP](https://pages.cs.wisc.edu/~remzi/OSTEP/)
- [Computer Science from the Bottom Up](https://www.bottomupcs.com/index.html)
- [MIT Missing Semester](https://missing.csail.mit.edu/)
- [CS50](https://cs50.harvard.edu/x/)
- [Nand2Tetris](https://www.nand2tetris.org/)

## Prototype

One lesson in two layouts, plus a module overview. Needs [Trunk](https://trunkrs.dev/) and
the `wasm32-unknown-unknown` target.

    just serve   # or: trunk serve --open
    just test    # or: cargo test

- `src/machine.rs`: simulated memory. Lessons run ops on it, views draw its snapshots.
- `src/lesson.rs`: lesson text and the ops for each step.
- `src/player.rs`: current step and playback.
- `src/stage.rs`: draws the memory cards.
- `src/pages.rs`: split and center stage layouts.
- `src/map.rs`: module overview, with sample modules.
