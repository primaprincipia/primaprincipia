//! What each page shows, and how it gets there.
//!
//! The server puts all pages together, see `assemble.rs`. The first page comes
//! with its content, and the browser loads others when the reader goes there. So
//! browsers only know what is on the pages that the reader has opened.

use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Pages that have been loaded, by path, for as long as the site is open.
static LOADED: Mutex<BTreeMap<String, &'static Page>> = Mutex::new(BTreeMap::new());

/// A page on its way to the reader, which is then kept in [`LOADED`].
#[derive(Clone, Copy)]
pub struct Loaded(pub &'static Page);

impl Loaded {
    /// If the browser has loaded it before. Never on the server.
    pub fn before(path: &str) -> Option<Self> {
        let loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        loaded.get(path).copied().map(Self)
    }
}

impl Serialize for Loaded {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Loaded {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let page = Page::deserialize(deserializer)?;
        let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        // Each page is leaked once at most, so that views can refer to it.
        let page = *loaded
            .entry(page.path.clone())
            .or_insert_with(|| Box::leak(Box::new(page)));
        Ok(Self(page))
    }
}

/// Why there is no page to show.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Problem {
    /// It doesn't exist.
    Missing,
    /// The server couldn't be reached, or is a different version.
    Failed,
}

/// Get a page by its path, which starts with the language.
#[cfg(feature = "ssr")]
pub async fn load(path: String) -> Result<Loaded, Problem> {
    crate::assemble::page(&path)
        .map(Loaded)
        .ok_or(Problem::Missing)
}

/// Ask the server for a page. Everything it depends on is in the path, because
/// the CDN ignores the rest of the address.
#[cfg(all(feature = "hydrate", not(feature = "ssr")))]
pub async fn load(path: String) -> Result<Loaded, Problem> {
    let request = async move {
        let url = format!("/content{path}");
        let response = gloo_net::http::Request::get(&url).send().await;
        match response.map_err(|_| Problem::Failed)? {
            r if r.ok() => r.json().await.map_err(|_| Problem::Failed),
            r if r.status() == 404 => Err(Problem::Missing),
            _ => Err(Problem::Failed),
        }
    };
    // Browsers have one thread, but resources don't know that.
    send_wrapper::SendWrapper::new(request).await
}

#[cfg(not(any(feature = "hydrate", feature = "ssr")))]
pub async fn load(_path: String) -> Result<Loaded, Problem> {
    Err(Problem::Failed)
}

/// Load a page that the reader will probably open next. If that fails, it is
/// loaded again when they do.
#[cfg(feature = "hydrate")]
pub fn load_early(path: String) {
    static ASKED: Mutex<std::collections::BTreeSet<String>> =
        Mutex::new(std::collections::BTreeSet::new());
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    if Loaded::before(&path).is_none() && asked.insert(path.clone()) {
        leptos::task::spawn_local(async move {
            let _ = load(path).await;
        });
    }
}

#[derive(Serialize, Deserialize)]
pub struct Page {
    pub path: String,
    /// The way to this page, which comes last. Empty for the front page.
    pub crumbs: Vec<Link>,
    pub body: Body,
}

