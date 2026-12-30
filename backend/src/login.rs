//! Logging in with GitHub or Google (OAuth), out again, and deleting the account.
//!
//! `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` switch on GitHub, and the same
//! for `GOOGLE_…`. Without them, or without a database, the site doesn't offer
//! to log in. `SITE_URL` is where readers find the site, because the providers
//! lead back there. Each has to know the address
//! `<SITE_URL>/api/login/<provider>/callback`.

use std::{fmt, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD as BASE64};
use frontend::{
    account::Status,
    language::{self, Language},
};
use reqwest::{Client, Url};
use serde::{Deserialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use tower_http::timeout::TimeoutLayer;

use crate::{
    accounts::{self, Entry, Identity},
    activity, cards,
    database::{self, Database},
    plan, progress, schedule,
    site::preferred,
};

/// Says who is logged in, with a random token.
const SESSION: &str = "session";
/// Remembers what a login was started with, until the provider leads back.
const STARTED: &str = "login";
const STARTED_PATH: &str = "/api/login";
const STARTED_MINUTES: i64 = 10;
/// How long a browser remembers the language, the same as in the header.
const LANGUAGE_SECONDS: i64 = 365 * 24 * 60 * 60;

/// The providers want to know who asks.
const AGENT: &str = "primaprincipia";

pub struct Provider {
    id: &'static str,
    client: String,
    secret: String,
    scope: &'static str,
    /// Page where people agree to log in
    authorize: String,
    /// Exchanges the code from there for a token
    token: String,
    /// Says who the token belongs to
    user: String,
}

impl Provider {
    fn github(client: String, secret: String) -> Self {
        Self {
            id: "github",
            client,
            secret,
            scope: "user:email",
            authorize: "https://github.com/login/oauth/authorize".to_owned(),
            token: "https://github.com/login/oauth/access_token".to_owned(),
            user: "https://api.github.com/user".to_owned(),
        }
    }

    fn google(client: String, secret: String) -> Self {
        Self {
            id: "google",
            client,
            secret,
            scope: "openid email profile",
            authorize: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token: "https://oauth2.googleapis.com/token".to_owned(),
            user: "https://openidconnect.googleapis.com/v1/userinfo".to_owned(),
        }
    }

    /// Replaces the real provider with one that our checks run.
    fn at(mut self, server: &str) -> Self {
        self.authorize = format!("{server}/{}/authorize", self.id);
        self.token = format!("{server}/{}/token", self.id);
        self.user = format!("{server}/{}/user", self.id);
        self
    }
}

#[derive(Clone)]
pub struct Logins(Arc<Inner>);

struct Inner {
    database: Option<Database>,
    providers: Vec<Provider>,
    /// Without a slash at the end
    site: String,
    http: Client,
}

impl Logins {
    /// `local` is where the site is without a `SITE_URL`.
    pub fn from_environment(database: Option<Database>, local: String) -> Self {
        let setting = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let both = |name| {
            let client = setting(&format!("{name}_CLIENT_ID"))?;
            Some((client, setting(&format!("{name}_CLIENT_SECRET"))?))
        };
        let mut providers: Vec<_> = [
            both("GITHUB").map(|(client, secret)| Provider::github(client, secret)),
            both("GOOGLE").map(|(client, secret)| Provider::google(client, secret)),
        ]
        .into_iter()
        .flatten()
        .collect();
        if let Some(server) = setting("LOGIN_TEST_SERVER") {
            tracing::warn!("logins are checked by {server}, never use this in production");
            providers = providers.into_iter().map(|p| p.at(&server)).collect();
        }
        Self::new(database, providers, setting("SITE_URL").unwrap_or(local))
    }

    pub fn new(database: Option<Database>, providers: Vec<Provider>, site: String) -> Self {
        let http = Client::builder()
            .user_agent(AGENT)
            .timeout(Duration::from_secs(5))
            .build()
            .expect("an HTTP client");
        Self(Arc::new(Inner {
            // Nobody could be remembered without one.
            providers: database.as_ref().map(|_| providers).unwrap_or_default(),
            database,
            site: site.trim_end_matches('/').to_owned(),
            http,
        }))
    }

    pub fn routes(self) -> Router {
        // Also stops waiting for a database that doesn't answer.
        let timeout =
            TimeoutLayer::with_status_code(StatusCode::GATEWAY_TIMEOUT, Duration::from_secs(20));
        Router::new()
            .route("/api/account", get(account).delete(delete))
            .route("/api/account/data", get(data))
            .route("/api/account/language/{code}", post(choose))
            .route("/api/login/{provider}", get(start))
            .route("/api/login/{provider}/callback", get(callback))
            .route("/api/logout", post(logout))
            .merge(activity::routes())
            .merge(cards::routes())
            .merge(progress::routes())
            .merge(plan::routes())
            .merge(schedule::routes())
            .layer(timeout)
            .with_state(self)
    }

    fn provider(&self, id: &str) -> Option<&Provider> {
        self.0.providers.iter().find(|p| p.id == id)
    }

    fn callback(&self, provider: &Provider) -> String {
        format!("{}{STARTED_PATH}/{}/callback", self.0.site, provider.id)
    }

    async fn connect(&self) -> Result<libsql::Connection, Error> {
        let database = self.0.database.as_ref().ok_or(Error::NoDatabase)?;
        Ok(database.connect().await?)
    }

    /// The account that the reader is logged in to. Nothing is looked up for all
    /// those who aren't.
    pub async fn reader(
        &self,
        jar: &CookieJar,
    ) -> Result<Option<(libsql::Connection, i64)>, Error> {
        let Some(session) = jar.get(SESSION).filter(|_| !self.0.providers.is_empty()) else {
            return Ok(None);
        };
        let connection = self.connect().await?;
        let user = accounts::user(&connection, session.value()).await?;
        Ok(user.map(|user| (connection, user)))
    }

    /// A cookie that scripts can't read, and that other sites can't send along
    /// with a form.
    fn cookie(
        &self,
        name: &'static str,
        value: String,
        path: &'static str,
        seconds: i64,
    ) -> Cookie<'static> {
        Cookie::build((name, value))
            .path(path)
            .http_only(true)
            .same_site(SameSite::Lax)
            // Not during development, where there is no encryption.
            .secure(self.0.site.starts_with("https://"))
            .max_age(time::Duration::seconds(seconds))
            .build()
    }
}

