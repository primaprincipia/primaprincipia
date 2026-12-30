//! Which cards readers should review today, and how they answered.
//!
//! `GET` on `/api/cards/<language>/<offset>` answers with [`Due`]. The offset is
//! that of the reader's time zone, in minutes as browsers count it (negative to
//! the east), because a new day starts at their midnight.
//! `POST` on `/api/cards/<id>` saves whether an answer was right.
//!
//! Only the answers are stored. When a card comes next is worked out from them
//! with FSRS, so the method can change without losing anything.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use axum_extra::extract::cookie::CookieJar;
use frontend::{
    assemble,
    cards::{Due, LIMIT, Review},
    language,
};
use fsrs::FSRS;
use libsql::{Connection, params};

use crate::{
    database,
    login::{self, Logins},
    progress::current,
    site::{in_language, in_original},
};

/// Days since 1970 in the reader's time zone.
type Day = i64;

/// How likely it should be that the reader still knows a card when it comes back.
/// With more, they have to review a lot more often.
const RETENTION: f32 = 0.9;

static METHOD: LazyLock<FSRS> = LazyLock::new(FSRS::default);

pub fn routes() -> Router<Logins> {
    Router::new()
        .route("/api/cards/{language}/{offset}", get(due))
        .route("/api/cards/{card}", post(answer))
}

