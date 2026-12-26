mod lesson;
mod machine;
mod map;
mod pages;
mod player;
mod stage;

use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

#[component]
fn App() -> impl IntoView {
    // Lives above the router, so switching layouts keeps your place.
    provide_context(player::Player::new());
    view! {
        <Router>
            <Routes fallback=|| view! { <p>"Page not found. " <a href="/">"All modules"</a></p> }>
                <Route path=path!("/") view=map::ModuleMap />
                <Route path=path!("/pointers/split") view=pages::Split />
                <Route path=path!("/pointers/center") view=pages::Center />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