#[derive(Debug)]
pub enum Error {
    NoDatabase,
    Database(database::Error),
    /// The provider didn't answer as expected.
    Provider(reqwest::Error),
    /// The answer doesn't belong to a login that was started in this browser.
    /// This happens if it took too long, or if someone wants to trick a reader
    /// into using a foreign account.
    NotStarted,
    /// The provider refused, with its reason.
    Refused(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoDatabase => write!(f, "there is no database"),
            Self::Database(error) => error.fmt(f),
            Self::Provider(error) => write!(f, "{error:?}"),
            Self::NotStarted => write!(f, "not started in this browser, or too long ago"),
            Self::Refused(reason) => write!(f, "refused: {reason:?}"),
        }
    }
}

impl From<database::Error> for Error {
    fn from(error: database::Error) -> Self {
        Self::Database(error)
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        // Its address could contain a secret.
        Self::Provider(error.without_url())
    }
}

fn random() -> String {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("random numbers");
    BASE64.encode(bytes)
}

/// What a login was started with. The browser keeps this in a cookie.
struct Started {
    /// Comes back from the provider, and has to be the same.
    state: String,
    /// Proves to the provider that we are the ones who started (PKCE).
    verifier: String,
    /// Add the login to the account that the reader is logged in to.
    connect: bool,
    /// Where the reader wants to go afterwards
    to: String,
}

impl Started {
    fn write(&self) -> String {
        let connect = if self.connect { "connect" } else { "" };
        format!("{}.{}.{connect}.{}", self.state, self.verifier, self.to)
    }

    fn read(cookie: &str) -> Option<Self> {
        let mut parts = cookie.splitn(4, '.').map(str::to_owned);
        Some(Self {
            state: parts.next()?,
            verifier: parts.next()?,
            connect: parts.next()? == "connect",
            to: parts.next()?,
        })
    }
}

/// Only paths on this site, or else a link to us could lead anywhere. Browsers
/// read `//` and `/\` as the start of another site's address.
fn safe(to: Option<String>) -> Option<String> {
    let to = to?;
    let harmless = |c: char| c.is_ascii_graphic() && !matches!(c, '\\' | ';' | ',' | '"');
    let ours = to.starts_with('/') && !to.starts_with("//");
    (ours && to.len() < 1000 && to.chars().all(harmless)).then_some(to)
}

#[derive(Deserialize)]
struct Start {
    to: Option<String>,
    connect: Option<String>,
}

