//! Which lessons readers have planned for when.
//!
//! `GET` on `/api/schedule/<language>` answers with a [`Schedule`]. `PUT` on the
//! same path replaces their study times and time zone ([`Settings`]), and
//! answers with the new schedule.
//!
//! Only these settings are stored. The lessons are worked out from them, from the
//! active modules and from what the reader has finished. So a lesson that they
//! missed moves to the next time by itself.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use axum_extra::extract::cookie::CookieJar;
use common::catalog::{Catalog, EXAM};
use frontend::{
    assemble::catalog,
    content::Link,
    language,
    schedule::{Day, Planned, Schedule, Settings, StudyTime, problem},
};
use jiff::{Timestamp, tz::TimeZone};
use libsql::{Connection, TransactionBehavior, params};

use crate::{
    database,
    login::{self, Logins},
    plan,
    progress::{self, current},
    site::in_language,
};

/// How far ahead we plan, starting today.
const DAYS: Day = 28;

/// Nobody needs more, and it limits what someone can store.
const MOST_TIMES: usize = 50;

/// A day and minutes after its midnight, on the reader's clock.
type Moment = (Day, u32);

pub fn routes() -> Router<Logins> {
    Router::new().route("/api/schedule/{language}", get(show).put(change))
}

async fn show(logins: State<Logins>, language: Path<String>, jar: CookieJar) -> Response {
    respond(logins, language, jar, None).await
}

