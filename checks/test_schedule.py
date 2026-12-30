"""The schedule, which gives lessons a time."""

import re

from playwright.sync_api import expect

from reader import go, heading, log_in, module_path, too_wide

SCHEDULE = "/en/profile/schedule"


def tomorrow(page):
    """The weekday of tomorrow in the browser, from 1 for Monday."""
    today = page.evaluate("new Date().getDay()")
    return today % 7 + 1


def activate(page, module="cs-shell"):
    go(page, module_path(module))
    page.get_by_role("button", name="Enroll", exact=True).click()
    page.get_by_role("button", name="Make active").click()
    page.get_by_role("button", name="Pause").wait_for()


def add(page, weekday, start, end):
    page.get_by_role("combobox", name="Day").select_option(str(weekday))
    page.get_by_label("From").fill(start)
    page.get_by_label("To", exact=True).fill(end)
    page.get_by_role("button", name="Add time").click()


def test_schedule_needs_an_account(visit):
    page = visit(SCHEDULE)
    heading(page, "Your schedule")
    main = page.locator("main")
    expect(main.get_by_role("link", name="Log in")).to_be_visible()
    log_in(page, "Ada Waits")
    expect(main).to_contain_text("You haven't scheduled any lessons yet.")
    # With a time, but nothing to learn
    add(page, 1, "18:00", "19:00")
    expect(main).to_contain_text("no active module has any lessons left")
    main.get_by_role("link", name="Go to your plan").click()
    heading(page, "Your plan")


def test_lessons_get_their_times(visit):
    page = visit(SCHEDULE)
    log_in(page, "Ada Plans")
    activate(page)
    go(page, SCHEDULE)
    add(page, tomorrow(page), "18:00", "19:00")
    planned = page.locator(".planned")
    expect(planned.locator("h3")).to_have_text(["Tomorrow"])
    expect(planned.locator("time")).to_have_text(["18:00", "18:20", "18:40"])
    expect(planned.locator("a")).to_have_text(
        ["Connecting programs", "Practical: a first script", "Exam"]
    )

    # The profile has the same, and leads to the page.
    go(page, "/en/profile")
    expect(planned.locator("time")).to_have_count(3)
    page.get_by_role("link", name="Schedule", exact=True).click()
    heading(page, "Your schedule")

    # What is finished makes room.
    assert page.request.put("/api/progress/cs-shell/pipes").ok
    page.reload()
    expect(planned.locator("time")).to_have_text(["18:00", "18:20"])
    planned.get_by_role("link", name="Practical: a first script").click()
    heading(page, "Practical: a first script")

    go(page, SCHEDULE)
    page.get_by_role("button", name=re.compile("^Remove")).click()
    expect(page.locator("main")).to_contain_text("You haven't scheduled any lessons yet.")
    expect(page.locator(".times li")).to_have_count(0)
    page.reload()
    expect(page.locator("main")).to_contain_text("You haven't scheduled any lessons yet.")


def test_times_are_checked(visit):
    page = visit(SCHEDULE, problems=("503",))
    log_in(page, "Ada Errs")
    times = page.locator(".times li span")
    alert = page.locator("main [role=alert]")
    add(page, 1, "19:00", "18:00")
    expect(alert).to_have_text("The end has to be after the start.")
    add(page, 3, "22:30", "00:00")
    expect(times).to_have_text(["Wednesday, 22:30 to 00:00"])
    expect(alert).to_have_count(0)
    add(page, 3, "23:00", "23:30")
    expect(alert).to_have_text("You already have a study time then.")
    # In the order of the week, and the form keeps what was entered.
    add(page, 1, "07:00", "07:30")
    expect(times).to_have_text(["Monday, 07:00 to 07:30", "Wednesday, 22:30 to 00:00"])
    expect(page.get_by_label("From")).to_have_value("07:00")

    page.route("**/api/schedule/**", lambda route: route.fulfill(status=503))
    add(page, 5, "07:00", "07:30")
    expect(alert).to_have_text("That couldn't be saved. Please try again.")
    expect(times).to_have_count(2)
    page.reload()
    expect(alert).to_contain_text("couldn't be loaded")


def test_the_time_zone_is_kept(visit):
    page = visit(SCHEDULE)
    log_in(page, "Ada Travels")
    here = page.evaluate("Intl.DateTimeFormat().resolvedOptions().timeZone")
    main = page.locator("main")
    add(page, 1, "18:00", "19:00")
    expect(main).to_contain_text(f"Your time zone is {here}.")
    expect(page.get_by_role("button", name=re.compile("^Change it"))).to_have_count(0)
    # As if saved somewhere else
    other = "Asia/Tokyo" if here != "Asia/Tokyo" else "Europe/Berlin"
    settings = {"time_zone": other, "times": [{"weekday": 1, "from": 1080, "to": 1140}]}
    assert page.request.put("/api/schedule/en", data=settings).ok
    page.reload()
    expect(main).to_contain_text(f"Your time zone is {other}.")
    # Another time doesn't change it, only the button does.
    add(page, 2, "18:00", "19:00")
    expect(page.locator(".times li")).to_have_count(2)
    expect(main).to_contain_text(f"Your time zone is {other}.")
    page.get_by_role("button", name=f"Change it to {here}").click()
    expect(main).to_contain_text(f"Your time zone is {here}.")
    expect(page.locator(".times li")).to_have_count(2)


def test_schedule_in_german_on_a_phone(visit):
    page = visit("/de/profile/schedule")
    page.set_viewport_size({"width": 360, "height": 740})
    log_in(page, "Ada Lernt")
    page.get_by_label("Tag").select_option("4")
    page.get_by_role("button", name="Zeit hinzufügen").click()
    expect(page.locator(".times li span")).to_have_text("Donnerstag, 18:00 bis 19:00")
    assert too_wide(page) <= 0
