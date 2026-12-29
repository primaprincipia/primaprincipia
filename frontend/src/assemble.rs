//! Puts together what each page shows, which only the server does.

use std::{collections::BTreeMap, sync::LazyLock};

use common::catalog::{self, Catalog};

use crate::{
    content::{
        Body, Choice, Course, CourseRow, Entry, Landing, LessonPage, Link, Module, ModuleLink,
        ModuleRow, Outline, Page, PlanPage, Subject, SubjectCard, Topic, TopicSection,
    },
    language::{language, root, t},
    parse::{self, markdown},
    plan::plan_page,
};

/// The catalog in each language, read and checked by the build script.
static CATALOGS: LazyLock<BTreeMap<String, Catalog>> = LazyLock::new(|| {
    let json = include_str!(concat!(env!("OUT_DIR"), "/catalogs.json"));
    serde_json::from_str(json).expect("written by the build script")
});

/// The catalog in the language of the request.
pub fn catalog() -> &'static Catalog {
    &CATALOGS[language().code]
}

/// The current path of a module or lesson, for links that have to last.
/// Understands former ids.
pub fn permalink(module: &str, name: Option<&str>) -> Option<String> {
    let module = catalog().resolve(module)?;
    match name {
        None => Some(module.url.clone()),
        Some(name) => module.lesson(name).map(|l| l.url.clone()),
    }
}

/// What a page shows, if there is one at this path. It has to be in the language
/// of the request.
pub fn page(path: &str) -> Option<&'static Page> {
    language().pages.get_or_init(all).get(path)
}

/// All pages in the language of the request, by path.
fn all() -> BTreeMap<String, Page> {
    let catalog = catalog();
    let mut pages = vec![Page {
        path: root(),
        crumbs: Vec::new(),
        body: Body::Landing(landing()),
    }];
    let mut add = |crumbs: Vec<Link>, body| {
        let path = crumbs.last().expect("the page itself").url.clone();
        pages.push(Page { path, crumbs, body });
    };
    add(vec![link(t("Your plan"), &plan_page())], Body::Plan(plan()));
    for s in &catalog.subjects {
        let home = link(&s.title, &s.url);
        add(vec![home.clone()], Body::Subject(subject(s)));
        for t in &s.topics {
            let crumbs = vec![home.clone(), link(&t.title, &t.url)];
            add(crumbs, Body::Topic(topic(s, t)));
        }
        for c in courses(s) {
            let crumbs = vec![home.clone(), link(&c.title, &c.url)];
            add(crumbs, Body::Course(course(c)));
        }
    }
    for m in catalog.modules.values() {
        let (subject, topic) = catalog.home(m);
        let mut crumbs = vec![
            link(&subject.title, &subject.url),
            link(&topic.title, &topic.url),
            link(&m.title, &m.url),
        ];
        add(crumbs.clone(), Body::Module(module(m)));
        for (i, entry) in m.lessons.iter().enumerate() {
            let catalog::Entry::Written(l) = entry else {
                continue;
            };
            crumbs.truncate(3);
            crumbs.push(link(&l.title, &l.url));
            let next = m.written().skip_while(|o| o.id != l.id).nth(1);
            let body = LessonPage {
                position: i + 1,
                total: m.lessons.len(),
                module: link(&m.title, &m.url),
                next: next.map(|l| link(&l.title, &l.url)),
                lesson: parse::lesson(m, l),
            };
            add(crumbs.clone(), Body::Lesson(body));
        }
    }
    pages.into_iter().map(|p| (p.path.clone(), p)).collect()
}

fn link(title: &str, url: &str) -> Link {
    Link {
        title: title.to_owned(),
        url: url.to_owned(),
    }
}

fn outline(module: &catalog::Module) -> Outline {
    let lessons: Vec<_> = module.written().map(|l| l.key.clone()).collect();
    Outline {
        id: module.id.clone(),
        planned: module.lessons.len() - lessons.len(),
        lessons,
    }
}

fn module_link(module: &catalog::Module) -> ModuleLink {
    ModuleLink {
        link: link(&module.title, &module.url),
        outline: outline(module),
    }
}

fn module_links(ids: &[String]) -> Vec<ModuleLink> {
    ids.iter()
        .map(|id| module_link(catalog().module(id)))
        .collect()
}

/// `within` is the subject of the page.
fn module_row(module: &catalog::Module, within: &str, goals: &[String]) -> ModuleRow {
    let subject = catalog().home(module).0;
    ModuleRow {
        module: module_link(module),
        summary: module.about.summary.clone(),
        subject: (subject.id != within).then(|| subject.title.clone()),
        needs: module_links(&module.needs),
        goal: goals.contains(&module.id),
    }
}

