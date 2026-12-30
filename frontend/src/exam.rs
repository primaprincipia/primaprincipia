//! The exam at the end of a module. Passing it finishes the module, for readers
//! with an account.
//!
//! Every attempt has other questions. They are picked in the browser, because
//! the page is the same for everyone.

use leptos::{ev::SubmitEvent, html, prelude::*, web_sys::js_sys};
use leptos_router::{
    NavigateOptions,
    components::A,
    hooks::{use_navigate, use_query_map},
};
use serde::{Deserialize, Serialize};

use crate::{
    account::{Account, login_page},
    content::{Answer, ExamPage, Page, Question},
    language::{language, t, tf},
    lesson::{Origin, PASSED},
    pages::Bar,
    progress::{Progress, Unsaved},
    quiz::{AnswerField, is_right},
};

/// How many questions an attempt has.
pub const QUESTIONS: u32 = 10;
/// How many right answers it takes to pass.
const NEEDED: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub correct: u32,
    pub questions: u32,
}

impl Score {
    /// Whether this passes the exam.
    pub fn is_enough(self) -> bool {
        self.questions == QUESTIONS && (NEEDED..=QUESTIONS).contains(&self.correct)
    }
}

/// A question of an attempt, by its index.
#[derive(Clone, Debug, PartialEq)]
struct Picked {
    question: usize,
    /// Its options in the order in which to show them. Empty if there are none.
    options: Vec<usize>,
}

/// Picks the questions for an attempt, first those that the last one didn't have.
/// `random` returns numbers from 0 to 1, without 1 itself.
fn pick(quiz: &[Question], before: &[Picked], random: &impl Fn() -> f64) -> Vec<Picked> {
    let mut all = shuffled(quiz.len(), random);
    all.sort_by_key(|i| before.iter().any(|p| p.question == *i));
    all.truncate(QUESTIONS as usize);
    // Or else the new ones would always come first.
    let order = shuffled(all.len(), random);
    let picked = order.into_iter().map(|i| {
        let options = match &quiz[all[i]].answer {
            Answer::Text(_) => 0,
            Answer::Choice { options, .. } => options.len(),
        };
        Picked {
            question: all[i],
            options: shuffled(options, random),
        }
    });
    picked.collect()
}

/// The numbers below `count` in any order.
pub fn shuffled(count: usize, random: &impl Fn() -> f64) -> Vec<usize> {
    let mut all: Vec<_> = (0..count).collect();
    for i in (1..count).rev() {
        all.swap(i, (random() * (i + 1) as f64) as usize);
    }
    all
}

#[component]
pub fn ExamView(page: &'static Page, this: &'static ExamPage) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let exam = &this.exam;
    // The questions of the current attempt, and how many there were before it.
    let paper = RwSignal::new(None::<(usize, Vec<Picked>)>);
    let passed = RwSignal::new(None::<Score>);
    save_once_passed(page, this, passed);
    let start = Callback::new(move |()| {
        let (attempt, before) = paper.get_untracked().unwrap_or_default();
        let picked = pick(&exam.quiz, &before, &js_sys::Math::random);
        paper.set(Some((attempt + 1, picked)));
    });
    let intro = move || {
        view! {
            <p>{tf(
                "The exam has {} questions about the whole module. There are no hints, and you see at the end which answers were right. With {} right answers, you pass.",
                &[&QUESTIONS, &NEEDED],
            )}</p>
            <p>{t("You can take it whenever you like and as often as you like. The questions vary.")}</p>
            <p class="state">{tf("{} min", &[&this.minutes])}</p>
            {move || progress.lesson(&exam.key).then(|| view! {
                <p class="passed">"✓ " {t("You have passed this exam.")}</p>
            })}
            <p>
                <button class="action" on:click=move |_| start.run(())>{t("Start the exam")}</button>
                " "
                <Unsaved />
            </p>
            {move || account.can_log_in().then(|| view! {
                <p><A href=login_page(&page.path)>{t("Log in to save your result")}</A></p>
            })}
            <noscript><p>{t("The exam needs JavaScript.")}</p></noscript>
        }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet exam" lang=exam.language.as_str()>
            <p class="state"><A href=this.module.url.as_str()>{this.module.title.as_str()}</A></p>
            <h1>{page.title()}</h1>
            {(exam.language != language().code).then(|| view! {
                <p class="state" lang=language().code>{t("This exam hasn't been translated yet, so you see the original.")}</p>
            })}
            {move || paper.with(Option::is_none).then(|| intro().into_any())}
            // Or else the next attempt would use the same fields, with the old answers.
            <For each=move || paper.get() key=|(attempt, _)| *attempt let((_, picked))>
                {view! { <Paper page this picked passed start /> }.into_any()}
            </For>
            <footer><Origin lesson=exam licensed=t("This exam is licensed under") /></footer>
        </main>
    }
}

