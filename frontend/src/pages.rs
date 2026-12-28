//! Everything around the lessons: landing page, subjects, topics, courses, modules.

use common::catalog::{Course, Entry, Module, Subject, Text, Topic};
use leptos::{either::Either, prelude::*};
use leptos_router::{
    NavigateOptions,
    components::{A, Redirect},
    hooks::{use_navigate, use_params_map},
    params::ParamsMap,
};

use crate::{
    content::{CATALOG, Lesson, lesson, markdown, written},
    language::{LanguageChoice, root, t, tf},
    progress::Progress,
};

const NAME: &str = "Prima Principia";
const REPOSITORY: &str = "https://github.com/primaprincipia/primaprincipia";

/// Within the page rather than a file of its own, so that CSS can colour it.
const LOGO: &str = include_str!("../assets/logo.svg");

type Crumb = (&'static str, String);

/// Header with the way back up. Also names the browser tab after the page.
#[component]
pub fn Bar(
    #[prop(optional)] crumbs: Vec<Crumb>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let title = crumbs
        .last()
        .map_or(NAME.to_owned(), |c| format!("{} · {NAME}", c.0));
    document().set_title(&title);
    let last = crumbs.len();
    let start = (NAME, root());
    let label = |i, name: &'static str| match i {
        0 => Either::Left(view! { <span class="home" inner_html=LOGO></span> }),
        _ => Either::Right(name),
    };
    view! {
        <header class="bar">
            <nav aria-label=t("Breadcrumb")>
                <ol class="crumbs">
                    {std::iter::once(start).chain(crumbs).enumerate().map(|(i, (name, url))| view! {
                        <li>{if i == last {
                            Either::Left(view! { <span aria-current="page">{label(i, name)}</span> })
                        } else {
                            Either::Right(view! { <A href=url exact=true>{label(i, name)}</A> })
                        }}</li>
                    }).collect_view()}
                </ol>
            </nav>
            {children.map(|c| c())}
            <LanguageChoice />
        </header>
    }
}

/// The way to a module, by way of the topic it belongs to.
pub fn crumbs_to(module: &'static Module) -> Vec<Crumb> {
    let (subject, topic) = CATALOG.home(module);
    vec![
        (&subject.title, subject.url.clone()),
        (&topic.title, topic.url.clone()),
        (&module.title, module.url.clone()),
    ]
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Bar crumbs=vec![(t("Not found"), String::new())] />
        <main class="sheet"><h1>{t("This page doesn't exist")}</h1> <p><A href=root()>{t("Back to the start")}</A></p></main>
    }
}

/// A full description, at the top of the page it belongs to.
#[component]
fn Description(text: &'static Text) -> impl IntoView {
    view! { <div class="lead" inner_html=markdown(&text.full)></div> }
}

/// "3 of 17 modules done", or just the number if none are.
fn tally(modules: Vec<&'static str>) -> impl Fn() -> String + Clone {
    let progress = expect_context::<Progress>();
    move || {
        let all = modules.len();
        match modules
            .iter()
            .filter(|m| progress.module(CATALOG.module(m)))
            .count()
        {
            0 if all == 1 => t("1 module").to_owned(),
            0 => tf("{} modules", &[&all]),
            done => tf("{} of {} modules done", &[&done, &all]),
        }
    }
}

