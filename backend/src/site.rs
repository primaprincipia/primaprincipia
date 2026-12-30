//! What is served at which path, and how long it may be kept.

use any_spawner::Executor;
use axum::{
    Json, Router,
    extract::{Path, Request},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use frontend::{
    DOWNLOADS,
    assemble::{self, permalink},
    language::{self, COOKIE, Language, Requested},
    shell,
};
use leptos::{nonce::Nonce, prelude::*};
use leptos_axum::render_app_async_with_context;
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::login::Logins;

/// Files with a hash in their name never change.
const FOREVER: &str = "public, max-age=31536000, immutable";
/// Fonts, icons and downloads.
const FILE: &str = "public, max-age=86400";
/// Browsers ask again soon, and the CDN (`s-maxage`) answers most of the time.
/// It can be much longer once deployments clear the CDN. The content
/// changes together with the pages that show it.
const PAGE: &str = "public, max-age=60, s-maxage=3600";
/// Missing pages may appear with the next deployment.
const MISSING: &str = "public, max-age=60";
/// Depends on the reader.
const NEVER: &str = "no-store";

pub fn router(options: LeptosOptions, logins: Logins) -> Router {
    // Only fails if it has been done already, as it has in all but one test.
    let _ = Executor::init_tokio();
    let files = ServeDir::new(&*options.site_root).append_index_html_on_directories(false);
    let render = render_app_async_with_context(
        || {
            let parts = expect_context::<Parts>();
            provide_context(Requested(language::of(parts.uri.path())));
            // Leptos adds a random value to each page, for a security policy
            // that we don't use. It would make every answer different.
            provide_context(Nonce::from_value(""));
        },
        move || shell(options.clone()),
    );
    let page = move |request: Request| async move {
        match moved(request.uri().path()) {
            Some(path) => Redirect::temporary(&path).into_response(),
            None => render(request).await,
        }
    };
    Router::new()
        .route("/", get(start))
        .route("/api/health", get(|| async { "ok" }))
        .route("/api/version", get(version))
        .route("/content/{*path}", get(content))
        .route("/files/{module}/{file}", get(download))
        .merge(logins.routes())
        // Everything else is a file, a page, or missing.
        .fallback_service(files.fallback(get(page)))
        .layer(middleware::from_fn(cache))
        .layer(middleware::map_response(unlisted))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http().on_response(DefaultOnResponse::new().level(Level::INFO)))
}

/// The commit that this was built from, which the container image knows.
/// Deployments wait until they see the new one.
async fn version() -> String {
    std::env::var("VERSION").unwrap_or_else(|_| "unknown".to_owned())
}

/// Leads to the start page in the reader's language.
async fn start(headers: HeaderMap) -> Redirect {
    Redirect::temporary(&format!("/{}", preferred(&headers).code))
}

/// The language that the reader chose, or else that of their browser.
pub fn preferred(headers: &HeaderMap) -> &'static Language {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    let chosen = text(header::COOKIE)
        .unwrap_or_default()
        .split("; ")
        .find_map(|c| c.strip_prefix(COOKIE)?.strip_prefix('='));
    language::preferred(chosen, text(header::ACCEPT_LANGUAGE).unwrap_or_default())
}

/// For `/en/module/cs-base-shell` or `/en/module/cs-base-shell/pipes`, where that is now.
/// Also for `/en/settings`, which is part of the profile now.
fn moved(path: &str) -> Option<String> {
    let mut parts = path.split('/').skip(1);
    let language = language::find(parts.next()?)?;
    if parts.clone().eq(["settings"]) {
        return Some(format!("/{}/profile/settings", language.code));
    }
    parts.next().filter(|p| *p == "module")?;
    let (module, lesson) = (parts.next()?, parts.next());
    if parts.next().is_some() {
        return None;
    }
    in_language(language, || permalink(module, lesson))
}

/// Like a request, so that the content is in the right language.
pub fn in_language<T>(language: &'static Language, look: impl FnOnce() -> T) -> T {
    Owner::new().with(|| {
        provide_context(Requested(language));
        look()
    })
}

/// For ids and other things that are the same in every language.
pub fn in_original<T>(look: impl FnOnce() -> T) -> T {
    in_language(language::of(""), look)
}

