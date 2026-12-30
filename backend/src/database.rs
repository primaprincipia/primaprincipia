//! Connects to the database, and keeps its tables up to date.
//!
//! In production, this is Bunny Database, which speaks libSQL over the network.
//! Bunny sets `BUNNY_DATABASE_URL` and `BUNNY_DATABASE_AUTH_TOKEN`. Everywhere
//! else it is a file, so nobody needs an account with Bunny to work on the site.
//!
//! Lessons don't need the database. If it is missing or can't be reached, only
//! what depends on it fails, and it is tried again with the next request.

use std::{fmt, sync::Arc, time::Duration};

use libsql::{Builder, Connection, TransactionBehavior};
use tokio::{sync::OnceCell, time::timeout};

/// Used during development. `cargo clean` removes it.
const LOCAL: &str = "file:target/database.sqlite";

/// How long connecting and updating the tables may take.
const PATIENCE: Duration = Duration::from_secs(10);

/// Changes to the tables, each with a name, in the order they are made. Only add
/// to the end, because the earlier ones have already run in production.
///
/// During a deployment, the previous version of the server still runs for a
/// while. So every change has to work with that one too: add a column first, and
/// remove the old one with a later deployment.
const MIGRATIONS: &[Migration] = &[
    ("accounts", include_str!("../migrations/0001_accounts.sql")),
    ("progress", include_str!("../migrations/0002_progress.sql")),
    ("language", include_str!("../migrations/0003_language.sql")),
    (
        "enrollment",
        include_str!("../migrations/0004_enrollment.sql"),
    ),
    ("active", include_str!("../migrations/0005_active.sql")),
    ("exam", include_str!("../migrations/0006_exam.sql")),
    ("cards", include_str!("../migrations/0007_cards.sql")),
    ("schedule", include_str!("../migrations/0008_schedule.sql")),
];

type Migration = (&'static str, &'static str);

#[derive(Clone)]
pub struct Database(Arc<Inner>);

struct Inner {
    database: libsql::Database,
    is_file: bool,
    migrations: &'static [Migration],
    migrated: OnceCell<()>,
}

#[derive(Debug)]
pub enum Error {
    Database(libsql::Error),
    TooSlow,
}

impl From<libsql::Error> for Error {
    fn from(error: libsql::Error) -> Self {
        Self::Database(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Database(error) => error.fmt(f),
            Self::TooSlow => write!(f, "no answer after {PATIENCE:?}"),
        }
    }
}

impl std::error::Error for Error {}

impl Database {
    /// The database from the environment. In production there is none without an
    /// address, because a file would be lost with the next deployment.
    pub async fn from_environment(production: bool) -> Result<Option<Self>, Error> {
        let setting = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
        let url = match setting("BUNNY_DATABASE_URL") {
            Some(url) => url,
            None if production => return Ok(None),
            None => LOCAL.to_owned(),
        };
        let token = setting("BUNNY_DATABASE_AUTH_TOKEN").unwrap_or_default();
        Self::open(&url, token, MIGRATIONS).await.map(Some)
    }

    /// An empty one with all tables, in a folder that the test keeps.
    #[cfg(test)]
    pub async fn test(folder: &tempfile::TempDir) -> Self {
        let url = format!("file:{}", folder.path().join("test.sqlite").display());
        Self::open(&url, String::new(), MIGRATIONS).await.unwrap()
    }

    /// Doesn't connect yet, so this works even if the database is down.
    async fn open(
        url: &str,
        token: String,
        migrations: &'static [Migration],
    ) -> Result<Self, Error> {
        let file = url.strip_prefix("file:");
        let database = match file {
            Some(path) => Builder::new_local(path).build().await?,
            None => Builder::new_remote(url.to_owned(), token).build().await?,
        };
        Ok(Self(Arc::new(Inner {
            database,
            is_file: file.is_some(),
            migrations,
            migrated: OnceCell::new(),
        })))
    }

    /// A connection to a database whose tables are up to date.
    pub async fn connect(&self) -> Result<Connection, Error> {
        let connection = self.0.database.connect()?;
        if self.0.is_file {
            // Bunny does both by itself.
            connection.busy_timeout(PATIENCE)?;
            connection.execute("PRAGMA foreign_keys = ON", ()).await?;
        }
        let migrate = || async {
            timeout(PATIENCE, migrate(&connection, self.0.migrations))
                .await
                .map_err(|_| Error::TooSlow)?
        };
        self.0.migrated.get_or_try_init(migrate).await?;
        Ok(connection)
    }
}

