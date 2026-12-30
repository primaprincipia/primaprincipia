"""Checks quizzes, and the progress that comes from them."""

from playwright.sync_api import expect

from reader import (
    agree,
    answer,
    go,
    heading,
    lesson_path,
    log_in,
    module_path,
    ready,
    row,
)


def test_quiz_finishes_a_lesson(visit):
    page = visit(module_path("cs-os-virtual-memory"))
    log_in(page, "Quiz Reader")
    page.get_by_role("link", name="Start: Pages and address translation").click()
    finish = page.locator(".finish")

    answer(page, 0, "0x234", "Not quite")
    expect(page.locator(".feedback").first).to_contain_text("16 KiB")
    page.locator(".feedback").first.get_by_text("Back to that part").click()
    expect(page.locator("section.active")).to_contain_text("Splitting an address")

    answer(page, 0, "4660", "Correct")
    answer(page, 2, 0, "Not quite")
    answer(page, 1, "0x47ABC", "Correct")
    answer(page, 2, 1, "Correct")
    expect(finish).to_contain_text("Answer all")
    answer(page, 3, 2, "Correct")
    expect(finish).to_contain_text("have finished")

    page.get_by_role("link", name="Next: Page tables in practice").click()
    heading(page, "Page tables in practice")
    assert page.evaluate("scrollY") == 0
    expect(finish).to_contain_text("Answer all")

    go(page, module_path("cs-os-virtual-memory"))
    expect(page.locator("main")).to_contain_text("1 of 5 lessons")
    expect(page.locator("main")).to_contain_text("Continue: Page tables in practice")


def test_shell_answers(visit):
    """Quizzes work without an account, but nothing is marked as done."""
    page = visit(lesson_path("cs-base-shell/pipes"))
    for question, value in enumerate((1, 2, 1, "3", 2)):
        answer(page, question, value, "Correct")
    expect(page.locator(".finish")).to_contain_text("answered all")

    page = visit(lesson_path("cs-base-shell/first-script"))
    for question, value in enumerate(("8", "22", "14", 1, 1)):
        answer(page, question, value, "Correct")
    expect(page.locator(".finish")).to_contain_text("answered all")


def test_skipped_module(visit):
    page = visit(module_path("cs-base-shell"))
    expect(page.locator(".bar .account")).to_have_text("Log in")
    expect(page.get_by_text("Skip this module")).to_have_count(0)
    log_in(page, "Skips Shells")
    page.get_by_text("Skip this module", exact=True).click()
    go(page, "/en/computer-science/foundations")
    expect(row(page, "The command line")).to_contain_text("Skipped")
    # Skipped modules are no longer listed as needed.
    expect(row(page, "Version control")).not_to_contain_text("After")
    go(page, "/en/computer-science/networks")
    networks = row(page, "How networks work")
    expect(networks).to_contain_text("After Binary and hexadecimal")
    expect(networks).not_to_contain_text("The command line")


def test_logging_in_after_the_quiz(visit):
    """The page is loaded again then, but the answers still count."""
    page = visit(lesson_path("cs-base-shell/pipes"))
    finish = page.locator(".finish")
    for question, value in enumerate((1, 2, 1, "3", 2)):
        answer(page, question, value, "Correct")
    finish.get_by_role("link", name="Log in to save").click()
    page.get_by_role("link", name="Continue with Google").click()
    agree(page, "Late Login")
    expect(finish).to_contain_text("have finished")
    assert page.evaluate("location.pathname + location.search") == lesson_path(
        "cs-base-shell/pipes"
    )

    # Taking it back lasts, also after loading the page again.
    finish.get_by_text("Mark as not done").click()
    expect(finish).to_contain_text("Answer all")
    page.reload()
    ready(page)
    expect(finish).to_contain_text("Mark as done")
    expect(finish).to_contain_text("Answer all")


def test_progress_is_on_all_devices(visit):
    path = lesson_path("cs-base-shell/first-script")
    page = visit(path)
    log_in(page, "Two Devices")
    page.get_by_text("Mark as done without the quiz").click()
    expect(page.locator(".finish")).to_contain_text("have finished")

    page = visit(path)
    expect(page.locator(".finish")).to_contain_text("Answer all")
    log_in(page, "Two Devices")
    expect(page.locator(".finish")).to_contain_text("have finished")
    go(page, module_path("cs-base-shell", "de"))
    expect(page.locator(".lessons")).to_contain_text("✓ Fertig")


def test_unsaved(visit):
    """Nothing is shown as done that the server hasn't saved."""
    page = visit(lesson_path("cs-base-shell/pipes"), problems=("503",))
    log_in(page, "Unlucky")
    page.route("**/api/progress/**", lambda route: route.fulfill(status=503))
    finish = page.locator(".finish")
    finish.get_by_text("Mark as done").click()
    expect(finish.get_by_role("alert")).to_contain_text("couldn't be saved")
    expect(finish).to_contain_text("Answer all")
    page.unroute("**/api/progress/**")
    finish.get_by_text("Mark as done").click()
    expect(finish).to_contain_text("have finished")
    expect(finish.get_by_role("alert")).to_have_count(0)