fn topic_modules(topic: &'static Topic) -> Vec<&'static str> {
    topic.modules.iter().map(String::as_str).collect()
}

/// "6 courses · 28 modules"
fn offers(subject: &'static Subject) -> impl IntoView {
    if subject.topics.is_empty() {
        return Either::Left(t("Planned"));
    }
    let courses = match subject.courses.len() {
        0 => String::new(),
        1 => format!("{} · ", t("1 course")),
        n => format!("{} · ", tf("{} courses", &[&n])),
    };
    let modules = tally(subject.modules().map(String::as_str).collect());
    Either::Right(view! { {courses} {modules} })
}

#[component]
pub fn Landing() -> impl IntoView {
    let featured = CATALOG
        .subjects
        .iter()
        .flat_map(courses_of)
        .filter(|c| c.featured);
    view! {
        <Bar />
        <main class="sheet landing">
            <div class="intro">
                <h1>{t("Understanding, built up from first principles")}</h1>
                <p>{t("Free, open-source courses that show you why things work, not just how. Optimized for building an intuition, rather than just memorizing facts. Follow the illustrations, try things out, and build from there.")}</p>
            </div>
            <h2>{t("Subjects")}</h2>
            <div class="subjects">
                {CATALOG.subjects.iter().map(|s| view! {
                    <A href=s.url.as_str()>
                        <h3>{s.title.as_str()}</h3>
                        <p>{s.about.summary.as_str()}</p>
                        <p class="state">{offers(s)}</p>
                    </A>
                }).collect_view()}
            </div>
            <h2 class="more">{t("Featured courses")}</h2>
            <Courses courses=featured.collect() labelled=true />
        </main>
        <footer class="closing">
            <div>
                <h2>{t("Free to learn.")} <br /> {t("Open to improve.")}</h2>
                <div>
                    <p>{t("Found a mistake, or a lesson that could be clearer? The lessons and the site are open for you to help with.")}</p>
                    <a href=REPOSITORY>{t("Help out on GitHub")}</a>
                </div>
            </div>
        </footer>
    }
}

fn find_subject(id: Option<String>) -> Option<&'static Subject> {
    CATALOG.subjects.iter().find(|s| Some(&s.id) == id.as_ref())
}

#[component]
pub fn SubjectPage() -> impl IntoView {
    let params = use_params_map();
    move || match find_subject(params.with(|p| p.get("subject"))) {
        None => Either::Left(view! { <NotFound /> }),
        Some(subject) => Either::Right(view! {
            <Bar crumbs=vec![(&subject.title, subject.url.clone())] />
            <main class="sheet">
                <div class="intro"><h1>{subject.title.as_str()}</h1> <Description text=&subject.about /></div>
                {subject.topics.is_empty().then(|| view! { <p class="state">{t("Planned")}</p> })}
                {(!subject.courses.is_empty()).then(|| view! {
                    <h2>{t("Courses")}</h2>
                    <Courses courses=courses_of(subject) />
                    <h2 class="more">{t("All topics")}</h2>
                })}
                {subject.topics.iter().map(|t| view! {
                    <section class="topic">
                        <div>
                            <h3><A href=t.url.as_str()>{t.title.as_str()}</A></h3>
                            <p>{t.about.summary.as_str()}</p>
                            <p class="state">{tally(topic_modules(t))}</p>
                        </div>
                        <ul>
                            {t.modules.iter().map(|id| CATALOG.module(id)).map(|m| view! {
                                <li><Mark module=m /><A href=m.url.as_str()>{m.title.as_str()}</A></li>
                            }).collect_view()}
                        </ul>
                    </section>
                }).collect_view()}
            </main>
        }),
    }
}

#[component]
pub fn TopicPage() -> impl IntoView {
    let params = use_params_map();
    let find = move || {
        let subject = find_subject(params.with(|p| p.get("subject")))?;
        let id = params.with(|p| p.get("topic"));
        Some((
            subject,
            subject.topics.iter().find(|t| Some(&t.id) == id.as_ref())?,
        ))
    };
    move || match find() {
        None => Either::Left(view! { <NotFound /> }),
        Some((subject, topic)) => Either::Right(view! {
            <Bar crumbs=vec![(&subject.title, subject.url.clone()), (&topic.title, topic.url.clone())] />
            <main class="sheet">
                <div class="intro"><h1>{topic.title.as_str()}</h1> <Description text=&topic.about /></div>
                <Rows ids=topic_modules(topic) within=subject.id.as_str() />
            </main>
        }),
    }
}

/// Courses as a list, with the subject they belong to if `labelled`.
#[component]
fn Courses(courses: Vec<&'static Course>, #[prop(optional)] labelled: bool) -> impl IntoView {
    view! {
        <div class="rows">
            {courses.into_iter().map(|c| {
                let plan = CATALOG.plan(c);
                let subject = labelled.then(|| subject_of(c).title.as_str());
                view! {
                    <A href=c.url.as_str() attr:class="row">
                        <span>
                            <b>{c.title.as_str()}</b>
                            <span class="state">{subject}</span>
                            <span class="about">{c.about.summary.as_str()}</span>
                        </span>
                        <span class="state">{tally(plan.required.iter().map(|m| m.id.as_str()).collect())}</span>
                    </A>
                }
            }).collect_view()}
        </div>
    }
}

