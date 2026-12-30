"""Concepts: their pages, and the box beside links to them."""

import re

from playwright.sync_api import expect

from reader import go, heading, lesson_path, too_wide

PIPE = "/en/computer-science/concepts/pipe"
SCRIPT = lesson_path("cs-base-shell/first-script")


def streams(page):
    """The first link to a concept in the lesson."""
    return page.locator("article section > div:first-child").get_by_role(
        "link", name="standard error", exact=True
    )


def box(page):
    return page.locator("#concept-box")


def test_page_of_a_concept(visit):
    page = visit(PIPE)
    heading(page, "Pipe")
    main = page.locator("main")
    lists = main.locator("ul")
    expect(lists.nth(0).locator("li")).to_have_text([re.compile("Connecting programs.*The command line")])
    # Not the lesson above, although that is about it.
    expect(lists.nth(1).locator("a")).to_have_text(["Practical: a first script", "Standard streams"])
    lists.nth(0).get_by_role("link").click()
    heading(page, "Connecting programs")


def test_several_lessons_explain_a_concept(visit):
    page = visit("/en/computer-science/concepts/page-table")
    lessons = page.locator("main ul").first.locator("a")
    expect(lessons).to_have_count(2)
    expect(lessons.nth(0)).to_have_attribute("href", lesson_path("cs-os-virtual-memory/translation"))


def test_box_explains_a_link(visit):
    page = visit(SCRIPT)
    link = streams(page)
    link.hover()
    expect(box(page)).to_contain_text("The three connections that every program starts with")
    expect(box(page)).not_to_contain_text("Normally")
    expect(link).to_have_attribute("aria-describedby", "concept-box")
    # The pointer can move there, and leads to the page.
    box(page).hover()
    page.wait_for_timeout(400)
    expect(box(page)).to_be_visible()
    page.locator("article h1").hover()
    expect(box(page)).to_have_count(0)
    expect(link).not_to_have_attribute("aria-describedby", "concept-box")

    link.hover()
    box(page).click()
    heading(page, "Standard streams")
    expect(box(page)).to_have_count(0)


def test_box_stays_on_the_page(visit):
    page = visit(SCRIPT)
    for block in ("start", "end"):
        link = streams(page)
        link.evaluate("(e, block) => e.scrollIntoView({ block })", block)
        link.hover()
        expect(box(page)).to_be_visible()
        place = box(page).bounding_box()
        size = page.viewport_size
        assert place["x"] >= 0 and place["x"] + place["width"] <= size["width"]
        assert place["y"] >= 0 and place["y"] + place["height"] <= size["height"], block
        page.keyboard.press("Escape")
        expect(box(page)).to_have_count(0)
        page.mouse.move(1, 1)


def test_box_with_the_keyboard(visit):
    page = visit(PIPE)
    link = page.locator(".text a")
    # Focused with a key, or else browsers don't show where the focus is.
    page.keyboard.press("Tab")
    link.focus()
    expect(box(page)).to_contain_text("Standard streams")
    page.keyboard.press("Escape")
    expect(box(page)).to_have_count(0)


def test_no_box_on_a_phone(visit, browser_name):
    page = visit(PIPE, phone=True, has_touch=True)
    assert too_wide(page) <= 0
    page.locator(".text a").tap()
    heading(page, "Standard streams")
    page.wait_for_timeout(500)
    expect(box(page)).to_have_count(0)


def test_concepts_in_german(visit):
    page = visit("/de/computer-science/concepts/exit-status")
    heading(page, "Exit-Status")
    expect(page.locator("main")).to_contain_text("Erklärt in")
    go(page, "/de/computer-science/concepts/pointer")
    expect(page.locator("main")).to_contain_text("A variable that holds an address")
