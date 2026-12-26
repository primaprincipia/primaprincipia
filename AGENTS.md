# Agents

Two modules with lessons, and placeholders for others. Needs [Trunk](https://trunkrs.dev/) and the
`wasm32-unknown-unknown` target.

    just serve   # or: trunk serve --open
    just test    # or: cargo test

- `content/modules/<id>/`: one folder per module, with a `module.md` and its lessons.
- `content/subjects/<id>/`: a subject, with its topics and its courses.
- `src/catalog.rs`: reads and checks all of that. The rules are described at the top.
- `src/content.rs`: reads them. The syntax for figures and quizzes is described at the top.
- `src/lesson.rs`: lesson page. Figures sit beside the text, or within it on small screens.
- `src/figures/`: code, tables and interactive drawings.
- `src/machine.rs`, `src/vm.rs`: the simulations behind them.
- `src/pages.rs`: landing page, subjects, topics, courses and modules.
- `src/progress.rs`: finished lessons, stored in the browser for now.

Text should make sense with figures in either place, so it never refers to "the right".
