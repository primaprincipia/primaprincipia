//! What readers have signed up for, as part of their account.
//!
//! `PUT` and `DELETE` on `/api/plan/course/<id>` and `/api/plan/module/<id>` add
//! something to the plan or remove it, and return the plan afterwards.
//! `/api/account` returns it too.
//!
//! Signing up also adds what is needed. When something is removed, so is what
//! was only there because of it, but never what the reader picked.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Method, StatusCode},
    response::{IntoResponse, Response},
    routing::put,
};
use axum_extra::extract::cookie::CookieJar;
use common::catalog::{Catalog, Module};
use frontend::{assemble::catalog, plan::Plan};
use libsql::{Connection, TransactionBehavior, params};

use crate::{
    database,
    login::{self, Logins},
    progress,
    site::in_original,
};

pub fn routes() -> Router<Logins> {
    Router::new()
        .route("/api/plan/course/{id}", put(course).delete(course))
        .route("/api/plan/module/{id}", put(module).delete(module))
}

async fn course(
    State(logins): State<Logins>,
    method: Method,
    Path(id): Path<String>,
    jar: CookieJar,
) -> Response {
    let catalog = original();
    // Without this, readers couldn't remove a course that no longer exists.
    let known = catalog.courses.contains_key(&id);
    if !known && method == Method::PUT {
        return StatusCode::NOT_FOUND.into_response();
    }
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        if method == Method::PUT {
            add_course(&connection, user, catalog, &id).await?;
        } else {
            remove_course(&connection, user, catalog, &id).await?;
        }
        Ok(Some(all(&connection, user).await?))
    };
    answer(change.await)
}

async fn module(
    State(logins): State<Logins>,
    method: Method,
    Path(id): Path<String>,
    jar: CookieJar,
) -> Response {
    let catalog = original();
    let Some(module) = catalog.resolve(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        if method == Method::PUT {
            add_module(&connection, user, catalog, module).await?;
        } else {
            remove_module(&connection, user, catalog, module).await?;
        }
        Ok(Some(all(&connection, user).await?))
    };
    answer(change.await)
}

fn answer(plan: Result<Option<Plan>, login::Error>) -> Response {
    match plan {
        Ok(Some(plan)) => Json(plan).into_response(),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't change a plan: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

fn original() -> &'static Catalog {
    in_original(catalog)
}

/// A list for `json_each`, so that one query can be about many modules.
fn list<'a>(ids: impl IntoIterator<Item = &'a str>) -> String {
    serde_json::json!(ids.into_iter().collect::<Vec<_>>()).to_string()
}

const NEEDED: &str = "INSERT INTO module_signup (user, module, explicit)
    SELECT ?1, value, 0 FROM json_each(?2) WHERE true ON CONFLICT DO NOTHING";

async fn add_course(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    id: &str,
) -> Result<(), database::Error> {
    let required = catalog.plan(&catalog.courses[id]).required;
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    transaction
        .execute(
            "INSERT INTO course_signup (user, course) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
            params![user, id],
        )
        .await?;
    let modules = list(required.iter().map(|m| m.id.as_str()));
    transaction.execute(NEEDED, params![user, modules]).await?;
    transaction.commit().await?;
    Ok(())
}

/// Also adds what the module needs, unless the reader is done with that.
async fn add_module(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    module: &Module,
) -> Result<(), database::Error> {
    let done = progress::all(connection, user).await?;
    let mut needs = catalog.foundations(&module.id);
    needs.retain(|id| !catalog.module(id).is_done(&done));
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    transaction
        .execute(
            "INSERT INTO module_signup (user, module, explicit) VALUES (?1, ?2, 1)
            ON CONFLICT DO UPDATE SET explicit = 1",
            params![user, module.id.as_str()],
        )
        .await?;
    transaction
        .execute(NEEDED, params![user, list(needs)])
        .await?;
    transaction.commit().await?;
    Ok(())
}

async fn remove_course(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    id: &str,
) -> Result<(), database::Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    transaction
        .execute(
            "DELETE FROM course_signup WHERE user = ?1 AND course = ?2",
            params![user, id],
        )
        .await?;
    clean_up(&transaction, user, catalog).await?;
    transaction.commit().await?;
    Ok(())
}

async fn remove_module(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    module: &Module,
) -> Result<(), database::Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let ids = module.formerly.iter().chain([&module.id]);
    transaction
        .execute(
            "DELETE FROM module_signup WHERE user = ?1
            AND module IN (SELECT value FROM json_each(?2))",
            params![user, list(ids.map(String::as_str))],
        )
        .await?;
    clean_up(&transaction, user, catalog).await?;
    transaction.commit().await?;
    Ok(())
}