/// Leads to the provider.
async fn start(
    State(logins): State<Logins>,
    Path(provider): Path<String>,
    Query(query): Query<Start>,
    jar: CookieJar,
) -> Response {
    let Some(provider) = logins.provider(&provider) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let started = Started {
        state: random(),
        verifier: random(),
        connect: query.connect.is_some(),
        to: safe(query.to).unwrap_or_else(|| "/".to_owned()),
    };
    let challenge = BASE64.encode(Sha256::digest(&started.verifier));
    let url = Url::parse_with_params(
        &provider.authorize,
        [
            ("client_id", provider.client.as_str()),
            ("redirect_uri", &logins.callback(provider)),
            ("response_type", "code"),
            ("scope", provider.scope),
            ("state", &started.state),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
        ],
    )
    .expect("a valid address");
    let seconds = STARTED_MINUTES * 60;
    let cookie = logins.cookie(STARTED, started.write(), STARTED_PATH, seconds);
    (jar.add(cookie), Redirect::to(url.as_str())).into_response()
}

#[derive(Deserialize)]
struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Where the provider leads back to. Logs the reader in, or explains why not on
/// the page where they started: the login page, or the settings to connect.
async fn callback(
    State(logins): State<Logins>,
    Path(provider): Path<String>,
    Query(query): Query<Callback>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Response {
    let Some(provider) = logins.provider(&provider) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let started = jar.get(STARTED).and_then(|c| Started::read(c.value()));
    let to = started.as_ref().map_or("/", |s| &s.to).to_owned();
    let connect = started.as_ref().is_some_and(|s| s.connect);
    let page = if connect { "profile/settings" } else { "login" };
    let session = jar.get(SESSION).map(|c| c.value().to_owned());
    let chosen = jar
        .get(language::COOKIE)
        .and_then(|c| language::find(c.value()));
    let jar = jar.remove(Cookie::build(STARTED).path(STARTED_PATH));

    let problem = match log_in(&logins, provider, started, query, session, chosen).await {
        Ok(Entered::Yes { token, language }) => {
            let jar = jar.add(logins.cookie(SESSION, token, "/", accounts::SESSION_SECONDS));
            let Some(language) = language else {
                return (jar, Redirect::to(&to)).into_response();
            };
            let code = language.code.to_owned();
            let mut cookie = logins.cookie(language::COOKIE, code, "/", LANGUAGE_SECONDS);
            // The choice in the header has to be able to change it.
            cookie.set_http_only(false);
            let to = language::switch(&to, language);
            return (jar.add(cookie), Redirect::to(&to)).into_response();
        }
        Ok(Entered::Exists { with }) => vec![("problem", "exists".to_owned()), ("with", with)],
        Ok(Entered::Taken) => vec![("problem", "taken".to_owned())],
        Err(Error::Refused(reason)) if reason == "access_denied" => {
            vec![("problem", "cancelled".to_owned())]
        }
        Err(error) => {
            tracing::error!("login with {} failed: {error}", provider.id);
            vec![("problem", "failed".to_owned())]
        }
    };
    let language = reading(&to, &headers);
    let page = format!("{}/{language}/{page}", logins.0.site);
    let more = [("provider", provider.id.to_owned()), ("to", to)];
    let url = Url::parse_with_params(&page, problem.into_iter().chain(more));
    (jar, Redirect::to(url.expect("a valid address").as_str())).into_response()
}

/// The language of the page that the reader comes from, or else their own.
fn reading(to: &str, headers: &HeaderMap) -> &'static str {
    let first = to.split('/').nth(1).unwrap_or_default();
    language::find(first)
        .unwrap_or_else(|| preferred(headers))
        .code
}

enum Entered {
    Yes {
        /// Of a new session
        token: String,
        /// The one that belongs to the account, if any
        language: Option<&'static Language>,
    },
    Exists {
        with: String,
    },
    Taken,
}

/// Checks everything, and starts a session if the reader may enter. `chosen` is
/// the language that they chose in this browser before.
async fn log_in(
    logins: &Logins,
    provider: &Provider,
    started: Option<Started>,
    query: Callback,
    session: Option<String>,
    chosen: Option<&Language>,
) -> Result<Entered, Error> {
    let started = started
        .filter(|s| query.state.as_deref() == Some(&s.state))
        .ok_or(Error::NotStarted)?;
    let code = match (query.code, query.error) {
        (_, Some(reason)) => return Err(Error::Refused(reason)),
        (None, None) => return Err(Error::Refused("no code".to_owned())),
        (Some(code), None) => code,
    };
    let identity = identify(logins, provider, &code, &started.verifier).await?;
    let connection = logins.connect().await?;
    let current = match &session {
        Some(token) => accounts::user(&connection, token).await?,
        None => None,
    };
    let connect = current.filter(|_| started.connect);
    let user = match accounts::enter(&connection, &identity, connect).await? {
        Entry::Allowed(user) => user,
        Entry::Exists { with } => return Ok(Entered::Exists { with }),
        Entry::Taken => return Ok(Entered::Taken),
    };
    let language = accounts::language(&connection, user, chosen.map(|l| l.code)).await?;
    let token = random();
    accounts::start_session(&connection, user, &token).await?;
    if let Some(old) = session {
        accounts::end_session(&connection, &old).await?;
    }
    Ok(Entered::Yes {
        token,
        language: language.as_deref().and_then(language::find),
    })
}

