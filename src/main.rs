mod catalog;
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
    components::{Route, Router, Routes},
    path,
};

#[component]
fn App() -> impl IntoView {
    provide_context(lesson::Beside(RwSignal::new(true)));
    provide_context(progress::Progress::load());
    view! {
        <Router>
            <Routes fallback=pages::NotFound>
                <Route path=path!("/") view=pages::Landing />
                <Route path=path!("/course/:course") view=pages::CoursePage />
                <Route path=path!("/subject/:subject") view=pages::SubjectPage />
                <Route path=path!("/subject/:subject/topic/:topic") view=pages::TopicPage />
                <Route path=path!("/module/:module") view=pages::ModulePage />
                <Route path=path!("/module/:module/lesson/:lesson") view=lesson::LessonPage />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    language::announce();
    mount_to_body(App);
}
