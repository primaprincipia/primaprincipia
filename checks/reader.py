"""What a reader does and sees on a page."""

from playwright.sync_api import expect

from content import CONTENT, MODULES

ACTIVE = """[...document.querySelectorAll('article section')]
    .findIndex(s => s.classList.contains('active'))"""


def module_path(module, language="en"):
    subject, _, topic, folder = MODULES[module].relative_to(CONTENT).parts
    return f"/{language}/{subject}/{topic}/{folder}"


def lesson_path(lesson, language="en"):
    module, name = lesson.split("/")
    return f"{module_path(module, language)}/{name}"


def ready(page):
    """Waits until the page reacts, which is a moment after it is shown."""
    page.wait_for_selector("html[data-ready]", state="attached")


def go(page, path):
    page.goto(path)
    ready(page)


def heading(page, text):
    expect(page.locator("h1")).to_have_text(text)


def too_wide(page):
    """By how many pixels the page is wider than the screen."""
    # Not `innerWidth`: phones zoom out until a wide page fits.
    width = page.evaluate("document.documentElement.scrollWidth")
    return width - page.viewport_size["width"]


def passages(page):
    return page.locator("article section").count()


def scroll_to(page, index):
    """Scrolls until a passage is the current one."""
    page.evaluate(
        """i => {
            const top = document.querySelectorAll('article section')[i]
                .getBoundingClientRect().top;
            const line = innerHeight * (i === 1 ? 0.3 : 0.43);
            scrollTo({ top: top + scrollY - line, behavior: 'instant' });
        }""",
        index,
    )
    if index:
        page.wait_for_function(f"i => {ACTIVE} === i", arg=index)


def scroll_past(page, text):
    """Scrolls to the passage after the one with this text."""
    found = page.evaluate(
        """text => [...document.querySelectorAll('article section')]
            .findIndex(s => s.textContent.includes(text))""",
        text,
    )
    assert found >= 0, f"no passage with {text!r}"
    scroll_to(page, found + 1)


def figure(page):
    """The figure shown beside the text."""
    return page.locator(".slot.on")


def answer(page, question, value, feedback):
    """Answers a question with a text, or with the position of a choice."""
    form = page.locator(".quiz form").nth(question)
    if isinstance(value, int):
        form.locator("input[type=radio]").nth(value).check()
    else:
        form.locator("input[type=text]").fill(value)
    form.evaluate("form => form.requestSubmit()")
    expect(page.locator(".feedback").nth(question)).to_contain_text(feedback)


def row(page, title):
    """The row of a module in a list of modules."""
    return page.locator(".row").filter(
        has=page.locator("b").get_by_text(title, exact=True)
    )
