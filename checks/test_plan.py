"""Enrolling in courses and modules, which puts them into the reader's plan."""

import re

from playwright.sync_api import expect

from reader import agree, enroll_in, go, heading, log_in, module_path, ready, row, too_wide

COURSE = "/en/computer-science/courses/learn-to-program"
ENROLL = "/en/profile/enroll/course/learn-to-program"
PLAN = "/en/profile/plan"


def choice(page, title):
    """A module on the page to enroll."""
    return page.locator(".enrolling li").filter(
        has=page.locator("h2").get_by_text(title, exact=True)
    )


def enroll(page):
    """Confirms, which leads to the plan."""
    page.get_by_role("button", name=re.compile("^Enroll in this")).click()
    heading(page, "Your plan")


def open_plan(page):
    """From any page, by way of the profile."""
    page.locator(".bar .account a").click()
    page.get_by_role("heading", name="Enrolled").get_by_role("link").click()
    heading(page, "Your plan")


def planned(page, title="Modules"):
    """Titles of the modules below a heading of the plan."""
    rows = page.locator(f"h2:text-is('{title}') + .rows")
    return rows.locator(".row b")


def unenroll(page):
    """Asks to leave, and returns the question what to remove too."""
    page.get_by_role("button", name="Unenroll").click()
    question = page.locator(".leaving")
    question.wait_for()
    return question


def leave(question):
    question.get_by_role("button", name="Unenroll").click()
    expect(question).to_have_count(0)


def test_enrolling_needs_an_account(visit):
    page = visit(PLAN)
    heading(page, "Your plan")
    page.locator("main").get_by_role("link", name="Log in").wait_for()
    expect(page.locator(".bar .account")).to_have_text("Log in")

    # Everyone can see what a course consists of.
    go(page, COURSE)
    page.get_by_role("link", name="Enroll").click()
    heading(page, "Enroll in “Learn to program”")
    expect(page.locator(".enrolling li")).to_have_count(10)
    expect(page.locator(".enrolling li button")).to_have_count(0)
    page.locator("main").get_by_role("link", name="Log in").click()
    page.get_by_role("link", name="Continue with GitHub").click()
    agree(page, "Ada Begins")
    heading(page, "Enroll in “Learn to program”")
    enroll(page)


def test_enroll_in_a_course(visit):
    page = visit(COURSE)
    log_in(page, "Ada Plans")
    page.get_by_role("link", name="Enroll").click()
    shell = choice(page, "The command line")
    expect(shell).to_contain_text("5 lessons, 2 of them ready · 55 min")
    git = choice(page, "Version control")
    expect(git).to_contain_text("Optional")
    expect(git.locator(".why")).to_contain_text("every day")
    git.get_by_role("button", name="Add").click()
    expect(git).to_contain_text("Added")

    # Nothing is saved before the end.
    go(page, PLAN)
    expect(page.locator("main")).to_contain_text("Your plan is empty.")
    go(page, ENROLL)
    expect(git).not_to_contain_text("Added")
    git.get_by_role("button", name="Add").click()
    enroll(page)
    # In an order that works, without the other optional ones.
    expect(planned(page)).to_have_text([
        "Introduction to computer science",
        "Setting up Linux",
        "The command line",
        "Version control",
        "Introduction to programming",
        "Rust",
        "Debugging",
    ])
    expect(planned(page, "Courses")).to_have_text(["Learn to program"])
    page.reload()
    expect(planned(page)).to_have_count(7)

    go(page, ENROLL)
    expect(page.locator(".confirm")).to_contain_text("You are enrolled.")
    go(page, COURSE)
    question = unenroll(page)
    expect(question).to_contain_text("because of this course")
    expect(question.locator("label")).to_have_text(
        ["Introduction to computer science", "Introduction to programming", "Rust", "Debugging"]
    )
    # Nothing has happened yet.
    question.get_by_role("button", name="Cancel").click()
    expect(question).to_have_count(0)
    leave(unenroll(page))
    page.get_by_role("link", name="Enroll").wait_for()
    open_plan(page)
    # The reader picked the last one, so it stays, and so does what it needs.
    expect(planned(page)).to_have_text(["Setting up Linux", "The command line", "Version control"])


