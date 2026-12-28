//! Questions at the end of a lesson. Answering all of them finishes it, for
//! readers with an account.

use leptos::{ev, prelude::*};

use crate::{
    content::{Answer, Lesson, Question},
    language::t,
};

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Open,
    Wrong,
    Right,
}

/// Compare as numbers if both are, so `0x1234`, `0X01234` and `4660` agree.
pub fn matches(given: &str, expected: &str) -> bool {
    let number = |s: &str| {
        let s = s.trim().to_lowercase().replace([',', '_', ' '], "");
        match s.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16).ok(),
            None => s.parse().ok(),
        }
    };
    match (number(given), number(expected)) {
        (Some(a), Some(b)) => a == b,
        _ => given.trim().eq_ignore_ascii_case(expected.trim()),
    }
}

#[component]
pub fn Quiz(
    lesson: &'static Lesson,
    go_to: Callback<usize>,
    /// Set once all answers are right.
    passed: RwSignal<bool>,
) -> impl IntoView {
    let statuses: Vec<_> = lesson
        .quiz
        .iter()
        .map(|_| RwSignal::new(Status::Open))
        .collect();
    let all = statuses.clone();
    let finished = Memo::new(move |_| all.iter().all(|s| s.get() == Status::Right));
    Effect::new(move |_| {
        if finished.get() && !lesson.quiz.is_empty() {
            passed.set(true);
        }
    });

    view! {
        <div class="quiz">
            <h2>{t("Check your understanding")}</h2>
            <ol>
                {lesson.quiz.iter().zip(statuses).enumerate().map(|(i, (question, status))| view! {
                    <li><QuestionView index=i question=question status=status go_to=go_to /></li>
                }).collect_view()}
            </ol>
        </div>
    }
}

#[component]
fn QuestionView(
    index: usize,
    question: &'static Question,
    status: RwSignal<Status>,
    go_to: Callback<usize>,
) -> impl IntoView {
    let given = RwSignal::new(String::new());
    let right = move || status.get() == Status::Right;
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if given.with_untracked(|g| g.trim().is_empty()) || status.get_untracked() == Status::Right
        {
            return;
        }
        let correct = given.with_untracked(|g| match &question.answer {
            Answer::Text(expected) => matches(g, expected),
            Answer::Choice { right, .. } => *g == right.to_string(),
        });
        status.set(if correct {
            Status::Right
        } else {
            Status::Wrong
        });
    };
    let input = move |e| {
        given.set(event_target_value(&e));
        status.set(Status::Open);
    };
    let label = format!("question-{index}");

    view! {
        // Some browsers fill in old answers after a reload, without telling us.
        <form autocomplete="off" on:submit=submit>
            <div id=label.clone() inner_html=question.text.as_str()></div>
            {match &question.answer {
                Answer::Text(_) => view! {
                    <input type="text" aria-labelledby=label autocomplete="off" spellcheck="false"
                        placeholder=t("Your answer") on:input=input readonly=right />
                }.into_any(),
                Answer::Choice { options, .. } => view! {
                    <div class="options" role="radiogroup" aria-labelledby=label>
                        {options.iter().enumerate().map(|(n, option)| view! {
                            <label>
                                <input type="radio" name=format!("q{index}") value=n on:change=input disabled=right />
                                <span inner_html=option.as_str()></span>
                            </label>
                        }).collect_view()}
                    </div>
                }.into_any(),
            }}
            <button type="submit" class:gone=right disabled=move || given.with(|g| g.trim().is_empty())>{t("Check")}</button>
            <div class="feedback" aria-live="polite">
                {move || match status.get() {
                    Status::Open => ().into_any(),
                    Status::Wrong => view! {
                        <div class="wrong">
                            <b>{t("Not quite.")} " "</b>
                            <span inner_html=question.hint.as_str()></span>
                            " "
                            <button type="button" class="link" on:click=move |_| go_to.run(question.see)>
                                {t("Back to that part")}
                            </button>
                        </div>
                    }.into_any(),
                    Status::Right => view! {
                        <div class="right"><b>{t("Correct.")} " "</b><span inner_html=question.why.as_str()></span></div>
                    }.into_any(),
                }}
            </div>
        </form>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_match_in_any_notation() {
        assert!(matches(" 0X01234", "0x1234"));
        assert!(matches("4660", "0x1234"));
        assert!(matches("1,024", "1024"));
        assert!(!matches("1234", "0x1234"));
        assert!(!matches("", "0"));
    }
}