/// `helps` are ids, and what they help with.
fn choices(plan: &catalog::Plan, helps: &[(String, String)]) -> Vec<Choice> {
    let required = plan.required.iter().map(|m| (m, true));
    let optional = plan.optional.iter().map(|m| (m, false));
    let choice = |(m, needed): (&&catalog::Module, bool)| Choice {
        module: module_link(m),
        needs: m.needs.clone(),
        why: helps
            .iter()
            .find(|(id, _)| !needed && *id == m.id)
            .map(|(_, why)| why.clone()),
        needed,
    };
    required.chain(optional).map(choice).collect()
}

/// The courses of a subject, in its order.
fn courses(subject: &catalog::Subject) -> impl Iterator<Item = &'static catalog::Course> {
    subject.courses.iter().map(|id| &catalog().courses[id])
}

fn course_row(course: &catalog::Course, subject: Option<&catalog::Subject>) -> CourseRow {
    let plan = catalog().plan(course);
    CourseRow {
        id: course.id.clone(),
        link: link(&course.title, &course.url),
        summary: course.about.summary.clone(),
        subject: subject.map(|s| s.title.clone()),
        modules: plan.required.into_iter().map(outline).collect(),
    }
}

fn plan() -> PlanPage {
    let subjects = &catalog().subjects;
    let courses = subjects
        .iter()
        .flat_map(|s| courses(s).map(move |c| course_row(c, Some(s))));
    PlanPage {
        courses: courses.collect(),
        modules: catalog()
            .in_order()
            .into_iter()
            .map(|m| module_row(m, "", &[]))
            .collect(),
    }
}

fn landing() -> Landing {
    let subjects = &catalog().subjects;
    let featured = subjects.iter().flat_map(|s| {
        let featured = courses(s).filter(|c| c.featured);
        featured.map(move |c| course_row(c, Some(s)))
    });
    let card = |s: &catalog::Subject| SubjectCard {
        link: link(&s.title, &s.url),
        summary: s.about.summary.clone(),
        courses: s.courses.len(),
        modules: s
            .modules()
            .map(|id| outline(catalog().module(id)))
            .collect(),
    };
    Landing {
        featured: featured.collect(),
        subjects: subjects.iter().map(card).collect(),
    }
}

fn subject(subject: &catalog::Subject) -> Subject {
    let section = |t: &catalog::Topic| TopicSection {
        link: link(&t.title, &t.url),
        summary: t.about.summary.clone(),
        modules: module_links(&t.modules),
    };
    Subject {
        about: markdown(&subject.about.full),
        courses: courses(subject).map(|c| course_row(c, None)).collect(),
        topics: subject.topics.iter().map(section).collect(),
    }
}

fn topic(subject: &catalog::Subject, topic: &catalog::Topic) -> Topic {
    let modules = topic.modules.iter().map(|id| catalog().module(id));
    Topic {
        about: markdown(&topic.about.full),
        modules: modules.map(|m| module_row(m, &subject.id, &[])).collect(),
    }
}

fn course(course: &catalog::Course) -> Course {
    let plan = catalog().plan(course);
    let rows = |modules: Vec<_>| {
        modules
            .into_iter()
            .map(|m| module_row(m, &course.subject, &course.goals))
            .collect()
    };
    Course {
        id: course.id.clone(),
        about: markdown(&course.about.full),
        choices: choices(&plan, &[]),
        required: rows(plan.required),
        optional: rows(plan.optional),
    }
}

fn module(module: &catalog::Module) -> Module {
    let catalog = catalog();
    let entry = |entry: &catalog::Entry| match entry {
        catalog::Entry::Written(l) => Entry::Written(link(&l.title, &l.url), l.key.clone()),
        catalog::Entry::Planned(title) => Entry::Planned(title.clone()),
    };
    let helps = |(id, why): &(String, String)| (module_link(catalog.module(id)), why.clone());
    let needed_by =
        |c: &&catalog::Course| catalog.plan(c).required.iter().any(|m| m.id == module.id);
    Module {
        this: module_link(module),
        about: markdown(&module.about.full),
        lessons: module.lessons.iter().map(entry).collect(),
        needs: module_links(&module.needs),
        helps: module.helps.iter().map(helps).collect(),
        leads_to: catalog
            .leads_to(&module.id)
            .into_iter()
            .map(module_link)
            .collect(),
        courses: catalog
            .courses
            .values()
            .filter(needed_by)
            .map(|c| link(&c.title, &c.url))
            .collect(),
        choices: choices(&catalog.preparation(module), &module.helps),
    }
}