fn subject_of(course: &Course) -> &'static Subject {
    CATALOG
        .subjects
        .iter()
        .find(|s| s.id == course.subject)
        .expect("checked by the build")
}

fn courses_of(subject: &Subject) -> Vec<&'static Course> {
    subject
        .courses
        .iter()
        .filter_map(|id| CATALOG.courses.iter().find(|c| c.id == *id))
        .collect()
}

#[component]
pub fn CoursePage() -> impl IntoView {
    let params = use_params_map();
    let find = move || {
        let (subject, id) = params.with(|p| Some((p.get("subject")?, p.get("course")?)))?;
        CATALOG
            .courses
            .iter()
            .find(|c| c.id == id && c.subject == subject)
    };
    move || match find() {
        None => Either::Left(view! { <NotFound /> }),
        Some(course) => Either::Right(view! { <CourseView course=course /> }),
    }
}

#[component]
fn CourseView(course: &'static Course) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let subject = subject_of(course);
    let plan = CATALOG.plan(course);
    let required = StoredValue::new(plan.required.clone());
    let ids =
        |modules: &[&'static Module]| modules.iter().map(|m| m.id.as_str()).collect::<Vec<_>>();
    let next = move || required.with_value(|r| r.iter().copied().find(|m| !progress.module(m)));
    let started = move || {
        required.with_value(|r| {
            r.iter()
                .any(|m| progress.module(m) || written(m).any(|l| progress.lesson(l)))
        })
    };
    // Only worth pointing out if there is anything besides the goals.
    let added = plan.required.len() > course.goals.len();
    let goals = if added { course.goals.as_slice() } else { &[] };

    view! {
        <Bar crumbs=vec![(&subject.title, subject.url.clone()), (&course.title, course.url.clone())] />
        <main class="sheet">
            <div class="intro">
                <h1>{course.title.as_str()}</h1>
                <Description text=&course.about />
                <Meter modules=plan.required.clone() />
                {move || match next() {
                    Some(m) => Either::Left(view! { <Action url=m.url.clone() title=m.title.as_str() started=started() /> }),
                    None => Either::Right(view! { <p><b>{t("You have completed this course.")}</b></p> }),
                }}
            </div>
            <h2>{t("Modules")}</h2>
            {added.then(|| view! {
                <p class="soft">{t("The highlighted modules are what this course is about. The others prepare you for them, so skip any that you know.")}</p>
            })}
            <Rows ids=ids(&plan.required) within=subject.id.as_str() numbered=true goals=goals />
            {(!plan.optional.is_empty()).then(|| view! {
                <h2 class="more">{t("Optional")}</h2>
                <Rows ids=ids(&plan.optional) within=subject.id.as_str() />
            })}
        </main>
    }
}

/// The link to what comes next.
#[component]
fn Action(url: String, title: &'static str, started: bool) -> impl IntoView {
    let label = if started {
        tf("Continue: {}", &[&title])
    } else {
        tf("Start: {}", &[&title])
    };
    view! { <A href=url attr:class="action">{label}</A> }
}

/// One segment per module, filled once it is done.
#[component]
fn Meter(modules: Vec<&'static Module>) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let label = tally(modules.iter().map(|m| m.id.as_str()).collect());
    view! {
        <div class="meter">
            <div aria-hidden="true">
                {modules.into_iter().map(|m| view! { <i class:done=move || progress.module(m)></i> }).collect_view()}
            </div>
            <span class="state">{label}</span>
        </div>
    }
}

/// Circle that shows whether a module is done, or its number on a path.
#[component]
fn Mark(
    module: &'static Module,
    #[prop(optional_no_strip)] number: Option<usize>,
) -> impl IntoView {
    let progress = expect_context::<Progress>();
    view! {
        <span class="mark" aria-hidden="true" class:done=move || progress.module(module)>
            {move || match number {
                _ if progress.module(module) => "✓".to_owned(),
                Some(n) => n.to_string(),
                None => String::new(),
            }}
        </span>
    }
}

/// How far the reader is, or what stands in the way.
fn status(module: &'static Module) -> impl Fn() -> String {
    let progress = expect_context::<Progress>();
    move || {
        let finished = written(module).filter(|l| progress.lesson(l)).count();
        let missing = progress.missing(module);
        if progress.module(module) {
            t("Done").to_owned()
        } else if finished > 0 {
            tf("{} of {} lessons", &[&finished, &module.lessons.len()])
        } else if !missing.is_empty() {
            tf("After {}", &[&missing.join(", ")])
        } else if written(module).next().is_none() {
            t("Planned").to_owned()
        } else {
            t("Ready to start").to_owned()
        }
    }
}

/// Modules as a list. `within` is the subject being shown; modules from others
/// are labelled with where they come from. `goals` are highlighted.
#[component]
fn Rows(
    ids: Vec<&'static str>,
    #[prop(optional)] within: &'static str,
    #[prop(optional)] numbered: bool,
    #[prop(optional)] goals: &'static [String],
) -> impl IntoView {
    view! {
        <div class="rows">
            {ids.into_iter().enumerate().map(|(i, id)| {
                let m = CATALOG.module(id);
                let home = CATALOG.home(m).0;
                view! {
                    <A href=m.url.as_str() attr:class=if goals.contains(&m.id) { "row goal" } else { "row" }>
                        <Mark module=m number=numbered.then_some(i + 1) />
                        <span>
                            <b>{m.title.as_str()}</b>
                            {(home.id != within).then(|| view! { <span class="state">{home.title.as_str()}</span> })}
                            <span class="about">{m.about.summary.as_str()}</span>
                        </span>
                        <span class="state">{status(m)}</span>
                    </A>
                }
            }).collect_view()}
        </div>
    }
}

/// The module that a path leads to.
pub fn module_at(params: &ParamsMap) -> Option<&'static Module> {
    CATALOG.at(
        &params.get("subject")?,
        &params.get("topic")?,
        &params.get("module")?,
    )
}

