//! Whether the reader is logged in, the page to do that, and their settings.
//!
//! Pages are the same for everyone, so the browser asks the server once a page
//! is there. Until then, and if the server can't be reached, the header shows
//! nothing about it. The same goes for a site without any providers set up.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::{
    components::A,
    hooks::{use_location, use_query_map},
    location::Url,
    params::ParamsMap,
};
use serde::{Deserialize, Serialize};

use crate::{
    content::Link,
    language::{root, t, tf},
    pages::Bar,
    plan::Plan,
    profile::profile_page,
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
    /// Keys of finished lessons, and ids of modules that the reader skips.
    pub progress: BTreeSet<String>,
    /// In seconds since 1970. During a deployment, the previous server may
    /// answer, which doesn't have this.
    #[serde(default)]
    pub joined: i64,
    /// The same goes for this.
    #[serde(default)]
    pub plan: Plan,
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
    pub fn load(self) {
        leptos::task::spawn_local(async move {
            let status = match gloo_net::http::Request::get("/api/account").send().await {
                Ok(response) if response.ok() => response.json().await.unwrap_or_default(),
                _ => Status::default(),
            };
            self.0.set(Some(status));
        });
    }

    /// Whether the server says that this is possible, and the reader hasn't.
    pub fn can_log_in(self) -> bool {
        self.0.with(|status| {
            let status = status.as_ref();
            status.is_some_and(|s| s.me.is_none() && !s.providers.is_empty())
        })
    }

    pub fn is_logged_in(self) -> bool {
        self.0.with(|s| s.as_ref().is_some_and(|s| s.me.is_some()))
    }

    /// Whether the reader has finished something.
    pub fn has(self, key: &str) -> bool {
        self.0.with(|status| {
            let me = status.as_ref().and_then(|s| s.me.as_ref());
            me.is_some_and(|me| me.progress.contains(key))
        })
    }

    /// Something about the reader, if they are logged in.
    pub fn me<T>(self, look: impl Fn(&Me) -> T) -> Option<T> {
        self.0.with(|status| {
            let me = status.as_ref().and_then(|s| s.me.as_ref());
            me.map(look)
        })
    }

    /// Something about their plan, if they are logged in.
    pub fn plan<T>(self, look: impl Fn(&Plan) -> T) -> Option<T> {
        self.me(|me| look(&me.plan))
    }

    #[cfg(feature = "hydrate")]
    pub fn set_me(self, me: Me) {
        self.0.update(|status| {
            if let Some(status) = status {
                status.me = Some(me);
            }
        });
    }

    /// Shows what the server has saved.
    #[cfg(feature = "hydrate")]
    pub fn mark(self, key: String, done: bool) {
        self.0.update(|status| {
            if let Some(me) = status.as_mut().and_then(|s| s.me.as_mut()) {
                if done {
                    me.progress.insert(key);
                } else {
                    me.progress.remove(&key);
                }
            }
        });
    }

    /// Saves the language that the reader chose, unless they aren't logged in.
    /// They leave the page right after, so the browser sends this on its own.
    pub fn save_language(self, code: &str) {
        let someone = |status: &Option<Status>| status.as_ref().is_none_or(|s| s.me.is_some());
        if self.0.with_untracked(someone) {
            let url = format!("/api/account/language/{code}");
            let _ = window().navigator().send_beacon(&url);
        }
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

    fn delete(self, deletion: RwSignal<Deletion>) {
        deletion.set(Deletion::Running);
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            let request = gloo_net::http::Request::delete("/api/account");
            match request.send().await {
                Ok(response) if response.ok() => {
                    deletion.set(Deletion::Done);
                    self.load();
                }
                // Logged out in the meantime
                Ok(response) if response.status() == 401 => {
                    deletion.set(Deletion::No);
                    self.load();
                }
                _ => deletion.set(Deletion::Failed),
            }
        });
    }
}

/// Whether the reader has deleted their account.
#[derive(Clone, Copy, PartialEq)]
enum Deletion {
    No,
    Running,
    Failed,
    Done,
}

/// Path that starts logging in, and then leads back to `to`.
fn start(provider: &str, to: &str) -> String {
    format!("/api/login/{provider}?to={}", Url::escape(to))
}

/// The same, but adds the login to the account that one is logged in to.
fn connect(provider: &str, to: &str) -> String {
    format!("/api/login/{provider}?connect=1&to={}", Url::escape(to))
}

/// Path of the settings.
pub fn settings() -> String {
    format!("{}/profile/settings", root())
}

/// Path of the login page, which then leads back to `to`.
pub fn login_page(to: &str) -> String {
    format!("{}/login?to={}", root(), Url::escape(to))
}

