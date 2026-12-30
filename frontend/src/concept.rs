//! Concepts: their pages, and the box that explains one beside a link to it.

use leptos::prelude::*;
use leptos_router::components::A;
#[cfg(feature = "hydrate")]
use leptos_router::hooks::use_location;

#[cfg(feature = "hydrate")]
use crate::content::{Body, Loaded};
use crate::{
    content::{Concept, Link, Page},
    language::t,
    pages::Bar,
};

/// Id of the box. While it is open, the link says that this describes it.
const BOX: &str = "concept-box";

#[component]
pub fn ConceptView(page: &'static Page, concept: &'static Concept) -> impl IntoView {
    // A link, and the module that it belongs to if it is a lesson
    let list = |links: &'static [(Link, Option<String>)]| {
        let item = |(link, module): &'static (Link, Option<String>)| {
            view! {
                <li>
                    <A href=link.url.as_str()>{link.title.as_str()}</A>
                    <span class="state">{module.as_deref()}</span>
                </li>
            }
        };
        view! { <ul>{links.iter().map(item).collect_view()}</ul> }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet concept">
            <h1>{page.title()}</h1>
            <div class="text" inner_html=concept.about.as_str()></div>
            <h2>{t("Explained in")}</h2>
            {if concept.introduced.is_empty() {
                view! { <p class="state">{t("There is no lesson about this yet.")}</p> }.into_any()
            } else {
                list(&concept.introduced).into_any()
            }}
            {(!concept.mentions.is_empty()).then(|| view! {
                <h2>{t("Mentioned in")}</h2>
                {list(&concept.mentions)}
            })}
        </main>
    }
}

/// Where the box is, and what it shows.
#[derive(Clone, Copy)]
struct Shown {
    page: &'static Page,
    concept: &'static Concept,
    /// Within the document, so that it scrolls with the text.
    left: f64,
    top: f64,
    /// Whether it ends there, because there is no space below the link.
    above: bool,
}

/// Shows the short version of a concept when the pointer rests on a link to it, or
/// the keyboard reaches one. On touch screens, the link only leads to its page.
#[component]
pub fn ConceptBox() -> impl IntoView {
    let shown = RwSignal::new(None::<Shown>);
    #[cfg(feature = "hydrate")]
    listen(shown);
    move || {
        shown.get().map(|s| {
            view! {
                <div
                    id=BOX class=BOX class:above=s.above role="tooltip"
                    style=format!("--left: {}px; --top: {}px", s.left, s.top)
                >
                    // The link itself leads to the same page, so the keyboard skips this one.
                    <a href=s.page.path.as_str() tabindex="-1">
                        <b>{s.page.title()}</b>
                        <span inner_html=s.concept.short.as_str()></span>
                    </a>
                </div>
            }
        })
    }
}

#[cfg(feature = "hydrate")]
fn listen(shown: RwSignal<Option<Shown>>) {
    use std::time::Duration;

    use leptos::{ev, leptos_dom::helpers::TimeoutHandle, task::spawn_local, wasm_bindgen::JsCast};
    use web_sys::{Element, Event};

    use crate::content::load;

    const LINK: &str = "a[href*='/concepts/']";
    /// How long the pointer has to rest on a link, so that the box doesn't open
    /// for everything on its way.
    const OPEN: Duration = Duration::from_millis(300);
    /// How long the pointer can be elsewhere, such as on its way to the box.
    const CLOSE: Duration = Duration::from_millis(200);

    // The path of the concept that the box shows, or will show in a moment
    let wanted = StoredValue::new(None::<String>);
    // Opens the box, or closes it once it is open
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    let is_open = move || shown.with_untracked(Option::is_some);

    let hide = move || {
        stop();
        wanted.set_value(None);
        if is_open() {
            shown.set(None);
            let selector = format!("[aria-describedby={BOX}]");
            if let Ok(Some(link)) = document().query_selector(&selector) {
                let _ = link.remove_attribute("aria-describedby");
            }
        }
    };
    let open = move |link: Element, path: String| {
        spawn_local(async move {
            let page = match Loaded::before(&path) {
                Some(page) => Some(page),
                None => load(path.clone()).await.ok(),
            };
            // The reader may have moved on in the meantime.
            let wanted = wanted.with_value(|w| w.as_ref() == Some(&path)) && link.is_connected();
            if let Some(Loaded(page)) = page
                && let Body::Concept(concept) = &page.body
                && wanted
            {
                shown.set(Some(Shown::beside(&link, page, concept)));
                let _ = link.set_attribute("aria-describedby", BOX);
            }
        });
    };
    let show = move |link: Element, after: Duration| {
        let Some(path) = link.get_attribute("href") else {
            return;
        };
        if wanted.with_value(|w| w.as_ref() == Some(&path)) {
            if is_open() {
                stop();
            }
            return;
        }
        hide();
        wanted.set_value(Some(path.clone()));
        let handle = set_timeout_with_handle(move || open(link, path), after);
        timer.set_value(handle.ok());
    };
    let reached = |event: &Event, selector: &str| {
        let element = event.target()?.dyn_into::<Element>().ok()?;
        element.closest(selector).ok()?
    };
    let on_box = move |event: &Event| reached(event, &format!("#{BOX}")).is_some();

    let location = use_location();
    Effect::new(move |_| {
        location.pathname.track();
        hide();
    });
    Effect::new(move |_| {
        window_event_listener(ev::pointerover, move |e| {
            if e.pointer_type() == "touch" {
                return;
            }
            if on_box(&e) {
                stop();
            } else if let Some(link) = reached(&e, LINK) {
                show(link, OPEN);
            } else if !is_open() {
                hide();
            } else if timer.with_value(Option::is_none) {
                timer.set_value(set_timeout_with_handle(hide, CLOSE).ok());
            }
        });
        window_event_listener(ev::focusin, move |e| match reached(&e, LINK) {
            // A click on the box moves the focus there.
            _ if on_box(&e) => {}
            Some(link) if link.matches(":focus-visible").unwrap_or(false) => {
                show(link, Duration::ZERO);
            }
            _ => hide(),
        });
        window_event_listener(ev::keydown, move |e| {
            if e.key() == "Escape" {
                hide();
            }
        });
    });
}

#[cfg(feature = "hydrate")]
impl Shown {
    fn beside(link: &web_sys::Element, page: &'static Page, concept: &'static Concept) -> Self {
        /// About as much space as a box needs.
        const HEIGHT: f64 = 240.0;
        let link = link.get_bounding_client_rect();
        let height = window().inner_height().ok().and_then(|h| h.as_f64());
        let above = link.bottom() + HEIGHT > height.unwrap_or(800.0) && link.top() > HEIGHT;
        let edge = if above { link.top() } else { link.bottom() };
        Self {
            page,
            concept,
            left: link.left() + window().scroll_x().unwrap_or(0.0),
            top: edge + window().scroll_y().unwrap_or(0.0),
            above,
        }
    }
}
