//! The pages of the site. The server renders them, and the same code then takes
//! over in the browser.
//!
//! A page has to be the same for everyone, so that the CDN can keep it. Anything
//! that depends on the reader is added in the browser, from an `Effect`.

pub mod account;
pub mod content;
mod figures;
pub mod language;
mod lesson;
mod machine;
mod pages;
#[cfg(feature = "ssr")]
pub mod parse;
mod pipeline;
mod progress;
mod quiz;
mod vm;

use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Outlet, ParentRoute, Route, Router, Routes},
    path,
};

use language::language;

/// Files that lessons offer, as (`<module>/<file>`, contents).
#[cfg(feature = "ssr")]
pub static DOWNLOADS: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/downloads.rs"));

/// The document around the app, which only the server needs.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang=language().code>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link rel="preload" href="/fonts/manrope.woff2" r#as="font" type="font/woff2" crossorigin="" />
                <link rel="icon" href="/favicon.ico" sizes="32x32" />
                <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                <link rel="manifest" href="/site.webmanifest" />
                <HashedStylesheet options=options.clone() />
                <AutoReload options=options.clone() />
                <HydrationScripts options=options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(lesson::Beside(RwSignal::new(true)));
    let account = account::Account::new();
    provide_context(account);
    provide_context(progress::Progress::new(account));
    view! {
        <pages::Prototype />
        <Router>
            <Routes fallback=pages::NotFound>
                <ParentRoute path=StaticSegment(language().code) view=Outlet>
                    <Route path=path!("") view=pages::Landing />
                    <Route path=path!("/login") view=account::AccountPage />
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

/// Take over the page that the server has rendered.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
    // Tells our checks that the page reacts from now on.
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("data-ready", "");
    }
}
