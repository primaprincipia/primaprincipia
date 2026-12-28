mod content;
mod figures;
mod language;
mod lesson;
mod machine;
mod pages;
mod pipeline;
mod progress;
mod quiz;
mod vm;

use leptos::prelude::*;
use leptos_router::{
    StaticSegment,
    components::{Outlet, ParentRoute, Route, Router, Routes},
    path,
};

use language::LANGUAGE;

#[component]
fn App() -> impl IntoView {
    provide_context(lesson::Beside(RwSignal::new(true)));
    provide_context(progress::Progress::load());
    view! {
        <Router>
            <Routes fallback=pages::NotFound>
                <ParentRoute path=StaticSegment(LANGUAGE.code) view=Outlet>
                    <Route path=path!("") view=pages::Landing />
                    <Route path=path!("/module/:module") view=pages::Permalink />
                    <Route path=path!("/module/:module/:lesson") view=pages::Permalink />
                    <Route path=path!("/:subject") view=pages::SubjectPage />
                    <Route path=path!("/:subject/courses/:course") view=pages::CoursePage />
                    <Route path=path!("/:subject/:topic") view=pages::TopicPage />
                    <Route path=path!("/:subject/:topic/:module") view=pages::ModulePage />
                    <Route path=path!("/:subject/:topic/:module/:lesson") view=lesson::LessonPage />
                </ParentRoute>
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    language::enter();
    language::announce();
    mount_to_body(App);
}
