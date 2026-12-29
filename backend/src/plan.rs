//! What readers have enrolled in, as part of their account.
//!
//! `PUT` and `DELETE` on `/api/plan/course/<id>` and `/api/plan/module/<id>` add
//! something to the plan or remove it, and return the plan afterwards.
//! `/api/account` returns it too.
//!
//! `PUT` comes with a list of modules to add as well: those that are needed, and
//! others that help, as far as the reader wants them. When something is removed,
//! so is what was only there because of it, but never what the reader picked.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::put,
};
use axum_extra::extract::cookie::CookieJar;
use common::catalog::{Catalog, Course, Module};
use frontend::{assemble::catalog, plan::Plan};
use libsql::{Connection, TransactionBehavior, params};

use crate::{
    database,
    login::{self, Logins},
    progress,
    site::in_original,
};

pub fn routes() -> Router<Logins> {
    let course = put(add_course).delete(remove_course);
    let module = put(add_module).delete(remove_module);
    Router::new()
        .route("/api/plan/course/{id}", course)
        .route("/api/plan/module/{id}", module)
}

async fn add_course(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(chosen): Json<Vec<String>>,
) -> Response {
    let Some(course) = original().courses.get(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        add(&connection, user, original(), Item::Course(course), &chosen).await?;
        Ok(Some(all(&connection, user).await?))
    };
    answer(change.await)
}

async fn add_module(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(chosen): Json<Vec<String>>,
) -> Response {
    let Some(module) = original().resolve(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        add(&connection, user, original(), Item::Module(module), &chosen).await?;
        Ok(Some(all(&connection, user).await?))
    };
    answer(change.await)
}

/// Also works for courses that don't exist any more.
async fn remove_course(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
) -> Response {
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        remove(&connection, user, original(), Removed::Course(&id)).await?;
        Ok(Some(all(&connection, user).await?))
    };
    answer(change.await)
}

async fn remove_module(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
) -> Response {
    let Some(module) = original().resolve(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        remove(&connection, user, original(), Removed::Module(module)).await?;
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

/// What readers enroll in.
#[derive(Clone, Copy)]
enum Item<'a> {
    Course(&'a Course),
    Module(&'a Module),
}

/// Adds it together with the modules that the reader chose to go with it. Those
/// that they are done with are left out.
async fn add(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    item: Item<'_>,
    chosen: &[String],
) -> Result<(), database::Error> {
    let done = progress::all(connection, user).await?;
    let mut chosen: BTreeSet<_> = chosen
        .iter()
        .filter_map(|id| catalog.resolve(id))
        .filter(|m| !m.is_done(&done))
        .map(|m| m.id.as_str())
        .collect();
    // Everything besides that was picked for its own sake, such as something
    // that only helps.
    let mut needed: BTreeSet<_> = chosen
        .iter()
        .flat_map(|id| catalog.foundations(id))
        .collect();
    match item {
        Item::Course(course) => {
            needed.extend(catalog.plan(course).required.iter().map(|m| m.id.as_str()));
        }
        Item::Module(module) => {
            needed.extend(catalog.foundations(&module.id));
            needed.remove(module.id.as_str());
            chosen.insert(&module.id);
        }
    }
    let (needed, picked): (Vec<&str>, Vec<&str>) =
        chosen.into_iter().partition(|id| needed.contains(id));

    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    if let Item::Course(course) = item {
        transaction
            .execute(
                "INSERT INTO course_enrollment (user, course) VALUES (?1, ?2)
                ON CONFLICT DO NOTHING",
                params![user, course.id.as_str()],
            )
            .await?;
    }
    for (ids, explicit) in [(needed, 0), (picked, 1)] {
        transaction
            .execute(
                "INSERT INTO module_enrollment (user, module, explicit)
                SELECT ?1, value, ?3 FROM json_each(?2) WHERE true
                ON CONFLICT DO UPDATE SET explicit = max(explicit, excluded.explicit)",
                params![user, list(ids), explicit],
            )
            .await?;
    }
    transaction.commit().await?;
    Ok(())
}

#[derive(Clone, Copy)]
enum Removed<'a> {
    /// By id, since it may not exist any more.
    Course(&'a str),
    Module(&'a Module),
}

async fn remove(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    item: Removed<'_>,
) -> Result<(), database::Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    match item {
        Removed::Course(id) => {
            let sql = "DELETE FROM course_enrollment WHERE user = ?1 AND course = ?2";
            transaction.execute(sql, params![user, id]).await?;
        }
        Removed::Module(module) => {
            let ids = module.formerly.iter().chain([&module.id]);
            let sql = "DELETE FROM module_enrollment WHERE user = ?1
                AND module IN (SELECT value FROM json_each(?2))";
            let ids = list(ids.map(String::as_str));
            transaction.execute(sql, params![user, ids]).await?;
        }
    }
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
            "DELETE FROM module_enrollment WHERE user = ?1 AND explicit = 0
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
    let sql = "SELECT 1, course, 1 FROM course_enrollment WHERE user = ?1
        UNION ALL SELECT 0, module, explicit FROM module_enrollment WHERE user = ?1";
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

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[tokio::test]
    async fn only_what_is_needed_stays() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let k = Item::Course(&catalog.courses["k"]);
        let module = |id| Item::Module(catalog.module(id));
        let gone = |id| Removed::Module(catalog.module(id));
        let abc = ids(&["a", "b", "c"]);
        for user in [1, 2] {
            add(&db, user, &catalog, k, &abc).await.unwrap();
            assert_eq!(modules(&db, user).await, "abc");
        }
        let ab = ids(&["a", "b"]);
        add(&db, 1, &catalog, module("d"), &ab).await.unwrap();
        assert_eq!(modules(&db, 1).await, "abcd");

        // The other module still needs the first two.
        remove(&db, 1, &catalog, Removed::Course("k"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "abd");
        // Picked by the reader, so it stays.
        add(&db, 1, &catalog, module("a"), &[]).await.unwrap();
        remove(&db, 1, &catalog, gone("d")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "a");
        remove(&db, 1, &catalog, gone("a")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "");
        assert_eq!(modules(&db, 2).await, "abc");

        // Part of a course, but the reader doesn't want it.
        remove(&db, 2, &catalog, gone("a")).await.unwrap();
        assert_eq!(modules(&db, 2).await, "bc");
    }

    #[tokio::test]
    async fn readers_choose_what_is_added() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let sql = "INSERT INTO known_module (user, module) VALUES (1, 'a')";
        db.execute(sql, ()).await.unwrap();
        let c = Item::Module(catalog.module("c"));
        // One that they know, one that is needed, one that isn't, and nonsense.
        let chosen = ids(&["a", "b", "e", "x"]);
        add(&db, 1, &catalog, c, &chosen).await.unwrap();
        assert_eq!(modules(&db, 1).await, "bce");
        let gone = Removed::Module(catalog.module("c"));
        remove(&db, 1, &catalog, gone).await.unwrap();
        assert_eq!(modules(&db, 1).await, "e");

        add(&db, 2, &catalog, c, &[]).await.unwrap();
        assert_eq!(modules(&db, 2).await, "c");
    }

    #[tokio::test]
    async fn former_ids_can_be_removed() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let sql = "INSERT INTO module_enrollment (user, module, explicit) VALUES (1, 'old', 1)";
        db.execute(sql, ()).await.unwrap();
        let gone = Removed::Module(catalog.module("a"));
        remove(&db, 1, &catalog, gone).await.unwrap();
        assert_eq!(modules(&db, 1).await, "");
    }
}