/// Leads from the id of a module or lesson to its current path, for links that
/// have to last. Understands former ids.
#[component]
pub fn Permalink() -> impl IntoView {
    let params = use_params_map();
    let find = move || {
        let (module, name) = params.with(|p| Some((p.get("module")?, p.get("lesson"))))?;
        let module = CATALOG.resolve(&module)?;
        match name {
            None => Some(module.url.clone()),
            Some(name) => lesson(&module.id, &name).map(Lesson::url),
        }
    };
    move || match find() {
        None => Either::Left(view! { <NotFound /> }),
        // Replaces the permalink, so that going back doesn't lead here again.
        Some(path) => Either::Right(view! {
            <Redirect path=path options=NavigateOptions { replace: true, ..Default::default() } />
        }),
    }
}

#[component]
pub fn ModulePage() -> impl IntoView {
    let params = use_params_map();
    move || match params.with(module_at) {
        None => Either::Left(view! { <NotFound /> }),
        Some(module) => Either::Right(view! { <ModuleView module=module /> }),
    }
}

#[component]
fn ModuleView(module: &'static Module) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let id = module.id.as_str();
    let next = move || written(module).find(|l| !progress.lesson(l));
    let started = move || written(module).any(|l| progress.lesson(l));
    let courses: Vec<_> = CATALOG
        .courses
        .iter()
        .filter(|c| CATALOG.plan(c).required.iter().any(|m| m.id == id))
        .collect();

    view! {
        <Bar crumbs=crumbs_to(module) />
        <main class="sheet module">
            <div>
                <h1>{module.title.as_str()}</h1>
                <Description text=&module.about />
                <p class="state">{status(module)}</p>
                {move || next().map(|l| view! { <Action url=l.url() title=l.title.as_str() started=started() /> })}

                <h2>{t("Lessons")}</h2>
                <ol class="lessons">
                    {module.lessons.iter().map(|entry| match entry {
                        Entry::Written(l) => {
                            let l = lesson(id, l).expect("checked by the build");
                            Either::Left(view! {
                                <li>
                                    <A href=l.url()>{l.title.as_str()}</A>
                                    <span class="state">{move || if progress.lesson(l) { format!("✓ {}", t("Done")) } else { String::new() }}</span>
                                </li>
                            })
                        }
                        Entry::Planned(title) => Either::Right(view! {
                            <li class="soft">{title.as_str()}<span class="state">{t("Planned")}</span></li>
                        }),
                    }).collect_view()}
                </ol>

                {(!module.helps.is_empty()).then(|| view! {
                    <h2>{t("Not required, but helpful")}</h2>
                    <ul class="helps">
                        {module.helps.iter().map(|(id, why)| {
                            let m = CATALOG.module(id);
                            view! { <li><A href=m.url.as_str()>{m.title.as_str()}</A>{format!(": {why}")}</li> }
                        }).collect_view()}
                    </ul>
                })}
                {(!courses.is_empty()).then(|| view! {
                    <h2>{t("Part of these courses")}</h2>
                    <ul class="helps">
                        {courses.into_iter().map(|c| view! { <li><A href=c.url.as_str()>{c.title.as_str()}</A></li> }).collect_view()}
                    </ul>
                })}
                <button class="link soft" on:click=move |_| progress.set_known(module, !progress.known(module))>
                    {move || if progress.known(module) { t("I don't know this after all") } else { t("I already know this") }}
                </button>
            </div>
            <aside aria-label=t("How this module connects to others")><Neighbours module=module /></aside>
        </main>
    }
}

