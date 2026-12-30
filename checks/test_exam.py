"""Checks exams, which finish a module. Each attempt has other questions, so the
answers come from what the server sends."""

import pytest
from playwright.sync_api import expect

from content import MODULES
from reader import agree, enroll_in, go, heading, log_in, module_path, ready, row, too_wide

EXAMS = [m for m, folder in MODULES.items() if (folder / "exam.md").exists()]
SHELL = f"{module_path('cs-base-shell')}/exam"


def start(page, button="Start the exam"):
    """Starts an attempt, and returns its questions."""
    page.get_by_role("button", name=button).click()
    expect(page.locator(".quiz li")).to_have_count(10)
    expect(page.locator(".hand-in")).to_contain_text("0 of 10 answered")
    assert page.locator(".quiz input:checked").count() == 0
    texts = page.locator(".quiz input[type=text]")
    assert all(not field.input_value() for field in texts.all())
    path = page.evaluate("location.pathname")
    quiz = page.request.get(f"/content{path}").json()["body"]["Exam"]["exam"]["quiz"]
    shown = page.evaluate(
        """texts => {
            const plain = html => Object.assign(
                document.createElement('div'), { innerHTML: html }).textContent;
            const all = texts.map(plain);
            return [...document.querySelectorAll('.quiz .question > div:first-child')]
                .map(q => all.indexOf(q.textContent));
        }""",
        [question["text"] for question in quiz],
    )
    assert -1 not in shown
    return [(i, quiz[i]) for i in shown]


def fill(page, questions, wrong=0):
    """Answers all questions, the first ones wrongly."""
    for i, (_, question) in enumerate(questions):
        field = page.locator(".quiz li").nth(i)
        answer = question["answer"]
        if "Text" in answer:
            text = "nope" if i < wrong else answer["Text"]
            field.locator("input").fill(text)
        else:
            right = answer["Choice"]["right"]
            value = (right + 1) % len(answer["Choice"]["options"]) if i < wrong else right
            field.locator(f"input[value='{value}']").check()


def finish(page):
    page.get_by_role("button", name="Finish the exam").click()


@pytest.mark.parametrize("module", EXAMS)
def test_every_exam(visit, module):
    page = visit(f"{module_path(module)}/exam")
    questions = start(page)
    assert len({i for i, _ in questions}) == 10
    fill(page, questions)
    expect(page.locator(".hand-in")).to_contain_text("10 of 10 answered")
    finish(page)
    expect(page.locator(".outcome")).to_contain_text("10 of 10 answers are right")
    expect(page.locator(".right")).to_have_count(10)


def test_passing_finishes_the_module(visit):
    page = visit(module_path("cs-base-shell"))
    log_in(page, "Ada Examined")
    for lesson in ("pipes", "first-script"):
        assert page.request.put(f"/api/progress/cs-base-shell/{lesson}").ok
    page.reload()
    main = page.locator("main")
    expect(main).to_contain_text("Ready for the exam")
    page.get_by_role("link", name="Continue: Exam").click()
    heading(page, "Exam")

    # Not enough
    questions = start(page)
    fill(page, questions, wrong=3)
    finish(page)
    outcome = page.locator(".outcome")
    expect(outcome).to_contain_text("7 of 10 answers are right. You need 8")
    expect(outcome.locator("h2")).to_be_focused()
    expect(outcome.locator("h2")).to_be_in_viewport()
    expect(page.locator(".wrong")).to_have_count(3)
    expect(page.locator(".wrong a").first).to_have_attribute(
        "href", page.evaluate("location.pathname.replace('exam', '')")
        + ("pipes" if questions[0][1]["see"] == 0 else "first-script")
    )
    # The right answers aren't given away, and the given ones can't change.
    assert questions[0][1]["why"] not in page.locator(".quiz li").first.inner_html()
    assert page.locator(".quiz input:not([disabled]):not([readonly])").count() == 0

    # Again, with those that weren't part of it
    again = start(page, "Take it again")
    expect(outcome).to_have_count(0)
    assert {i for i, _ in again} | {i for i, _ in questions} == set(range(12))
    fill(page, again, wrong=2)
    with page.expect_response("**/api/exam/cs-base-shell") as saved:
        finish(page)
    assert saved.value.ok
    expect(outcome).to_contain_text("You have passed")
    outcome.get_by_role("link", name="Back to The command line").click()
    expect(main).to_contain_text("✓ Passed")
    # Three lessons are only planned, but the exam is what counts.
    expect(main.locator("p.state").first).to_have_text("Done")
    expect(page.locator(".action")).to_have_count(0)
    go(page, "/en/computer-science/foundations")
    expect(row(page, "The command line")).to_contain_text("Done")
    go(page, "/en/profile")
    expect(page.locator(".feed")).to_contain_text("Passed the exam · The command line")
    go(page, SHELL)
    expect(main).to_contain_text("You have passed this exam")


def test_the_exam_is_the_next_step(visit):
    """The profile leads there once all lessons are finished."""
    page = visit(module_path("cs-base-shell"))
    log_in(page, "Ada Continues")
    enroll_in(page, "cs-base-shell")
    page.get_by_role("button", name="Make active").click()
    expect(page.get_by_role("button", name="Pause")).to_be_visible()
    for lesson in ("pipes", "first-script"):
        assert page.request.put(f"/api/progress/cs-base-shell/{lesson}").ok
    go(page, "/en/profile")
    page.locator(".learning").get_by_role("link", name="Continue: Exam").click()
    heading(page, "Exam")


def test_unanswered_questions_are_wrong(visit):
    page = visit(SHELL)
    questions = start(page)
    fill(page, questions[:1])
    expect(page.locator(".hand-in")).to_contain_text("1 of 10 answered")
    finish(page)
    expect(page.locator(".outcome")).to_contain_text("1 of 10 answers are right")


def test_logging_in_after_the_exam(visit):
    page = visit(SHELL)
    expect(page.get_by_role("link", name="Log in to save your result")).to_be_visible()
    fill(page, start(page))
    finish(page)
    outcome = page.locator(".outcome")
    outcome.get_by_role("link", name="Log in to save your result").click()
    page.get_by_role("link", name="Continue with GitHub").click()
    agree(page, "Late Examinee")
    expect(page.locator("main")).to_contain_text("You have passed this exam")
    assert page.evaluate("location.pathname + location.search") == SHELL


def test_unsaved(visit):
    page = visit(SHELL, problems=("503",))
    log_in(page, "Unlucky Examinee")
    page.route("**/api/exam/**", lambda route: route.fulfill(status=503))
    fill(page, start(page))
    finish(page)
    outcome = page.locator(".outcome")
    expect(outcome.get_by_role("alert")).to_contain_text("couldn't be saved")
    page.unroute("**/api/exam/**")
    outcome.get_by_role("button", name="Try again").click()
    expect(outcome.get_by_role("alert")).to_have_count(0)
    go(page, SHELL)
    expect(page.locator("main")).to_contain_text("You have passed this exam")


def test_german_on_a_phone(visit):
    page = visit(f"{module_path('cs-base-shell', 'de')}/exam", phone=True)
    ready(page)
    heading(page, "Prüfung")
    page.get_by_role("button", name="Prüfung starten").click()
    expect(page.locator(".quiz li")).to_have_count(10)
    assert too_wide(page) <= 0
    page.get_by_role("button", name="Prüfung abgeben").click()
    expect(page.locator(".outcome")).to_contain_text("0 von 10 Antworten sind richtig")
    assert too_wide(page) <= 0
