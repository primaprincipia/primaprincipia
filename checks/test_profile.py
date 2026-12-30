"""The profile, which leads to everything that is about the reader."""

import re

from playwright.sync_api import expect

from reader import agree, go, heading, log_in, module_path, ready, row, too_wide

PROFILE = "/en/profile"
COURSE = "/en/profile/enroll/course/learn-to-program"


def number(page, label):
    """The number above this label."""
    return page.locator(".numbers div").filter(has_text=label).locator("dd")


def enroll(page, path):
    go(page, path)
    page.get_by_role("button", name=re.compile("^Enroll")).click()


def test_profile_needs_an_account(visit):
    page = visit(PROFILE)
    heading(page, "Your profile")
    page.locator("main").get_by_role("link", name="Log in").click()
    page.get_by_role("link", name="Continue with GitHub").click()
    agree(page, "Ada Arrives")
    heading(page, "Ada Arrives")
    main = page.locator("main")
    expect(main).to_contain_text(re.compile(r"Joined on \w+ \d+, \d{4}"))
    for text in [
        "You haven't scheduled any lessons yet.",
        "No modules currently active.",
        "You haven't enrolled in anything yet.",
    ]:
        expect(main).to_contain_text(text)
    expect(number(page, "Lessons finished")).to_have_text("0")


def test_profile_shows_what_is_mine(visit):
    page = visit(module_path("cs-base-shell"))
    log_in(page, "Ada Owns")
    enroll(page, COURSE)
    heading(page, "Your plan")
    enroll(page, module_path("cs-arch-binary"))
    page.get_by_role("button", name="Unenroll").wait_for()
    # Part of the course, so it isn't listed once more.
    go(page, module_path("cs-base-shell"))
    page.get_by_role("button", name="Make active").click()
    page.get_by_role("button", name="Pause").wait_for()
    assert page.request.put("/api/progress/cs-base-shell/pipes").ok
    page.reload()
    ready(page)

    page.locator(".bar .account a").click()
    heading(page, "Ada Owns")
    expect(row(page, "Learn to program")).to_be_visible()
    expect(page.locator(".row b")).to_have_text(["Learn to program", "Binary and hexadecimal"])
    expect(number(page, "Lessons finished")).to_have_text("1")
    expect(number(page, "Modules finished")).to_have_text("0")

    # The row leads to the module, and the button to its next lesson.
    active = page.locator(".learning li")
    expect(active).to_have_count(1)
    active.locator(".action").click()
    expect(page.locator("article")).to_be_visible()
    page.go_back()
    active.click(position={"x": 5, "y": 5})
    heading(page, "The command line")
    page.go_back()
    active.get_by_role("button", name="Pause").click()
    expect(page.locator("main")).to_contain_text("No modules currently active.")

    page.get_by_role("heading", name="Enrolled").get_by_role("link").click()
    heading(page, "Your plan")
    expect(row(page, "Introduction to programming")).to_be_visible()


def test_german_on_a_phone(visit):
    page = visit("/de/profile", phone=True)
    log_in(page, "Ada Klein")
    page.goto("/de/profile")
    ready(page)
    heading(page, "Ada Klein")
    expect(page.locator("main")).to_contain_text(re.compile(r"Dabei seit \d+\. \w+ \d{4}"))
    expect(number(page, "Lektionen abgeschlossen")).to_have_text("0")
    assert too_wide(page) <= 0