def test_a_course_that_builds_on_another(visit):
    course = "/en/computer-science/courses/how-computers-work"
    page = visit(module_path("cs-base-linux"))
    log_in(page, "Ada Builds")
    page.get_by_text("Skip this module", exact=True).click()
    page.get_by_text("Don't skip this module").wait_for()
    go(page, course)
    needed = page.locator(".before p").nth(1)
    expect(needed).to_have_text(
        "What you need from there: The command line, Introduction to programming, Rust"
    )
    page.get_by_role("link", name="Enroll").click()
    heading(page, "Enroll in “How computers work”")
    expect(page.locator("main")).to_contain_text("The course builds on “Learn to program”")
    lists = page.locator(".enrolling ol")
    expect(lists).to_have_count(2)
    expect(lists.first.locator("h2")).to_have_text(
        ["Setting up Linux", "The command line", "Introduction to programming", "Rust"]
    )
    expect(choice(page, "Setting up Linux")).to_contain_text("Skipped")
    # It isn't part of this course, but its modules need it.
    rust = choice(page, "Rust")
    rust.get_by_role("button", name="Skip").click()
    expect(rust.get_by_role("alert")).not_to_contain_text("part of the course")
    expect(rust.get_by_role("alert")).to_contain_text("These build on it: Pointers")
    rust.get_by_role("button", name="Keep it").click()
    enroll(page)
    # Only the modules, and before those of the course itself
    expect(planned(page, "Courses")).to_have_text(["How computers work"])
    expect(planned(page).nth(0)).to_have_text("The command line")
    expect(planned(page).nth(2)).to_have_text("Rust")
    expect(planned(page)).to_have_count(13)
    expect(planned(page, "Skipped")).to_have_text(["Setting up Linux"])

    go(page, course)
    question = unenroll(page)
    expect(question.get_by_label("Rust")).to_be_checked()
    leave(question)
    go(page, PLAN)
    expect(page.locator("main")).not_to_contain_text("The command line")


def test_skip_a_module(visit):
    page = visit(ENROLL)
    log_in(page, "Ada Skips")
    page.goto(ENROLL)
    rust = choice(page, "Rust")
    rust.get_by_role("button", name="Skip").click()
    warning = rust.get_by_role("alert")
    expect(warning).to_contain_text("don't recommend skipping")
    # Not the optional one, which the reader doesn't take.
    expect(warning).to_contain_text("These build on it: Debugging.")
    warning.get_by_role("button", name="Keep it").click()
    expect(warning).to_have_count(0)
    expect(rust).not_to_contain_text("Skipped")

    rust.get_by_role("button", name="Skip").click()
    warning.get_by_role("button", name="Skip anyway").click()
    expect(rust).to_contain_text("Skipped")
    enroll(page)
    others = [
        "Introduction to computer science",
        "Setting up Linux",
        "The command line",
        "Introduction to programming",
    ]
    expect(planned(page)).to_have_text([*others, "Debugging"])
    expect(planned(page, "Skipped")).to_have_text(["Rust"])
    expect(row(page, "The command line")).to_contain_text("After Setting up Linux")

    # Skipped isn't done, but it isn't in the way either.
    go(page, COURSE)
    expect(page.locator(".meter")).to_contain_text("0 of 6 modules done, 1 skipped")
    expect(row(page, "Debugging")).not_to_contain_text("After")

    # Undoing it brings the module back into the plan.
    row(page, "Rust").click()
    page.get_by_role("button", name="Don't skip this module").click()
    expect(page.get_by_role("button", name="Unenroll")).to_be_visible()
    open_plan(page)
    expect(planned(page)).to_have_text([*others, "Rust", "Debugging"])


def test_enroll_in_a_module(visit):
    page = visit(module_path("cs-base-linux"))
    log_in(page, "Ada Picks")
    # It needs nothing, so there is nothing to ask.
    page.get_by_role("button", name="Enroll").click()
    expect(page.get_by_role("button", name="Unenroll")).to_be_visible()

    go(page, module_path("cs-arch-memory"))
    page.get_by_role("link", name="Enroll").click()
    heading(page, "Enroll in “Stack and heap”")
    expect(choice(page, "Setting up Linux")).to_contain_text("Enrolled")
    expect(choice(page, "Setting up Linux").get_by_role("button")).to_have_count(0)
    expect(page.locator(".enrolling li").last).to_contain_text("This module")
    # Together with what it needs itself.
    choice(page, "Reading assembly").get_by_role("button", name="Add").click()
    expect(choice(page, "The processor")).to_contain_text("Added")
    choice(page, "Reading assembly").get_by_role("button", name="Remove").click()
    choice(page, "The processor").get_by_role("button", name="Remove").click()
    enroll(page)
    expect(planned(page)).to_have_count(7)
    expect(row(page, "Stack and heap")).to_be_visible()


def learning(page, title):
    """An active module at the top of the plan."""
    return page.locator(".learning li").filter(
        has=page.locator("h3").get_by_text(title, exact=True)
    )


def test_active_modules(visit):
    page = visit(module_path("cs-os-virtual-memory"))
    log_in(page, "Ada Focuses")
    start = page.get_by_role("button", name="Make active", exact=True)
    pause = page.get_by_role("button", name="Pause", exact=True)
    page.get_by_role("link", name="Enroll").click()
    enroll(page)
    # Nothing is active before the reader says so.
    expect(page.locator(".learning")).to_have_count(0)
    expect(page.locator("main")).to_contain_text("make it active")

    row(page, "Virtual memory").click()
    start.click()
    expect(pause).to_be_visible()
    expect(page.locator(".module .state").first).to_contain_text("Active")
    # Only the one that has a lesson, and only until it is active too.
    offer = page.locator(".offer")
    expect(offer).to_have_count(1)
    expect(offer).to_contain_text("Pointers")
    offer.get_by_role("button", name="Make that active too").click()
    expect(offer).to_have_count(0)

    open_plan(page)
    titles = page.locator(".learning h3")
    expect(titles).to_have_text(["Pointers", "Virtual memory"])
    expect(planned(page).get_by_text("Pointers", exact=True)).to_have_count(0)
    page.reload()
    expect(titles).to_have_count(2)
    ready(page)
    learning(page, "Pointers").get_by_role("button", name="Pause").click()
    expect(titles).to_have_text(["Virtual memory"])
    expect(planned(page).get_by_text("Pointers", exact=True)).to_have_count(1)

    # Leads to a lesson, not to the module.
    learning(page, "Virtual memory").locator(".action").click()
    expect(page.locator("article")).to_be_visible()

    # It stays active only as long as it is in the plan.
    go(page, module_path("cs-os-virtual-memory"))
    leave(unenroll(page))
    expect(pause).to_have_count(0)
    open_plan(page)
    expect(page.locator(".learning")).to_have_count(0)