async fn change(
    logins: State<Logins>,
    language: Path<String>,
    jar: CookieJar,
    Json(settings): Json<Settings>,
) -> Response {
    let known = TimeZone::get(&settings.time_zone).is_ok();
    if !known || settings.times.len() > MOST_TIMES || problem(&settings.times).is_some() {
        return StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    respond(logins, language, jar, Some(settings)).await
}

/// Saves the settings if there are new ones.
async fn respond(
    State(logins): State<Logins>,
    Path(language): Path<String>,
    jar: CookieJar,
    settings: Option<Settings>,
) -> Response {
    let Some(language) = language::find(&language) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let look = async {
        let Some((connection, user)) = logins.reader(&jar).await? else {
            return Ok(None);
        };
        if let Some(settings) = settings {
            save(&connection, user, &settings).await?;
        }
        Ok::<_, login::Error>(Some(Reader::of(&connection, user).await?))
    };
    match look.await {
        Ok(Some(reader)) => {
            let now = Timestamp::now().as_second();
            Json(in_language(language, || reader.schedule(catalog(), now))).into_response()
        }
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            tracing::error!("can't use a schedule: {error}");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

async fn save(
    connection: &Connection,
    user: i64,
    settings: &Settings,
) -> Result<(), database::Error> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    transaction
        .execute(
            "UPDATE user SET time_zone = ?2 WHERE id = ?1",
            params![user, settings.time_zone.as_str()],
        )
        .await?;
    transaction
        .execute("DELETE FROM study_time WHERE user = ?1", [user])
        .await?;
    for time in &settings.times {
        transaction
            .execute(
                "INSERT INTO study_time (user, weekday, starts, ends) VALUES (?1, ?2, ?3, ?4)",
                params![user, time.weekday, time.from, time.to],
            )
            .await?;
    }
    transaction.commit().await?;
    Ok(())
}

/// Everything that the schedule depends on.
struct Reader {
    time_zone: Option<String>,
    /// In the order of the week.
    times: Vec<StudyTime>,
    /// Ids of modules.
    active: BTreeSet<String>,
    /// Keys as in the progress.
    done: BTreeSet<String>,
    /// When they finished lessons and passed exams, by key, in seconds since 1970.
    finished: BTreeMap<String, i64>,
}

impl Reader {
    async fn of(connection: &Connection, user: i64) -> Result<Self, database::Error> {
        let sql = "SELECT time_zone FROM user WHERE id = ?1";
        let mut rows = connection.query(sql, [user]).await?;
        let time_zone = match rows.next().await? {
            Some(row) => row.get(0)?,
            None => None,
        };
        let sql = "SELECT weekday, starts, ends FROM study_time WHERE user = ?1
            ORDER BY weekday, starts";
        let mut rows = connection.query(sql, [user]).await?;
        let mut times = Vec::new();
        while let Some(row) = rows.next().await? {
            times.push(StudyTime {
                weekday: row.get::<u32>(0)? as u8,
                from: row.get(1)?,
                to: row.get(2)?,
            });
        }
        let sql = "SELECT module || '/' || lesson, at FROM finished_lesson WHERE user = ?1
            UNION ALL SELECT module || '/' || ?2, at FROM passed_exam WHERE user = ?1
            ORDER BY at";
        let mut rows = connection.query(sql, params![user, EXAM]).await?;
        let mut finished = BTreeMap::new();
        while let Some(row) = rows.next().await? {
            // It can be there twice, if the module got a new id in between.
            let key = current(&row.get::<String>(0)?);
            finished.entry(key).or_insert(row.get(1)?);
        }
        Ok(Self {
            time_zone,
            times,
            active: plan::all(connection, user).await?.active,
            done: progress::all(connection, user).await?,
            finished,
        })
    }

    /// `now` is in seconds since 1970.
    fn schedule(&self, catalog: &Catalog, now: i64) -> Schedule {
        // Without one, there are no study times either.
        let zone = self.time_zone.as_deref();
        let zone = zone.and_then(|z| TimeZone::get(z).ok());
        let zone = zone.unwrap_or(TimeZone::UTC);
        let now = moment(&zone, now);
        let finished = self.finished.iter().filter_map(|(key, at)| {
            let (module, name) = key.split_once('/')?;
            let module = catalog.modules.get(module)?;
            let mut steps = module.written().chain(&module.exam);
            Some(Finished {
                module: &module.id,
                minutes: steps.find(|s| s.id == name)?.minutes,
                at: moment(&zone, *at),
            })
        });
        let open = catalog.in_order().into_iter().filter(|m| {
            // Skipped ones are active again once the reader changes their mind.
            self.active.contains(&m.id) && !self.done.contains(&m.id) && !m.is_done(&self.done)
        });
        let work = open.map(|m| Work {
            module: &m.id,
            needs: catalog.foundations(&m.id),
            steps: m
                .written()
                .chain(&m.exam)
                .filter(|s| !self.done.contains(&s.key))
                .map(|s| (s.id.as_str(), s.minutes))
                .collect(),
        });
        let slots = fill(
            &self.times,
            now,
            &finished.collect::<Vec<_>>(),
            work.collect(),
        );
        let lessons = slots.into_iter().map(|slot| {
            let module = catalog.module(slot.module);
            let mut steps = module.written().chain(&module.exam);
            let step = steps.find(|s| s.id == slot.step).expect("from the catalog");
            Planned {
                day: slot.at.0,
                from: slot.at.1,
                minutes: step.minutes,
                link: Link {
                    title: step.title.clone(),
                    url: step.url.clone(),
                },
                module: module.title.clone(),
            }
        });
        Schedule {
            time_zone: self.time_zone.clone(),
            times: self.times.clone(),
            today: now.0,
            lessons: lessons.collect(),
        }
    }
}

/// What a clock in this time zone shows then.
fn moment(zone: &TimeZone, at: i64) -> Moment {
    let at = Timestamp::from_second(at).unwrap_or_default();
    let local = at.as_second() + i64::from(zone.to_offset(at).seconds());
    let minute = local.rem_euclid(24 * 60 * 60) / 60;
    (local.div_euclid(24 * 60 * 60), minute as u32)
}

struct Finished<'a> {
    module: &'a str,
    minutes: u32,
    at: Moment,
}

/// What is left of an active module.
struct Work<'a> {
    module: &'a str,
    /// Everything it builds on, directly or not.
    needs: BTreeSet<&'a str>,
    /// Lessons and the exam, with their minutes.
    steps: VecDeque<(&'a str, u32)>,
}

#[derive(Debug, PartialEq)]
struct Slot<'a> {
    at: Moment,
    module: &'a str,
    step: &'a str,
}

