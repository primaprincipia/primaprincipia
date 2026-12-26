mod content;
mod figures;
mod lesson;
mod machine;
mod map;
mod vm;

use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

#[component]
fn App() -> impl IntoView {
    provide_context(lesson::Beside(RwSignal::new(true)));
    view! {
        <Router>
            <Routes fallback=|| view! { <p>"Page not found. " <a href="/">"All modules"</a></p> }>
                <Route path=path!("/") view=map::ModuleMap />
                <Route path=path!("/lessons/:id") view=lesson::LessonPage />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
