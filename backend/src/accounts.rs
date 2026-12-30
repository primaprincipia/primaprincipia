//! Accounts, how people log in to them, and who is logged in. All queries for
//! that are here.

use frontend::account::Me;
use libsql::{Connection, Rows, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use crate::{database::Error, plan, progress};

/// How long someone stays logged in.
pub const SESSION_SECONDS: i64 = 90 * 24 * 60 * 60;

/// Who someone is, according to a provider.
#[derive(Debug)]
pub struct Identity {
    pub provider: &'static str,
    pub subject: String,
    pub name: String,
    /// Only if the provider has checked it.
    pub email: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Entry {
    /// Id of the account.
    Allowed(i64),
    /// There is an account with this email address, but with another provider.
    /// An address alone lets nobody in, so they have to log in there first.
    Exists { with: String },
    /// Asked to connect a login that belongs to a different account.
    Taken,
}

/// Finds or creates the account for someone. With `connect`, the login is added
/// to that account instead.
pub async fn enter(
    connection: &Connection,
    identity: &Identity,
    connect: Option<i64>,
) -> Result<Entry, Error> {
    // Immediate, so that logging in twice at once can't create two accounts.
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let known = transaction
        .query(
            "SELECT user FROM login WHERE provider = ?1 AND subject = ?2",
            params![identity.provider, identity.subject.as_str()],
        )
        .await?;
    if let Some(user) = id(known).await? {
        transaction.rollback().await?;
        return Ok(match connect {
            Some(other) if other != user => Entry::Taken,
            _ => Entry::Allowed(user),
        });
    }

    let same_email = transaction
        .query(
            "SELECT id FROM user WHERE email = ?1",
            params![identity.email.as_deref()],
        )
        .await?;
    let same_email = id(same_email).await?;
    if let Some(owner) = same_email.filter(|owner| connect != Some(*owner)) {
        let mut logins = transaction
            .query(
                "SELECT provider FROM login WHERE user = ?1 ORDER BY created_at",
                [owner],
            )
            .await?;
        let with = logins.next().await?.map(|row| row.get(0)).transpose()?;
        let with = with.unwrap_or_default();
        drop(logins);
        transaction.rollback().await?;
        return Ok(Entry::Exists { with });
    }

    let user = match connect {
        Some(user) => user,
        None => {
            transaction
                .execute(
                    "INSERT INTO user (name, email) VALUES (?1, ?2)",
                    params![identity.name.as_str(), identity.email.as_deref()],
                )
                .await?;
            transaction.last_insert_rowid()
        }
    };
    transaction
        .execute(
            "INSERT INTO login (provider, subject, user) VALUES (?1, ?2, ?3)",
            params![identity.provider, identity.subject.as_str(), user],
        )
        .await?;
    transaction.commit().await?;
    Ok(Entry::Allowed(user))
}

/// Remembers that someone is logged in, and forgets sessions that have ended.
pub async fn start_session(connection: &Connection, user: i64, token: &str) -> Result<(), Error> {
    connection
        .execute("DELETE FROM session WHERE valid_until <= unixepoch()", ())
        .await?;
    connection
        .execute(
            "INSERT INTO session (token_hash, user, valid_until) VALUES (?1, ?2, unixepoch() + ?3)",
            params![hash(token), user, SESSION_SECONDS],
        )
        .await?;
    Ok(())
}

pub async fn end_session(connection: &Connection, token: &str) -> Result<(), Error> {
    connection
        .execute("DELETE FROM session WHERE token_hash = ?1", [hash(token)])
        .await?;
    Ok(())
}

/// The account that a session belongs to.
pub async fn user(connection: &Connection, token: &str) -> Result<Option<i64>, Error> {
    let rows = connection
        .query(
            "SELECT user FROM session WHERE token_hash = ?1 AND valid_until > unixepoch()",
            [hash(token)],
        )
        .await?;
    id(rows).await
}

/// The language of the account. If it has none yet, that becomes the one that
/// the reader chose in this browser before.
pub async fn language(
    connection: &Connection,
    user: i64,
    chosen: Option<&str>,
) -> Result<Option<String>, Error> {
    let mut rows = connection
        .query(
            "UPDATE user SET language = coalesce(language, ?2) WHERE id = ?1 RETURNING language",
            params![user, chosen],
        )
        .await?;
    let row = rows.next().await?;
    Ok(row.map(|row| row.get(0)).transpose()?.flatten())
}

pub async fn set_language(connection: &Connection, user: i64, code: &str) -> Result<(), Error> {
    connection
        .execute(
            "UPDATE user SET language = ?2 WHERE id = ?1",
            params![user, code],
        )
        .await?;
    Ok(())
}

/// Everything that we store about someone, as JSON.
pub async fn data(connection: &Connection, user: i64) -> Result<Option<String>, Error> {
    let mut rows = connection
        .query(include_str!("accounts_data.sql"), [user])
        .await?;
    Ok(rows.next().await?.map(|row| row.get(0)).transpose()?)
}

/// Deletes the account and everything that belongs to it, because all other
/// tables refer to it with `ON DELETE CASCADE`.
pub async fn delete(connection: &Connection, user: i64) -> Result<(), Error> {
    connection
        .execute("DELETE FROM user WHERE id = ?1", [user])
        .await?;
    Ok(())
}

/// What the reader sees about their own account.
pub async fn me(connection: &Connection, user: i64) -> Result<Option<Me>, Error> {
    let mut rows = connection
        .query(
            "SELECT name, email, created_at FROM user WHERE id = ?1",
            [user],
        )
        .await?;
    let Some(row) = rows.next().await? else {
        return Ok(None);
    };
    let (name, email, joined) = (row.get(0)?, row.get(1)?, row.get(2)?);
    let mut rows = connection
        .query(
            "SELECT DISTINCT provider FROM login WHERE user = ?1 ORDER BY provider",
            [user],
        )
        .await?;
    let mut logins = Vec::new();
    while let Some(row) = rows.next().await? {
        logins.push(row.get(0)?);
    }
    let progress = progress::all(connection, user).await?;
    let plan = plan::all(connection, user).await?;
    Ok(Some(Me {
        name,
        email,
        logins,
        joined,
        progress,
        plan,
    }))
}

fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}

/// The first column of the first row, for queries that look for an id.
async fn id(mut rows: Rows) -> Result<Option<i64>, Error> {
    Ok(rows.next().await?.map(|row| row.get(0)).transpose()?)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    async fn open(folder: &TempDir) -> Connection {
        Database::test(folder).await.connect().await.unwrap()
    }

    fn github(subject: &str, email: Option<&str>) -> Identity {
        Identity {
            provider: "github",
            subject: subject.to_owned(),
            name: "Ada".to_owned(),
            email: email.map(str::to_owned),
        }
    }

    fn google(subject: &str, email: Option<&str>) -> Identity {
        let provider = "google";
        Identity {
            provider,
            ..github(subject, email)
        }
    }

    async fn allowed(connection: &Connection, who: &Identity, connect: Option<i64>) -> i64 {
        match enter(connection, who, connect).await.unwrap() {
            Entry::Allowed(user) => user,
            other => panic!("{other:?}"),
        }
    }

    #[tokio::test]
    async fn everyone_has_one_account() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let ada = allowed(&db, &github("1", Some("ada@example.org")), None).await;
        // Also after changing the address.
        let again = allowed(&db, &github("1", Some("new@example.org")), None).await;
        assert_eq!(ada, again);
        // The same id elsewhere is someone else, and so are people without one.
        let mut all = vec![ada];
        for who in [google("1", None), github("2", None), google("2", None)] {
            all.push(allowed(&db, &who, None).await);
        }
        all.dedup();
        assert_eq!(all.len(), 4);
    }

    #[tokio::test]
    async fn an_address_alone_lets_nobody_in() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let ada = allowed(&db, &github("1", Some("ada@example.org")), None).await;
        let same = google("9", Some("Ada@Example.org"));
        let exists = Entry::Exists {
            with: "github".to_owned(),
        };
        assert_eq!(enter(&db, &same, None).await.unwrap(), exists);
        // Not even for someone who is logged in to a different account.
        let other = allowed(&db, &github("2", None), None).await;
        assert_eq!(enter(&db, &same, Some(other)).await.unwrap(), exists);

        assert_eq!(allowed(&db, &same, Some(ada)).await, ada);
        assert_eq!(allowed(&db, &same, None).await, ada);
        let me = me(&db, ada).await.unwrap().unwrap();
        assert_eq!(me.logins, ["github", "google"]);
        assert_eq!(enter(&db, &same, Some(other)).await.unwrap(), Entry::Taken);
    }

    #[tokio::test]
    async fn sessions_end() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let ada = allowed(&db, &github("1", None), None).await;
        for token in ["one", "two", "three"] {
            start_session(&db, ada, token).await.unwrap();
        }
        assert_eq!(user(&db, "one").await.unwrap(), Some(ada));
        assert_eq!(user(&db, "nope").await.unwrap(), None);
        end_session(&db, "one").await.unwrap();
        assert_eq!(user(&db, "one").await.unwrap(), None);
        db.execute(
            "UPDATE session SET valid_until = unixepoch() WHERE token_hash = ?1",
            [hash("two")],
        )
        .await
        .unwrap();
        assert_eq!(user(&db, "two").await.unwrap(), None);
        assert_eq!(user(&db, "three").await.unwrap(), Some(ada));
    }

    /// Tables with something about a reader, and what happens to it when the
    /// account is deleted.
    async fn personal(db: &Connection) -> Vec<(String, Option<String>)> {
        let mut rows = db
            .query(
                "SELECT t.name, f.on_delete FROM sqlite_schema t
                JOIN pragma_table_info(t.name) c ON c.name = 'user'
                LEFT JOIN pragma_foreign_key_list(t.name) f ON f.\"from\" = 'user'
                WHERE t.type = 'table'",
                (),
            )
            .await
            .unwrap();
        let mut tables = Vec::new();
        while let Some(row) = rows.next().await.unwrap() {
            tables.push((row.get(0).unwrap(), row.get(1).unwrap()));
        }
        assert!(tables.len() >= 4);
        tables
    }

    /// Also fails for tables and columns that are added later and are missing.
    #[tokio::test]
    async fn readers_get_all_their_data() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let ada = allowed(&db, &github("1", Some("ada@example.org")), None).await;
        let other = allowed(&db, &github("2", None), None).await;
        for user in [ada, other] {
            start_session(&db, user, &format!("token {user}"))
                .await
                .unwrap();
            for sql in [
                "INSERT INTO finished_lesson VALUES (?1, 'cs-base-shell', 'pipes', 0)",
                "INSERT INTO known_module VALUES (?1, 'cs-base-shell', 0)",
                "INSERT INTO passed_exam VALUES (?1, 'cs-base-shell', 0, 9, 10)",
                "INSERT INTO card_answer VALUES (?1, 'shell-wc', 0, 1)",
                "INSERT INTO study_time VALUES (?1, 1, 1080, 1140)",
                "INSERT INTO course_enrollment VALUES (?1, 'programming', 0)",
                "INSERT INTO module_enrollment VALUES (?1, 'cs-base-shell', 0, 1, 0)",
            ] {
                db.execute(sql, [user]).await.unwrap();
            }
        }
        let data = data(&db, ada).await.unwrap().unwrap();
        let data: serde_json::Value = serde_json::from_str(&data).unwrap();
        assert_eq!(data["email"], "ada@example.org");
        assert_eq!(data["finished_lesson"][0]["at"], "1970-01-01T00:00:00Z");

        let mut tables = vec![("user".to_owned(), &data)];
        for (table, _) in personal(&db).await {
            // Nothing of the other reader.
            assert_eq!(data[&table].as_array().map(Vec::len), Some(1), "{table}");
            tables.push((table.clone(), &data[&table][0]));
        }
        for (table, entry) in tables {
            let sql = "SELECT name FROM pragma_table_info(?1)";
            let mut columns = db.query(sql, [table.as_str()]).await.unwrap();
            while let Some(row) = columns.next().await.unwrap() {
                let column: String = row.get(0).unwrap();
                if !["id", "user", "token_hash"].contains(&column.as_str()) {
                    assert!(entry.get(&column).is_some(), "{table}.{column}");
                }
            }
        }
    }

    /// Also fails for tables that are added later and forget about this.
    #[tokio::test]
    async fn nothing_is_left_of_a_deleted_account() {
        let folder = TempDir::new().unwrap();
        let db = open(&folder).await;
        let ada = allowed(&db, &github("1", None), None).await;
        let other = allowed(&db, &github("2", None), None).await;
        for (user, token) in [(ada, "one"), (ada, "two"), (other, "three")] {
            start_session(&db, user, token).await.unwrap();
        }
        delete(&db, ada).await.unwrap();
        assert_eq!(user(&db, "one").await.unwrap(), None);
        assert_eq!(user(&db, "two").await.unwrap(), None);
        assert_eq!(user(&db, "three").await.unwrap(), Some(other));
        assert_eq!(me(&db, ada).await.unwrap(), None);
        // Whoever comes back starts with a new account.
        let again = allowed(&db, &github("1", None), None).await;
        assert!(again != ada && again != other);

        for (table, rule) in personal(&db).await {
            assert_eq!(rule.as_deref(), Some("CASCADE"), "{table}");
        }
    }
}
