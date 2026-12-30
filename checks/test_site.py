"""Checks the pages around the lessons, and the links between them."""

import re
from urllib.parse import urlsplit

import pytest
from playwright.sync_api import expect

from reader import (
    ACTIVE,
    go,
    heading,
    lesson_path,
    log_in,
    module_path,
    ready,
    row,
    scroll_to,
    too_wide,
)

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
    """Of a page, or of an address."""
    if isinstance(page, str):
        return urlsplit(page).path
    return page.evaluate("location.pathname")


def test_browsing(home):
    assert too_wide(home) <= 0
    follow(home, "Mathematics")
    assert path(home) == "/en/mathematics"
    expect(home).to_have_title(re.compile("Mathematics"))
    home.go_back()
    heading(home, START)

    follow(home, "Computer Science")
    follow(home, "Computers")
    assert path(home) == "/en/computer-science/computers"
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
    order = [names.index(n) for n in ("Pointers", "Caches", "From source to program")]
    assert order == sorted(order)
    # Optional modules are part of the list, and say what they are good for.
    expect(row(home, "Reading C")).to_contain_text("Optional")
    expect(row(home, "Reading C").locator(".why")).to_contain_text("operating systems")
    expect(row(home, "Pointers")).not_to_contain_text("Optional")
    expect(home.locator(".meter")).to_contain_text("8 modules")
    # What another course has isn't repeated.
    before = home.locator(".before")
    expect(before).to_contain_text("Builds on: Learn to program")
    expect(before.locator("p").nth(1)).to_have_text(
        "What you need from there: "
        "Setting up Linux, The command line, Introduction to programming, Rust"
    )
    expect(row(home, "Rust")).to_have_count(0)
    before.get_by_role("link", name="Learn to program").click()
    heading(home, "Learn to program")
    expect(home.locator(".before")).to_have_count(0)


def test_optional_from_another_subject(visit):
    page = visit("/en/computer-science/courses/security-foundations")
    expect(row(page, "Vectors").locator(".state").first).to_have_text("Mathematics · Optional")


def test_finishing_a_course(home):
    course = "Learn to program"
    log_in(home, "Course Reader")
    home.evaluate("window.kept = true")  # Logging in has loaded the page again.
    follow(home, "How computers work")
    follow(home, "The command line")
    follow(home, course)
    for module in (
        "Introduction to computer science",
        "Setting up Linux",
        "The command line",
        "Introduction to programming",
        "Rust",
        "Debugging",
    ):
        expect(home.locator(".action:not(.second)")).to_contain_text(module)
        row(home, module).click()
        heading(home, module)
        home.get_by_text("Skip this module", exact=True).click()
        home.go_back()
        heading(home, course)
    expect(home.locator("main")).to_contain_text("completed this course")


def test_link_between_lessons(visit):
    page = visit(lesson_path("cs-os-virtual-memory/tlb"))
    page.evaluate("window.kept = true")
    page.get_by_role("link", name="Page tables with several levels").first.click()
    heading(page, "Page tables in practice")
    assert page.evaluate("window.kept"), "the app was reloaded"


def content(path):
    """Matches the request for what a page shows."""
    return f"**/content{path}"


def test_loading_a_page(visit):
    """Waits for the server, but going back needs no loading."""
    page = visit(lesson_path("cs-os-virtual-memory/tlb"))
    waiting = []
    page.route(content("/**"), waiting.append)
    scroll_to(page, 2)
    # WebKit takes a moment to remember the place.
    page.wait_for_timeout(500)
    # The mouse would scroll to the link, and load the page before the click.
    page.get_by_role("link", name="Page tables with several levels").first.evaluate(
        "link => link.click()"
    )
    expect(page.get_by_text("Loading…")).to_be_visible()
    expect(page.locator("h1")).to_have_count(0)
    waiting[0].continue_()
    heading(page, "Page tables in practice")
    expect(page.get_by_text("Loading…")).to_have_count(0)

    page.go_back()
    heading(page, "The TLB")
    page.wait_for_function(f"{ACTIVE} === 2")
    page.go_forward()
    heading(page, "Page tables in practice")
    assert [path(route.request.url) for route in waiting] == [
        "/content" + lesson_path("cs-os-virtual-memory/page-tables")
    ]


