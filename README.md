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

Two modules with lessons, and an overview of planned ones. Needs [Trunk](https://trunkrs.dev/) and the
`wasm32-unknown-unknown` target.

    just serve   # or: trunk serve --open
    just test    # or: cargo test

- `content/catalog.md`: topics, modules, dependencies and the order of lessons.
- `content/<module>/*.md`: the lessons. Each file states its license and sources.
- `src/content.rs`: reads them. The syntax for figures and quizzes is described at the top.
- `src/lesson.rs`: lesson page. Figures sit beside the text, or within it on small screens.
- `src/figures/`: code, tables and interactive drawings.
- `src/machine.rs`, `src/vm.rs`: the simulations behind them.
- `src/overview.rs`: module overview.
- `src/progress.rs`: finished lessons, stored in the browser for now.

Text should make sense with figures in either place, so it never refers to "the right".