/// Saves it after passing, or after logging in, whichever comes last.
fn save_once_passed(page: &'static Page, this: &'static ExamPage, passed: RwSignal<Option<Score>>) {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let logged_in = Memo::new(move |_| account.is_logged_in());
    let query = use_query_map();
    let navigate = use_navigate();
    Effect::new(move |_| {
        let Some(correct) = query.with_untracked(|q| q.get(PASSED)) else {
            return;
        };
        let score = Score {
            correct: correct.parse().unwrap_or_default(),
            questions: QUESTIONS,
        };
        if score.is_enough() {
            passed.set(Some(score));
        }
        let options = NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        };
        navigate(&page.path, options);
    });
    Effect::new(move |_| {
        if let Some(score) = passed.get()
            && logged_in.get()
        {
            progress.pass_exam(&this.id, &this.exam.key, score);
        }
    });
}

/// One attempt: the questions, and the result once the reader has finished.
#[component]
fn Paper(
    page: &'static Page,
    this: &'static ExamPage,
    picked: Vec<Picked>,
    passed: RwSignal<Option<Score>>,
    /// Starts the next attempt.
    start: Callback<()>,
) -> impl IntoView {
    let quiz = &this.exam.quiz;
    let result = RwSignal::new(None::<Score>);
    let answers: Vec<_> = picked
        .iter()
        .map(|p| (&quiz[p.question], RwSignal::new(String::new())))
        .collect();
    let answers = StoredValue::new(answers);
    let answered = move || {
        let given = |(_, a): &&(_, RwSignal<String>)| a.with(|a| !a.trim().is_empty());
        answers.with_value(|all| all.iter().filter(given).count())
    };
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if result.get_untracked().is_some() {
            return;
        }
        let right =
            |(q, a): &&(&'static Question, RwSignal<String>)| a.with_untracked(|a| is_right(q, a));
        let score = Score {
            correct: answers.with_value(|all| all.iter().filter(right).count()) as u32,
            questions: QUESTIONS,
        };
        result.set(Some(score));
        if score.is_enough() {
            passed.set(Some(score));
        }
    };
    let questions = picked.into_iter().enumerate().map(|(index, picked)| {
        let (question, given) = answers.with_value(|a| a[index]);
        let lesson = &this.lessons[question.see];
        view! {
            <li>
                <div class="question">
                    <div id=format!("question-{index}") inner_html=question.text.as_str()></div>
                    <AnswerField
                        index question order=picked.options
                        fixed=Signal::derive(move || result.get().is_some())
                        change=Callback::new(move |answer| given.set(answer))
                    />
                    {move || result.get().map(|_| if given.with_untracked(|g| is_right(question, g)) {
                        view! {
                            <div class="feedback"><div class="right">
                                <b>{t("Correct.")} " "</b><span inner_html=question.why.as_str()></span>
                            </div></div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="feedback"><div class="wrong">
                                <b>{t("Not correct.")} " "</b>
                                {t("Have another look at this lesson:")} " "
                                <A href=lesson.url.as_str()>{lesson.title.as_str()}</A>
                            </div></div>
                        }.into_any()
                    })}
                </div>
            </li>
        }
    });
    let questions = questions.collect_view();
    view! {
        {move || result.get().map(|score| view! { <Outcome page this score start /> })}
        // Some browsers fill in old answers after a reload, without telling us.
        <form class="quiz" autocomplete="off" on:submit=submit>
            <ol>{questions}</ol>
            {move || result.get().is_none().then(|| view! {
                <p class="hand-in">
                    <button type="submit" class="action">{t("Finish the exam")}</button>
                    <span class="state">{move || tf("{} of {} answered", &[&answered(), &QUESTIONS])}</span>
                </p>
            })}
        </form>
    }
}