/// What a page shows, for readers who come from another one. The address is that
/// of the page, after `/content`.
async fn content(Path(path): Path<String>) -> Response {
    let path = format!("/{path}");
    match in_language(language::of(&path), || assemble::page(&path)) {
        Some(page) => Json(page).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn download(Path((module, file)): Path<(String, String)>) -> Response {
    let name = format!("{module}/{file}");
    match DOWNLOADS.iter().find(|(n, _)| *n == name) {
        Some((_, contents)) => (
            [
                (header::CONTENT_TYPE, "application/octet-stream"),
                (header::CONTENT_DISPOSITION, "attachment"),
            ],
            *contents,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Tells browsers and the CDN how long to keep each answer.
async fn cache(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let mut response = next.run(request).await;
    let is_page = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|t| t.as_bytes().starts_with(b"text/html"));
    let value = match path.as_str() {
        _ if response.status().is_server_error() => NEVER,
        "/" => NEVER,
        p if p.starts_with("/api/") => NEVER,
        _ if response.status().is_client_error() => MISSING,
        p if p.starts_with("/pkg/") => FOREVER,
        p if p.starts_with("/content/") => PAGE,
        _ if is_page || response.status().is_redirection() => PAGE,
        _ => FILE,
    };
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    // What deployments clear from the CDN. Files that never change stay, for
    // readers who still have an older page open.
    if value != FOREVER {
        headers.insert("cdn-tag", HeaderValue::from_static("changing"));
    }
    response
}

/// Asks search engines not to list anything while the site is a prototype. They
/// have to be able to read this, so no robots.txt should keep them out.
async fn unlisted(mut response: Response) -> Response {
    let value = HeaderValue::from_static("noindex");
    response.headers_mut().insert("x-robots-tag", value);
    response
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    use super::*;

    async fn get(path: &str, headers: &[(&str, &str)]) -> Response {
        let options = LeptosOptions::builder().output_name("test").build();
        let mut request = Request::get(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = request.body(Body::empty()).unwrap();
        let logins = Logins::new(None, Vec::new(), String::new());
        router(options, logins).oneshot(request).await.unwrap()
    }

    fn header(response: &Response, name: &str) -> String {
        let value = response.headers().get(name);
        value.map_or("", |v| v.to_str().unwrap()).to_owned()
    }

    async fn text(response: Response) -> String {
        let body = axum::body::to_bytes(response.into_body(), usize::MAX);
        String::from_utf8(body.await.unwrap().to_vec()).unwrap()
    }

    #[tokio::test]
    async fn the_start_depends_on_the_reader() {
        let german = ("accept-language", "de-AT,en;q=0.5");
        let response = get("/", &[german]).await;
        assert_eq!(header(&response, "location"), "/de");
        assert_eq!(header(&response, "cache-control"), NEVER);
        let response = get("/", &[german, ("cookie", "a=b; language=en")]).await;
        assert_eq!(header(&response, "location"), "/en");
    }

    #[tokio::test]
    async fn pages_are_the_same_for_everyone() {
        let path = "/de/computer-science/foundations/shell/pipes";
        let one = get(path, &[]).await;
        assert_eq!(one.status(), StatusCode::OK);
        assert_eq!(header(&one, "cache-control"), PAGE);
        assert_eq!(header(&one, "cdn-tag"), "changing");
        assert_eq!(header(&one, "set-cookie"), "");
        let one = text(one).await;
        assert!(one.contains("<html lang=\"de\"") && one.contains("Programme verbinden"));
        let other = get(
            path,
            &[("cookie", "language=en"), ("accept-language", "en")],
        )
        .await;
        assert_eq!(one, text(other).await);
    }

    #[tokio::test]
    async fn content_can_be_kept() {
        let one = get("/content/de/computer-science/foundations/shell/pipes", &[]).await;
        assert_eq!(header(&one, "content-type"), "application/json");
        assert_eq!(header(&one, "cache-control"), PAGE);
        assert_eq!(header(&one, "cdn-tag"), "changing");
        let one = text(one).await;
        assert!(one.contains("\"language\":\"de\"") && one.contains("Programme"));
        // The CDN ignores these, so they can't matter.
        let other = get(
            "/content/de/computer-science/foundations/shell/pipes?language=en",
            &[("cookie", "language=en"), ("accept-language", "en")],
        )
        .await;
        assert_eq!(one, text(other).await);
    }

    #[tokio::test]
    async fn search_engines_list_nothing() {
        for path in ["/", "/en", "/en/nope", "/files/cs-base-shell/server.log"] {
            let response = get(path, &[]).await;
            assert_eq!(header(&response, "x-robots-tag"), "noindex", "{path}");
        }
    }

    #[tokio::test]
    async fn the_version_is_never_kept() {
        let response = get("/api/version", &[]).await;
        assert_eq!(header(&response, "cache-control"), NEVER);
        assert_eq!(text(response).await, "unknown");
    }

    /// Rendering can move between threads, and nothing in a page may mind.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn pages_can_be_rendered_by_several_threads() {
        for path in [
            "/en",
            "/en/computer-science",
            "/en/computer-science/programming",
            "/en/computer-science/courses/learn-to-program",
            "/en/computer-science/foundations/shell",
            "/en/computer-science/foundations/shell/pipes",
        ] {
            let all: Vec<_> = (0..100)
                .map(|_| tokio::spawn(async move { text(get(path, &[]).await).await }))
                .collect();
            for page in all {
                let page = page.await.expect(path);
                assert!(page.contains("</html>"), "{path}");
            }
        }
    }

    #[tokio::test]
    async fn languages_dont_mix() {
        let path = "/computer-science/foundations/shell";
        let (en, de) = (format!("/en{path}"), format!("/de{path}"));
        let (en, de) = tokio::join!(get(&en, &[]), get(&de, &[]));
        assert!(text(en).await.contains("The command line"));
        assert!(text(de).await.contains("Die Kommandozeile"));
    }

    #[tokio::test]
    async fn permalinks_lead_to_the_current_path() {
        let shell = "/de/computer-science/foundations/shell";
        for (from, to) in [
            ("/de/module/cs-base-shell", shell.to_owned()),
            ("/de/module/cs-shell/pipes", format!("{shell}/pipes")),
            ("/de/settings", "/de/profile/settings".to_owned()),
        ] {
            let response = get(from, &[]).await;
            assert!(response.status().is_redirection());
            assert_eq!(header(&response, "location"), to);
        }
    }

    #[tokio::test]
    async fn missing_things_are_not_found() {
        for path in [
            "/nope",
            "/en/nope",
            "/en/module/nope",
            "/en/module/cs-base-shell/pipes/nope",
            "/content/en/nope",
            "/content/xx/mathematics",
            "/content/mathematics",
            "/files/cs-base-shell/nope",
            "/files/cs-base-shell/..%2Fmodule.md",
            "/pkg/nope.js",
        ] {
            let response = get(path, &[]).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
            assert_eq!(header(&response, "cache-control"), MISSING, "{path}");
        }
    }

    #[tokio::test]
    async fn downloads_are_there() {
        let response = get("/files/cs-base-shell/server.log", &[]).await;
        assert_eq!(header(&response, "content-disposition"), "attachment");
        assert_eq!(text(response).await.lines().count(), 400);
    }
}