/// Makes all changes that are still missing, or none if one of them fails.
///
/// Several servers may start at once. The transaction is immediate, so only one
/// of them makes the changes, and the others wait and then find nothing to do.
async fn migrate(connection: &Connection, migrations: &[Migration]) -> Result<(), Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS migration (
                name TEXT PRIMARY KEY,
                at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            ) STRICT",
            (),
        )
        .await?;
    for (name, sql) in migrations {
        let made = transaction
            .execute(
                "INSERT INTO migration (name) VALUES (?1) ON CONFLICT DO NOTHING",
                [*name],
            )
            .await?;
        if made == 1 {
            transaction.execute_batch(sql).await?;
            tracing::info!("changed the database: {name}");
        }
    }
    transaction.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    const ONE: Migration = (
        "one",
        "CREATE TABLE a (id INTEGER PRIMARY KEY) STRICT;
        CREATE TABLE b (a INTEGER NOT NULL REFERENCES a ON DELETE CASCADE) STRICT;",
    );
    const TWO: Migration = ("two", "INSERT INTO a VALUES (1); INSERT INTO b VALUES (1);");
    const BROKEN: Migration = (
        "broken",
        "INSERT INTO a VALUES (2); INSERT INTO nope VALUES (1);",
    );

    async fn open(folder: &TempDir, migrations: &'static [Migration]) -> Database {
        let url = format!("file:{}", folder.path().join("test.sqlite").display());
        Database::open(&url, String::new(), migrations)
            .await
            .unwrap()
    }

    async fn count(connection: &Connection, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        let mut rows = connection.query(&sql, ()).await.unwrap();
        rows.next().await.unwrap().unwrap().get(0).unwrap()
    }

    #[tokio::test]
    async fn changes_are_made_once() {
        let folder = TempDir::new().unwrap();
        open(&folder, &[ONE]).await.connect().await.unwrap();
        for _ in 0..2 {
            let connection = open(&folder, &[ONE, TWO]).await.connect().await.unwrap();
            assert_eq!(count(&connection, "a").await, 1);
            assert_eq!(count(&connection, "migration").await, 2);
        }
        // An older server doesn't mind changes that it doesn't know.
        open(&folder, &[ONE]).await.connect().await.unwrap();
    }

    #[tokio::test]
    async fn a_broken_change_leaves_nothing_behind() {
        let folder = TempDir::new().unwrap();
        let broken = open(&folder, &[ONE, TWO, BROKEN]).await;
        assert!(broken.connect().await.is_err());
        let connection = open(&folder, &[ONE]).await.connect().await.unwrap();
        assert_eq!(count(&connection, "a").await, 0);
        assert_eq!(count(&connection, "migration").await, 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn servers_can_start_at_once() {
        let folder = TempDir::new().unwrap();
        let mut servers = tokio::task::JoinSet::new();
        for _ in 0..8 {
            let database = open(&folder, &[ONE, TWO]).await;
            servers.spawn(async move { database.connect().await.map(|_| ()) });
        }
        for result in servers.join_all().await {
            result.unwrap();
        }
    }

    #[tokio::test]
    async fn an_unreachable_database_fails_and_is_tried_again() {
        let folder = TempDir::new().unwrap();
        let missing = folder.path().join("later");
        let url = format!("file:{}", missing.join("test.sqlite").display());
        let database = Database::open(&url, String::new(), &[ONE]).await.unwrap();
        assert!(database.connect().await.is_err());
        std::fs::create_dir(missing).unwrap();
        assert!(database.connect().await.is_ok());

        let nobody = "http://127.0.0.1:9";
        let database = Database::open(nobody, String::new(), &[]).await.unwrap();
        assert!(database.connect().await.is_err());
    }

    /// Production uses the network, which behaves differently from a file. Needs
    /// an empty libSQL server, which CI has.
    #[tokio::test(flavor = "multi_thread")]
    async fn it_works_over_the_network() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("skipped, because TEST_DATABASE_URL is not set");
            return;
        };
        let open = |migrations| Database::open(&url, String::new(), migrations);
        let broken = open(&[ONE, TWO, BROKEN]).await.unwrap();
        assert!(broken.connect().await.is_err());
        let mut servers = tokio::task::JoinSet::new();
        for _ in 0..4 {
            let database = open(&[ONE, TWO]).await.unwrap();
            servers.spawn(async move { database.connect().await.map(|_| ()) });
        }
        for result in servers.join_all().await {
            result.unwrap();
        }
        let connection = open(&[ONE, TWO]).await.unwrap().connect().await.unwrap();
        assert_eq!(count(&connection, "migration").await, 2);
        connection.execute("DELETE FROM a", ()).await.unwrap();
        assert_eq!(count(&connection, "b").await, 0, "foreign keys are on");
    }
}
