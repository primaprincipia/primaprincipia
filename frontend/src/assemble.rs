//! Puts together what each page shows, which only the server does.

use std::{collections::BTreeMap, sync::LazyLock};

use common::catalog::{self, Catalog, Mention, Preparation};

use crate::{
    activity::activity_page,
    cards::cards_page,
    content::{
        Body, Choice, Concept, Course, CourseRow, EnrollPage, Entry, ExamPage, Landing, LessonPage,
        Link, Module, ModuleLink, ModuleRow, Outline, Page, PlanPage, Question, Subject,
        SubjectCard, Topic, TopicSection,
    },
    language::{language, root, t},
    parse::{self, markdown, without_links},
    plan::{Unneeded, enroll_in, plan_page},
    profile::profile_page,
    schedule::schedule_page,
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
        Some(name) => {
            let mut all = module.written().chain(&module.exam);
            all.find(|l| l.id == name).map(|l| l.url.clone())
        }
    }
}

/// What a page shows, if there is one at this path. It has to be in the language
/// of the request.
pub fn page(path: &str) -> Option<&'static Page> {
    language().pages.get_or_init(all).get(path)
}

/// A card, and the lesson that it belongs to.
pub struct Card {
    pub id: &'static str,
    /// Key of the lesson.
    pub lesson: &'static str,
    pub link: Link,
    pub question: &'static Question,
}

