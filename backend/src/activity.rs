//! What readers have done and when, for `/api/account/activity`. There is no
//! table for that, because the dates are stored with everything else.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use axum_extra::extract::cookie::CookieJar;
use frontend::activity::{Event, What};
use libsql::Connection;

use crate::{
    database,
    login::{self, Logins},
    progress::current,
};

pub fn routes() -> Router<Logins> {
    Router::new().route("/api/account/activity", get(activity))
}

async fn activity(State(logins): State<Logins>, jar: CookieJar) -> Response {
    let events = async {
        match logins.reader(&jar).await? {
            Some((connection, user)) => Ok::<_, login::Error>(Some(all(&connection, user).await?)),
            None => Ok(None),
        }
    };
    match events.await {
        Ok(Some(events)) => Json(events).into_response(),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't collect what someone has done: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

/// The newest first, with the current ids of all modules. Modules that are only
/// in the plan because others need them don't count.
async fn all(connection: &Connection, user: i64) -> Result<Vec<Event>, database::Error> {
    let sql = "SELECT at, 0 AS what, module || '/' || lesson FROM finished_lesson WHERE user = ?1
        UNION ALL SELECT at, 1, course FROM course_enrollment WHERE user = ?1
        UNION ALL SELECT at, 2, module FROM module_enrollment WHERE user = ?1 AND explicit = 1
        UNION ALL SELECT at, 3, module FROM passed_exam WHERE user = ?1
        ORDER BY at, what DESC";
    let mut rows = connection.query(sql, [user]).await?;
    let (mut events, mut seen) = (Vec::new(), BTreeSet::new());
    while let Some(row) = rows.next().await? {
        let id: String = row.get(2)?;
        let what = match row.get::<i64>(1)? {
            0 => What::Lesson(current(&id)),
            1 => What::Course(id),
            2 => What::Module(current(&id)),
            _ => What::Exam(current(&id)),
        };
        // It can be there twice, if the module got a new id in between.
        if seen.insert(what.clone()) {
            events.push(Event {
                at: row.get(0)?,
                what,
            });
        }
    }
    events.reverse();
    Ok(events)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    #[tokio::test]
    async fn the_newest_comes_first() {
        let folder = TempDir::new().unwrap();
        let db = Database::test(&folder).await.connect().await.unwrap();
        for sql in [
            "INSERT INTO user (name) VALUES ('Ada'), ('Eve')",
            // Once with the former id
            "INSERT INTO finished_lesson (user, module, lesson, at) VALUES
                (1, 'cs-shell', 'pipes', 20), (1, 'cs-base-shell', 'pipes', 40), (2, 'cs-base-shell', 'pipes', 5)",
            "INSERT INTO course_enrollment (user, course, at) VALUES (1, 'learn-to-program', 10)",
            "INSERT INTO module_enrollment (user, module, at, explicit) VALUES
                (1, 'cs-base-shell', 10, 0), (1, 'cs-prog-c', 10, 1), (1, 'cs-arch-binary', 30, 1)",
            "INSERT INTO passed_exam VALUES (1, 'cs-shell', 50, 9, 10)",
        ] {
            db.execute(sql, ()).await.unwrap();
        }
        let events = all(&db, 1).await.unwrap();
        let events: Vec<_> = events.into_iter().map(|e| (e.at, e.what)).collect();
        let id = str::to_owned;
        assert_eq!(
            events,
            [
                (50, What::Exam(id("cs-base-shell"))),
                (30, What::Module(id("cs-arch-binary"))),
                (20, What::Lesson(id("cs-base-shell/pipes"))),
                (10, What::Course(id("learn-to-program"))),
                (10, What::Module(id("cs-prog-c"))),
            ]
        );
    }
}
