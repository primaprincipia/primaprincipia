"""Enrolling in courses and modules, which puts them into the reader's plan."""

from playwright.sync_api import expect

from reader import go, heading, log_in, module_path, row, too_wide

COURSE = "/en/computer-science/courses/learn-to-code"


def dialog(page):
    """Opens the dialog that asks what else to add."""
    page.get_by_role("button", name="Enroll", exact=True).click()
    expect(page.get_by_role("dialog")).to_be_visible()
    return page.get_by_role("dialog")


def add(page):
    dialog(page).get_by_role("button", name="Enroll", exact=True).click()
    expect(page.get_by_role("dialog")).to_be_hidden()
    expect(page.get_by_role("button", name="Unenroll")).to_be_visible()


def remove(page):
    page.get_by_role("button", name="Unenroll").click()
    expect(page.get_by_role("button", name="Enroll", exact=True)).to_be_visible()


def test_plan_needs_an_account(visit):
    page = visit("/en/profile/plan")
    heading(page, "Your plan")
    page.locator("main").get_by_role("link", name="Log in").wait_for()
    expect(page.locator(".bar .plan")).to_have_count(0)
    go(page, COURSE)
    expect(page.locator(".bar .account")).to_have_text("Log in")
    expect(page.get_by_role("button", name="plan")).to_have_count(0)


def test_enroll_in_a_course(visit):
    page = visit(COURSE)
    log_in(page, "Ada Plans")
    required = page.locator(".rows .row").filter(has_not_text="Optional")
    modules = required.locator("b").all_text_contents()
    add(page)
    page.locator(".bar .plan").get_by_role("link", name="Your plan").click()
    heading(page, "Your plan")
    # The course itself, and all of its modules except optional ones.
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


def test_enroll_in_a_module(visit):
    page = visit(module_path("cs-shell", "de"))
    log_in(page, "Ada Picks")
    page.get_by_role("button", name="Einschreiben").click()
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
    dialog(page).get_by_role("button", name="Enroll", exact=True).click()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be saved")
    expect(page.get_by_role("button", name="Enroll", exact=True)).to_be_visible()


def test_choose_modules(visit):
    """Needed ones are ticked, others aren't, and what is known can't be."""
    page = visit(module_path("cs-shell"))
    log_in(page, "Ada Chooses")
    page.get_by_role("button", name="I already know this").click()
    page.get_by_role("button", name="I don't know this after all").wait_for()
    # There is nothing to choose any more.
    expect(page.get_by_role("button", name="Enroll", exact=True)).to_have_count(0)

    go(page, module_path("cs-memory"))
    box = dialog(page)
    shell = box.get_by_role("checkbox", name="The shell")
    expect(shell).to_be_disabled()
    expect(box.locator("li", has_text="The shell")).to_contain_text("Known")
    assert box.locator("ul").count() == 2
    for ticked in box.locator("ul").first.get_by_role("checkbox").all():
        expect(ticked).to_be_checked()
    for ticked in box.locator("ul").nth(1).get_by_role("checkbox").all():
        expect(ticked).not_to_be_checked()

    # Cancelling changes nothing, also with the keyboard.
    page.keyboard.press("Escape")
    expect(box).to_be_hidden()
    expect(page.get_by_role("button", name="Enroll", exact=True)).to_be_visible()

    # Ticking something also ticks what it needs.
    dialog(page).get_by_role("button", name="Only this module").click()
    python = box.get_by_role("checkbox", name="Python basics")
    expect(python).not_to_be_checked()
    box.get_by_role("checkbox", name="C basics").check()
    expect(python).to_be_checked()
    box.get_by_role("button", name="Enroll", exact=True).click()
    page.locator(".bar .plan a").click()
    heading(page, "Your plan")
    expect(page.locator(".rows .row b")).to_have_text(
        ["Python basics", "C basics", "Stack and heap"], use_inner_text=True
    )