/// All cards in the language of the request, in the order of the lessons.
pub fn cards() -> Vec<Card> {
    let lessons = catalog().modules.values().flat_map(|m| m.written());
    let cards = lessons.flat_map(|l| {
        let Some(Body::Lesson(this)) = page(&l.url).map(|p| &p.body) else {
            unreachable!("every written lesson has a page");
        };
        this.lesson.all_cards().map(|(id, question)| Card {
            id,
            lesson: &l.key,
            link: link(&l.title, &l.url),
            question,
        })
    });
    cards.collect()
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
    let profile = link(t("Your profile"), &profile_page());
    add(vec![profile.clone()], Body::Profile(plan()));
    let crumbs = vec![profile.clone(), link(t("Your plan"), &plan_page())];
    add(crumbs, Body::Plan(plan()));
    let crumbs = vec![profile.clone(), link(t("Your activity"), &activity_page())];
    add(crumbs, Body::Activity(plan()));
    let crumbs = vec![profile.clone(), link(t("Your schedule"), &schedule_page())];
    add(crumbs, Body::Schedule);
    let crumbs = vec![profile, link(t("Your cards"), &cards_page())];
    add(crumbs, Body::Cards);
    for s in &catalog.subjects {
        let home = link(&s.title, &s.url);
        add(vec![home.clone()], Body::Subject(subject(s)));
        for t in &s.topics {
            let crumbs = vec![home.clone(), link(&t.title, &t.url)];
            add(crumbs, Body::Topic(topic(s, t)));
        }
        for c in courses(s) {
            let crumbs = vec![home.clone(), link(&c.title, &c.url)];
            add(crumbs.clone(), Body::Course(course(c)));
            let mut crumbs = crumbs;
            crumbs.push(link(t("Enroll"), &enroll_in("course", &c.id)));
            add(crumbs, Body::Enroll(enroll_in_course(c)));
        }
        for c in catalog.concepts.values().filter(|c| c.subject == s.id) {
            let crumbs = vec![home.clone(), link(&c.title, &c.url)];
            add(crumbs, Body::Concept(concept(c)));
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
        crumbs.push(link(t("Enroll"), &enroll_in("module", &m.id)));
        add(crumbs.clone(), Body::Enroll(enroll_in_module(m)));
        for (i, entry) in m.lessons.iter().enumerate() {
            let catalog::Entry::Written(l) = entry else {
                continue;
            };
            crumbs.truncate(3);
            crumbs.push(link(&l.title, &l.url));
            let next = m.written().skip_while(|o| o.id != l.id).nth(1);
            let next = next.or(m.exam.as_ref());
            let body = LessonPage {
                position: i + 1,
                total: m.lessons.len(),
                module: link(&m.title, &m.url),
                next: next.map(|l| link(&l.title, &l.url)),
                lesson: parse::lesson(m, l),
            };
            add(crumbs.clone(), Body::Lesson(body));
        }
        if let Some(exam) = &m.exam {
            crumbs.truncate(3);
            crumbs.push(link(&exam.title, &exam.url));
            let body = ExamPage {
                id: m.id.clone(),
                module: link(&m.title, &m.url),
                minutes: exam.minutes,
                lessons: m.written().map(|l| link(&l.title, &l.url)).collect(),
                exam: parse::lesson(m, exam),
            };
            add(crumbs, Body::Exam(body));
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
        exam: module.exam.as_ref().map(|e| e.key.clone()),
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
fn module_row(module: &catalog::Module, within: &str) -> ModuleRow {
    let subject = catalog().home(module).0;
    ModuleRow {
        module: module_link(module),
        summary: module.about.summary.clone(),
        subject: (subject.id != within).then(|| subject.title.clone()),
        needs: module_links(&module.needs),
        optional: None,
    }
}

fn choice(module: &catalog::Module, optional: bool, why: Option<&String>) -> Choice {
    Choice {
        module: module_link(module),
        summary: module.about.summary.clone(),
        minutes: module
            .written()
            .chain(&module.exam)
            .map(|l| l.minutes)
            .sum(),
        needs: module.needs.clone(),
        optional,
        why: why.cloned(),
    }
}

fn enroll_in_course(course: &catalog::Course) -> EnrollPage {
    let earlier = catalog().earlier(course);
    let count = earlier.len();
    let earlier = earlier
        .into_iter()
        .map(|e| choice(e.module, e.optional, None));
    let modules = course.modules.iter().map(|m| {
        let why = m.optional.as_ref();
        choice(catalog().module(&m.id), why.is_some(), why)
    });
    EnrollPage {
        course: Some(course.id.clone()),
        title: course.title.clone(),
        builds_on: builds_on(course).map(|c| c.title.clone()).collect(),
        earlier: count,
        modules: earlier.chain(modules).collect(),
    }
}

fn enroll_in_module(module: &catalog::Module) -> EnrollPage {
    let Preparation { required, optional } = catalog().preparation(module);
    let why = |m: &catalog::Module| {
        let found = module.helps.iter().find(|(id, _)| *id == m.id);
        found.map(|(_, why)| why)
    };
    let required = required.into_iter().map(|m| choice(m, false, None));
    let optional = optional.into_iter().map(|m| choice(m, true, why(m)));
    let this = choice(module, false, None);
    EnrollPage {
        course: None,
        title: module.title.clone(),
        builds_on: Vec::new(),
        earlier: 0,
        modules: required.chain(optional).chain([this]).collect(),
    }
}

/// The courses of a subject, in its order.
fn courses(subject: &catalog::Subject) -> impl Iterator<Item = &'static catalog::Course> {
    subject.courses.iter().map(|id| &catalog().courses[id])
}

/// Those that a course names itself.
fn builds_on(course: &catalog::Course) -> impl Iterator<Item = &'static catalog::Course> {
    course.builds_on.iter().map(|id| &catalog().courses[id])
}

fn course_row(course: &catalog::Course, subject: Option<&catalog::Subject>) -> CourseRow {
    CourseRow {
        id: course.id.clone(),
        link: link(&course.title, &course.url),
        summary: course.about.summary.clone(),
        subject: subject.map(|s| s.title.clone()),
        modules: course
            .required()
            .map(|id| outline(catalog().module(id)))
            .collect(),
    }
}

fn plan() -> PlanPage {
    let subjects = &catalog().subjects;
    let course = |c: &catalog::Course, s| {
        let earlier = catalog().earlier(c).into_iter().map(|e| &e.module.id);
        let order = earlier.chain(c.modules.iter().map(|m| &m.id)).cloned();
        (course_row(c, Some(s)), order.collect())
    };
    let courses = subjects
        .iter()
        .flat_map(|s| courses(s).map(move |c| course(c, s)));
    PlanPage {
        courses: courses.collect(),
        modules: catalog()
            .in_order()
            .into_iter()
            .map(|m| {
                let steps = m.written().chain(&m.exam);
                let steps = steps.map(|l| link(&l.title, &l.url));
                (module_row(m, ""), steps.collect())
            })
            .collect(),
    }
}

/// What the reader can also remove when they unenroll from something.
pub fn unneeded(ids: &[&str]) -> Vec<Unneeded> {
    let modules = ids.iter().map(|id| {
        let mut needs = catalog().foundations(id);
        needs.retain(|n| ids.contains(n));
        Unneeded {
            module: module_link(catalog().module(id)),
            needs: needs.into_iter().map(str::to_owned).collect(),
        }
    });
    modules.collect()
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
        modules: modules.map(|m| module_row(m, &subject.id)).collect(),
    }
}

fn course(course: &catalog::Course) -> Course {
    let row = |m: &catalog::CourseModule| ModuleRow {
        optional: m.optional.clone(),
        ..module_row(catalog().module(&m.id), &course.subject)
    };
    let earlier = catalog().earlier(course).into_iter();
    let earlier = earlier.filter(|e| !e.optional);
    Course {
        id: course.id.clone(),
        about: markdown(&course.about.full),
        builds_on: builds_on(course).map(|c| link(&c.title, &c.url)).collect(),
        earlier: earlier.map(|e| module_link(e.module)).collect(),
        modules: course.modules.iter().map(row).collect(),
    }
}

fn concept(concept: &catalog::Concept) -> Concept {
    let catalog = catalog();
    let short = concept.about.full.split("\n\n").next();
    let introduced = catalog.introducing(&concept.id);
    let lesson = |(m, l): &(&catalog::Module, &catalog::Written)| {
        (link(&l.title, &l.url), Some(m.title.clone()))
    };
    let is_introduced = |key: &str| introduced.iter().any(|(_, l)| l.key == key);

    // Lessons and modules in the order in which to learn them, and then the rest.
    let mentioned = |mention| concept.mentions.contains(&mention);
    let mut mentions = Vec::new();
    for m in catalog.in_order() {
        if mentioned(Mention::Module(m.id.clone())) {
            mentions.push((link(&m.title, &m.url), None));
        }
        let lessons = m.written().filter(|l| {
            let (module, lesson) = (m.id.clone(), l.id.clone());
            mentioned(Mention::Lesson { module, lesson }) && !is_introduced(&l.key)
        });
        mentions.extend(lessons.map(|l| lesson(&(m, l))));
        if let Some(exam) = &m.exam
            && mentioned(Mention::Exam(m.id.clone()))
        {
            mentions.push(lesson(&(m, exam)));
        }
    }
    let others = concept.mentions.iter().filter_map(|mention| {
        let subject = |id: &str| catalog.subjects.iter().find(|s| s.id == id);
        let (title, url) = match mention {
            Mention::Module(_) | Mention::Lesson { .. } | Mention::Exam(_) => return None,
            Mention::Subject(id) => subject(id).map(|s| (&s.title, &s.url)),
            Mention::Topic { subject: id, topic } => {
                let mut topics = subject(id)?.topics.iter();
                topics.find(|t| t.id == *topic).map(|t| (&t.title, &t.url))
            }
            Mention::Course(id) => catalog.courses.get(id).map(|c| (&c.title, &c.url)),
            Mention::Concept(id) => catalog.concepts.get(id).map(|c| (&c.title, &c.url)),
        }?;
        Some((link(title, url), None))
    });
    mentions.extend(others);
    Concept {
        about: markdown(&concept.about.full),
        short: without_links(&markdown(short.unwrap_or_default())),
        introduced: introduced.iter().map(lesson).collect(),
        mentions,
    }
}

fn module(module: &catalog::Module) -> Module {
    let catalog = catalog();
    let entry = |entry: &catalog::Entry| match entry {
        catalog::Entry::Written(l) => Entry::Written {
            link: link(&l.title, &l.url),
            key: l.key.clone(),
            minutes: l.minutes,
        },
        catalog::Entry::Planned(title) => Entry::Planned(title.clone()),
    };
    let helps = |(id, why): &(String, String)| (module_link(catalog.module(id)), why.clone());
    let Preparation { required, optional } = catalog.preparation(module);
    let needed_by = |c: &&catalog::Course| c.required().any(|id| id == module.id);
    Module {
        this: module_link(module),
        about: markdown(&module.about.full),
        lessons: module.lessons.iter().map(entry).collect(),
        exam: module
            .exam
            .as_ref()
            .map(|e| (link(&e.title, &e.url), e.minutes)),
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
        preparation: required.into_iter().chain(optional).map(outline).collect(),
    }
}
