"""Logging in and out, with a stand-in for the providers.

All checks of one run share a database, so each uses people of its own.
"""

import json
import re

from playwright.sync_api import expect

from reader import agree, go, heading, lesson_path, ready, too_wide


def account(page):
    """The part of the header about the reader."""
    return page.locator(".bar .account")


def open_settings(page, name="Settings"):
    """From any page, by way of the profile."""
    account(page).get_by_role("link").click()
    page.locator("main").get_by_role("link", name=name).click()
    heading(page, name)


def choose(page, provider, name):
    page.get_by_role("link", name=provider).click()
    agree(page, name)


def test_login_leads_back(visit):
    """Readers return to where they were, stay logged in, and can log out."""
    lesson = lesson_path("cs-base-shell/pipes", "de")
    page = visit(lesson, languages=("de",))
    account(page).get_by_role("link", name="Anmelden").click()
    heading(page, "Anmelden")
    choose(page, "Weiter mit GitHub", "Ada Back")
    assert page.evaluate("location.pathname") == lesson
    expect(account(page)).to_have_text("Ada Back")
    page.reload()
    ready(page)

    open_settings(page, "Einstellungen")
    assert page.evaluate("location.pathname") == "/de/profile/settings"
    expect(page.locator("main")).to_contain_text("ada back@example.org")
    page.get_by_role("button", name="Abmelden").click()
    heading(page, "Anmelden")
    page.reload()
    ready(page)
    expect(account(page)).to_have_text("Anmelden")


def test_second_provider(visit):
    """The same address from another provider has to be connected first."""
    page = visit("/en/login")
    choose(page, "Continue with GitHub", "Ada Twice")
    page = visit("/en/login?to=/en/mathematics")
    choose(page, "Continue with Google", "Ada Twice")
    expect(page.get_by_role("alert")).to_contain_text("an account with GitHub")
    expect(page.locator("main .ways a")).to_have_count(1)

    # First the known one, which then goes on to the new one by itself.
    page.get_by_role("link", name="Continue with GitHub").click()
    page.get_by_label("Name").fill("Ada Twice")
    page.get_by_role("button", name="Agree").click()
    page.wait_for_url(re.compile("/google/authorize"))
    agree(page, "Ada Twice")
    assert page.evaluate("location.pathname") == "/en/mathematics"
    open_settings(page)
    expect(page.locator("main")).to_contain_text("GitHub, Google")


def test_connect_from_the_account(visit):
    page = visit("/en/login")
    choose(page, "Continue with Google", "Ada Adds")
    open_settings(page)
    page.get_by_role("link", name="Connect GitHub").click()
    page.get_by_role("button", name="Cancel").click()
    heading(page, "Settings")
    expect(page.get_by_role("alert")).to_have_text("You cancelled the login.")
    choose(page, "Connect GitHub", "Someone Else")
    heading(page, "Settings")
    expect(page.locator("main")).to_contain_text("GitHub, Google")
    expect(account(page)).to_have_text("Ada Adds")


def test_cancelled(visit):
    page = visit("/de/login", languages=("en",))
    page.get_by_role("link", name="Weiter mit Google").click()
    page.get_by_role("button", name="Cancel").click()
    expect(page.get_by_role("alert")).to_have_text("Du hast die Anmeldung abgebrochen.")
    expect(account(page)).to_have_text("Anmelden")


def test_long_names_fit(visit):
    page = visit("/en/login", phone=True)
    choose(page, "Continue with GitHub", "Ada Augusta King Countess of Lovelace")
    page.goto(lesson_path("cs-base-shell/pipes"))
    ready(page)
    expect(account(page)).to_contain_text("Ada Augusta")
    assert too_wide(page) <= 0
    account(page).get_by_role("link").click()
    heading(page, "Ada Augusta King Countess of Lovelace")
    assert too_wide(page) <= 0
    open_settings(page)
    page.get_by_text("Delete your account").click()
    assert too_wide(page) <= 0


def test_login_page_of_someone_logged_in(visit):
    page = visit("/en/login")
    choose(page, "Continue with GitHub", "Ada Again")
    page.goto("/en/login")
    ready(page)
    expect(page.locator("main")).to_contain_text("You are logged in as Ada Again.")
    page.get_by_role("link", name="Go to your profile").click()
    heading(page, "Ada Again")


def test_settings_need_a_login(visit):
    # The former address
    page = visit("/en/settings")
    assert page.evaluate("location.pathname") == "/en/profile/settings"
    heading(page, "Log in")
    choose(page, "Continue with GitHub", "Ada Settles")
    heading(page, "Settings")


def test_delete_the_account(visit):
    page = visit("/en/profile/settings", problems=("Failed to load resource", "503"))
    choose(page, "Continue with GitHub", "Ada Leaves")
    button = page.get_by_role("button", name="Delete for good")
    expect(button).to_be_hidden()
    page.get_by_text("Delete your account").click()

    # If that fails, the page says so, and the account is still there.
    page.route(
        "**/api/account",
        lambda route: route.fulfill(status=503)
        if route.request.method == "DELETE"
        else route.fallback(),
    )
    button.click()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be deleted")
    expect(account(page)).to_have_text("Ada Leaves")
    page.unroute("**/api/account")

    button.click()
    heading(page, "Your account is deleted")
    expect(account(page)).to_have_text("Log in")
    page.reload()
    ready(page)
    heading(page, "Log in")


def test_language_belongs_to_the_account(visit):
    """Chosen in one browser, and there after logging in with another."""
    page = visit("/en/login")
    choose(page, "Continue with GitHub", "Ada Speaks")
    page.locator(".language").select_option("de")
    page.wait_for_url("**/de")
    ready(page)
    page = visit("/en/login?to=/en/mathematics")
    choose(page, "Continue with GitHub", "Ada Speaks")
    assert page.evaluate("location.pathname") == "/de/mathematics"
    go(page, "/")
    assert page.evaluate("location.pathname") == "/de"

    # The choice in the header still counts.
    page.locator(".language").select_option("en")
    page.wait_for_url("**/en")
    ready(page)
    go(page, "/")
    assert page.evaluate("location.pathname") == "/en"


def test_download_the_data(visit):
    page = visit("/de/profile/settings")
    choose(page, "Weiter mit GitHub", "Ada Collects")
    with page.expect_download() as download:
        page.get_by_role("link", name="Deine Daten herunterladen").click()
    assert download.value.suggested_filename == "prima-principia.json"
    data = json.loads(download.value.path().read_text())
    assert data["name"] == "Ada Collects"
    assert [login["provider"] for login in data["login"]] == ["github"]
    heading(page, "Einstellungen")