async fn due(
    State(logins): State<Logins>,
    Path((language, offset)): Path<(String, i64)>,
    jar: CookieJar,
) -> Response {
    let load = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        Ok::<_, login::Error>(Some(History::of(&connection, user).await?))
    };
    match load.await {
        Ok(Some(history)) => {
            let now = time::OffsetDateTime::now_utc().unix_timestamp();
            // No place on earth is further away.
            let offset = offset.clamp(-14 * 60, 14 * 60);
            let language = language::of(&format!("/{language}"));
            let due = in_language(language, || history.due(now, offset));
            Json(due).into_response()
        }
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't find out which cards are due: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

async fn answer(
    State(logins): State<Logins>,
    Path(card): Path<String>,
    jar: CookieJar,
    Json(correct): Json<bool>,
) -> StatusCode {
    if !in_original(|| assemble::cards().iter().any(|c| c.id == card)) {
        return StatusCode::NOT_FOUND;
    }
    let save = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(StatusCode::UNAUTHORIZED);
        };
        save(&connection, user, &card, correct).await?;
        Ok::<_, login::Error>(StatusCode::NO_CONTENT)
    };
    save.await.unwrap_or_else(|error| {
        tracing::error!("can't save an answer: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

async fn save(
    connection: &Connection,
    user: i64,
    card: &str,
    correct: bool,
) -> Result<(), database::Error> {
    let sql = "INSERT INTO card_answer (user, card, correct) VALUES (?1, ?2, ?3)
        ON CONFLICT DO NOTHING";
    connection
        .execute(sql, params![user, card, i64::from(correct)])
        .await?;
    Ok(())
}

/// What a reader has done so far, as far as it matters for their cards. All times
/// are in seconds since 1970.
struct History {
    /// When they finished each lesson, by its key.
    lessons: BTreeMap<String, i64>,
    /// Answers to each card, the oldest first.
    answers: BTreeMap<String, Vec<(i64, bool)>>,
}

impl History {
    async fn of(connection: &Connection, user: i64) -> Result<Self, database::Error> {
        let sql = "SELECT module || '/' || lesson, at FROM finished_lesson WHERE user = ?1
            ORDER BY at";
        let mut rows = connection.query(sql, [user]).await?;
        let mut lessons = BTreeMap::new();
        while let Some(row) = rows.next().await? {
            // It can be there twice, if the module got a new id in between.
            let key = current(&row.get::<String>(0)?);
            lessons.entry(key).or_insert(row.get(1)?);
        }
        let sql = "SELECT card, at, correct FROM card_answer WHERE user = ?1 ORDER BY at";
        let mut rows = connection.query(sql, [user]).await?;
        let mut answers: BTreeMap<_, Vec<_>> = BTreeMap::new();
        while let Some(row) = rows.next().await? {
            let answer = (row.get(1)?, row.get::<i64>(2)? != 0);
            answers.entry(row.get(0)?).or_default().push(answer);
        }
        Ok(Self { lessons, answers })
    }

    /// The cards of all finished lessons that are due, in the language of the
    /// request. Those that have waited for longest come first.
    fn due(&self, now: i64, offset: i64) -> Due {
        let day = |at: i64| (at - offset * 60).div_euclid(24 * 60 * 60);
        let today = day(now);
        let (mut due, mut next) = (Vec::new(), None::<Day>);
        for card in assemble::cards() {
            let Some(finished) = self.lessons.get(card.lesson) else {
                continue;
            };
            let answers = self.answers.get(card.id).map_or(&[][..], Vec::as_slice);
            let answers = answers.iter().map(|(at, correct)| (day(*at), *correct));
            let when = next_day(day(*finished), answers);
            if when <= today {
                due.push((when, card));
            } else {
                next = Some(next.map_or(when, |n| n.min(when)));
            }
        }
        due.sort_by_key(|(when, _)| *when);
        let answered: BTreeSet<_> = self
            .answers
            .iter()
            .filter(|(_, all)| all.iter().any(|(at, _)| day(*at) == today))
            .collect();
        let left = LIMIT.saturating_sub(answered.len());
        let waiting = due.len().saturating_sub(left);
        due.truncate(left);
        let cards = due.into_iter().map(|(_, card)| Review {
            id: card.id.to_owned(),
            question: card.question.clone(),
            lesson: card.link,
        });
        Due {
            cards: cards.collect(),
            waiting,
            next,
        }
    }
}

/// When a card is due: the day after its lesson, and then depending on the
/// answers. Only the first one of each day counts, because after that the reader
/// has just seen what is right.
fn next_day(finished: Day, answers: impl Iterator<Item = (Day, bool)>) -> Day {
    let mut due = finished + 1;
    let mut memory = None;
    let mut last = None;
    for (day, correct) in answers {
        if last.is_some_and(|last| day <= last) {
            continue;
        }
        let elapsed = last.map_or(0, |last| u32::try_from(day - last).unwrap_or(u32::MAX));
        // Only fails for numbers that don't come from here.
        let Ok(next) = METHOD.next_states(memory, RETENTION, elapsed) else {
            continue;
        };
        let (next, days) = if correct {
            let days = next.good.interval.round().max(1.) as i64;
            (next.good, days)
        } else {
            (next.again, 1)
        };
        due = day + days;
        memory = Some(next.memory);
        last = Some(day);
    }
    due
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::database::Database;

    const DAY: i64 = 24 * 60 * 60;

    #[test]
    fn right_answers_make_the_wait_longer() {
        assert_eq!(next_day(100, [].into_iter()), 101);
        let (mut answers, mut waits) = (Vec::new(), Vec::new());
        let mut due = 101;
        for _ in 0..6 {
            answers.push((due, true));
            let next = next_day(100, answers.iter().copied());
            waits.push(next - due);
            due = next;
        }
        assert!(waits.is_sorted_by(|a, b| a < b), "{waits:?}");
        assert!((2..10).contains(&waits[0]), "{waits:?}");

        // A wrong one brings it back the next day, and then more often than before.
        answers.push((due, false));
        assert_eq!(next_day(100, answers.iter().copied()), due + 1);
        answers.push((due + 1, true));
        let wait = next_day(100, answers.iter().copied()) - (due + 1);
        assert!(wait < waits[5], "{wait} {waits:?}");
    }

    #[test]
    fn only_the_first_answer_of_a_day_counts() {
        let once = next_day(100, [(101, false)].into_iter());
        let again = next_day(100, [(101, false), (101, true), (101, true)].into_iter());
        assert_eq!(once, again);
    }

    fn due(history: &History, now: i64, offset: i64) -> Due {
        in_language(language::of("/de"), || history.due(now, offset))
    }

    #[test]
    fn cards_come_the_day_after_the_lesson() {
        // Eleven in the evening in London, and the next morning in Tokyo.
        let late = 1000 * DAY + 23 * 60 * 60;
        let mut history = History {
            lessons: BTreeMap::from([("cs-base-shell/pipes".to_owned(), late)]),
            answers: BTreeMap::new(),
        };
        let today = due(&history, late, 0);
        assert!(today.cards.is_empty());
        assert_eq!((today.waiting, today.next), (0, Some(1001)));
        // Two hours later it's tomorrow in London, but still today in Tokyo.
        let later = late + 2 * 60 * 60;
        assert!(due(&history, later, -9 * 60).cards.is_empty());
        let cards = due(&history, later, 0).cards;
        assert!(cards.len() > 3);
        assert!(cards.iter().all(|c| c.lesson.url.starts_with("/de/")));

        // An answer takes one of them away until later.
        let id = cards[0].id.clone();
        history.answers.insert(id.clone(), vec![(later, true)]);
        let left = due(&history, later, 0);
        assert_eq!(left.cards.len(), cards.len() - 1);
        assert!(left.cards.iter().all(|c| c.id != id));
        assert!(left.next.unwrap() > 1002);

        // Without the lesson, there are none. Nor are there with only the exam.
        history.lessons = BTreeMap::from([("cs-base-shell/exam".to_owned(), late)]);
        let none = due(&history, later, 0);
        assert!(none.cards.is_empty() && none.next.is_none());
    }

    #[test]
    fn there_is_a_limit_for_each_day() {
        let now = 1000 * DAY;
        let answered = |i| (format!("retired-{i}"), vec![(now, true)]);
        let history = History {
            lessons: BTreeMap::from([("cs-base-shell/pipes".to_owned(), 0)]),
            answers: (0..LIMIT - 2).map(answered).collect(),
        };
        let today = due(&history, now, 0);
        assert_eq!(today.cards.len(), 2);
        assert!(today.waiting > 0);
        let tomorrow = due(&history, now + DAY, 0);
        assert_eq!(tomorrow.cards.len(), 2 + today.waiting);
    }

    #[tokio::test]
    async fn answers_belong_to_one_reader() {
        let folder = TempDir::new().unwrap();
        let db = Database::test(&folder).await.connect().await.unwrap();
        for sql in [
            "INSERT INTO user (name) VALUES ('Ada'), ('Eve')",
            // Once with the former id
            "INSERT INTO finished_lesson (user, module, lesson, at) VALUES
                (1, 'cs-shell', 'pipes', 20), (1, 'cs-base-shell', 'pipes', 40)",
        ] {
            db.execute(sql, ()).await.unwrap();
        }
        save(&db, 1, "shell-wc", false).await.unwrap();
        let ada = History::of(&db, 1).await.unwrap();
        assert_eq!(ada.lessons["cs-base-shell/pipes"], 20);
        assert!(!ada.answers["shell-wc"][0].1);
        let eve = History::of(&db, 2).await.unwrap();
        assert!(eve.lessons.is_empty() && eve.answers.is_empty());
    }
}