def test_choose_what_to_remove(visit):
    page = visit(ENROLL)
    log_in(page, "Ada Leaves")
    page.goto(ENROLL)
    enroll(page)
    row(page, "The command line").click()
    page.get_by_role("button", name="Make active").click()
    page.get_by_role("button", name="Pause").wait_for()

    go(page, COURSE)
    question = unenroll(page)
    linux = question.get_by_label("Setting up Linux")
    shell = question.get_by_label("The command line")
    intro = question.get_by_label("Introduction to programming")
    rust = question.get_by_label("Rust")
    # What the reader is learning now stays, unless they tick it, and so does
    # what it needs.
    expect(shell).not_to_be_checked()
    expect(linux).not_to_be_checked()
    expect(intro).to_be_checked()
    expect(question.locator("label").nth(2)).to_contain_text("Active")
    # Rust needs the other one, so keeping it keeps that.
    rust.uncheck()
    expect(intro).not_to_be_checked()
    # And without that one, it goes too.
    intro.check()
    expect(rust).to_be_checked()
    expect(shell).not_to_be_checked()
    leave(question)
    go(page, PLAN)
    expect(learning(page, "The command line")).to_be_visible()
    expect(planned(page)).to_have_text(["Setting up Linux"])

    # The first is only there for the second now, but can stay without it.
    learning(page, "The command line").locator("h3 a").click()
    question = unenroll(page)
    linux = question.get_by_label("Setting up Linux")
    expect(linux).to_be_checked()
    linux.uncheck()
    leave(question)
    open_plan(page)
    expect(planned(page)).to_have_text(["Setting up Linux"])


def test_finishing_a_lesson_activates_nothing(visit):
    page = visit(module_path("cs-base-shell"))
    log_in(page, "Ada Finishes")
    enroll_in(page, "cs-base-shell")
    expect(page.get_by_role("button", name="Make active")).to_be_visible()
    # As if the quiz had been answered
    saved = page.request.put("/api/progress/cs-base-shell/pipes")
    assert saved.ok
    go(page, PLAN)
    expect(row(page, "The command line")).to_contain_text("1 of 5 lessons")
    expect(page.locator(".learning")).to_have_count(0)
    # The next lesson is the other one.
    row(page, "The command line").click()
    page.get_by_role("button", name="Make active").click()
    open_plan(page)
    shell = learning(page, "The command line")
    expect(shell).to_contain_text("1 of 5 lessons")
    expect(shell.locator(".action")).not_to_have_attribute("href", re.compile("/pipes$"))


def test_german(visit):
    page = visit("/de/profile/enroll/course/learn-to-program")
    log_in(page, "Ada Plant")
    page.goto("/de/profile/enroll/course/learn-to-program")
    heading(page, "In „Programmieren lernen“ einschreiben")
    page.get_by_role("button", name="In diesen Kurs einschreiben").click()
    heading(page, "Dein Plan")
    expect(row(page, "Die Kommandozeile")).to_be_visible()


def test_on_a_phone(visit):
    page = visit(COURSE, phone=True)
    log_in(page, "Ada Walks")
    assert too_wide(page) <= 0
    page.get_by_role("link", name="Enroll").click()
    choice(page, "Introduction to programming").get_by_role("button", name="Skip").click()
    expect(page.get_by_role("alert")).to_be_visible()
    assert too_wide(page) <= 0
    enroll(page)
    assert too_wide(page) <= 0
    row(page, "The command line").click()
    page.get_by_role("button", name="Make active").click()
    page.get_by_role("button", name="Pause").wait_for()
    assert too_wide(page) <= 0
    go(page, COURSE)
    unenroll(page)
    assert too_wide(page) <= 0
    open_plan(page)
    expect(learning(page, "The command line")).to_be_visible()
    assert too_wide(page) <= 0


def test_unsaved_plan(visit):
    page = visit(ENROLL, problems=("Failed to load resource", "503"))
    log_in(page, "Ada Fails")
    page.goto(ENROLL)
    page.route("**/api/plan/**", lambda route: route.fulfill(status=503))
    page.get_by_role("button", name="Enroll in this course").click()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be saved")
    heading(page, "Enroll in “Learn to program”")
