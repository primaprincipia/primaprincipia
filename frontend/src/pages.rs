//! Loads pages and shows them: landing page, subjects, topics, courses, modules.
//! Lessons are in `lesson.rs`.

use leptos::{either::Either, prelude::*};
use leptos_meta::Title;
use leptos_router::{
    components::A,
    hooks::{use_navigate, use_params_map},
};

use crate::{
    account::{Account, AccountLink},
    activity::ActivityView,
    cards::CardsView,
    concept::ConceptView,
    content::{
        Body, Course, CourseRow, Entry, Landing, Link, Loaded, Module, ModuleLink, ModuleRow,
        Outline, Page, Problem, Subject, Topic, load,
    },
    exam::ExamView,
    language::{LanguageChoice, root, t, tf},
    lesson::LessonView,
    plan::{Activate, Enroll, EnrollView, Item, PlanView},
    profile::ProfileView,
    progress::{Progress, State, Unsaved},
    schedule::ScheduleView,
};

const NAME: &str = "Prima Principia";
const REPOSITORY: &str = "https://github.com/primaprincipia/primaprincipia";

/// Within the page rather than a file of its own, so that CSS can colour it.
const LOGO: &str = include_str!("../assets/logo.svg");

/// Says on every page that the site isn't finished.
#[component]
pub fn Prototype() -> impl IntoView {
    view! { <p class="prototype" role="note">{t("This site is a prototype. Much is still missing, and some of it may be wrong.")}</p> }
}

/// Header with the way back up. Also names the browser tab after the page.
#[component]
pub fn Bar(
    #[prop(optional)] crumbs: Vec<Link>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let title = crumbs
        .last()
        .map_or(NAME.to_owned(), |c| format!("{} · {NAME}", c.title));
    let last = crumbs.len();
    let start = Link {
        title: NAME.to_owned(),
        url: root(),
    };
    let label = |i, name: String| match i {
        0 => Either::Left(view! { <span class="home" inner_html=LOGO></span> }),
        _ => Either::Right(name),
    };
    view! {
        <Title text=title />
        <header class="bar">
            <nav aria-label=t("Breadcrumb")>
                <ol class="crumbs">
                    {std::iter::once(start).chain(crumbs).enumerate().map(|(i, Link { title: name, url })| view! {
                        <li>{if i == last {
                            Either::Left(view! { <span aria-current="page">{label(i, name)}</span> })
                        } else {
                            Either::Right(view! { <A href=url exact=true>{label(i, name)}</A> })
                        }}</li>
                    }).collect_view()}
                </ol>
            </nav>
            {children.map(|c| c())}
            <AccountLink />
            <LanguageChoice />
        </header>
    }
}

/// Everything except the login page and the settings: whatever the server has at this path.
#[component]
pub fn AnyPage() -> impl IntoView {
    let params = use_params_map();
    let path = Memo::new(move |_| {
        let rest = params.with(|p| p.get("rest")).unwrap_or_default();
        format!("{}/{rest}", root())
            .trim_end_matches('/')
            .to_owned()
    });
    move || {
        let path = path.get();
        // Without waiting, or else going back would lose the place on the page.
        match Loaded::before(&path) {
            Some(Loaded(page)) => view! { <PageView page /> }.into_any(),
            None => view! { <Loading path /> }.into_any(),
        }
    }
}

