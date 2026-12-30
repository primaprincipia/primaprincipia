//! What readers have finished, as part of their account.
//!
//! `PUT` and `DELETE` on `/api/progress/<module>/<lesson>` say whether a lesson
//! is finished, and without a lesson, whether someone skips a module.
//! `PUT` on `/api/exam/<module>` says that someone has passed the exam, with their
//! [`Score`]. The browser checks the answers, like those of the quizzes.
//! `/api/account` returns all of it.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Method, StatusCode},
    routing::put,
};
use axum_extra::extract::cookie::CookieJar;
use common::catalog::EXAM;
use frontend::{assemble::catalog, exam::Score};
use libsql::{Connection, params};

use crate::{database, login::Logins, site::in_original};

pub fn routes() -> Router<Logins> {
    Router::new()
        .route("/api/progress/{module}", put(module).delete(module))
        .route(
            "/api/progress/{module}/{lesson}",
            put(lesson).delete(lesson),
        )
        .route("/api/exam/{module}", put(exam))
}

async fn module(
    state: State<Logins>,
    method: Method,
    Path(module): Path<String>,
    jar: CookieJar,
) -> StatusCode {
    change(state, method, module, None, jar).await
}

async fn lesson(
    state: State<Logins>,
    method: Method,
    Path((module, lesson)): Path<(String, String)>,
    jar: CookieJar,
) -> StatusCode {
    change(state, method, module, Some(lesson), jar).await
}

