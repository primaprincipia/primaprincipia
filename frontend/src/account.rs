//! Whether the reader is logged in, and the page to do that.
//!
//! Pages are the same for everyone, so the browser asks the server once a page
//! is there. Until then, and if the server can't be reached, the header shows
//! nothing about it. The same goes for a site without any providers set up.

use leptos::{either::Either, prelude::*};
use leptos_router::{
    components::A,
    hooks::{use_location, use_query_map},
    location::Url,
    params::ParamsMap,
};
use serde::{Deserialize, Serialize};

use crate::{
    language::{root, t, tf},
    pages::Bar,
};

/// Answer to `/api/account`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// Ids of the providers that one can log in with.
    pub providers: Vec<String>,
    pub me: Option<Me>,
}

/// What the reader sees about their own account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Me {
    pub name: String,
    pub email: Option<String>,
    /// Ids of the providers that are connected.
    pub logins: Vec<String>,
}

/// Name of a provider, which is the same in every language.
fn name(provider: &str) -> &'static str {
    match provider {
        "github" => "GitHub",
        "google" => "Google",
        _ => "?",
    }
}

#[derive(Clone, Copy)]
pub struct Account(RwSignal<Option<Status>>);

impl Account {
    pub fn new() -> Self {
        let account = Self(RwSignal::new(None));
        #[cfg(feature = "hydrate")]
        Effect::new(move |_| account.load());
        account
    }

    #[cfg(feature = "hydrate")]
    fn load(self) {
        leptos::task::spawn_local(async move {
            let status = match gloo_net::http::Request::get("/api/account").send().await {
                Ok(response) if response.ok() => response.json().await.unwrap_or_default(),
                _ => Status::default(),
            };
            self.0.set(Some(status));
        });
    }

    /// Asks the server again afterwards, so that the page shows what is true
    /// even if this has failed.
    fn log_out(self) {
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            let _ = gloo_net::http::Request::post("/api/logout").send().await;
            self.load();
        });
    }
}

/// Path that starts logging in, and then leads back to `to`.
fn start(provider: &str, to: &str) -> String {
    format!("/api/login/{provider}?to={}", Url::escape(to))
}

/// The same, but adds the login to the account that one is logged in to.
fn connect(provider: &str, to: &str) -> String {
    format!("/api/login/{provider}?connect=1&to={}", Url::escape(to))
}

/// In the header: a link to log in, or the name of the reader.
#[component]
pub fn AccountLink() -> impl IntoView {
    let Account(status) = expect_context();
    let path = use_location().pathname;
    let page = format!("{}/login", root());
    move || {
        let status = status.get().filter(|s| !s.providers.is_empty())?;
        let (url, label) = match status.me {
            Some(me) => (page.clone(), me.name),
            None if path.get() == page => (page.clone(), t("Log in").to_owned()),
            None => (
                format!("{page}?to={}", Url::escape(&path.get())),
                t("Log in").to_owned(),
            ),
        };
        Some(view! { <span class="account"><A href=url exact=true>{label}</A></span> })
    }
}

/// What went wrong, from the address that the server leads back to.
fn problem(query: &ParamsMap) -> Option<String> {
    let provider = name(&query.get("provider").unwrap_or_default());
    Some(match query.get("problem")?.as_str() {
        "cancelled" => t("You cancelled the login.").to_owned(),
        "exists" => tf(
            "You already have an account with {}. Log in with it to connect {}.",
            &[&name(&query.get("with").unwrap_or_default()), &provider],
        ),
        "taken" => tf(
            "This login with {} already belongs to a different account.",
            &[&provider],
        ),
        _ => t("Logging in didn't work. Please try again.").to_owned(),
    })
}

/// Logging in, or the account of someone who is.
#[component]
pub fn AccountPage() -> impl IntoView {
    let account: Account = expect_context();
    // Only read in the browser, since the CDN may keep one page for all of them.
    let query = RwSignal::new(ParamsMap::new());
    let current = use_query_map();
    Effect::new(move |_| query.set(current.get()));

    let body = move || {
        let status = account.0.get()?;
        let query = query.get();
        let problem =
            problem(&query).map(|text| view! { <p class="problem" role="alert">{text}</p> });
        let to = query.get("to").unwrap_or_else(root);
        Some(match status.me {
            Some(me) => {
                Either::Left(view! { <LoggedIn account me providers=status.providers problem /> })
            }
            None => {
                Either::Right(view! { <LoggedOut query to providers=status.providers problem /> })
            }
        })
    };
    view! {
        <Bar crumbs=vec![(t("Account"), String::new())] />
        <main class="sheet login">
            {body}
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

#[component]
fn LoggedOut(
    query: ParamsMap,
    to: String,
    providers: Vec<String>,
    problem: impl IntoView,
) -> impl IntoView {
    if providers.is_empty() {
        return Either::Left(view! {
            <h1>{t("Log in")}</h1>
            <p>{t("Logging in isn't possible at the moment.")}</p>
        });
    }
    // Someone who has to connect a login first gets only that one way.
    let first = query
        .get("with")
        .zip(query.get("provider"))
        .filter(|_| query.get("problem").as_deref() == Some("exists"));
    let ways = match first {
        Some((with, provider)) => vec![(start(&with, &connect(&provider, &to)), name(&with))],
        None => providers.iter().map(|p| (start(p, &to), name(p))).collect(),
    };
    Either::Right(view! {
        <h1>{t("Log in")}</h1>
        {problem}
        <p>{t("All lessons work without an account. Later, an account will keep your progress on all your devices.")}</p>
        <ul class="ways">
            {ways.into_iter().map(|(url, name)| view! {
                // Not a page of this app, so the browser has to load it.
                <li><a class="action" href=url rel="external">{tf("Continue with {}", &[&name])}</a></li>
            }).collect_view()}
        </ul>
        <p class="remark">{t("We store your name, your email address, and which of these you use. Nothing is posted in your name.")}</p>
    })
}

#[component]
fn LoggedIn(
    account: Account,
    me: Me,
    providers: Vec<String>,
    problem: impl IntoView,
) -> impl IntoView {
    let here = format!("{}/login", root());
    let missing = providers
        .into_iter()
        .filter(|p| !me.logins.contains(p))
        .map(|p| view! {
            <li><a href=connect(&p, &here) rel="external">{tf("Connect {}", &[&name(&p)])}</a></li>
        })
        .collect_view();
    let logins: Vec<_> = me.logins.iter().map(|l| name(l)).collect();
    view! {
        <h1>{t("Your account")}</h1>
        {problem}
        <dl>
            <dt>{t("Name")}</dt><dd>{me.name}</dd>
            {me.email.map(|email| view! { <dt>{t("Email address")}</dt><dd>{email}</dd> })}
            <dt>{t("You log in with")}</dt><dd>{logins.join(", ")}</dd>
        </dl>
        <ul class="ways">{missing}</ul>
        <button on:click=move |_| account.log_out()>{t("Log out")}</button>
    }
}