#[component]
fn Loading(path: String) -> impl IntoView {
    let page = Resource::new(
        {
            let path = path.clone();
            move || path.clone()
        },
        load,
    );
    let waiting = || {
        view! {
            <Bar />
            <main class="sheet" aria-busy="true"><p class="waiting">{t("Loading…")}</p></main>
        }
    };
    let failed = move || {
        view! {
            <Bar />
            <main class="sheet">
                <p role="alert">
                    {t("This page couldn't be loaded.")} " "
                    // Loads everything again, in case the site has changed.
                    <a href=path.clone() rel="external">{t("Try again")}</a>
                </p>
            </main>
        }
    };
    view! {
        <Suspense fallback=waiting>
            {move || {
                let failed = failed.clone();
                Suspend::new(async move {
                    match page.await {
                        Ok(Loaded(page)) => view! { <PageView page /> }.into_any(),
                        Err(Problem::Missing) => view! { <NotFound /> }.into_any(),
                        Err(Problem::Failed) => failed().into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn PageView(page: &'static Page) -> impl IntoView {
    match &page.body {
        Body::Landing(landing) => view! { <LandingView landing /> }.into_any(),
        Body::Subject(subject) => view! { <SubjectView page subject /> }.into_any(),
        Body::Topic(topic) => view! { <TopicView page topic /> }.into_any(),
        Body::Course(course) => view! { <CourseView page course /> }.into_any(),
        Body::Module(module) => view! { <ModuleView page module /> }.into_any(),
        Body::Concept(concept) => view! { <ConceptView page concept /> }.into_any(),
        Body::Profile(all) => view! { <ProfileView page all /> }.into_any(),
        Body::Plan(all) => view! { <PlanView page all /> }.into_any(),
        Body::Activity(all) => view! { <ActivityView page all /> }.into_any(),
        Body::Schedule => view! { <ScheduleView page /> }.into_any(),
        Body::Cards => view! { <CardsView page /> }.into_any(),
        Body::Enroll(this) => view! { <EnrollView page this /> }.into_any(),
        Body::Lesson(this) => view! { <LessonView page this /> }.into_any(),
        Body::Exam(this) => view! { <ExamView page this /> }.into_any(),
    }
}

impl Page {
    pub fn title(&self) -> &str {
        self.crumbs.last().map_or(NAME, |c| &c.title)
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(http::StatusCode::NOT_FOUND);
    }
    view! {
        <Bar crumbs=vec![Link { title: t("Not found").to_owned(), url: String::new() }] />
        <main class="sheet"><h1>{t("This page doesn't exist")}</h1> <p><A href=root()>{t("Back to the start")}</A></p></main>
    }
}

/// "3 of 17 modules done, 1 skipped", or just the number if none are.
fn tally(modules: Vec<&'static Outline>) -> impl Fn() -> String + Clone {
    let progress = expect_context::<Progress>();
    move || {
        let all = modules.len();
        let count = |state| {
            let same = modules.iter().filter(|m| progress.state(m) == state);
            same.count()
        };
        match (count(State::Done), count(State::Skipped)) {
            (0, 0) if all == 1 => t("1 module").to_owned(),
            (0, 0) => tf("{} modules", &[&all]),
            (done, 0) => tf("{} of {} modules done", &[&done, &all]),
            (done, skipped) => tf(
                "{} of {} modules done, {} skipped",
                &[&done, &all, &skipped],
            ),
        }
    }
}

/// "6 courses · 28 modules"
fn offers(courses: usize, modules: &'static [Outline]) -> impl IntoView {
    if modules.is_empty() {
        return Either::Left(t("Planned"));
    }
    let courses = match courses {
        0 => String::new(),
        1 => format!("{} · ", t("1 course")),
        n => format!("{} · ", tf("{} courses", &[&n])),
    };
    Either::Right(view! { {courses} {tally(modules.iter().collect())} })
}

#[component]
fn LandingView(landing: &'static Landing) -> impl IntoView {
    view! {
        <Bar />
        <main class="sheet landing">
            <div class="intro">
                <h1>{t("Understanding, built up from first principles")}</h1>
                <p>{t("Free, open-source courses that show you why things work, not just how. Optimized for building an intuition, rather than just memorizing facts. Follow the illustrations, try things out, and build from there.")}</p>
            </div>
            <h2>{t("Subjects")}</h2>
            <div class="subjects">
                {landing.subjects.iter().map(|s| view! {
                    <A href=s.link.url.as_str()>
                        <h3>{s.link.title.as_str()}</h3>
                        <p>{s.summary.as_str()}</p>
                        <p class="state">{offers(s.courses, &s.modules)}</p>
                    </A>
                }).collect_view()}
            </div>
            <h2 class="more">{t("Featured courses")}</h2>
            <Courses courses=landing.featured.iter().collect() />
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

#[component]
fn SubjectView(page: &'static Page, subject: &'static Subject) -> impl IntoView {
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet">
            <div class="intro"><h1>{page.title()}</h1> <div class="lead" inner_html=subject.about.as_str()></div></div>
            {subject.topics.is_empty().then(|| view! { <p class="state">{t("Planned")}</p> })}
            {(!subject.courses.is_empty()).then(|| view! {
                <h2>{t("Courses")}</h2>
                <Courses courses=subject.courses.iter().collect() />
                <h2 class="more">{t("All topics")}</h2>
            })}
            {subject.topics.iter().map(|t| view! {
                <section class="topic">
                    <div>
                        <h3><A href=t.link.url.as_str()>{t.link.title.as_str()}</A></h3>
                        <p>{t.summary.as_str()}</p>
                        <p class="state">{tally(t.modules.iter().map(|m| &m.outline).collect())}</p>
                    </div>
                    <ul>
                        {t.modules.iter().map(|m| view! {
                            <li><Mark module=&m.outline /><A href=m.link.url.as_str()>{m.link.title.as_str()}</A></li>
                        }).collect_view()}
                    </ul>
                </section>
            }).collect_view()}
        </main>
    }
}

#[component]
fn TopicView(page: &'static Page, topic: &'static Topic) -> impl IntoView {
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet">
            <div class="intro"><h1>{page.title()}</h1> <div class="lead" inner_html=topic.about.as_str()></div></div>
            <Rows rows=topic.modules.iter().collect() />
        </main>
    }
}

/// Courses as a list.
#[component]
pub fn Courses(courses: Vec<&'static CourseRow>) -> impl IntoView {
    view! {
        <div class="rows">
            {courses.into_iter().map(|c| view! {
                <A href=c.link.url.as_str() attr:class="row">
                    <span>
                        <b>{c.link.title.as_str()}</b>
                        <span class="state">{c.subject.as_deref()}</span>
                        <span class="about">{c.summary.as_str()}</span>
                    </span>
                    <span class="state">{tally(c.modules.iter().collect())}</span>
                </A>
            }).collect_view()}
        </div>
    }
}

#[component]
fn CourseView(page: &'static Page, course: &'static Course) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let required = course.modules.iter().filter(|r| r.optional.is_none());
    let modules = StoredValue::new(required.map(|r| &r.module).collect::<Vec<_>>());
    let next = move || {
        let mut modules = modules.get_value().into_iter();
        modules.find(|m| !progress.settled(&m.outline))
    };
    let started = move || {
        modules.get_value().iter().any(|m| {
            progress.module(&m.outline) || m.outline.lessons.iter().any(|l| progress.lesson(l))
        })
    };

    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet">
            <div class="intro">
                <h1>{page.title()}</h1>
                <div class="lead" inner_html=course.about.as_str()></div>
                <BuildsOn course />
                <Meter modules=modules.get_value().into_iter().map(|m| &m.outline).collect() />
                {move || match next() {
                    Some(m) => Either::Left(view! { <Action link=&m.link started=started() /> }),
                    None => Either::Right(view! { <p><b>{t("You have completed this course.")}</b></p> }),
                }}
                <div class="enroll"><Enroll item=Item::Course(&course.id) /> " " <Unsaved /></div>
            </div>
            <h2>{t("Modules")}</h2>
            <p class="soft">{t("In the order that we recommend.")}</p>
            <Rows rows=course.modules.iter().collect() numbered=true />
        </main>
    }
}

/// The courses to take before this one, and what the reader still needs from them.
#[component]
fn BuildsOn(course: &'static Course) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let links = |links: Vec<&'static Link>| {
        let last = links.len().saturating_sub(1);
        let link = |(i, l): (usize, &'static Link)| {
            view! { <A href=l.url.as_str()>{l.title.as_str()}</A> {(i < last).then_some(", ")} }
        };
        links.into_iter().enumerate().map(link).collect_view()
    };
    let missing = move || {
        let missing = course.earlier.iter();
        let missing = missing.filter(|m| !progress.settled(&m.outline));
        let missing: Vec<_> = missing.map(|m| &m.link).collect();
        (!missing.is_empty())
            .then(|| view! { <p>{t("What you need from there:")} " " {links(missing)}</p> })
    };
    (!course.builds_on.is_empty()).then(|| {
        view! {
            <div class="before">
                <p>{t("Builds on")} ": " {links(course.builds_on.iter().collect())}</p>
                {missing}
            </div>
        }
    })
}

/// The link to what comes next.
#[component]
pub fn Action(link: &'static Link, started: bool) -> impl IntoView {
    let label = if started {
        tf("Continue: {}", &[&link.title])
    } else {
        tf("Start: {}", &[&link.title])
    };
    view! { <A href=link.url.as_str() attr:class="action">{label}</A> }
}

/// One segment per module, filled once it is done.
#[component]
fn Meter(modules: Vec<&'static Outline>) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let label = tally(modules.clone());
    view! {
        <div class="meter">
            <div aria-hidden="true">
                {modules.into_iter().map(|m| view! { <i class:done=move || progress.module(m) class:skipped=move || progress.state(m) == State::Skipped></i> }).collect_view()}
            </div>
            <span class="state">{label}</span>
        </div>
    }
}

/// Circle that shows whether a module is done, or its number on a path.
#[component]
pub fn Mark(
    module: &'static Outline,
    #[prop(optional_no_strip)] number: Option<usize>,
) -> impl IntoView {
    let progress = expect_context::<Progress>();
    view! {
        <span
            class="mark" aria-hidden="true"
            class:done=move || progress.module(module)
            class:active=move || progress.state(module) == State::Active
        >
            {move || match number {
                _ if progress.module(module) => "✓".to_owned(),
                Some(n) => n.to_string(),
                None => String::new(),
            }}
        </span>
    }
}

/// The same as `how_far`, and whether the module is active.
fn status(module: &'static Outline, needs: &'static [ModuleLink]) -> impl Fn() -> String {
    let progress = expect_context::<Progress>();
    let how_far = how_far(module, needs);
    move || match progress.state(module) {
        State::Active => format!("{} · {}", State::Active.label(), how_far()),
        _ => how_far(),
    }
}

/// How far the reader is, or what stands in the way.
pub fn how_far(module: &'static Outline, needs: &'static [ModuleLink]) -> impl Fn() -> String {
    let progress = expect_context::<Progress>();
    move || {
        let finished = module.lessons.iter().filter(|l| progress.lesson(l)).count();
        let missing: Vec<_> = needs
            .iter()
            .filter(|n| !progress.settled(&n.outline))
            .map(|n| n.link.title.as_str())
            .collect();
        let state = progress.state(module);
        if matches!(state, State::Done | State::Skipped) {
            state.label().to_owned()
        } else if module.exam.is_some() && finished > 0 && finished == module.lessons.len() {
            t("Ready for the exam").to_owned()
        } else if finished > 0 {
            let all = module.lessons.len() + module.planned;
            tf("{} of {} lessons", &[&finished, &all])
        } else if !missing.is_empty() {
            tf("After {}", &[&missing.join(", ")])
        } else if module.lessons.is_empty() {
            t("Planned").to_owned()
        } else {
            t("Ready to start").to_owned()
        }
    }
}

/// Modules as a list.
#[component]
pub fn Rows(rows: Vec<&'static ModuleRow>, #[prop(optional)] numbered: bool) -> impl IntoView {
    view! {
        <div class="rows">
            {rows.into_iter().enumerate().map(|(i, row)| {
                let ModuleLink { link, outline } = &row.module;
                let optional = row.optional.as_ref().map(|_| t("Optional"));
                let notes: Vec<_> = row.subject.as_deref().into_iter().chain(optional).collect();
                view! {
                    <A href=link.url.as_str() attr:class="row">
                        <Mark module=outline number=numbered.then_some(i + 1) />
                        <span>
                            <b>{link.title.as_str()}</b>
                            {(!notes.is_empty()).then(|| view! { <span class="state">{notes.join(" · ")}</span> })}
                            <span class="about">{row.summary.as_str()}</span>
                            {row.optional.as_deref().map(|why| view! { <span class="about why">{why}</span> })}
                        </span>
                        <span class="state">{status(outline, &row.needs)}</span>
                    </A>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn ModuleView(page: &'static Page, module: &'static Module) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let outline = &module.this.outline;
    let id = outline.id.as_str();
    let next = move || {
        // Whoever has passed the exam doesn't need the lessons that are left.
        if progress.module(outline) {
            return None;
        }
        let lesson = module.lessons.iter().find_map(|entry| match entry {
            Entry::Written { link, key, .. } => (!progress.lesson(key)).then_some(link),
            Entry::Planned(_) => None,
        });
        lesson.or(module.exam.as_ref().map(|(link, _)| link))
    };
    let started = move || outline.lessons.iter().any(|l| progress.lesson(l));

    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet module">
            <div>
                <h1>{page.title()}</h1>
                <div class="lead" inner_html=module.about.as_str()></div>
                <p class="state">{status(outline, &module.needs)}</p>
                {move || next().map(|link| view! { <Action link started=started() /> })}
                <div class="enroll"><Activate module=outline needs=&module.needs /> " " <Enroll item=Item::Module(outline) preparation=&module.preparation /></div>

                {(!module.lessons.is_empty()).then(|| view! {
                    <h2>{t("Lessons")}</h2>
                    <ol class="lessons">
                        {module.lessons.iter().map(|entry| match entry {
                            Entry::Written { link, key, minutes } => Either::Left(view! {
                                <li>
                                    <A href=link.url.as_str()>{link.title.as_str()}</A>
                                    <span class="state">{move || if progress.lesson(key) { format!("✓ {}", t("Done")) } else { tf("{} min", &[minutes]) }}</span>
                                </li>
                            }),
                            Entry::Planned(title) => Either::Right(view! {
                                <li class="soft">{title.as_str()}<span class="state">{t("Planned")}</span></li>
                            }),
                        }).collect_view()}
                    </ol>
                })}
                {module.exam.as_ref().map(|(link, minutes)| view! {
                    <p class="exam-link">
                        <A href=link.url.as_str()>{link.title.as_str()}</A>
                        <span class="state">{move || if progress.module(outline) { format!("✓ {}", t("Passed")) } else { tf("{} min", &[minutes]) }}</span>
                    </p>
                })}

                {(!module.helps.is_empty()).then(|| view! {
                    <h2>{t("Not required, but helpful")}</h2>
                    <ul class="helps">
                        {module.helps.iter().map(|(m, why)| view! {
                            <li><A href=m.link.url.as_str()>{m.link.title.as_str()}</A>{format!(": {why}")}</li>
                        }).collect_view()}
                    </ul>
                })}
                {(!module.courses.is_empty()).then(|| view! {
                    <h2>{t("Part of these courses")}</h2>
                    <ul class="helps">
                        {module.courses.iter().map(|c| view! { <li><A href=c.url.as_str()>{c.title.as_str()}</A></li> }).collect_view()}
                    </ul>
                })}
                {move || {
                    let skipped = progress.state(outline) == State::Skipped;
                    (account.is_logged_in() && !progress.module(outline)).then(|| view! {
                        <button class="link soft" on:click=move |_| progress.set_skipped(id, !skipped)>
                            {if skipped { t("Don't skip this module") } else { t("Skip this module") }}
                        </button>
                    })
                }}
                " "
                <Unsaved />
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
    let navigate = StoredValue::new(use_navigate());
    let open = move |m: &ModuleLink| navigate.with_value(|n| n(&m.link.url, Default::default()));

    let node = move |m: &'static ModuleLink, y: usize, class: &'static str| {
        view! {
            <g
                class=format!("node {class}")
                role="link" tabindex="0" aria-label=m.link.title.as_str()
                // For `follow_pointer`, since it isn't a real link.
                data-href=m.link.url.as_str()
                on:click=move |_| open(m)
                on:keydown=move |e| {
                    if e.key() == "Enter" {
                        open(m);
                    }
                }
            >
                <rect x="36" y=y width="248" height=H rx="5" />
                <text x="50" y=y + 24>{m.link.title.as_str()}</text>
                <text class="tick" x="262" y=y + 24>{move || if progress.module(&m.outline) { "✓" } else { "" }}</text>
            </g>
        }
    };

    // Stack the groups that have any modules, and remember where each node went.
    let helps: Vec<_> = module.helps.iter().map(|h| &h.0).collect();
    let needs: Vec<_> = module.needs.iter().collect();
    let next: Vec<_> = module.leads_to.iter().collect();
    let mut y = 0;
    let mut nodes = Vec::new();
    let mut group = |title: &'static str,
                     class: &'static str,
                     modules: Vec<&'static ModuleLink>,
                     y: &mut usize| {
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
            {node(&module.this, main_y, "main")}
        </svg>
    }
}

/// Loads the page behind a link once the pointer or the keyboard reaches it, so
/// that it is usually there when the reader opens it.
pub fn follow_pointer() {
    #[cfg(feature = "hydrate")]
    {
        use leptos::{ev, wasm_bindgen::JsCast};
        use web_sys::{Element, Event};

        use crate::content::load_early;

        let page_behind = |event: &Event| {
            let element = event.target()?.dyn_into::<Element>().ok()?;
            let link = element.closest("a[href], [data-href]").ok()??;
            let to = link
                .get_attribute("href")
                .or_else(|| link.get_attribute("data-href"))?;
            // These two are part of the code, and others aren't ours.
            let ours = to == root() || to.starts_with(&format!("{}/", root()));
            let code = |page| to.starts_with(&format!("{}/{page}", root()));
            (ours && !code("login") && !code("profile/settings")).then_some(to)
        };
        Effect::new(move |_| {
            let load = move |event: &Event| {
                if let Some(path) = page_behind(event) {
                    load_early(path);
                }
            };
            window_event_listener(ev::pointerover, move |e| load(&e));
            window_event_listener(ev::focusin, move |e| load(&e));
        });
    }
}
