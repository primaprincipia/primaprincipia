"""Reviewing cards, which come back after some days."""

import re

from playwright.sync_api import expect

from reader import go, heading, log_in, too_wide

CARDS = "/en/profile/cards"
PIPES = "/api/progress/cs-base-shell/pipes"


def due(page):
    """What the server would show today."""
    return page.request.get("/api/cards/en/0").json()


def with_cards(page, name, days_pass):
    """Logs in someone who has finished a lesson yesterday."""
    log_in(page, name)
    assert page.request.put(PIPES).ok
    days_pass(name)
    go(page, CARDS)
    return due(page)["cards"]


def fill(page, card, correct=True):
    answer = card["question"]["answer"]
    field = page.locator(".question")
    if "Text" in answer:
        field.locator("input").fill(answer["Text"] if correct else "nope")
    else:
        right = answer["Choice"]["right"]
        field.locator(f"input[value='{right if correct else (right + 1) % 3}']").check()


def answer(page, card, correct=True):
    # Nothing is left of the card before.
    assert page.locator(".question input:checked").count() == 0
    fill(page, card, correct)
    page.get_by_role("button", name="Check").click()
    shown = "Correct." if correct else "The right answer:"
    expect(page.locator(".feedback")).to_contain_text(shown)


def proceed(page):
    page.get_by_role("button", name="Continue").click()


def test_cards_need_an_account(visit):
    page = visit(CARDS)
    heading(page, "Your cards")
    main = page.locator("main")
    expect(main.get_by_role("link", name="Log in")).to_be_visible()
    log_in(page, "Ada Forgets")
    expect(main).to_contain_text("You don't have any cards yet")
    assert page.request.put(PIPES).ok
    page.reload()
    expect(main).to_contain_text(
        re.compile(r"nothing to review today. The next cards come on \w+ \d+, \d{4}")
    )
    expect(page.locator(".question")).to_have_count(0)


def test_review(visit, days_pass):
    page = visit(CARDS)
    cards = with_cards(page, "Ada Remembers", days_pass)
    count = len(cards)
    assert count > 3
    main = page.locator("main")
    expect(main).to_contain_text(f"Card 1 of {count}")
    expect(page.get_by_role("button", name="Check")).to_be_disabled()

    # A wrong answer shows the right one, and the card comes once more.
    answer(page, cards[0], correct=False)
    expect(page.locator(".feedback .wrong")).to_be_visible()
    expect(main.get_by_role("link", name="Connecting programs")).to_be_visible()
    expect(main).to_contain_text(f"Card 1 of {count + 1}")
    # The keyboard is enough to go on.
    expect(page.get_by_role("button", name="Continue")).to_be_focused()
    page.keyboard.press("Enter")
    expect(main).to_contain_text(f"Card 2 of {count + 1}")
    page.get_by_role("button", name="I don't know").click()
    expect(page.locator(".feedback")).to_contain_text("The right answer:")
    proceed(page)
    for card in cards[2:]:
        answer(page, card)
        proceed(page)
    for card in cards[:2]:
        expect(main).to_contain_text("once more")
        answer(page, card)
        proceed(page)
    expect(main).to_contain_text("Done for today")
    expect(main).to_contain_text(f"You knew {count - 2} of {count} right away.")
    expect(main).to_contain_text("The next cards come on")
    assert due(page)["cards"] == []

    # Only the two that were wrong come back the next day.
    days_pass("Ada Remembers")
    again = {card["id"] for card in due(page)["cards"]}
    assert again == {cards[0]["id"], cards[1]["id"]}
    days_pass("Ada Remembers", days=30)
    assert len(due(page)["cards"]) == count


def test_profile_shows_cards(visit, days_pass):
    page = visit(CARDS)
    cards = with_cards(page, "Ada Reviews", days_pass)
    go(page, "/en/profile")
    page.get_by_role("link", name=f"Review {len(cards)} cards").click()
    heading(page, "Your cards")
    expect(page.locator(".question")).to_be_visible()


def test_unsaved_answers_come_back(visit, days_pass):
    page = visit(CARDS, problems=("503",))
    cards = with_cards(page, "Ada Offline", days_pass)
    page.route("**/api/cards/*", lambda route: route.fulfill(status=503))
    answer(page, cards[0])
    expect(page.get_by_role("alert")).to_contain_text("couldn't be saved")
    page.unroute("**/api/cards/*")
    proceed(page)
    expect(page.get_by_role("alert")).to_have_count(0)
    for card in cards[1:]:
        answer(page, card)
        proceed(page)
    page.get_by_role("button", name="Review 1 card").click()
    answer(page, cards[0])
    proceed(page)
    expect(page.locator("main")).to_contain_text("You knew 1 of 1 right away.")


def test_german_on_a_phone(visit, days_pass):
    page = visit("/de/profile/cards", phone=True)
    log_in(page, "Ada Lernt")
    assert page.request.put(PIPES).ok
    days_pass("Ada Lernt")
    go(page, "/de/profile/cards")
    heading(page, "Deine Karten")
    page.get_by_role("button", name="Weiß ich nicht").click()
    expect(page.locator(".feedback")).to_contain_text("Die richtige Antwort:")
    expect(page.get_by_role("link", name="Programme verbinden")).to_be_visible()
    assert too_wide(page) <= 0
