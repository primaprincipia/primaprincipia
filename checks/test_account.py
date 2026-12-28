"""Logging in and out, with a stand-in for the providers.

All checks of one run share a database, so each uses people of its own.
"""

import re

from playwright.sync_api import expect

from reader import heading, lesson_path, ready, too_wide


def account(page):
    """The part of the header about the reader."""
    return page.locator(".bar .account")


def agree(page, name):
    page.get_by_label("Name").fill(name)
    page.get_by_role("button", name="Agree").click()
    page.wait_for_url(re.compile("/(en|de)(/|$)"))
    ready(page)


def log_in(page, provider, name):
    page.get_by_role("link", name=provider).click()
    agree(page, name)


def test_login_leads_back(visit):
    """Readers return to where they were, stay logged in, and can log out."""
    lesson = lesson_path("cs-shell/pipes", "de")
    page = visit(lesson, languages=("de",))
    account(page).get_by_role("link", name="Anmelden").click()
    heading(page, "Anmelden")
    log_in(page, "Weiter mit GitHub", "Ada Back")
    assert page.evaluate("location.pathname") == lesson
    expect(account(page)).to_have_text("Ada Back")
    page.reload()
    ready(page)

    account(page).get_by_role("link").click()
    heading(page, "Dein Konto")
    expect(page.locator("main")).to_contain_text("ada back@example.org")
    page.get_by_role("button", name="Abmelden").click()
    heading(page, "Anmelden")
    page.reload()
    ready(page)
    expect(account(page)).to_have_text("Anmelden")


def test_second_provider(visit):
    """The same address from another provider has to be connected first."""
    page = visit("/en/login")
    log_in(page, "Continue with GitHub", "Ada Twice")
    page = visit("/en/login?to=/en/mathematics")
    log_in(page, "Continue with Google", "Ada Twice")
    expect(page.get_by_role("alert")).to_contain_text("an account with GitHub")
    expect(page.locator("main .ways a")).to_have_count(1)

    # First the known one, which then goes on to the new one by itself.
    page.get_by_role("link", name="Continue with GitHub").click()
    page.get_by_label("Name").fill("Ada Twice")
    page.get_by_role("button", name="Agree").click()
    page.wait_for_url(re.compile("/google/authorize"))
    agree(page, "Ada Twice")
    assert page.evaluate("location.pathname") == "/en/mathematics"
    account(page).get_by_role("link", name="Ada Twice").click()
    expect(page.locator("main")).to_contain_text("GitHub, Google")


def test_connect_from_the_account(visit):
    page = visit("/en/login")
    log_in(page, "Continue with Google", "Ada Adds")
    account(page).get_by_role("link", name="Ada Adds").click()
    log_in(page, "Connect GitHub", "Someone Else")
    heading(page, "Your account")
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
    log_in(page, "Continue with GitHub", "Ada Augusta King Countess of Lovelace")
    page.goto(lesson_path("cs-shell/pipes"))
    ready(page)
    expect(account(page)).to_contain_text("Ada Augusta")
    assert too_wide(page) <= 0
    account(page).get_by_role("link").click()
    heading(page, "Your account")
    assert too_wide(page) <= 0