/// A module between what it builds on and what it leads to.
#[component]
fn Neighbours(module: &'static Module) -> impl IntoView {
    const H: usize = 38;
    const PITCH: usize = 48;
    let progress = expect_context::<Progress>();
    let navigate = StoredValue::new_local(use_navigate());
    let open = move |m: &Module| navigate.with_value(|n| n(&m.url, Default::default()));

    let node = move |m: &'static Module, y: usize, class: &'static str| {
        view! {
            <g
                class=format!("node {class}")
                role="link" tabindex="0" aria-label=m.title.as_str()
                on:click=move |_| open(m)
                on:keydown=move |e| {
                    if e.key() == "Enter" {
                        open(m);
                    }
                }
            >
                <rect x="36" y=y width="248" height=H rx="5" />
                <text x="50" y=y + 24>{m.title.as_str()}</text>
                <text class="tick" x="262" y=y + 24>{move || if progress.module(m) { "✓" } else { "" }}</text>
            </g>
        }
    };

    // Stack the groups that have any modules, and remember where each node went.
    let helps: Vec<_> = module.helps.iter().map(|h| CATALOG.module(&h.0)).collect();
    let needs: Vec<_> = module.needs.iter().map(|n| CATALOG.module(n)).collect();
    let next = CATALOG.leads_to(&module.id);
    let mut y = 0;
    let mut nodes = Vec::new();
    let mut group =
        |title: &'static str, class: &'static str, modules: Vec<&'static Module>, y: &mut usize| {
            if modules.is_empty() {
                return Vec::new();
            }
            nodes.push(view! { <text class="heading" x="36" y=*y + 18>{title}</text> }.into_any());
            *y += 30;
            let middles = modules
                .into_iter()
                .map(|m| {
                    nodes.push(node(m, *y, class).into_any());
                    *y += PITCH;
                    *y - PITCH + H / 2
                })
                .collect();
            *y += 6;
            middles
        };
    let help_at = group(t("Helpful"), "help", helps, &mut y);
    let need_at = group(t("Builds on"), "", needs, &mut y);
    y += if y == 0 { 2 } else { 14 };
    let main_y = y;
    let main = main_y + H / 2;
    y += H + 16;
    let next_at = group(t("Leads to"), "", next, &mut y);
    let height = if next_at.is_empty() {
        main_y + H + 2
    } else {
        y
    };

    // Brackets: what comes before enters on the left, what follows leaves on
    // the right. Optional ones are dashed and stay outside the others.
    let edges = help_at
        .iter()
        .map(|from| ("edge help", format!("M 36 {from} H 5 V {main} H 33")))
        .chain(
            need_at
                .iter()
                .map(|from| ("edge", format!("M 36 {from} H 18 V {main} H 33"))),
        )
        .chain(
            next_at
                .iter()
                .map(|to| ("edge", format!("M 284 {main} H 306 V {to} H 287"))),
        );

    view! {
        <svg class="neighbours" viewBox=format!("0 0 320 {height}") role="group">
            <defs>
                <marker id="tip-next" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8"
                    markerHeight="8" markerUnits="userSpaceOnUse" orient="auto">
                    <path d="M0 0 L10 5 L0 10 z" />
                </marker>
            </defs>
            {edges.map(|(class, d)| view! { <path class=class d=d marker-end="url(#tip-next)" /> }).collect_view()}
            {nodes}
            {node(module, main_y, "main")}
        </svg>
    }
}
