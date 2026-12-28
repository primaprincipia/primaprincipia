"""Checks quizzes, and the progress that comes from them."""

from playwright.sync_api import expect

from reader import answer, go, heading, lesson_path, module_path, ready, row


def test_quiz_finishes_a_lesson(visit):
    page = visit(module_path("cs-virtual-memory"))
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

    go(page, module_path("cs-virtual-memory"))
    expect(page.locator("main")).to_contain_text("1 of 5 lessons")
    expect(page.locator("main")).to_contain_text("Continue: Page tables in practice")


def test_shell_answers(visit):
    page = visit(lesson_path("cs-shell/pipes"))
    for question, value in enumerate((1, 2, 1, "3", 2)):
        answer(page, question, value, "Correct")
    expect(page.locator(".finish")).to_contain_text("have finished")

    page = visit(lesson_path("cs-shell/first-script"))
    for question, value in enumerate(("8", "22", "14", 1, 1)):
        answer(page, question, value, "Correct")
    expect(page.locator(".finish")).to_contain_text("have finished")


def test_known_module(visit):
    page = visit(module_path("cs-shell"))
    page.get_by_text("I already know this", exact=True).click()
    go(page, "/en/computer-science/programming")
    expect(row(page, "The shell")).to_contain_text("Done")
    # Known modules are no longer listed as needed.
    expect(row(page, "C basics")).to_contain_text("After Python basics")
    expect(row(page, "C basics")).not_to_contain_text("The shell")


def test_stored_progress(visit):
    """Progress may use former ids, and name lessons that no longer exist."""
    page = visit(module_path("cs-pointers"))
    page.evaluate(
        "localStorage.setItem('courses.progress', 'virtual-memory/tlb\\ngone/x\\npointers')"
    )
    page.reload()
    ready(page)
    expect(page.locator("main")).to_contain_text("I don't know this after all")
    go(page, module_path("cs-virtual-memory"))
    expect(page.locator("main")).to_contain_text("1 of 5 lessons")
