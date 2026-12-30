//! What readers have enrolled in, as part of their account.
//!
//! `PUT` on `/api/plan/course/<id>` and `/api/plan/module/<id>` adds something
//! to the plan. It comes with a [`Selection`]: which modules to add as well, and
//! which to skip. Skipped ones are part of the plan too, so that they are back
//! when the reader changes their mind.
//!
//! `POST` on the same path with `/unenroll` removes it. Some modules may only be
//! there because of it, and `/unneeded/<language>` lists them, never those that
//! the reader picked. The request to unenroll says which of them to remove too.
//!
//! `PUT` and `DELETE` on `/api/plan/active/<id>` say whether the reader is
//! learning a module of their plan now. Only they decide that.
//!
//! All changes return the account afterwards. `/api/account` has the plan too.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use axum_extra::extract::cookie::CookieJar;
use common::catalog::{Catalog, Course, Module};
use frontend::{
    assemble::{self, catalog},
    language,
    plan::{Plan, Selection},
};
use libsql::{Connection, TransactionBehavior, params};
use serde::Serialize;

use crate::{
    accounts, database,
    login::{self, Logins},
    progress,
    site::{in_language, in_original},
};

pub fn routes() -> Router<Logins> {
    Router::new()
        .route("/api/plan/course/{id}", put(add_course))
        .route("/api/plan/module/{id}", put(add_module))
        .route("/api/plan/course/{id}/unenroll", post(leave_course))
        .route("/api/plan/module/{id}/unenroll", post(leave_module))
        .route(
            "/api/plan/course/{id}/unneeded/{language}",
            get(unneeded_after_course),
        )
        .route(
            "/api/plan/module/{id}/unneeded/{language}",
            get(unneeded_after_module),
        )
        .route("/api/plan/active/{id}", put(activate).delete(activate))
}

async fn add_course(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(selection): Json<Selection>,
) -> Response {
    let Some(course) = original().courses.get(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        add(
            &connection,
            user,
            original(),
            Item::Course(course),
            &selection,
        )
        .await?;
        Ok(accounts::me(&connection, user).await?)
    };
    answer(change.await)
}

async fn add_module(
    State(logins): State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(selection): Json<Selection>,
) -> Response {
    let Some(module) = original().resolve(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        add(
            &connection,
            user,
            original(),
            Item::Module(module),
            &selection,
        )
        .await?;
        Ok(accounts::me(&connection, user).await?)
    };
    answer(change.await)
}

/// Also works for courses that don't exist any more.
async fn leave_course(
    logins: State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(also): Json<Vec<String>>,
) -> Response {
    leave(logins, jar, Left::Course(&id), &also).await
}

