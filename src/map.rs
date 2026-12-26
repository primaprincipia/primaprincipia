//! Module overview, as a graph or as a list. Placeholder modules.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::components::A;

use crate::content::LESSONS;

struct Module {
    id: &'static str,
    title: &'static str,
    about: &'static str,
    practical: bool,
    needs: &'static [&'static str],
    /// Position in the graph: column (0 to 3) and row. Deeper rows are closer to the machine.
    at: (f64, usize),
}

const fn module(
    id: &'static str, title: &'static str, about: &'static str, practical: bool,
    needs: &'static [&'static str], at: (f64, usize),
) -> Module {
    Module { id, title, about, practical, needs, at }
}

const MODULES: &[Module] = &[
    module("python", "Python basics", "Write your first programs: variables, decisions and functions.", true, &[], (0.6, 0)),
    module("shell", "The shell", "Talk to your computer by typing: commands, files and pipes.", true, &[], (2.0, 0)),
    module("lists", "Lists and loops", "Handle many things at once, and repeat work without repeating yourself.", true, &["python"], (0.6, 1)),
    module("processes", "Files and processes", "What is actually running when you run a command?", false, &["shell"], (2.7, 1)),
    module("c", "C basics", "A small language that hides very little from you.", true, &["lists", "shell"], (1.2, 2)),
    module("pointers", "Pointers", "Memory, addresses, and variables that hold addresses.", false, &["c"], (1.2, 3)),
    module("syscalls", "System calls", "How programs ask the operating system to do things for them.", false, &["c", "processes"], (2.7, 3)),
    module("memory", "Stack and heap", "Where variables live, and for how long.", false, &["pointers"], (0.8, 4)),
    module("assembly", "Reading assembly", "See the instructions your C code turns into.", true, &["pointers"], (1.9, 4)),
    module("rust", "Rust ownership", "Let the compiler catch memory mistakes for you.", true, &["memory"], (0.0, 5)),
    module("virtual-memory", "Virtual memory", "Why two programs can use the same address without getting in each other's way.", false, &["syscalls", "memory"], (2.7, 5)),
    module("caches", "Caches", "Why two loops that do the same work can differ hugely in speed.", false, &["memory"], (1.3, 5)),
];

const LEVELS: [&str; 3] = ["Everyday programming", "Under the hood", "Close to the machine"];

const PATHS: &[(&str, &[&str])] = &[
    ("Learn to code", &["python", "lists", "shell", "c"]),
    ("What happens when a program runs?", &["shell", "processes", "python", "lists", "c", "pointers", "syscalls"]),
    ("From Python to Rust", &["python", "lists", "shell", "c", "pointers", "memory", "rust"]),
];

const W: f64 = 196.0;
const H: f64 = 58.0;
const ROW: f64 = 104.0;

fn find(id: &str) -> &'static Module {
    MODULES.iter().find(|m| m.id == id).expect("unknown module")
}

fn corner(m: &Module) -> (f64, f64) {
    (24.0 + m.at.0 * 214.0, 40.0 + m.at.1 as f64 * ROW)
}

/// A module and everything it builds on.
fn with_needs(id: &'static str, out: &mut BTreeSet<&'static str>) {
    if out.insert(id) {
        find(id).needs.iter().for_each(|n| with_needs(n, out));
    }
}

#[component]
pub fn ModuleMap() -> impl IntoView {
    let narrow = window().inner_width().ok().and_then(|w| w.as_f64()).is_some_and(|w| w < 860.0);
    let graph = RwSignal::new(!narrow);
    let picked = RwSignal::new("virtual-memory");
    let path = RwSignal::new(None::<usize>);
    let lit = Memo::new(move |_| match path.get() {
        Some(i) => PATHS[i].1.iter().copied().collect(),
        None => {
            let mut set = BTreeSet::new();
            with_needs(picked.get(), &mut set);
            set
        }
    });
    let pick = move |id| {
        path.set(None);
        picked.set(id);
    };

    view! {
        <header class="bar">
            <strong>"Courses"</strong>
            <nav aria-label="View">
                <button aria-pressed=move || graph.get().to_string() on:click=move |_| graph.set(true)>"Map"</button>
                <button aria-pressed=move || (!graph.get()).to_string() on:click=move |_| graph.set(false)>"List"</button>
            </nav>
        </header>
        <main class="map">
            <div class="intro">
                <h1>"Start anywhere. Go as deep as you like."</h1>
                <p>"Sample modules, to try out the overview. Only “Pointers” and “Virtual memory” open."</p>
                <div class="paths">
                    {PATHS.iter().enumerate().map(|(i, (name, _))| view! {
                        <button
                            aria-pressed=move || (path.get() == Some(i)).to_string()
                            on:click=move |_| path.update(|p| *p = if *p == Some(i) { None } else { Some(i) })
                        >{*name}</button>
                    }).collect_view()}
                </div>
            </div>
            <div class="modules">
                <Show when=move || graph.get() fallback=move || view! { <List lit=lit picked=picked pick=pick /> }>
                    <Graph lit=lit picked=picked pick=pick />
                </Show>
            </div>
            <Detail picked=picked pick=pick />
        </main>
    }
}