/// Fills the study times with what is left to do, each with one module. The next
/// one has its turn the time after, or once a module has nothing left.
fn fill<'a>(
    times: &[StudyTime],
    now: Moment,
    finished: &[Finished],
    mut work: Vec<Work<'a>>,
) -> Vec<Slot<'a>> {
    let (today, minute) = now;
    // During a study time, the lessons that are finished already keep their
    // place, so that the others don't move.
    let running = times
        .iter()
        .find(|t| t.is_on(today) && (t.from..t.to).contains(&minute));
    let start = running.map_or(now, |t| (today, t.from));
    let (before, during): (Vec<&Finished>, Vec<_>) = finished.iter().partition(|f| f.at < start);
    let used: u32 = during.iter().map(|f| f.minutes).sum();

    // First what the reader is in the middle of, and then what they haven't
    // worked on for longest.
    let current = during.iter().max_by_key(|f| f.at).map(|f| f.module);
    let last = |module| {
        let same = before.iter().filter(|f| f.module == module);
        same.map(|f| f.at).max()
    };
    work.sort_by_key(|w| (current != Some(w.module), last(w.module)));

    let mut slots = Vec::new();
    for day in today..today + DAYS {
        for time in times.iter().filter(|t| t.is_on(day)) {
            if day == today && time.to <= minute {
                continue;
            }
            let used = if day == today && time.from <= minute {
                used
            } else {
                0
            };
            let mut at = time.from + used;
            // Or else it would never have its turn.
            let mut may_be_longer = used == 0;
            while let Some(i) = work.iter().position(|w| is_ready(w, &work)) {
                let (module, steps) = (work[i].module, &mut work[i].steps);
                let mut fits = false;
                while let Some(&(step, minutes)) = steps.front()
                    && (at + minutes <= time.to || may_be_longer)
                {
                    slots.push(Slot {
                        at: (day, at),
                        module,
                        step,
                    });
                    steps.pop_front();
                    at += minutes;
                    fits = true;
                    may_be_longer = false;
                }
                if !steps.is_empty() {
                    if fits {
                        let done_for_now = work.remove(i);
                        work.push(done_for_now);
                    }
                    break;
                }
            }
        }
    }
    slots
}