/// Removes modules that the reader didn't pick, and that nothing in the plan
/// needs any more.
async fn clean_up(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
) -> Result<(), database::Error> {
    let (courses, modules) = saved(connection, user).await?;
    let mut needed = BTreeSet::new();
    for course in courses.iter().filter_map(|id| catalog.courses.get(id)) {
        needed.extend(catalog.plan(course).required.iter().map(|m| m.id.as_str()));
    }
    let picked = modules.iter().filter(|(_, explicit)| *explicit);
    for module in picked.filter_map(|(id, _)| catalog.resolve(id)) {
        needed.extend(catalog.foundations(&module.id));
    }
    let unneeded = modules.iter().filter(|(id, explicit)| {
        let current = catalog.resolve(id).map(|m| m.id.as_str());
        !explicit && current.is_none_or(|id| !needed.contains(id))
    });
    connection
        .execute(
            "DELETE FROM module_signup WHERE user = ?1 AND explicit = 0
            AND module IN (SELECT value FROM json_each(?2))",
            params![user, list(unneeded.map(|(id, _)| id.as_str()))],
        )
        .await?;
    Ok(())
}

/// Ids of courses, and of modules with whether the reader picked them, as they
/// are in the database.
async fn saved(
    connection: &Connection,
    user: i64,
) -> Result<(Vec<String>, Vec<(String, bool)>), database::Error> {
    let sql = "SELECT 1, course, 1 FROM course_signup WHERE user = ?1
        UNION ALL SELECT 0, module, explicit FROM module_signup WHERE user = ?1";
    let mut rows = connection.query(sql, [user]).await?;
    let (mut courses, mut modules) = (Vec::new(), Vec::new());
    while let Some(row) = rows.next().await? {
        if row.get::<i64>(0)? == 1 {
            courses.push(row.get(1)?);
        } else {
            modules.push((row.get(1)?, row.get::<i64>(2)? == 1));
        }
    }
    Ok((courses, modules))
}

/// The plan of a reader, with the current ids of all modules.
pub async fn all(connection: &Connection, user: i64) -> Result<Plan, database::Error> {
    let catalog = original();
    let (courses, modules) = saved(connection, user).await?;
    let current = |(id, _): &(String, bool)| catalog.resolve(id).map(|m| m.id.clone());
    Ok(Plan {
        courses: courses.into_iter().collect(),
        modules: modules.iter().filter_map(current).collect(),
    })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    /// The course `k` is about `c`, which needs `b`, which needs `a`. So does
    /// `d`, and `e` needs nothing.
    fn example() -> Catalog {
        let module = |id: &str, more: &str| {
            let path = format!("s/topics/t/{id}/module.md");
            (path, format!("---\nid: {id}\ntitle: T\n{more}---\nText"))
        };
        let files = [
            module("a", "formerly: [old]\nlessons: [planned: L]\n"),
            module("b", "needs: [a]\nlessons: [planned: L]\n"),
            module("c", "needs: [b]\nlessons: [planned: L]\n"),
            module("d", "needs: [b]\nlessons: [planned: L]\n"),
            module("e", "lessons: [planned: L]\n"),
            (
                "s/courses/k.md".to_owned(),
                "---\ntitle: K\nmodules: [c]\n---\nText".to_owned(),
            ),
        ];
        let files: Vec<_> = files
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        Catalog::read(&files).0
    }

    async fn open(folder: &TempDir) -> Connection {
        let db = Database::test(folder).await.connect().await.unwrap();
        db.execute("INSERT INTO user (name) VALUES ('Ada'), ('Eve')", ())
            .await
            .unwrap();
        db
    }

    async fn modules(db: &Connection, user: i64) -> String {
        let mut ids: Vec<_> = saved(db, user).await.unwrap().1;
        ids.sort();
        ids.into_iter().map(|(id, _)| id).collect()
    }

    #[tokio::test]
    async fn plans_have_what_is_needed() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let module = |id| catalog.module(id);
        add_course(&db, 1, &catalog, "k").await.unwrap();
        assert_eq!(modules(&db, 1).await, "abc");
        add_module(&db, 1, &catalog, module("d")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "abcd");
        add_course(&db, 2, &catalog, "k").await.unwrap();

        // The other module still needs the first two.
        remove_course(&db, 1, &catalog, "k").await.unwrap();
        assert_eq!(modules(&db, 1).await, "abd");
        // Picked by the reader, so it stays.
        add_module(&db, 1, &catalog, module("a")).await.unwrap();
        remove_module(&db, 1, &catalog, module("d")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "a");
        remove_module(&db, 1, &catalog, module("a")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "");
        assert_eq!(modules(&db, 2).await, "abc");

        // Part of a course, but the reader doesn't want it.
        remove_module(&db, 2, &catalog, module("a")).await.unwrap();
        assert_eq!(modules(&db, 2).await, "bc");
    }

    #[tokio::test]
    async fn what_someone_knows_is_not_added() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        db.execute(
            "INSERT INTO known_module (user, module) VALUES (1, 'a')",
            (),
        )
        .await
        .unwrap();
        add_module(&db, 1, &catalog, catalog.module("c"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "bc");
    }

    #[tokio::test]
    async fn former_ids_can_be_removed() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let sql = "INSERT INTO module_signup (user, module, explicit) VALUES (1, 'old', ?1)";
        db.execute(sql, [0]).await.unwrap();
        add_module(&db, 1, &catalog, catalog.module("e"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "eold");
        remove_module(&db, 1, &catalog, catalog.module("a"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "e");
    }
}