/// Asks the provider who has logged in.
async fn identify(
    logins: &Logins,
    provider: &Provider,
    code: &str,
    verifier: &str,
) -> Result<Identity, Error> {
    #[derive(Deserialize)]
    struct Token {
        access_token: Option<String>,
        /// GitHub reports problems like this, and not as a failed request.
        error: Option<String>,
    }
    let http = &logins.0.http;
    let token: Token = http
        .post(&provider.token)
        .header("accept", "application/json")
        .form(&[
            ("client_id", provider.client.as_str()),
            ("client_secret", &provider.secret),
            ("code", code),
            ("code_verifier", verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", &logins.callback(provider)),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let token = token
        .access_token
        .ok_or_else(|| Error::Refused(token.error.unwrap_or_default()))?;

    async fn ask<T: DeserializeOwned>(http: &Client, url: &str, token: &str) -> Result<T, Error> {
        let request = http.get(url).header("accept", "application/json");
        let response = request.bearer_auth(token).send().await?;
        Ok(response.error_for_status()?.json().await?)
    }

    if provider.id == "github" {
        #[derive(Deserialize)]
        struct User {
            id: u64,
            login: String,
            name: Option<String>,
        }
        #[derive(Deserialize)]
        struct Email {
            email: String,
            primary: bool,
            verified: bool,
        }
        let emails = format!("{}/emails", provider.user);
        let user: User = ask(http, &provider.user, &token).await?;
        let emails: Vec<Email> = ask(http, &emails, &token).await?;
        let email = emails.into_iter().find(|e| e.primary && e.verified);
        Ok(Identity {
            provider: provider.id,
            subject: user.id.to_string(),
            name: user.name.filter(|n| !n.is_empty()).unwrap_or(user.login),
            email: email.map(|e| e.email),
        })
    } else {
        #[derive(Deserialize)]
        struct User {
            sub: String,
            name: Option<String>,
            email: Option<String>,
            #[serde(default)]
            email_verified: bool,
        }
        let user: User = ask(http, &provider.user, &token).await?;
        let email = user.email.filter(|_| user.email_verified);
        Ok(Identity {
            provider: provider.id,
            subject: user.sub,
            name: user.name.or_else(|| email.clone()).unwrap_or_default(),
            email,
        })
    }
}

/// Who is logged in, for the browser.
async fn account(State(logins): State<Logins>, jar: CookieJar) -> Response {
    let me = async {
        match logins.reader(&jar).await? {
            Some((connection, user)) => Ok::<_, Error>(accounts::me(&connection, user).await?),
            None => Ok(None),
        }
    };
    match me.await {
        Ok(me) => {
            let providers = logins.0.providers.iter().map(|p| p.id.to_owned());
            let providers = providers.collect();
            Json(Status { providers, me }).into_response()
        }
        Err(error) => {
            tracing::error!("can't look up an account: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

/// Only by `POST`, so that other sites can't log readers out with a link.
async fn logout(State(logins): State<Logins>, jar: CookieJar) -> Response {
    if let Some(session) = jar.get(SESSION) {
        let end = async {
            let connection = logins.connect().await?;
            Ok::<_, Error>(accounts::end_session(&connection, session.value()).await?)
        };
        if let Err(error) = end.await {
            // The session would go on, so better say that it didn't work.
            tracing::error!("can't log out: {error}");
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    }
    let jar = jar.remove(Cookie::build(SESSION).path("/"));
    (jar, StatusCode::NO_CONTENT).into_response()
}

/// Saves the language that the reader chose. By `POST`, because that is all that
/// browsers can send while they leave a page.
async fn choose(
    State(logins): State<Logins>,
    Path(code): Path<String>,
    jar: CookieJar,
) -> StatusCode {
    let Some(language) = language::find(&code) else {
        return StatusCode::NOT_FOUND;
    };
    let save = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(StatusCode::UNAUTHORIZED);
        };
        accounts::set_language(&connection, user, language.code).await?;
        Ok::<_, Error>(StatusCode::NO_CONTENT)
    };
    save.await.unwrap_or_else(|error| {
        tracing::error!("can't save a language: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// Everything that we store about the reader, as a file.
async fn data(State(logins): State<Logins>, jar: CookieJar) -> Response {
    let data = async {
        match logins.reader(&jar).await? {
            Some((connection, user)) => Ok::<_, Error>(accounts::data(&connection, user).await?),
            None => Ok(None),
        }
    };
    match data.await {
        Ok(Some(data)) => {
            let headers = [
                (header::CONTENT_TYPE, "application/json"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"prima-principia.json\"",
                ),
            ];
            // With line breaks, for people who look at it.
            let data: serde_json::Value = serde_json::from_str(&data).expect("JSON from SQL");
            (headers, format!("{data:#}")).into_response()
        }
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't collect the data of an account: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

/// Deletes the account of the reader. Other sites can't ask for that, because
/// browsers leave out the cookie then.
async fn delete(State(logins): State<Logins>, jar: CookieJar) -> Response {
    let deleted = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(false);
        };
        accounts::delete(&connection, user).await?;
        Ok::<_, Error>(true)
    };
    match deleted.await {
        Ok(true) => {
            let jar = jar.remove(Cookie::build(SESSION).path("/"));
            (jar, StatusCode::NO_CONTENT).into_response()
        }
        Ok(false) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't delete an account: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use axum::{Form, body::Body, http::Request};
    use serde_json::{Value, json};
    use tempfile::TempDir;
    use tokio::net::TcpListener;
    use tower::ServiceExt;

    use super::*;

    const SITE: &str = "https://example.org";

    /// A provider where the code is the token, and also the name of the person.
    async fn provider() -> String {
        async fn token(Form(form): Form<HashMap<String, String>>) -> Json<Value> {
            assert_eq!(form["client_secret"], "secret");
            // The checks in browsers compare it with the challenge.
            assert_eq!(form["code_verifier"].len(), 43);
            Json(match form["code"].as_str() {
                "expired" => json!({ "error": "bad_verification_code" }),
                code => json!({ "access_token": code }),
            })
        }
        fn name(headers: &HeaderMap) -> String {
            let token = headers["authorization"].to_str().unwrap();
            token.strip_prefix("Bearer ").unwrap().to_owned()
        }
        let github = |headers: HeaderMap| async move {
            Json(json!({ "id": 7, "login": name(&headers), "name": null }))
        };
        let emails = |headers: HeaderMap| async move {
            let email = format!("{}@example.org", name(&headers));
            Json(json!([
                { "email": "other@example.org", "primary": false, "verified": true },
                { "email": email, "primary": true, "verified": true },
            ]))
        };
        let google = |headers: HeaderMap| async move {
            let name = name(&headers);
            let email = format!("{}@example.org", name.trim_end_matches('?'));
            Json(json!({
                "sub": "7", "name": name, "email": email, "email_verified": !name.ends_with('?'),
            }))
        };
        let app = Router::new()
            .route("/github/token", post(token))
            .route("/google/token", post(token))
            .route("/github/user", get(github))
            .route("/github/user/emails", get(emails))
            .route("/google/user", get(google));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await });
        format!("http://{address}")
    }

    /// Keeps cookies, like a browser.
    struct Browser {
        app: Router,
        cookies: HashMap<String, String>,
        _folder: TempDir,
    }

    impl Browser {
        async fn new() -> Self {
            let folder = TempDir::new().unwrap();
            let server = provider().await;
            let secrets = || ("client".to_owned(), "secret".to_owned());
            let (github, google) = (secrets(), secrets());
            let providers = vec![
                Provider::github(github.0, github.1).at(&server),
                Provider::google(google.0, google.1).at(&server),
            ];
            let database = Database::test(&folder).await;
            Self {
                app: Logins::new(Some(database), providers, SITE.to_owned()).routes(),
                cookies: HashMap::new(),
                _folder: folder,
            }
        }

        async fn send(&mut self, method: &str, path: &str) -> Response {
            self.send_json(method, path, "{}").await
        }

        async fn send_json(&mut self, method: &str, path: &str, body: &str) -> Response {
            let cookies = self.cookies.iter().map(|(n, v)| format!("{n}={v}"));
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header("cookie", cookies.collect::<Vec<_>>().join("; "))
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap();
            let response = self.app.clone().oneshot(request).await.unwrap();
            for cookie in response.headers().get_all(header::SET_COOKIE) {
                let cookie = cookie.to_str().unwrap();
                let (name, value) = cookie.split(';').next().unwrap().split_once('=').unwrap();
                if value.is_empty() {
                    self.cookies.remove(name);
                } else {
                    // Only the language is for scripts too.
                    assert_eq!(cookie.contains("HttpOnly"), name != language::COOKIE);
                    assert!(cookie.contains("SameSite=Lax") && cookie.contains("Secure"));
                    self.cookies.insert(name.to_owned(), value.to_owned());
                }
            }
            response
        }

        /// Starts to log in, and returns the `state`.
        async fn start(&mut self, provider: &str, query: &str) -> String {
            let response = self
                .send("GET", &format!("/api/login/{provider}?{query}"))
                .await;
            let url = Url::parse(&location(&response)).unwrap();
            let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
            let callback = format!("{SITE}/api/login/{provider}/callback");
            assert_eq!(query["redirect_uri"], callback);
            assert_eq!(query["code_challenge_method"], "S256");
            query["state"].clone()
        }

        /// Logs in as someone, and returns where that leads.
        async fn log_in(&mut self, provider: &str, who: &str, query: &str) -> String {
            let state = self.start(provider, query).await;
            let path = format!("/api/login/{provider}/callback?code={who}&state={state}");
            location(&self.send("GET", &path).await)
        }

        async fn status(&mut self) -> Status {
            let response = self.send("GET", "/api/account").await;
            assert_eq!(response.status(), StatusCode::OK);
            let body = axum::body::to_bytes(response.into_body(), usize::MAX);
            serde_json::from_slice(&body.await.unwrap()).unwrap()
        }

        async fn name(&mut self) -> Option<String> {
            self.status().await.me.map(|me| me.name)
        }
    }

    fn location(response: &Response) -> String {
        response.headers()["location"].to_str().unwrap().to_owned()
    }

    #[tokio::test]
    async fn readers_log_in_and_out() {
        let mut browser = Browser::new().await;
        let status = browser.status().await;
        assert_eq!((status.providers.len(), status.me), (2, None));
        assert_eq!(browser.log_in("github", "ada", "to=/de/x").await, "/de/x");
        assert_eq!(browser.cookies.keys().collect::<Vec<_>>(), ["session"]);
        let me = browser.status().await.me.unwrap();
        assert_eq!(
            (me.name.as_str(), me.email.as_deref()),
            ("ada", Some("ada@example.org"))
        );

        // The session has to end on the server too.
        let session = browser.cookies.clone();
        browser.send("POST", "/api/logout").await;
        assert!(browser.cookies.is_empty());
        browser.cookies = session;
        assert_eq!(browser.name().await, None);
        let response = browser.send("GET", "/api/logout").await;
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn a_second_provider_has_to_be_connected() {
        let mut browser = Browser::new().await;
        browser.log_in("github", "ada", "").await;
        browser.send("POST", "/api/logout").await;
        let page = browser.log_in("google", "ada", "to=/de/x").await;
        assert_eq!(
            page,
            format!("{SITE}/de/login?problem=exists&with=github&provider=google&to=%2Fde%2Fx")
        );
        assert_eq!(browser.name().await, None);
        // Being logged in isn't enough, the reader has to ask for it.
        browser.log_in("github", "ada", "").await;
        assert!(
            browser
                .log_in("google", "ada", "")
                .await
                .contains("problem=exists")
        );
        assert_eq!(
            browser.log_in("google", "ada", "connect=1&to=/en").await,
            "/en"
        );
        assert_eq!(
            browser.status().await.me.unwrap().logins,
            ["github", "google"]
        );
    }

    #[tokio::test]
    async fn accounts_have_a_language() {
        let mut browser = Browser::new().await;
        let choose = "/api/account/language/de";
        let status = browser.send("POST", choose).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        // Without a choice, nothing changes.
        assert_eq!(browser.log_in("github", "ada", "to=/en/x").await, "/en/x");
        assert!(!browser.cookies.contains_key("language"));
        let status = browser.send("POST", "/api/account/language/xx").await;
        assert_eq!(status.status(), StatusCode::NOT_FOUND);
        let status = browser.send("POST", choose).await.status();
        assert_eq!(status, StatusCode::NO_CONTENT);

        // On another device, and also if that had a different language.
        for before in [None, Some("en")] {
            browser.cookies.clear();
            if let Some(before) = before {
                let cookie = ("language".to_owned(), before.to_owned());
                browser.cookies.extend([cookie]);
            }
            assert_eq!(browser.log_in("github", "ada", "to=/en/x").await, "/de/x");
            assert_eq!(browser.cookies["language"], "de");
        }
    }

    #[tokio::test]
    async fn new_accounts_take_the_language_of_the_browser() {
        let mut browser = Browser::new().await;
        let cookie = ("language".to_owned(), "de".to_owned());
        browser.cookies.extend([cookie]);
        browser.log_in("github", "ada", "to=/de").await;
        browser.cookies.clear();
        assert_eq!(browser.log_in("github", "ada", "to=/en").await, "/de");
    }

    #[tokio::test]
    async fn data_needs_an_account() {
        let mut browser = Browser::new().await;
        for path in ["/api/account/data", "/api/account/activity"] {
            let status = browser.send("GET", path).await.status();
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let path = "/api/account/data";
        browser.log_in("github", "ada", "").await;
        let response = browser.send("GET", path).await;
        assert_eq!(response.status(), StatusCode::OK);
        let disposition = response.headers()["content-disposition"].to_str().unwrap();
        assert!(disposition.starts_with("attachment"));
    }

    #[tokio::test]
    async fn readers_can_delete_their_account() {
        let mut browser = Browser::new().await;
        let status = browser.send("DELETE", "/api/account").await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        browser.log_in("github", "ada", "").await;
        browser
            .send("PUT", "/api/progress/cs-base-shell/pipes")
            .await;
        // Also ends the session on another device.
        let elsewhere = browser.cookies.clone();
        browser.cookies.clear();
        browser.log_in("github", "ada", "").await;
        let status = browser.send("DELETE", "/api/account").await.status();
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert!(browser.cookies.is_empty());
        browser.cookies = elsewhere;
        assert_eq!(browser.name().await, None);

        browser.log_in("github", "ada", "").await;
        assert!(browser.status().await.me.unwrap().progress.is_empty());
    }

    #[tokio::test]
    async fn progress_needs_an_account() {
        let mut browser = Browser::new().await;
        let pipes = "/api/progress/cs-base-shell/pipes";
        let status = browser.send("PUT", pipes).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        browser.log_in("github", "ada", "").await;
        for path in [pipes, "/api/progress/cs-base-shell"] {
            let status = browser.send("PUT", path).await.status();
            assert_eq!(status, StatusCode::NO_CONTENT);
        }
        let status = browser
            .send("PUT", "/api/progress/cs-base-shell/x")
            .await
            .status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        browser.send("DELETE", "/api/progress/cs-base-shell").await;
        let me = browser.status().await.me.unwrap();
        assert_eq!(Vec::from_iter(me.progress), ["cs-base-shell/pipes"]);
    }

    #[tokio::test]
    async fn exams_have_to_be_passed() {
        let mut browser = Browser::new().await;
        let (shell, good) = (
            "/api/exam/cs-base-shell",
            r#"{"correct": 8, "questions": 10}"#,
        );
        let status = browser.send_json("PUT", shell, good).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        browser.log_in("github", "ada", "").await;
        for (path, score, expected) in [
            // Without an exam
            ("/api/exam/cs-prog-c", good, StatusCode::NOT_FOUND),
            (
                shell,
                r#"{"correct": 7, "questions": 10}"#,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            ("/api/exam/cs-shell", good, StatusCode::NO_CONTENT),
        ] {
            let status = browser.send_json("PUT", path, score).await.status();
            assert_eq!(status, expected, "{path}");
        }
        let me = browser.status().await.me.unwrap();
        assert_eq!(Vec::from_iter(me.progress), ["cs-base-shell/exam"]);
    }

    #[tokio::test]
    async fn cards_need_an_account() {
        let mut browser = Browser::new().await;
        let (card, due) = ("/api/cards/shell-wc", "/api/cards/en/0");
        let status = browser.send_json("POST", card, "true").await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            browser.send("GET", due).await.status(),
            StatusCode::UNAUTHORIZED
        );
        browser.log_in("github", "ada", "").await;
        let status = browser.send_json("POST", card, "true").await.status();
        assert_eq!(status, StatusCode::NO_CONTENT);
        let status = browser.send_json("POST", "/api/cards/nope", "true").await;
        assert_eq!(status.status(), StatusCode::NOT_FOUND);
        assert_eq!(browser.send("GET", due).await.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn schedules_are_checked() {
        let mut browser = Browser::new().await;
        let path = "/api/schedule/en";
        let settings = |zone, from, to| {
            format!(
                r#"{{"time_zone": "{zone}", "times": [{{"weekday": 1, "from": {from}, "to": {to}}}]}}"#
            )
        };
        let good = settings("Europe/Berlin", 1080, 1140);
        let status = browser.send_json("PUT", path, &good).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        browser.log_in("github", "ada", "").await;
        for (path, body, expected) in [
            (path, good.clone(), StatusCode::OK),
            (
                path,
                settings("Europe/Nowhere", 1080, 1140),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                path,
                settings("Europe/Berlin", 1140, 1080),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            ("/api/schedule/xx", good, StatusCode::NOT_FOUND),
        ] {
            let status = browser.send_json("PUT", path, &body).await.status();
            assert_eq!(status, expected, "{path} {body}");
        }
    }

    #[tokio::test]
    async fn plans_need_an_account() {
        let mut browser = Browser::new().await;
        let shell = "/api/plan/module/cs-base-shell";
        let status = browser.send("PUT", shell).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        browser.log_in("github", "ada", "").await;
        assert_eq!(browser.send("PUT", shell).await.status(), StatusCode::OK);
        let plan = browser.status().await.me.unwrap().plan;
        assert!(plan.modules.contains("cs-base-shell") && plan.courses.is_empty());
        let (path, body) = (
            "/api/plan/module/cs-prog-c",
            r#"{"modules": ["cs-arch-pointers"]}"#,
        );
        browser.send_json("PUT", path, body).await;
        let plan = browser.status().await.me.unwrap().plan;
        assert_eq!(
            Vec::from_iter(plan.modules),
            ["cs-arch-pointers", "cs-base-shell", "cs-prog-c"]
        );
        // In the language of the page
        let unneeded = browser.send("GET", &format!("{path}/unneeded/de")).await;
        let unneeded = axum::body::to_bytes(unneeded.into_body(), usize::MAX)
            .await
            .unwrap();
        let unneeded: serde_json::Value = serde_json::from_slice(&unneeded).unwrap();
        assert_eq!(unneeded[0]["module"]["outline"]["id"], "cs-arch-pointers");
        let url = unneeded[0]["module"]["link"]["url"].as_str().unwrap();
        assert!(url.starts_with("/de/"), "{url}");
        for (path, also) in [(path, r#"["cs-arch-pointers"]"#), (shell, "[]")] {
            let path = format!("{path}/unenroll");
            let status = browser.send_json("POST", &path, also).await.status();
            assert_eq!(status, StatusCode::OK);
        }
        assert!(browser.status().await.me.unwrap().plan.modules.is_empty());
        for path in ["/api/plan/module/nope", "/api/plan/course/nope"] {
            let status = browser.send("PUT", path).await.status();
            assert_eq!(status, StatusCode::NOT_FOUND);
        }
    }

    #[tokio::test]
    async fn unchecked_addresses_dont_count() {
        let mut browser = Browser::new().await;
        browser.log_in("google", "ada?", "").await;
        let me = browser.status().await.me.unwrap();
        assert_eq!(me.email, None);
    }

    #[tokio::test]
    async fn only_logins_from_this_browser_count() {
        let mut browser = Browser::new().await;
        for path in ["code=eve&state=x", "code=eve", "state=x", ""] {
            browser.start("github", "").await;
            let path = format!("/api/login/github/callback?{path}");
            let page = location(&browser.send("GET", &path).await);
            assert!(page.contains("problem=failed"), "{page}");
            // Without having started at all
            let page = location(&browser.send("GET", &path).await);
            assert!(page.contains("problem=failed"), "{page}");
        }
        assert!(browser.cookies.is_empty());
    }

    #[tokio::test]
    async fn problems_lead_back_to_the_login() {
        let mut browser = Browser::new().await;
        let page = browser.log_in("github", "expired", "to=/de").await;
        assert!(page.contains("/de/login?problem=failed"), "{page}");
        let state = browser.start("google", "to=/de").await;
        let path = format!("/api/login/google/callback?error=access_denied&state={state}");
        let page = location(&browser.send("GET", &path).await);
        assert!(page.contains("/de/login?problem=cancelled"), "{page}");
        // Those who connect a login come from the settings.
        let page = browser
            .log_in("github", "expired", "connect=1&to=/de")
            .await;
        assert!(
            page.contains("/de/profile/settings?problem=failed"),
            "{page}"
        );
        let response = browser.send("GET", "/api/login/nope").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn nobody_is_led_to_other_sites() {
        for to in [
            "https://x.org",
            "//x.org",
            "/\\x.org",
            "x",
            "",
            "/a;b",
            "/a\nb",
        ] {
            assert_eq!(safe(Some(to.to_owned())), None, "{to}");
        }
        assert!(safe(Some("/api/login/google?connect=1&to=%2Fde".to_owned())).is_some());
    }

    #[tokio::test]
    async fn nothing_is_offered_without_a_database() {
        let github = Provider::github("client".to_owned(), "secret".to_owned());
        let app = Logins::new(None, vec![github], SITE.to_owned()).routes();
        let request = Request::get("/api/account").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await;
        assert_eq!(
            serde_json::from_slice::<Status>(&body.unwrap()).unwrap(),
            Status::default()
        );
    }
}
