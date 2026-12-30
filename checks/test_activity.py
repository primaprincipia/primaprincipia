"""What the reader has done, as a map of the last year and as a list."""

from datetime import datetime, timedelta, timezone

from playwright.sync_api import expect

from reader import go, heading, log_in, module_path, ready, too_wide

PROFILE = "/en/profile"
ACTIVITY = "/en/profile/activity"

# Twelve o'clock, so that a day more or less is a matter of the time zone only.
NOON = datetime.now(timezone.utc).replace(hour=12, minute=0, second=0, microsecond=0)


def lesson(key, when):
    return {"at": int(when.timestamp()), "what": {"Lesson": key}}


def show(page, events):
    """Opens the page as if the reader had done this."""
    page.route("**/api/account/activity", lambda route: route.fulfill(json=events))
    page.reload()
    ready(page)


def test_activity(visit):
    page = visit(module_path("cs-base-shell"))
    log_in(page, "Ada Acts")
    go(page, PROFILE)
    expect(page.locator("main")).to_contain_text("Nothing here yet.")
    expect(page.locator(".heatmap button")).to_have_count(0)

    # Needs nothing, so there is nothing to confirm.
    go(page, module_path("cs-base-linux"))
    page.get_by_role("button", name="Enroll").click()
    page.get_by_role("button", name="Unenroll").wait_for()
    assert page.request.put("/api/progress/cs-base-shell/pipes").ok
    go(page, PROFILE)
    feed = page.locator(".feed li")
    expect(feed).to_have_count(2)
    expect(page.locator(".feed")).to_contain_text("Finished a lesson · The command line")
    expect(page.locator(".feed")).to_contain_text("Enrolled in a module")
    # Only lessons count for the map.
    expect(page.locator(".heatmap")).to_contain_text("1 lesson finished in the last 12 months")
    expect(page.locator(".heatmap button")).to_have_count(1)
    page.get_by_role("heading", name="Activity").get_by_role("link").click()
    heading(page, "Your activity")
    expect(feed).to_have_count(2)
    feed.filter(has_text="Finished").get_by_role("link").click()
    expect(page.locator("article")).to_be_visible()


def test_select_a_day(visit):
    page = visit(PROFILE)
    log_in(page, "Ada Selects")
    week = NOON - timedelta(days=7)
    events = [
        lesson("cs-base-shell/pipes", NOON - timedelta(days=1)),
        lesson("cs-arch-pointers/memory", week),
        lesson("cs-os-virtual-memory/pages", week),
        # Neither of them is on the map.
        lesson("nope/nope", week),
        lesson("cs-base-shell/pipes", NOON - timedelta(days=400)),
    ]
    lessons = page.request.get("/content/en/profile").json()["body"]["Profile"]["modules"]
    keys = [k for row, _ in lessons for k in row["module"]["outline"]["lessons"]]
    # Whatever they are called, as long as they exist.
    events[1]["what"]["Lesson"], events[2]["what"]["Lesson"] = keys[:2]
    show(page, events)
    days = page.locator(".heatmap button")
    feed = page.locator(".feed li")
    expect(days).to_have_count(2)
    expect(feed).to_have_count(4)
    expect(page.locator(".heatmap")).to_contain_text("3 lessons finished")
    days.first.click()
    expect(days.first).to_have_attribute("aria-pressed", "true")
    expect(feed).to_have_count(2)
    page.get_by_role("button", name="Show all days").click()
    expect(feed).to_have_count(4)

    # Only one stop for the tab key, and the arrows do the rest.
    expect(page.locator(".heatmap button[tabindex='0']")).to_have_count(1)
    days.first.focus()
    page.keyboard.press("ArrowRight")
    expect(days.last).to_be_focused()
    page.keyboard.press("Enter")
    expect(feed).to_have_count(1)


def test_profile_shows_the_newest(visit):
    page = visit(PROFILE)
    log_in(page, "Ada Exceeds")
    events = [lesson("cs-base-shell/pipes", NOON - timedelta(days=d)) for d in range(1, 15)]
    show(page, events)
    expect(page.locator(".feed li")).to_have_count(10)
    page.goto(ACTIVITY)
    expect(page.locator(".feed li")).to_have_count(14)


def test_days_are_those_of_the_reader(visit):
    """Eleven in the evening in London is the next day in Tokyo."""
    late = (NOON - timedelta(days=3)).replace(hour=23)
    for zone, day in [("UTC", late), ("Asia/Tokyo", late + timedelta(days=1))]:
        page = visit(PROFILE, timezone_id=zone)
        log_in(page, "Ada Travels")
        show(page, [lesson("cs-base-shell/pipes", late)])
        name = f"{day:%B} {day.day}, {day.year}: 1 lesson finished"
        expect(page.locator(".heatmap button")).to_have_accessible_name(name)


def test_on_a_phone(visit):
    page = visit("/de/profile/activity", phone=True)
    page.get_by_role("link", name="Anmelden").last.wait_for()
    log_in(page, "Ada Scrollt")
    page.goto("/de/profile/activity")
    ready(page)
    heading(page, "Deine Aktivität")
    show(page, [lesson("cs-base-shell/pipes", NOON)])
    # The map scrolls, and starts with today.
    expect(page.locator(".heatmap button")).to_be_in_viewport()
    assert too_wide(page) <= 0


def test_activity_without_an_answer(visit):
    page = visit(PROFILE, problems=("Failed to load resource", "503"))
    log_in(page, "Ada Waits")
    page.route("**/api/account/activity", lambda route: route.fulfill(status=503))
    page.reload()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be loaded")