/// Whether the reader has passed, and what to do next.
#[component]
fn Outcome(
    page: &'static Page,
    this: &'static ExamPage,
    score: Score,
    start: Callback<()>,
) -> impl IntoView {
    let progress = expect_context::<Progress>();
    let account = expect_context::<Account>();
    let heading = NodeRef::<html::H2>::new();
    // The reader is at the end of the questions, and this is above them.
    Effect::new(move |_| {
        if let Some(heading) = heading.get() {
            let _ = heading.focus();
            // Safari doesn't do that by itself here.
            heading.scroll_into_view();
        }
    });
    let passed = score.is_enough();
    let save = move |_| progress.pass_exam(&this.id, &this.exam.key, score);
    view! {
        <section class="outcome" class:passed=passed>
            <h2 node_ref=heading tabindex="-1">
                {if passed { t("You have passed") } else { t("Not passed this time") }}
            </h2>
            <p>
                {tf("{} of {} answers are right.", &[&score.correct, &score.questions])}
                " "
                {(!passed).then(|| tf("You need {} to pass. Below you see which lessons can help.", &[&NEEDED]))}
            </p>
            <p>
                {if passed {
                    let label = tf("Back to {}", &[&this.module.title]);
                    view! { <A href=this.module.url.as_str() attr:class="action">{label}</A> }.into_any()
                } else {
                    view! { <button class="action" on:click=move |_| start.run(())>{t("Take it again")}</button> }.into_any()
                }}
            </p>
            {passed.then(|| view! {
                {move || account.can_log_in().then(|| {
                    let to = format!("{}?{PASSED}={}", page.path, score.correct);
                    view! { <p><A href=login_page(&to)>{t("Log in to save your result")}</A></p> }
                })}
                {move || progress.has_failed().then(|| view! {
                    <p><Unsaved /> " " <button class="link" on:click=save>{t("Try again")}</button></p>
                })}
            })}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, collections::BTreeSet};

    use super::*;

    #[test]
    fn eight_of_ten_are_enough() {
        let enough = |correct, questions| Score { correct, questions }.is_enough();
        assert!(enough(8, 10) && enough(10, 10));
        assert!(!enough(7, 10));
        // Can only come from someone who makes up their own requests.
        assert!(!enough(0, 0) && !enough(11, 10) && !enough(8, 8));
    }

    #[test]
    fn attempts_differ() {
        let question = |i: usize| Question {
            text: String::new(),
            answer: match i % 2 {
                0 => Answer::Text(String::new()),
                _ => Answer::Choice {
                    options: vec![String::new(); 3],
                    right: 0,
                },
            },
            hint: String::new(),
            why: String::new(),
            see: 0,
            card: None,
        };
        let quiz: Vec<_> = (0..12).map(question).collect();
        let state = Cell::new(1_u32);
        let random = || {
            state.set(
                state
                    .get()
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223),
            );
            f64::from(state.get()) / 4_294_967_296.
        };
        let numbers =
            |picked: &[Picked]| -> BTreeSet<usize> { picked.iter().map(|p| p.question).collect() };
        let mut before = pick(&quiz, &[], &random);
        for _ in 0..50 {
            let now = pick(&quiz, &before, &random);
            assert_eq!(numbers(&now).len(), QUESTIONS as usize);
            // Together they have all of them.
            let both = &numbers(&now) | &numbers(&before);
            assert_eq!(both.len(), quiz.len());
            for p in &now {
                let mut options = p.options.clone();
                options.sort_unstable();
                assert_eq!(options, Vec::from_iter(0..3 * (p.question % 2)));
            }
            assert_ne!(now, before);
            before = now;
        }
    }
}