/// Whether something is left of it, and nothing of the active ones it builds on.
/// If one of those isn't active, the reader has decided to go without.
fn is_ready(work: &Work, all: &[Work]) -> bool {
    let waits = |other: &Work| !other.steps.is_empty() && work.needs.contains(other.module);
    !work.steps.is_empty() && !all.iter().any(waits)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::{database::Database, site::in_original};

    /// 2024-01-01, a Monday
    const MONDAY: Day = 19_723;

    fn time(weekday: u8, from: u32, to: u32) -> StudyTime {
        StudyTime { weekday, from, to }
    }

    fn work<'a>(module: &'a str, needs: &[&'a str], steps: &[(&'a str, u32)]) -> Work<'a> {
        Work {
            module,
            needs: needs.iter().copied().collect(),
            steps: steps.iter().copied().collect(),
        }
    }

    /// As day of the first weeks, minute and step.
    fn short<'a>(slots: &[Slot<'a>]) -> Vec<(Day, u32, &'a str)> {
        let short = slots.iter().map(|s| (s.at.0 - MONDAY, s.at.1, s.step));
        short.collect()
    }

    /// Mondays and Thursdays from 18:00 to 19:00
    fn evenings() -> [StudyTime; 2] {
        [time(1, 1080, 1140), time(4, 1080, 1140)]
    }

    fn two_modules<'a>() -> Vec<Work<'a>> {
        vec![
            work(
                "a",
                &[],
                &[("a1", 20), ("a2", 20), ("a3", 30), ("exam", 15)],
            ),
            work("b", &[], &[("b1", 25), ("b2", 25), ("b3", 25)]),
        ]
    }

    #[test]
    fn modules_take_turns() {
        let slots = fill(&evenings(), (MONDAY, 600), &[], two_modules());
        assert_eq!(
            short(&slots),
            [
                (0, 1080, "a1"),
                (0, 1100, "a2"),
                (3, 1080, "b1"),
                (3, 1105, "b2"),
                (7, 1080, "a3"),
                (7, 1110, "exam"),
                // Nothing is left of the first one then.
                (10, 1080, "b3"),
            ]
        );
    }

    #[test]
    fn turns_depend_on_what_was_done() {
        // The first module was the last one, so now it's the other's turn.
        let finished = [Finished {
            module: "a",
            minutes: 20,
            at: (MONDAY - 1, 700),
        }];
        let slots = fill(&evenings(), (MONDAY, 600), &finished, two_modules());
        assert_eq!(slots[0].step, "b1");

        // In the middle of a study time, it goes on, and nothing moves.
        let finished = [Finished {
            module: "a",
            minutes: 20,
            at: (MONDAY, 1098),
        }];
        let mut left = two_modules();
        left[0].steps.pop_front();
        let slots = fill(&evenings(), (MONDAY, 1099), &finished, left);
        assert_eq!(short(&slots)[..2], [(0, 1100, "a2"), (3, 1080, "b1")]);
        // Afterwards it's over, and what is left moves to the next time.
        let slots = fill(&evenings(), (MONDAY, 1140), &[], two_modules());
        assert_eq!(short(&slots)[0], (3, 1080, "a1"));
    }

    #[test]
    fn long_lessons_have_their_turn() {
        let work = vec![work("a", &[], &[("a1", 40), ("a2", 10)])];
        let slots = fill(&[time(1, 1080, 1100)], (MONDAY, 0), &[], work);
        assert_eq!(short(&slots), [(0, 1080, "a1"), (7, 1080, "a2")]);
    }

    #[test]
    fn modules_wait_for_what_they_need() {
        let long = [time(2, 600, 800)];
        let both = || {
            vec![
                work("b", &["a", "x"], &[("b1", 20)]),
                work("a", &["x"], &[("a1", 20), ("a2", 20)]),
            ]
        };
        let slots = fill(&long, (MONDAY, 0), &[], both());
        assert_eq!(
            short(&slots),
            [(1, 600, "a1"), (1, 620, "a2"), (1, 640, "b1")]
        );
        // Nothing is planned further ahead, or without any times.
        let every = [time(1, 0, 20)];
        let many = vec![work("a", &[], &[("s", 20); 9])];
        assert_eq!(fill(&every, (MONDAY, 0), &[], many).len(), 4);
        assert!(fill(&[], (MONDAY, 0), &[], both()).is_empty());
    }

    #[test]
    fn clocks_change() {
        let berlin = TimeZone::get("Europe/Berlin").unwrap();
        // Noon in London in winter and in summer
        let noon = |day: Day| (day * 24 + 12) * 60 * 60;
        assert_eq!(moment(&berlin, noon(MONDAY)), (MONDAY, 13 * 60));
        assert_eq!(moment(&berlin, noon(MONDAY + 180)), (MONDAY + 180, 14 * 60));
        let tokyo = TimeZone::get("Asia/Tokyo").unwrap();
        let late = noon(MONDAY) + 10 * 60 * 60;
        assert_eq!(moment(&tokyo, late), (MONDAY + 1, 7 * 60));
    }

    #[tokio::test]
    async fn the_schedule_follows_the_reader() {
        let folder = TempDir::new().unwrap();
        let db = Database::test(&folder).await.connect().await.unwrap();
        for sql in [
            "INSERT INTO user (name) VALUES ('Ada'), ('Eve')",
            "INSERT INTO module_enrollment (user, module, explicit, active_since) VALUES
                (1, 'cs-base-shell', 1, 0), (1, 'cs-os-virtual-memory', 1, NULL)",
            "INSERT INTO finished_lesson (user, module, lesson, at) VALUES
                (1, 'cs-base-shell', 'pipes', 20)",
        ] {
            db.execute(sql, ()).await.unwrap();
        }
        let settings = Settings {
            time_zone: "Europe/Berlin".to_owned(),
            times: vec![time(1, 1080, 1140)],
        };
        for _ in 0..2 {
            save(&db, 1, &settings).await.unwrap();
        }
        let now = MONDAY * 24 * 60 * 60;
        let catalog = in_original(catalog);
        let ada = Reader::of(&db, 1).await.unwrap().schedule(catalog, now);
        assert_eq!((ada.today, ada.times.len()), (MONDAY, 1));
        let titles: Vec<_> = ada.lessons.iter().map(|l| l.link.title.as_str()).collect();
        assert_eq!(titles, ["Practical: a first script", "Exam"]);
        assert_eq!(ada.lessons[1].from, 1100);
        let eve = Reader::of(&db, 2).await.unwrap().schedule(catalog, now);
        assert!(eve.time_zone.is_none() && eve.times.is_empty() && eve.lessons.is_empty());

        // Nothing is left of a module that is skipped or done.
        db.execute(
            "INSERT INTO known_module (user, module) VALUES (1, 'cs-base-shell')",
            (),
        )
        .await
        .unwrap();
        let ada = Reader::of(&db, 1).await.unwrap().schedule(catalog, now);
        assert!(ada.lessons.is_empty());
    }
}
