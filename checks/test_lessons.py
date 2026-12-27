"""Checks that every written lesson can be read, in every language it exists in."""

import pytest

from content import lessons
from reader import ACTIVE, passages, scroll_to, too_wide

LESSONS = [
    pytest.param(f"/module/{module}/lesson/{name}", language, id=f"{name}-{language}")
    for module, name, language in lessons()
]
every_lesson = pytest.mark.parametrize("path, language", LESSONS)


@every_lesson
@pytest.mark.parametrize(
    "width, height, colours", [(1280, 800, "light"), (1000, 720, "dark")]
)
def test_figures_fit(visit, path, language, width, height, colours):
    """Every passage shows exactly one figure, and all of it is visible."""
    # With reduced motion, figures show their last step straight away.
    page = visit(
        path,
        width,
        height,
        languages=(language,),
        color_scheme=colours,
        reduced_motion="reduce",
    )
    problems = []
    for passage in range(passages(page)):
        scroll_to(page, passage)
        shown, down, across = page.evaluate(
            """async () => {
                await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
                const aside = document.querySelector('aside');
                const slots = [...document.querySelectorAll('.slot.on')];
                return [
                    slots.length,
                    slots[0].scrollHeight - aside.clientHeight,
                    slots[0].scrollWidth - slots[0].clientWidth,
                ];
            }"""
        )
        if shown != 1 or down > 0 or across > 0:
            problems.append(f"passage {passage}: {shown=} {down=} {across=}")
    assert not problems
    assert too_wide(page) <= 0


@every_lesson
def test_scrolling_reaches_every_passage(visit, path, language):
    """Scrolling down makes each passage the current one, in order."""
    page = visit(path, 1280, 1300, languages=(language,))
    seen = page.evaluate(
        f"""async () => {{
            const frame = () => new Promise(r => requestAnimationFrame(r));
            const seen = [{ACTIVE}];
            const end = document.documentElement.scrollHeight - innerHeight;
            for (let y = 0; y < end; ) {{
                y += 40;
                scrollTo({{ top: y, behavior: 'instant' }});
                await frame();
                await frame();
                const active = {ACTIVE};
                if (active !== seen.at(-1)) seen.push(active);
            }}
            return seen;
        }}"""
    )
    assert seen == list(range(passages(page)))


@every_lesson
def test_phone(visit, path, language):
    """On a phone, figures are in the text and nothing is wider than the screen."""
    page = visit(path, phone=True, languages=(language,))
    assert page.locator("aside").evaluate("e => getComputedStyle(e).display") == "none"
    assert page.locator(".inline").first.is_visible()
    assert too_wide(page) <= 0
    # Tables and listings scroll on their own.
    cut_off = page.evaluate(
        """width => [...document.querySelectorAll('.inline *')].filter(e => e.clientWidth
            && e.getBoundingClientRect().right > width + 1
            && !e.closest('.table, .listing')).map(e => e.outerHTML.slice(0, 100))""",
        page.viewport_size["width"],
    )
    assert not cut_off