#[component]
fn Graph(
    lit: Memo<BTreeSet<&'static str>>,
    picked: RwSignal<&'static str>,
    pick: impl Fn(&'static str) + Copy + Send + 'static,
) -> impl IntoView {
    let edges = MODULES.iter().flat_map(|m| m.needs.iter().map(move |n| (find(n), m)));
    view! {
        <div class="scroll">
            <svg class="graph" viewBox="0 0 800 640" role="group" aria-label="Module map">
                {LEVELS.iter().enumerate().map(|(i, name)| {
                    let y = i as f64 * 2.0 * ROW + if i == 0 { 0.0 } else { 17.0 };
                    let h = 2.0 * ROW + 17.0;
                    view! {
                        <rect class=format!("level l{i}") x="0" y=y width="800" height=h />
                        <text class=format!("level-name l{i}") x="16" y=y + 26.0>{*name}</text>
                    }
                }).collect_view()}
                {edges.map(|(a, b)| {
                    let ((x0, y0), (x1, y1)) = (corner(a), corner(b));
                    let (x0, y0, x1) = (x0 + W / 2.0, y0 + H, x1 + W / 2.0);
                    let mid = (y0 + y1) / 2.0;
                    view! {
                        <path
                            class="edge"
                            class:lit=move || lit.with(|l| l.contains(a.id) && l.contains(b.id))
                            d=format!("M {x0} {y0} C {x0} {mid} {x1} {mid} {x1} {y1}")
                        />
                    }
                }).collect_view()}
                {MODULES.iter().map(|m| {
                    let (x, y) = corner(m);
                    view! {
                        <g
                            class="node"
                            class:lit=move || lit.with(|l| l.contains(m.id))
                            class:picked=move || picked.get() == m.id
                            transform=format!("translate({x} {y})")
                            role="button" tabindex="0" aria-label=m.title
                            on:click=move |_| pick(m.id)
                            on:keydown=move |e| if e.key() == "Enter" || e.key() == " " {
                                e.prevent_default();
                                pick(m.id);
                            }
                        >
                            <rect width=W height=H rx="6" />
                            <text class="title" x="14" y="25">{m.title}</text>
                            <text class="kind" x="14" y="45">{if m.practical { "Practical" } else { "Theory" }}</text>
                        </g>
                    }
                }).collect_view()}
            </svg>
        </div>
    }
}

#[component]
fn List(
    lit: Memo<BTreeSet<&'static str>>,
    picked: RwSignal<&'static str>,
    pick: impl Fn(&'static str) + Copy + Send + 'static,
) -> impl IntoView {
    LEVELS.iter().enumerate().map(|(i, name)| view! {
        <section class=format!("group l{i}")>
            <h2>{*name}</h2>
            <div class="items">
                {MODULES.iter().filter(|m| m.at.1 / 2 == i).map(|m| view! {
                    <button
                        class="item"
                        class:lit=move || lit.with(|l| l.contains(m.id))
                        class:picked=move || picked.get() == m.id
                        on:click=move |_| pick(m.id)
                    >
                        <b>{m.title}</b>
                        <small>{if m.practical { "Practical" } else { "Theory" }}</small>
                    </button>
                }).collect_view()}
            </div>
        </section>
    }).collect_view()
}

#[component]
fn Detail(
    picked: RwSignal<&'static str>,
    pick: impl Fn(&'static str) + Copy + Send + 'static,
) -> impl IntoView {
    move || {
        let m = find(picked.get());
        let links = |ids: Vec<&'static str>| {
            ids.into_iter()
                .map(|id| view! { <button on:click=move |_| pick(id)>{find(id).title}</button> })
                .collect_view()
        };
        let next: Vec<_> = MODULES.iter().filter(|o| o.needs.contains(&m.id)).map(|o| o.id).collect();
        view! {
            <aside class="detail" aria-live="polite">
                <h2>{m.title}</h2>
                <p>{m.about}</p>
                {LESSONS.iter().any(|l| l.id == m.id).then(|| view! {
                    <div class="open"><A href=format!("/lessons/{}", m.id)>"Open lesson"</A></div>
                })}
                {(!m.needs.is_empty()).then(|| view! { <h3>"Builds on"</h3> <div class="links">{links(m.needs.to_vec())}</div> })}
                {(!next.is_empty()).then(|| view! { <h3>"Leads to"</h3> <div class="links">{links(next)}</div> })}
            </aside>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_exist_and_sit_higher_up() {
        for m in MODULES {
            for n in m.needs {
                assert!(find(n).at.1 < m.at.1, "{n} should be above {}", m.id);
            }
        }
    }

    #[test]
    fn paths_include_everything_they_need() {
        for (name, ids) in PATHS {
            for id in *ids {
                for n in find(id).needs {
                    assert!(ids.contains(n), "{name}: {id} needs {n}");
                }
            }
        }
    }
}
