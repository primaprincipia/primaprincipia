"""Checks the pages around the lessons, and the links between them."""

import re

import pytest
from playwright.sync_api import expect

from reader import heading, lesson_path, module_path, row, too_wide

START = re.compile("^Understanding")


@pytest.fixture
def home(visit):
    """The landing page. Fails if a link reloads the app instead of the page."""
    page = visit("/")
    page.evaluate("window.kept = true")
    yield page
    assert page.evaluate("window.kept"), "the app was reloaded"


def follow(page, title):
    """Clicks the link with this title. In lists, the title is in bold."""
    links = page.locator("main a")
    in_list = links.filter(has=page.locator("b").get_by_text(title, exact=True))
    links.get_by_text(title, exact=True).or_(in_list).first.click()
    heading(page, title)


def path(page):
    return page.evaluate("location.pathname")


def test_browsing(home):
    assert too_wide(home) <= 0
    follow(home, "Mathematics")
    assert path(home) == "/en/mathematics"
    expect(home).to_have_title(re.compile("Mathematics"))
    home.go_back()
    heading(home, START)

    follow(home, "Computer Science")
    follow(home, "Data representation")
    assert path(home) == "/en/computer-science/data-representation"
    # Only modules of another subject say which one.
    expect(row(home, "Boolean algebra")).to_contain_text("Mathematics")
    expect(row(home, "Numbers and text")).not_to_contain_text("Computer Science")

    follow(home, "Boolean algebra")
    assert path(home) == "/en/mathematics/logic/boolean-algebra"
    crumbs = home.locator(".crumbs")
    expect(crumbs).to_have_text("MathematicsLogicBoolean algebra")
    home.locator(".node").filter(has_text="Logic gates").dispatch_event("click")
    heading(home, "Logic gates")
    crumbs.get_by_role("link", name="Prima Principia").click()
    heading(home, START)


def test_course(home):
    follow(home, "How computers work")
    assert path(home) == "/en/computer-science/courses/how-computers-work"
    names = home.locator(".row b").all_text_contents()
    order = [names.index(n) for n in ("Pointers", "Virtual memory", "Caches")]
    assert order == sorted(order)
    expect(home.locator(".goal b")).to_have_text(
        ["Reading assembly", "From source to program", "System calls", "Virtual memory"]
    )


def test_finishing_a_course(home):
    course = "From Python to Rust"
    follow(home, "How computers work")
    follow(home, "Pointers")
    follow(home, course)
    for module in (
        "Python basics",
        "The shell",
        "C basics",
        "Binary and hexadecimal",
        "Pointers",
        "Stack and heap",
        "Rust ownership",
    ):
        expect(home.locator(".action")).to_contain_text(module)
        row(home, module).click()
        heading(home, module)
        home.get_by_text("I already know this", exact=True).click()
        home.go_back()
        heading(home, course)
    expect(home.locator("main")).to_contain_text("completed this course")


def test_link_between_lessons(visit):
    page = visit(lesson_path("cs-virtual-memory/tlb"))
    page.evaluate("window.kept = true")
    page.get_by_role("link", name="Page tables with several levels").first.click()
    heading(page, "Page tables in practice")
    assert page.evaluate("window.kept"), "the app was reloaded"


@pytest.mark.parametrize(
    "link, to",
    [
        ("/en/module/cs-shell", module_path("cs-shell")),
        ("/en/module/cs-shell/pipes", lesson_path("cs-shell/pipes")),
        # Former ids keep working.
        ("/en/module/shell/pipes", lesson_path("cs-shell/pipes")),
    ],
)
def test_permalink(visit, link, to):
    page = visit("/")
    page.goto(link)
    page.wait_for_url(f"**{to}")
    expect(page.locator("h1")).to_be_visible()
    # Going back must not lead to the permalink again.
    page.go_back()
    heading(page, START)


def test_download(visit):
    page = visit(lesson_path("cs-shell/first-script"))
    link = page.locator("article a[download]").first
    assert link.get_attribute("href") == "/files/cs-shell/server.log"
    with page.expect_download() as download:
        link.click()
    assert len(download.value.path().read_text().splitlines()) == 400
    expect(page.locator("h1")).to_contain_text("a first script")


@pytest.mark.parametrize(
    "missing",
    [
        "/nope",
        "/mathematics",
        "/xx/mathematics",
        "/en/nope",
        "/en/mathematics/nope",
        "/en/mathematics/courses/how-computers-work",
        "/en/mathematics/logic/nope",
        "/en/computer-science/operating-systems/virtual-memory/nope",
        "/en/computer-science/operating-systems/virtual-memory/tlb/nope",
        "/en/module/nope",
        "/en/module/cs-virtual-memory/nope",
    ],
)
def test_missing_page(visit, missing):
    heading(visit(missing), "This page doesn't exist")


@pytest.mark.parametrize("language", ["en", "de"])
@pytest.mark.parametrize(
    "page",
    [
        "",
        "/computer-science",
        "/computer-science/programming",
        "/computer-science/courses/how-computers-work",
        "/computer-science/operating-systems/virtual-memory",
    ],
)
def test_phone(visit, page, language):
    assert too_wide(visit(f"/{language}{page}", phone=True)) <= 0


@pytest.mark.parametrize(
    "icon",
    [
        "favicon.ico",
        "favicon.svg",
        "apple-touch-icon.png",
        "icon-192.png",
        "icon-512.png",
    ],
)
def test_icons(visit, icon):
    response = visit("/").request.get(f"/{icon}")
    assert response.headers["content-type"].startswith("image/")


@pytest.mark.parametrize("language", ["en", "de"])
def test_landing(visit, language):
    page = visit(f"/{language}")
    expect(page.locator(".subjects h3")).to_have_count(6)
    expect(page.locator(".rows .row")).to_have_count(3)
    first = page.locator(".row b").first
    expect(first).to_have_text(
        "Learn to code" if language == "en" else "Programmieren lernen"
    )
    help = page.locator("footer a")
    expect(help).to_have_attribute("href", re.compile("^https://github.com/"))