#[derive(Serialize, Deserialize)]
pub enum Body {
    Landing(Landing),
    Subject(Subject),
    Topic(Topic),
    Course(Course),
    Module(Module),
    Concept(Concept),
    Lesson(LessonPage),
    Exam(ExamPage),
    Profile(PlanPage),
    Plan(PlanPage),
    Activity(PlanPage),
    // What these two show depends on the reader.
    Cards,
    Schedule,
    Enroll(EnrollPage),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Link {
    pub title: String,
    pub url: String,
}

/// What it takes to finish a module.
#[derive(Clone, Serialize, Deserialize)]
pub struct Outline {
    pub id: String,
    /// Keys of the lessons that can be read.
    pub lessons: Vec<String>,
    /// How many are still to be written.
    pub planned: usize,
    /// Key of the exam, if there is one. Then only that finishes the module.
    pub exam: Option<String>,
}

impl Outline {
    /// Keys of everything to do: the lessons, and then the exam.
    pub fn steps(&self) -> impl Iterator<Item = &String> {
        self.lessons.iter().chain(&self.exam)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ModuleLink {
    pub link: Link,
    pub outline: Outline,
}

/// A module in a list that describes each of them.
#[derive(Serialize, Deserialize)]
pub struct ModuleRow {
    pub module: ModuleLink,
    pub summary: String,
    /// Where it comes from, if that is another subject than the page's.
    pub subject: Option<String>,
    pub needs: Vec<ModuleLink>,
    /// Why to take it, if the course works without it.
    pub optional: Option<String>,
}

/// The page to enroll in a course or a module.
#[derive(Serialize, Deserialize)]
pub struct EnrollPage {
    /// Id of the course, or none for the last module of the list.
    pub course: Option<String>,
    pub title: String,
    /// Titles of the courses that it builds on.
    pub builds_on: Vec<String>,
    /// How many modules come from these. They are the first ones.
    pub earlier: usize,
    /// In the order in which to learn them.
    pub modules: Vec<Choice>,
}

/// A module that can be added to the plan together with something else.
#[derive(Serialize, Deserialize)]
pub struct Choice {
    pub module: ModuleLink,
    pub summary: String,
    /// How long all written lessons and the exam take.
    pub minutes: u32,
    /// Ids of what it needs itself.
    pub needs: Vec<String>,
    pub optional: bool,
    pub why: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct CourseRow {
    pub id: String,
    pub link: Link,
    pub summary: String,
    /// Where it comes from, if the page doesn't say so.
    pub subject: Option<String>,
    pub modules: Vec<Outline>,
}

#[derive(Serialize, Deserialize)]
pub struct Landing {
    pub subjects: Vec<SubjectCard>,
    pub featured: Vec<CourseRow>,
}

#[derive(Serialize, Deserialize)]
pub struct SubjectCard {
    pub link: Link,
    pub summary: String,
    pub courses: usize,
    pub modules: Vec<Outline>,
}

// All descriptions called `about` are HTML.

#[derive(Serialize, Deserialize)]
pub struct Subject {
    pub about: String,
    pub courses: Vec<CourseRow>,
    pub topics: Vec<TopicSection>,
}

#[derive(Serialize, Deserialize)]
pub struct TopicSection {
    pub link: Link,
    pub summary: String,
    pub modules: Vec<ModuleLink>,
}

#[derive(Serialize, Deserialize)]
pub struct Topic {
    pub about: String,
    pub modules: Vec<ModuleRow>,
}

/// Everything that can be in a plan, also for the
/// profile and the activity. The browser picks what the reader has.
#[derive(Serialize, Deserialize)]
pub struct PlanPage {
    /// With the ids of all modules, in the order in which to learn them, also of
    /// those that it needs from other courses.
    pub courses: Vec<(CourseRow, Vec<String>)>,
    /// With what [`Outline::steps`] leads to. Each after those that it needs.
    pub modules: Vec<(ModuleRow, Vec<Link>)>,
}

#[derive(Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub about: String,
    pub builds_on: Vec<Link>,
    /// What it needs from these.
    pub earlier: Vec<ModuleLink>,
    /// In the order in which to learn them.
    pub modules: Vec<ModuleRow>,
}

#[derive(Serialize, Deserialize)]
pub struct Module {
    pub this: ModuleLink,
    pub about: String,
    pub lessons: Vec<Entry>,
    /// With the minutes that it takes.
    pub exam: Option<(Link, u32)>,
    pub needs: Vec<ModuleLink>,
    /// Modules, and what they help with.
    pub helps: Vec<(ModuleLink, String)>,
    pub leads_to: Vec<ModuleLink>,
    /// Those that need it.
    pub courses: Vec<Link>,
    /// Everything that it needs or that helps, directly or not.
    pub preparation: Vec<Outline>,
}

#[derive(Serialize, Deserialize)]
pub struct Concept {
    pub about: String,
    /// The first paragraph of it, without links.
    pub short: String,
    /// Lessons that explain it, in the order in which to learn them. Those here and
    /// below come with the title of their module, and others without one.
    pub introduced: Vec<(Link, Option<String>)>,
    /// Whatever else links to it.
    pub mentions: Vec<(Link, Option<String>)>,
}

#[derive(Serialize, Deserialize)]
pub enum Entry {
    Written {
        link: Link,
        key: String,
        minutes: u32,
    },
    /// Title of a lesson that doesn't exist yet.
    Planned(String),
}

#[derive(Serialize, Deserialize)]
pub struct LessonPage {
    /// Counted from 1, out of all lessons of the module.
    pub position: usize,
    pub total: usize,
    pub module: Link,
    pub next: Option<Link>,
    pub lesson: Lesson,
}

#[derive(Serialize, Deserialize)]
pub struct ExamPage {
    /// Id of the module.
    pub id: String,
    pub module: Link,
    pub minutes: u32,
    pub lessons: Vec<Link>,
    /// Only has questions, more than an attempt needs.
    pub exam: Lesson,
}

/// Also an exam, which has no figures and passages.
#[derive(Serialize, Deserialize)]
pub struct Lesson {
    /// Identifies it in saved progress, such as `cs-base-shell/pipes`.
    pub key: String,
    /// The original if there is no translation.
    pub language: String,
    pub license: String,
    pub license_url: String,
    /// Name and link of the work this is adapted from, and what we changed.
    pub source: Option<(String, String, String)>,
    pub figures: Vec<Figure>,
    pub passages: Vec<Passage>,
    pub quiz: Vec<Question>,
    /// Questions that only appear in reviews. Browsers don't get them with the
    /// lesson, because it doesn't show them.
    #[serde(skip)]
    pub cards: Vec<Question>,
}

impl Lesson {
    /// Everything that readers review later, with the ids.
    pub fn all_cards(&self) -> impl Iterator<Item = (&str, &Question)> {
        let all = self.quiz.iter().chain(&self.cards);
        all.filter_map(|q| Some((q.card.as_deref()?, q)))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Question {
    pub text: String,
    pub answer: Answer,
    /// Exams have none, and neither do questions that are only for reviews.
    pub hint: String,
    pub why: String,
    /// Passage that explains it, or the lesson for a question of an exam.
    pub see: usize,
    /// Id for reviews, if it is one of the cards. It never changes, because the
    /// answers are saved with it. Only on the server.
    #[serde(skip)]
    pub card: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Answer {
    Text(String),
    Choice { options: Vec<String>, right: usize },
}

#[derive(Serialize, Deserialize)]
pub struct Figure {
    pub id: String,
    pub caption: String,
    pub kind: Kind,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Kind {
    Code(Language, Vec<String>),
    Table(String),
    Terminal(Vec<Command>),
    Widget(String),
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Language {
    C,
    Shell,
}

/// A command in a terminal, and the lines it prints.
#[derive(Clone, Serialize, Deserialize)]
pub struct Command {
    pub input: String,
    pub output: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Passage {
    pub html: String,
    /// Index into [`Lesson::figures`].
    pub figure: usize,
    pub state: State,
}

/// What a figure should show for a passage.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct State {
    /// Play from this step…
    pub from: usize,
    /// …to this one.
    pub to: usize,
    /// Highlighted lines of code, counted from 1.
    pub lines: Option<(usize, usize)>,
    /// Values to show below the code.
    pub watch: Vec<String>,
}