async fn leave_module(
    logins: State<Logins>,
    Path(id): Path<String>,
    jar: CookieJar,
    Json(also): Json<Vec<String>>,
) -> Response {
    match original().resolve(&id) {
        Some(module) => leave(logins, jar, Left::Module(module), &also).await,
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn leave(
    State(logins): State<Logins>,
    jar: CookieJar,
    item: Left<'_>,
    also: &[String],
) -> Response {
    let change = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        remove(&connection, user, original(), item, also).await?;
        Ok(accounts::me(&connection, user).await?)
    };
    answer(change.await)
}

async fn unneeded_after_course(
    logins: State<Logins>,
    Path((id, language)): Path<(String, String)>,
    jar: CookieJar,
) -> Response {
    unneeded_after(logins, jar, Left::Course(&id), &language).await
}

async fn unneeded_after_module(
    logins: State<Logins>,
    Path((id, language)): Path<(String, String)>,
    jar: CookieJar,
) -> Response {
    match original().resolve(&id) {
        Some(module) => unneeded_after(logins, jar, Left::Module(module), &language).await,
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn unneeded_after(
    State(logins): State<Logins>,
    jar: CookieJar,
    item: Left<'_>,
    language: &str,
) -> Response {
    let Some(language) = language::find(language) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let look = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        let ids = unneeded(&saved(&connection, user).await?, original(), item);
        Ok(Some(in_language(language, || assemble::unneeded(&ids))))
    };
    answer(look.await)
}

async fn activate(
    State(logins): State<Logins>,
    method: Method,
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
        set_active(&connection, user, module, method == Method::PUT).await?;
        Ok(accounts::me(&connection, user).await?)
    };
    answer(change.await)
}

fn answer(result: Result<Option<impl Serialize>, login::Error>) -> Response {
    match result {
        Ok(Some(result)) => Json(result).into_response(),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't use a plan: {error}");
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

/// Adds it together with the modules that the reader selected. Those that they
/// are done with are left out.
async fn add(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    item: Item<'_>,
    selection: &Selection,
) -> Result<(), database::Error> {
    let done = progress::all(connection, user).await?;
    let find = |ids: &[String]| -> BTreeSet<&str> {
        let modules = ids.iter().filter_map(|id| catalog.resolve(id));
        let open = modules.filter(|m| !m.is_done(&done));
        open.map(|m| m.id.as_str()).collect()
    };
    let (mut chosen, mut skipped) = (find(&selection.modules), find(&selection.skip));
    if let Item::Module(module) = item {
        chosen.insert(&module.id);
    }
    skipped.retain(|id| !chosen.contains(id));

    // Everything besides that was picked for its own sake, such as something
    // that only helps.
    let mut needed: BTreeSet<_> = chosen
        .iter()
        .flat_map(|id| catalog.foundations(id))
        .collect();
    match item {
        Item::Course(course) => needed.extend(catalog.needed_for(course)),
        Item::Module(module) => {
            needed.remove(module.id.as_str());
        }
    }
    let unskip = chosen.iter().flat_map(|id| {
        let module = catalog.module(id);
        module.formerly.iter().chain([&module.id])
    });
    let unskip = list(unskip.map(String::as_str));
    let (mut needed, picked): (Vec<&str>, Vec<&str>) =
        chosen.into_iter().partition(|id| needed.contains(id));
    needed.extend(&skipped);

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
    transaction
        .execute(
            "DELETE FROM known_module WHERE user = ?1
            AND module IN (SELECT value FROM json_each(?2))",
            params![user, unskip],
        )
        .await?;
    transaction
        .execute(
            "INSERT INTO known_module (user, module)
            SELECT ?1, value FROM json_each(?2) WHERE true ON CONFLICT DO NOTHING",
            params![user, list(skipped)],
        )
        .await?;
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

/// What readers unenroll from.
#[derive(Clone, Copy)]
enum Left<'a> {
    /// By id, since it may not exist any more.
    Course(&'a str),
    Module(&'a Module),
}

/// Removes it, and those modules of `also` that nothing needs without it. The
/// others stay, because the reader wants to keep them.
async fn remove(
    connection: &Connection,
    user: i64,
    catalog: &Catalog,
    item: Left<'_>,
    also: &[String],
) -> Result<(), database::Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let unneeded = unneeded(&saved(&transaction, user).await?, catalog, item);
    let (gone, kept): (Vec<&str>, Vec<&str>) = unneeded
        .into_iter()
        .partition(|id| also.iter().any(|a| a == id));
    // From now on they are there for their own sake, or because of each other.
    let needed: BTreeSet<_> = kept.iter().flat_map(|id| catalog.foundations(id)).collect();
    let picked = kept.into_iter().filter(|id| !needed.contains(id));
    let with_former = |id: &str| {
        let module = catalog.module(id);
        module.formerly.iter().chain([&module.id])
    };
    let mut gone: Vec<_> = gone.into_iter().flat_map(with_former).collect();
    match item {
        Left::Course(id) => {
            let sql = "DELETE FROM course_enrollment WHERE user = ?1 AND course = ?2";
            transaction.execute(sql, params![user, id]).await?;
        }
        Left::Module(module) => gone.extend(with_former(&module.id)),
    }
    let sql = "DELETE FROM module_enrollment WHERE user = ?1
        AND module IN (SELECT value FROM json_each(?2))";
    let gone = list(gone.into_iter().map(String::as_str));
    transaction.execute(sql, params![user, gone]).await?;
    let sql = "UPDATE module_enrollment SET explicit = 1 WHERE user = ?1
        AND module IN (SELECT value FROM json_each(?2))";
    let picked = list(picked.flat_map(with_former).map(String::as_str));
    transaction.execute(sql, params![user, picked]).await?;
    transaction.commit().await?;
    Ok(())
}

/// Modules that the reader didn't pick, and that nothing else in the plan needs
/// once this is gone. With their current ids, in the order in which to learn them.
fn unneeded<'a>(
    (courses, modules): &Saved,
    catalog: &'a Catalog,
    without: Left<'_>,
) -> Vec<&'a str> {
    let stays = |module: &&Module| !matches!(without, Left::Module(m) if m.id == module.id);
    let with = |explicit| {
        let same = modules.iter().filter(move |(_, e)| *e == explicit);
        same.filter_map(|(id, _)| catalog.resolve(id)).filter(stays)
    };
    let mut needed = BTreeSet::new();
    let others = courses
        .iter()
        .filter(|id| !matches!(without, Left::Course(c) if c == *id));
    for course in others.filter_map(|id| catalog.courses.get(id)) {
        needed.extend(catalog.needed_for(course));
    }
    for module in with(true) {
        needed.insert(module.id.as_str());
        needed.extend(catalog.foundations(&module.id));
    }
    let mut found: Vec<_> = with(false).map(|m| m.id.as_str()).collect();
    found.retain(|id| !needed.contains(id));
    let order = catalog.in_order();
    found.sort_by_key(|id| (order.iter().position(|m| m.id == *id), *id));
    found.dedup();
    found
}

/// Changes nothing if the module isn't in the plan. Doing the same again keeps
/// the first date.
async fn set_active(
    connection: &Connection,
    user: i64,
    module: &Module,
    active: bool,
) -> Result<(), database::Error> {
    let ids = module.formerly.iter().chain([&module.id]);
    connection
        .execute(
            "UPDATE module_enrollment
            SET active_since = CASE WHEN ?3 THEN coalesce(active_since, unixepoch()) END
            WHERE user = ?1 AND module IN (SELECT value FROM json_each(?2))",
            params![user, list(ids.map(String::as_str)), i64::from(active)],
        )
        .await?;
    Ok(())
}

/// Ids of courses, and of modules with whether the reader picked them, as they
/// are in the database.
type Saved = (Vec<String>, Vec<(String, bool)>);

async fn saved(connection: &Connection, user: i64) -> Result<Saved, database::Error> {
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
    let current = |id: &String| catalog.resolve(id).map(|m| m.id.clone());
    let sql = "SELECT module FROM module_enrollment WHERE user = ?1 AND active_since IS NOT NULL";
    let mut rows = connection.query(sql, [user]).await?;
    let mut active = BTreeSet::new();
    while let Some(row) = rows.next().await? {
        active.extend(current(&row.get(0)?));
    }
    Ok(Plan {
        courses: courses.into_iter().collect(),
        modules: modules.iter().filter_map(|(id, _)| current(id)).collect(),
        picked: modules
            .iter()
            .filter(|(_, explicit)| *explicit)
            .filter_map(|(id, _)| current(id))
            .collect(),
        active,
    })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    /// The course `k` has `a`, `b` and `c`, which build on each other. `d` needs
    /// `b`, and `e` needs nothing. The course `l` builds on `k`, and has `d`.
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
                "---\ntitle: K\nmodules: [a, b, c]\n---\nText".to_owned(),
            ),
            (
                "s/courses/l.md".to_owned(),
                "---\ntitle: L\nbuilds_on: [k]\nmodules: [d]\n---\nText".to_owned(),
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

    fn select(modules: &[&str], skip: &[&str]) -> Selection {
        let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect();
        Selection {
            modules: ids(modules),
            skip: ids(skip),
        }
    }

    /// Together with everything that nothing needs any more.
    async fn leave_all(
        db: &Connection,
        user: i64,
        catalog: &Catalog,
        item: Left<'_>,
    ) -> Result<(), database::Error> {
        let also = unneeded(&saved(db, user).await?, catalog, item);
        let also: Vec<_> = also.into_iter().map(str::to_owned).collect();
        remove(db, user, catalog, item, &also).await
    }

    #[tokio::test]
    async fn readers_choose_what_is_removed() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let k = Item::Course(&catalog.courses["k"]);
        add(&db, 1, &catalog, k, &select(&["a", "b", "c"], &[]))
            .await
            .unwrap();
        let without_k = Left::Course("k");
        let all = saved(&db, 1).await.unwrap();
        assert_eq!(unneeded(&all, &catalog, without_k), ["a", "b", "c"]);
        // Looking changes nothing, and what is still needed can't be removed.
        assert_eq!(modules(&db, 1).await, "abc");
        let without_c = Left::Module(catalog.module("c"));
        assert!(unneeded(&all, &catalog, without_c).is_empty());

        let gone = ["c".to_owned(), "nope".to_owned()];
        remove(&db, 1, &catalog, without_k, &gone).await.unwrap();
        // One of them was kept for its own sake, and the other because of that.
        let (courses, mut kept) = saved(&db, 1).await.unwrap();
        kept.sort();
        assert!(courses.is_empty());
        assert_eq!(kept, [("a".to_owned(), false), ("b".to_owned(), true)]);
    }

    #[tokio::test]
    async fn only_what_is_needed_stays() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let k = Item::Course(&catalog.courses["k"]);
        let module = |id| Item::Module(catalog.module(id));
        let gone = |id| Left::Module(catalog.module(id));
        let abc = select(&["a", "b", "c"], &[]);
        for user in [1, 2] {
            add(&db, user, &catalog, k, &abc).await.unwrap();
            assert_eq!(modules(&db, user).await, "abc");
        }
        let ab = select(&["a", "b"], &[]);
        add(&db, 1, &catalog, module("d"), &ab).await.unwrap();
        assert_eq!(modules(&db, 1).await, "abcd");

        // The other module still needs the first two.
        leave_all(&db, 1, &catalog, Left::Course("k"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "abd");
        // Picked by the reader, so it stays.
        add(&db, 1, &catalog, module("a"), &Selection::default())
            .await
            .unwrap();
        leave_all(&db, 1, &catalog, gone("d")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "a");
        leave_all(&db, 1, &catalog, gone("a")).await.unwrap();
        assert_eq!(modules(&db, 1).await, "");
        assert_eq!(modules(&db, 2).await, "abc");

        // Part of a course, but the reader doesn't want it.
        leave_all(&db, 2, &catalog, gone("a")).await.unwrap();
        assert_eq!(modules(&db, 2).await, "bc");
    }

    #[tokio::test]
    async fn courses_keep_what_they_build_on() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let course = |id: &str| Item::Course(&catalog.courses[id]);
        let abc = select(&["a", "b", "c"], &[]);
        add(&db, 1, &catalog, course("k"), &abc).await.unwrap();
        let abd = select(&["a", "b", "d"], &[]);
        add(&db, 1, &catalog, course("l"), &abd).await.unwrap();
        leave_all(&db, 1, &catalog, Left::Course("k"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "abd");
        // They are only there because of the course.
        leave_all(&db, 1, &catalog, Left::Course("l"))
            .await
            .unwrap();
        assert_eq!(modules(&db, 1).await, "");
    }

    #[tokio::test]
    async fn readers_choose_what_is_added() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let c = Item::Module(catalog.module("c"));
        // One that is needed, one that isn't, and nonsense.
        let chosen = select(&["b", "e", "x"], &[]);
        add(&db, 1, &catalog, c, &chosen).await.unwrap();
        assert_eq!(modules(&db, 1).await, "bce");
        let gone = Left::Module(catalog.module("c"));
        leave_all(&db, 1, &catalog, gone).await.unwrap();
        assert_eq!(modules(&db, 1).await, "e");

        let nothing = Selection::default();
        add(&db, 2, &catalog, c, &nothing).await.unwrap();
        assert_eq!(modules(&db, 2).await, "c");
    }

    #[tokio::test]
    async fn skipping_can_be_undone() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let skipped = async || Vec::from_iter(progress::all(&db, 1).await.unwrap()).concat();
        // With the former id of `a`, which only the example knows.
        let sql = "INSERT INTO known_module (user, module) VALUES (1, 'old')";
        db.execute(sql, ()).await.unwrap();
        let k = Item::Course(&catalog.courses["k"]);
        let selection = select(&["a", "c"], &["b"]);
        add(&db, 1, &catalog, k, &selection).await.unwrap();
        assert_eq!(modules(&db, 1).await, "abc");
        assert_eq!(skipped().await, "b");
        // Whoever enrolls in it doesn't skip it any more.
        let b = Item::Module(catalog.module("b"));
        let both = select(&[], &["b"]);
        add(&db, 1, &catalog, b, &both).await.unwrap();
        assert_eq!(skipped().await, "");
    }

    #[tokio::test]
    async fn only_modules_in_the_plan_can_be_active() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let shell = original().module("cs-base-shell");
        let active = async |user| Vec::from_iter(all(&db, user).await.unwrap().active).concat();
        set_active(&db, 1, shell, true).await.unwrap();
        assert_eq!(active(1).await, "");

        let sql = "INSERT INTO module_enrollment (user, module, explicit)
            VALUES (1, 'cs-shell', 1), (2, 'cs-base-shell', 1)";
        db.execute(sql, ()).await.unwrap();
        set_active(&db, 1, shell, true).await.unwrap();
        // The first date stays.
        let sql = "UPDATE module_enrollment SET active_since = 5 WHERE user = 1";
        db.execute(sql, ()).await.unwrap();
        set_active(&db, 1, shell, true).await.unwrap();
        let sql = "SELECT active_since FROM module_enrollment WHERE user = 1";
        let mut rows = db.query(sql, ()).await.unwrap();
        let since: i64 = rows.next().await.unwrap().unwrap().get(0).unwrap();
        drop(rows);
        assert_eq!(since, 5);
        assert_eq!(active(1).await, "cs-base-shell");
        assert!(all(&db, 1).await.unwrap().picked.contains("cs-base-shell"));
        assert_eq!(active(2).await, "");

        set_active(&db, 1, shell, false).await.unwrap();
        assert_eq!(active(1).await, "");
        assert_eq!(modules(&db, 1).await, "cs-shell");
    }

    #[tokio::test]
    async fn former_ids_can_be_removed() {
        let folder = TempDir::new().unwrap();
        let (db, catalog) = (open(&folder).await, example());
        let sql = "INSERT INTO module_enrollment (user, module, explicit) VALUES (1, 'old', 1)";
        db.execute(sql, ()).await.unwrap();
        let gone = Left::Module(catalog.module("a"));
        leave_all(&db, 1, &catalog, gone).await.unwrap();
        assert_eq!(modules(&db, 1).await, "");
    }
}
