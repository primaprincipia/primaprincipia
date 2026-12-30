//! Cards, which bring back what the reader has learned just before they would
//! forget it. The server says which are due, and saves the answers.

use leptos::{ev::SubmitEvent, html, prelude::*, web_sys::js_sys};
use leptos_router::components::A;
use serde::{Deserialize, Serialize};

use crate::{
    account::{Account, login_page},
    activity::day_name,
    content::{Answer, Link, Page, Question},
    exam::shuffled,
    language::{root, t, tf},
    pages::Bar,
    quiz::{AnswerField, is_right},
};

/// How many cards a reader gets each day. More would be a chore.
pub const LIMIT: usize = 20;

/// A card to review.
#[derive(Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub question: Question,
    pub lesson: Link,
}

/// What there is to review today.
#[derive(Clone, Serialize, Deserialize)]
pub struct Due {
    pub cards: Vec<Review>,
    /// How many more are due, but above the limit.
    pub waiting: usize,
    /// The first day after today with cards that aren't due yet, in days since
    /// 1970. None if the reader has no others.
    pub next: Option<i64>,
}

/// Path of the page to review them.
pub fn cards_page() -> String {
    format!("{}/profile/cards", root())
}

/// Asks what is due. None if that didn't work.
fn fetch(then: impl FnOnce(Option<Due>) + 'static) {
    #[cfg(feature = "hydrate")]
    {
        let offset = js_sys::Date::new_0().get_timezone_offset();
        let url = format!("/api/cards/{}/{offset}", crate::language::language().code);
        leptos::task::spawn_local(async move {
            then(match gloo_net::http::Request::get(&url).send().await {
                Ok(response) if response.ok() => response.json().await.ok(),
                _ => None,
            });
        });
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = then;
}

/// Saves an answer, and says in `failed` if that didn't work.
fn save(card: &'static str, correct: bool, failed: RwSignal<bool>) {
    #[cfg(feature = "hydrate")]
    leptos::task::spawn_local(async move {
        let request = gloo_net::http::Request::post(&format!("/api/cards/{card}")).json(&correct);
        let saved = match request {
            Ok(request) => request.send().await.is_ok_and(|r| r.ok()),
            Err(_) => false,
        };
        // The reader may have left the page in the meantime.
        failed.try_set(!saved);
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = (card, correct, failed);
}

#[component]
pub fn CardsView(page: &'static Page) -> impl IntoView {
    let account = expect_context::<Account>();
    let logged_in = Memo::new(move |_| account.is_logged_in());
    let can_log_in = Memo::new(move |_| account.can_log_in());
    let body = move || {
        if logged_in.get() {
            view! { <Today /> }.into_any()
        } else if can_log_in.get() {
            view! {
                <p>{t("With an account, you get questions about the lessons you have finished, just before you would forget the answers.")}</p>
                <p><A href=login_page(&cards_page())>{t("Log in")}</A></p>
            }
            .into_any()
        } else {
            ().into_any()
        }
    };
    view! {
        <Bar crumbs=page.crumbs.clone() />
        <main class="sheet cards">
            <h1>{page.title()}</h1>
            {body}
            <noscript><p>{t("Logging in needs JavaScript.")}</p></noscript>
        </main>
    }
}

/// The cards for today, or when the next ones come.
#[component]
fn Today() -> impl IntoView {
    let due = RwSignal::new(None::<Option<Due>>);
    let load = Callback::new(move |()| {
        due.set(None);
        fetch(move |answer| {
            due.try_set(Some(answer));
        });
    });
    load.run(());
    move || match due.get() {
        None => ().into_any(),
        Some(None) => view! { <Unavailable /> }.into_any(),
        Some(Some(due)) if due.cards.is_empty() => view! { <Later due load /> }.into_any(),
        Some(Some(due)) => view! { <Session cards=due.cards load /> }.into_any(),
    }
}

#[component]
fn Unavailable() -> impl IntoView {
    view! { <p role="alert">{t("Your cards couldn't be loaded. Please try again later.")}</p> }
}

/// What comes after today's cards.
#[component]
fn Later(due: Due, load: Callback<()>) -> impl IntoView {
    if !due.cards.is_empty() {
        // Some answers couldn't be saved, or a new day has started.
        return view! {
            <p>
                <button class="action" on:click=move |_| load.run(())>{review(due.cards.len())}</button>
            </p>
        }
        .into_any();
    }
    let text = match due.next {
        _ if due.waiting > 0 => tf(
            "That's {} cards today, which is enough. More are waiting for tomorrow.",
            &[&LIMIT],
        ),
        Some(day) => tf(
            "There is nothing to review today. The next cards come on {}.",
            &[&day_name(day)],
        ),
        None => t(
            "You don't have any cards yet. Finish a lesson, and the first ones come the next day.",
        )
        .to_owned(),
    };
    view! { <p>{text}</p> }.into_any()
}

/// "Review 5 cards"
fn review(count: usize) -> String {
    match count {
        1 => t("Review 1 card").to_owned(),
        _ => tf("Review {} cards", &[&count]),
    }
}

/// Goes through the cards one by one. Those with a wrong answer come once more at
/// the end.
#[component]
fn Session(cards: Vec<Review>, load: Callback<()>) -> impl IntoView {
    // At most a few per day, so that views can refer to them.
    let cards: &'static [Review] = Box::leak(cards.into_boxed_slice());
    // Which card comes when, and whether it is the second time.
    let turns = RwSignal::new((0..cards.len()).map(|i| (i, false)).collect::<Vec<_>>());
    let position = RwSignal::new(0_usize);
    let right = RwSignal::new(0_usize);
    let failed = RwSignal::new(false);
    let current = move || {
        let position = position.get();
        turns.with(|t| t.get(position).map(|turn| (position, *turn)))
    };
    let is_over = Memo::new(move |_| current().is_none());
    view! {
        // Each has its own fields, or else the old answer would still be there.
        <For each=current key=|(position, _)| *position let((index, (card, repeated)))>
            {
                let done = Callback::new(move |correct| {
                    if repeated {
                        return;
                    }
                    save(&cards[card].id, correct, failed);
                    if correct {
                        right.update(|r| *r += 1);
                    } else {
                        turns.update(|t| t.push((card, true)));
                    }
                });
                let next = Callback::new(move |()| {
                    failed.set(false);
                    position.update(|p| *p += 1);
                });
                view! {
                    <p class="state">
                        {move || tf("Card {} of {}", &[&(index + 1), &turns.with(Vec::len)])}
                        {repeated.then(|| format!(" · {}", t("once more")))}
                    </p>
                    <Turn index card=&cards[card] done next />
                }.into_any()
            }
        </For>
        {move || failed.get().then(|| view! {
            <p role="alert">{t("Your answer couldn't be saved, so this card will come back.")}</p>
        })}
        {move || is_over.get().then(|| {
            // Asks again, since the answers have changed what comes next.
            let due = RwSignal::new(None::<Option<Due>>);
            fetch(move |answer| {
                due.try_set(Some(answer));
            });
            view! {
                <h2>{t("Done for today")}</h2>
                <p>{tf("You knew {} of {} right away.", &[&right.get_untracked(), &cards.len()])}</p>
                {move || match due.get() {
                    None => ().into_any(),
                    Some(None) => view! { <Unavailable /> }.into_any(),
                    Some(Some(due)) => view! { <Later due load /> }.into_any(),
                }}
            }.into_any()
        })}
    }
}

/// One card: first the question, then what is right.
#[component]
fn Turn(
    index: usize,
    card: &'static Review,
    /// Gets whether the answer is right.
    done: Callback<bool>,
    next: Callback<()>,
) -> impl IntoView {
    let question = &card.question;
    let given = RwSignal::new(String::new());
    let result = RwSignal::new(None::<bool>);
    let finish = move |correct| {
        if result.get_untracked().is_none() {
            result.set(Some(correct));
            done.run(correct);
        }
    };
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if given.with_untracked(|g| !g.trim().is_empty()) {
            finish(given.with_untracked(|g| is_right(question, g)));
        }
    };
    // What had the focus is gone after each step, so that the keyboard would
    // start at the top of the page.
    let text = NodeRef::<html::Div>::new();
    let button = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Some(text) = text.get().filter(|_| index > 0) {
            let _ = text.focus();
        }
    });
    Effect::new(move |_| {
        if let Some(button) = button.get() {
            let _ = button.focus();
        }
    });
    let order = match &question.answer {
        Answer::Text(_) => Vec::new(),
        Answer::Choice { options, .. } => shuffled(options.len(), &js_sys::Math::random),
    };
    let fixed = Signal::derive(move || result.get().is_some());
    let change = Callback::new(move |answer| given.set(answer));
    let feedback = move |correct: bool| {
        let class = if correct { "right" } else { "wrong" };
        view! {
            <div class="feedback" role="status">
                <div class=class>
                    {if correct {
                        view! { <b>{t("Correct.")} " "</b> }.into_any()
                    } else {
                        view! { <b>{t("The right answer:")}</b> " " <Solution question /> <br /> }.into_any()
                    }}
                    <span inner_html=question.why.as_str()></span>
                </div>
            </div>
            <p class="state">{t("From the lesson")} " " <A href=card.lesson.url.as_str()>{card.lesson.title.as_str()}</A></p>
            <button type="button" class="action" node_ref=button on:click=move |_| next.run(())>{t("Continue")}</button>
        }
    };
    view! {
        <div class="quiz">
            <form class="question" autocomplete="off" on:submit=submit>
                <div id=format!("question-{index}") node_ref=text tabindex="-1" inner_html=question.text.as_str()></div>
                <AnswerField index question order fixed change />
                {move || match result.get() {
                    Some(correct) => feedback(correct).into_any(),
                    None => view! {
                        <p class="choices">
                            <button type="submit" class="action" disabled=move || given.with(|g| g.trim().is_empty())>{t("Check")}</button>
                            <button type="button" class="link" on:click=move |_| finish(false)>{t("I don't know")}</button>
                        </p>
                    }.into_any(),
                }}
            </form>
        </div>
    }
}

#[component]
fn Solution(question: &'static Question) -> impl IntoView {
    match &question.answer {
        Answer::Text(text) => view! { <code>{text.as_str()}</code> }.into_any(),
        Answer::Choice { options, right } => {
            view! { <span inner_html=options[*right].as_str()></span> }.into_any()
        }
    }
}

/// How many cards are due, for the profile.
#[component]
pub fn CardsToday() -> impl IntoView {
    let due = RwSignal::new(None::<Option<Due>>);
    fetch(move |answer| {
        due.try_set(Some(answer));
    });
    move || match due.get() {
        None => ().into_any(),
        Some(Some(due)) if !due.cards.is_empty() => {
            view! { <A href=cards_page() attr:class="action">{review(due.cards.len())}</A> }
                .into_any()
        }
        Some(Some(due)) => {
            view! { <div class="soft"><Later due load=Callback::new(|()| {}) /></div> }.into_any()
        }
        Some(None) => view! { <Unavailable /> }.into_any(),
    }
}