def test_loading_before_the_click(visit):
    page = visit("/en")
    for name, reach in (("Physics", "hover"), ("Linguistics", "focus")):
        link = page.locator("main a").filter(has_text=name)
        with page.expect_response(content(f"/en/{name.lower()}")):
            getattr(link, reach)()
    # Give the app a moment to keep what has arrived.
    page.wait_for_timeout(200)
    page.route(content("/**"), lambda route: route.abort())
    page.locator("main a").filter(has_text="Physics").evaluate("a => a.click()")
    heading(page, "Physics")


def test_page_that_cannot_be_loaded(visit):
    page = visit(module_path("cs-base-shell"), problems=("503",))
    page.route(content("/**"), lambda route: route.fulfill(status=503))
    page.locator(".lessons a").first.click()
    expect(page.get_by_role("alert")).to_contain_text("couldn't be loaded")
    page.get_by_role("link", name="Try again").click()
    expect(page.locator("article section")).not_to_have_count(0)
    heading(page, "Connecting programs")


def test_content_stays_on_the_server(visit):
    """Or else every reader would download all of it, again after each change."""
    page = visit("/en")
    url = page.evaluate(
        """performance.getEntriesByType('resource')
            .map(entry => entry.name).find(name => name.endsWith('.wasm'))"""
    )
    code = page.request.get(url).body()
    assert b"Free to learn." in code, "the interface is part of it"
    for text in (b"Connecting programs", b"Virtual memory", b"save space but cost"):
        assert text not in code


@pytest.mark.parametrize(
    "link, to",
    [
        ("/en/module/cs-base-shell", module_path("cs-base-shell")),
        ("/en/module/cs-base-shell/pipes", lesson_path("cs-base-shell/pipes")),
        # Former ids keep working.
        ("/en/module/cs-shell/pipes", lesson_path("cs-base-shell/pipes")),
    ],
)
def test_permalink(visit, link, to):
    page = visit("/")
    go(page, link)
    page.wait_for_url(f"**{to}")
    expect(page.locator("h1")).to_be_visible()
    # Going back must not lead to the permalink again.
    page.go_back()
    heading(page, START)


def test_without_javascript(browser, base_url):
    """The server sends complete pages, so they can be read straight away."""
    page = browser.new_page(java_script_enabled=False, base_url=base_url)
    page.goto(lesson_path("cs-base-shell/pipes"))
    heading(page, "Connecting programs")
    expect(page.locator("article section")).not_to_have_count(0)
    expect(page.locator("figure").first).to_be_visible()
    page.locator(".crumbs a").nth(1).click()
    heading(page, "Computer Science")
    page.close()


def test_reload_keeps_the_place(visit):
    page = visit(lesson_path("cs-base-shell/pipes"))
    scroll_to(page, 5)
    # WebKit takes a moment to remember the place.
    page.wait_for_timeout(500)
    page.reload()
    ready(page)
    page.wait_for_function(f"{ACTIVE} === 5")


def test_download(visit):
    page = visit(lesson_path("cs-base-shell/first-script"))
    link = page.locator("article a[download]").first
    assert link.get_attribute("href") == "/files/cs-base-shell/server.log"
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
        "/en/module/cs-os-virtual-memory/nope",
    ],
)
def test_missing_page(visit, missing):
    heading(visit(missing, status=404), "This page doesn't exist")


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


@pytest.mark.parametrize("path", ["/de", "/de/nope", lesson_path("cs-base-shell/pipes", "de")])
def test_prototype(visit, path):
    page = visit(path, status=404 if "nope" in path else 200)
    expect(page.locator(".prototype")).to_contain_text("ein Prototyp")


@pytest.mark.parametrize("language", ["en", "de"])
def test_landing(visit, language):
    page = visit(f"/{language}")
    expect(page.locator(".subjects h3")).to_have_count(6)
    expect(page.locator(".rows .row")).to_have_count(3)
    first = page.locator(".row b").first
    expect(first).to_have_text(
        "Learn to program" if language == "en" else "Programmieren lernen"
    )
    help = page.locator("footer a")
    expect(help).to_have_attribute("href", re.compile("^https://github.com/"))