/// In the header: a link to log in, or the name of the reader, which leads to
/// their profile.
#[component]
pub fn AccountLink() -> impl IntoView {
    let Account(status) = expect_context();
    let path = use_location().pathname;
    let page = format!("{}/login", root());
    move || {
        let status = status.get().filter(|s| !s.providers.is_empty())?;
        let (url, label) = match status.me {
            Some(me) => (profile_page(), me.name),
            None if path.get() == page => (page.clone(), t("Log in").to_owned()),
            None => (login_page(&path.get()), t("Log in").to_owned()),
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

/// The query of the address. Only read in the browser, since the CDN may keep
/// one page for all of them.
fn query() -> RwSignal<ParamsMap> {
    let query = RwSignal::new(ParamsMap::new());
    let current = use_query_map();
    Effect::new(move |_| query.set(current.get()));
    query
}

/// A page about the account, which only the browser can fill in.
#[component]
fn Page(
    title: &'static str,
    /// Whether it is below the profile.
    #[prop(optional)]
    in_profile: bool,
    children: Children,
) -> impl IntoView {
    let link = |title: &str, url| Link {
        title: title.to_owned(),
        url,
    };
    let mut crumbs = vec![link(title, String::new())];
    if in_profile {
        crumbs.insert(0, link(t("Your profile"), profile_page()));
    }
    view! {
        <Bar crumbs />
        <main class="sheet login">
            {children()}
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let account: Account = expect_context();
    let query = query();
    let body = move || {
        let status = account.0.get()?;
        let query = query.get();
        let to = query.get("to").unwrap_or_else(root);
        Some(match status.me {
            Some(me) => view! {
                <h1>{t("Log in")}</h1>
                <Problem query />
                <p>{tf("You are logged in as {}.", &[&me.name])}</p>
                <p><A href=profile_page()>{t("Go to your profile")}</A></p>
            }
            .into_any(),
            None => view! { <LoggedOut query to providers=status.providers /> }.into_any(),
        })
    };
    view! { <Page title=t("Log in")>{body}</Page> }
}

#[component]
pub fn SettingsPage() -> impl IntoView {
    let account: Account = expect_context();
    let query = query();
    let deletion = RwSignal::new(Deletion::No);
    // Changes only once, so that nothing else redraws the page.
    let deleted = Memo::new(move |_| deletion.get() == Deletion::Done);
    let body = move || {
        if deleted.get() {
            let gone = view! {
                <h1>{t("Your account is deleted")}</h1>
                <p role="status">{t("We have deleted your account and everything that belonged to it. All lessons still work without one.")}</p>
            };
            return Some(gone.into_any());
        }
        let status = account.0.get()?;
        let query = query.get();
        let providers = status.providers;
        Some(match status.me {
            Some(me) => view! { <LoggedIn account deletion me providers query /> }.into_any(),
            None => {
                let to = query.get("to").unwrap_or_else(settings);
                view! { <LoggedOut query to providers /> }.into_any()
            }
        })
    };
    view! { <Page title=t("Settings") in_profile=true>{body}</Page> }
}

#[component]
fn Problem(query: ParamsMap) -> impl IntoView {
    problem(&query).map(|text| view! { <p class="problem" role="alert">{text}</p> })
}

#[component]
fn LoggedOut(query: ParamsMap, to: String, providers: Vec<String>) -> impl IntoView {
    if providers.is_empty() {
        return view! {
            <h1>{t("Log in")}</h1>
            <p>{t("Logging in isn't possible at the moment.")}</p>
        }
        .into_any();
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
    view! {
        <h1>{t("Log in")}</h1>
        <Problem query />
        <p>{t("All lessons work without an account. With one, we save what you have finished, and you see it on all your devices.")}</p>
        <ul class="ways">
            {ways.into_iter().map(|(url, name)| view! {
                // Not a page of this app, so the browser has to load it.
                <li><a class="action" href=url rel="external">{tf("Continue with {}", &[&name])}</a></li>
            }).collect_view()}
        </ul>
        <p class="remark">{t("We store your name, your email address, which of these you use, your language and time zone, what you plan, and what you have finished and answered. Nothing is posted in your name.")}</p>
    }
    .into_any()
}

#[component]
fn LoggedIn(
    account: Account,
    deletion: RwSignal<Deletion>,
    me: Me,
    providers: Vec<String>,
    query: ParamsMap,
) -> impl IntoView {
    let missing = providers
        .into_iter()
        .filter(|p| !me.logins.contains(p))
        .map(|p| view! {
            <li><a href=connect(&p, &settings()) rel="external">{tf("Connect {}", &[&name(&p)])}</a></li>
        })
        .collect_view();
    let logins: Vec<_> = me.logins.iter().map(|l| name(l)).collect();
    view! {
        <h1>{t("Settings")}</h1>
        <Problem query />
        <h2>{t("Your account")}</h2>
        <dl>
            <dt>{t("Name")}</dt><dd>{me.name}</dd>
            {me.email.map(|email| view! { <dt>{t("Email address")}</dt><dd>{email}</dd> })}
            <dt>{t("You log in with")}</dt><dd>{logins.join(", ")}</dd>
        </dl>
        <ul class="ways">{missing}</ul>
        <button on:click=move |_| account.log_out()>{t("Log out")}</button>
        <p class="data">
            <a href="/api/account/data" download="prima-principia.json" rel="external">{t("Download your data")}</a>
            " "{t("Everything we store about you, as a JSON file.")}
        </p>
        // Has to be opened first, so that nobody deletes it with one click.
        <details>
            <summary>{t("Delete your account")}</summary>
            <p>{t("This deletes your name, your email address, your logins, your settings, your plan, and everything you have finished and answered. It can't be undone.")}</p>
            <button
                disabled=move || deletion.get() == Deletion::Running
                on:click=move |_| account.delete(deletion)
            >
                {t("Delete for good")}
            </button>
            {move || (deletion.get() == Deletion::Failed).then(|| view! {
                <p class="problem" role="alert">{t("Your account couldn't be deleted. Please try again.")}</p>
            })}
        </details>
    }
}