async fn exam(
    State(logins): State<Logins>,
    Path(module): Path<String>,
    jar: CookieJar,
    Json(score): Json<Score>,
) -> StatusCode {
    let id = in_original(|| {
        let module = catalog().resolve(&module)?;
        module.exam.as_ref().map(|_| module.id.as_str())
    });
    let Some(id) = id else {
        return StatusCode::NOT_FOUND;
    };
    if !score.is_enough() {
        return StatusCode::UNPROCESSABLE_ENTITY;
    }
    let save = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(StatusCode::UNAUTHORIZED);
        };
        pass(&connection, user, id, score).await?;
        Ok::<_, crate::login::Error>(StatusCode::NO_CONTENT)
    };
    save.await.unwrap_or_else(|error| {
        tracing::error!("can't save an exam: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// Only the first time counts.
async fn pass(
    connection: &Connection,
    user: i64,
    module: &str,
    score: Score,
) -> Result<(), database::Error> {
    connection
        .execute(
            "INSERT INTO passed_exam (user, module, correct, questions) VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT DO NOTHING",
            params![user, module, score.correct, score.questions],
        )
        .await?;
    Ok(())
}

async fn change(
    State(logins): State<Logins>,
    method: Method,
    module: String,
    lesson: Option<String>,
    jar: CookieJar,
) -> StatusCode {
    let Some(ids) = ids(&module, lesson.as_deref()) else {
        return StatusCode::NOT_FOUND;
    };
    let done = method == Method::PUT;
    let save = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(StatusCode::UNAUTHORIZED);
        };
        set(&connection, user, &ids, lesson.as_deref(), done).await?;
        Ok::<_, crate::login::Error>(StatusCode::NO_CONTENT)
    };
    save.await.unwrap_or_else(|error| {
        tracing::error!("can't save progress: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// The current id of a module, and then its former ones. Only if it exists, and
/// has the lesson.
fn ids(module: &str, lesson: Option<&str>) -> Option<Vec<String>> {
    in_original(|| {
        let module = catalog().resolve(module)?;
        if let Some(lesson) = lesson {
            module.lesson(lesson)?;
        }
        let former = module.formerly.iter().cloned();
        Some(std::iter::once(module.id.clone()).chain(former).collect())
    })
}

/// Update a key that was saved before its module got a new id.
pub fn current(key: &str) -> String {
    let (module, lesson) = key.split_at(key.find('/').unwrap_or(key.len()));
    let id = in_original(|| catalog().resolve(module).map(|m| m.id.as_str()));
    format!("{}{lesson}", id.unwrap_or(module))
}

/// Skipped modules are in `known_module`, because they used to count as known.
/// Doing the same again changes nothing, so the first date stays.
async fn set(
    connection: &Connection,
    user: i64,
    ids: &[String],
    lesson: Option<&str>,
    done: bool,
) -> Result<(), database::Error> {
    if done {
        let module = ids[0].as_str();
        match lesson {
            Some(lesson) => {
                let sql = "INSERT INTO finished_lesson (user, module, lesson) VALUES (?1, ?2, ?3)
                    ON CONFLICT DO NOTHING";
                connection
                    .execute(sql, params![user, module, lesson])
                    .await?
            }
            None => {
                let sql = "INSERT INTO known_module (user, module) VALUES (?1, ?2)
                    ON CONFLICT DO NOTHING";
                connection.execute(sql, params![user, module]).await?
            }
        };
        return Ok(());
    }
    for module in ids.iter().map(String::as_str) {
        match lesson {
            Some(lesson) => {
                let sql =
                    "DELETE FROM finished_lesson WHERE user = ?1 AND module = ?2 AND lesson = ?3";
                connection
                    .execute(sql, params![user, module, lesson])
                    .await?
            }
            None => {
                let sql = "DELETE FROM known_module WHERE user = ?1 AND module = ?2";
                connection.execute(sql, params![user, module]).await?
            }
        };
    }
    Ok(())
}

/// Finished lessons as `module/lesson`, passed exams as `module/exam`, and skipped
/// modules as `module`, with the current ids of all modules.
pub async fn all(connection: &Connection, user: i64) -> Result<BTreeSet<String>, database::Error> {
    let sql = "SELECT module || '/' || lesson FROM finished_lesson WHERE user = ?1
        UNION ALL SELECT module || '/' || ?2 FROM passed_exam WHERE user = ?1
        UNION ALL SELECT module FROM known_module WHERE user = ?1";
    let mut rows = connection.query(sql, params![user, EXAM]).await?;
    let mut all = BTreeSet::new();
    while let Some(row) = rows.next().await? {
        all.insert(current(&row.get::<String>(0)?));
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    #[test]
    fn only_things_that_exist_count() {
        assert!(ids("cs-base-shell", None).is_some());
        assert!(ids("nope", None).is_none());
        assert!(ids("cs-base-shell", Some("nope")).is_none());
        // A link with the former id saves the current one.
        assert_eq!(
            ids("cs-shell", Some("pipes")).unwrap(),
            ["cs-base-shell", "cs-shell"]
        );
    }

    #[tokio::test]
    async fn only_the_first_time_counts() {
        let folder = TempDir::new().unwrap();
        let db = Database::test(&folder).await.connect().await.unwrap();
        db.execute("INSERT INTO user (name) VALUES ('Ada')", ())
            .await
            .unwrap();
        for correct in [8, 10] {
            let score = Score {
                correct,
                questions: 10,
            };
            pass(&db, 1, "cs-base-shell", score).await.unwrap();
        }
        assert_eq!(
            Vec::from_iter(all(&db, 1).await.unwrap()),
            ["cs-base-shell/exam"]
        );
        let mut rows = db
            .query("SELECT correct FROM passed_exam", ())
            .await
            .unwrap();
        let correct: i64 = rows.next().await.unwrap().unwrap().get(0).unwrap();
        assert_eq!(correct, 8);
    }

    #[tokio::test]
    async fn progress_belongs_to_one_reader() {
        let folder = TempDir::new().unwrap();
        let db = Database::test(&folder).await.connect().await.unwrap();
        db.execute("INSERT INTO user (name) VALUES ('Ada'), ('Eve')", ())
            .await
            .unwrap();
        let shell = ["cs-base-shell".to_owned(), "cs-shell".to_owned()];
        // Saved before the module got its current id
        set(&db, 1, &shell[1..], Some("pipes"), true).await.unwrap();
        for _ in 0..2 {
            set(&db, 1, &shell, Some("pipes"), true).await.unwrap();
            set(&db, 1, &shell, None, true).await.unwrap();
            set(&db, 2, &shell, None, true).await.unwrap();
        }
        let ada = all(&db, 1).await.unwrap();
        assert_eq!(
            Vec::from_iter(ada),
            ["cs-base-shell", "cs-base-shell/pipes"]
        );
        set(&db, 1, &shell, Some("pipes"), false).await.unwrap();
        assert_eq!(
            Vec::from_iter(all(&db, 1).await.unwrap()),
            ["cs-base-shell"]
        );
        set(&db, 1, &shell, None, false).await.unwrap();
        assert!(all(&db, 1).await.unwrap().is_empty());
        assert_eq!(all(&db, 2).await.unwrap().len(), 1);
    }
}
