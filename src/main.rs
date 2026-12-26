mod catalog;
mod content;
mod figures;
mod lesson;
mod machine;
mod overview;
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
    provide_context(overview::Selected(RwSignal::new("pointers")));
    provide_context(progress::Progress::load());
    view! {
        <Router>
            <Routes fallback=|| view! { <p>"Page not found. " <a href="/">"All modules"</a></p> }>
                <Route path=path!("/") view=overview::Overview />
                <Route path=path!("/lessons/:module/:lesson") view=lesson::LessonPage />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
