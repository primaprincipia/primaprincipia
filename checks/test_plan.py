"""Signing up for courses and modules, which puts them into the reader's plan."""

from playwright.sync_api import expect

from reader import go, heading, log_in, module_path, row, too_wide

COURSE = "/en/computer-science/courses/learn-to-code"


def add(page):
    page.get_by_role("button", name="Add to your plan").click()
    expect(page.get_by_role("button", name="Remove from your plan")).to_be_visible()


def remove(page):
    page.get_by_role("button", name="Remove from your plan").click()
    expect(page.get_by_role("button", name="Add to your plan")).to_be_visible()


def test_plan_needs_an_account(visit):
    page = visit("/en/plan")
    heading(page, "Your plan")
    page.locator("main").get_by_role("link", name="Log in").wait_for()
    expect(page.locator(".bar .plan")).to_have_count(0)
    go(page, COURSE)
    expect(page.locator(".bar .account")).to_have_text("Log in")
    expect(page.get_by_role("button", name="plan")).to_have_count(0)


def test_sign_up_for_a_course(visit):
    page = visit(COURSE)
    log_in(page, "Ada Plans")
    modules = page.locator(".rows").first.locator(".row b").all_text_contents()
    add(page)
    page.locator(".bar .plan").get_by_role("link", name="Your plan").click()
    heading(page, "Your plan")
    # The course itself, and all of its modules.
    expect(page.locator(".rows").first.locator(".row")).to_have_count(1)
    planned = page.locator(".rows").nth(1).locator(".row b").all_text_contents()
    assert sorted(planned) == sorted(modules)
    page.reload()
    expect(page.locator(".rows").nth(1).locator(".row")).to_have_count(len(modules))

    # What someone knows moves to the end.
    go(page, module_path("cs-shell"))
    page.get_by_role("button", name="I already know this").click()
    page.get_by_role("button", name="I don't know this after all").wait_for()
    page.locator(".bar .plan a").click()
    heading(page, "Your plan")
    expect(page.locator("main h2").last).to_have_text("Done")
    expect(page.locator(".rows").last.locator(".row")).to_have_count(1)

    go(page, COURSE)
    remove(page)
    page.locator(".bar .plan a").click()
    expect(page.locator("main")).to_contain_text("Your plan is empty.")


def test_sign_up_for_a_module(visit):
    page = visit(module_path("cs-shell", "de"))
    log_in(page, "Ada Picks")
    page.get_by_role("button", name="Zu deinem Plan hinzufügen").click()
    page.locator(".bar .plan").get_by_role("link", name="Dein Plan").click()
    heading(page, "Dein Plan")
    expect(row(page, "Die Shell")).to_be_visible()
    # Its lessons are written, so there is something to start with.
    expect(page.locator("main .action")).to_be_visible()


def test_plan_on_a_phone(visit):
    page = visit(COURSE, phone=True)
    log_in(page, "Ada Walks")
    add(page)
    assert too_wide(page) <= 0
    page.locator(".bar .account a").click()
    page.locator("main").get_by_role("link", name="Your plan").click()
    heading(page, "Your plan")
    assert too_wide(page) <= 0


def test_unsaved_plan(visit):
    page = visit(COURSE, problems=("Failed to load resource", "503"))
    log_in(page, "Ada Fails")
    page.route("**/api/plan/**", lambda route: route.fulfill(status=503))
    page.get_by_role("button", name="Add to your plan").click()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be saved")
    expect(page.get_by_role("button", name="Add to your plan")).to_be_visible()
