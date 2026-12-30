"""Checks the figures that readers can play with."""

from playwright.sync_api import expect

from reader import figure, lesson_path, passages, scroll_past, scroll_to


def test_pipeline(visit):
    page = visit(lesson_path("cs-base-shell/pipes"))
    scroll_past(page, "starts all three")
    result = figure(page).locator(".result")
    read = figure(page).locator(".source.read")
    step = figure(page).get_by_role("button", name="Next step")

    # It plays by itself.
    expect(result).to_have_text("3", timeout=20_000)
    expect(figure(page).locator(".ended")).to_have_count(3)
    expect(step).to_be_disabled()

    # Replay starts over, and stepping stops the animation.
    figure(page).get_by_role("button", name="Replay").click()
    expect(result).to_have_text("")
    expect(read).to_have_count(0)
    step.click()
    step.click()
    page.wait_for_timeout(1800)
    expect(read).to_have_count(2)

    figure(page).get_by_role("button", name="grep network").click()
    expect(result).to_have_text("2", timeout=20_000)


def test_memory(visit):
    page = visit(lesson_path("cs-arch-pointers/memory-and-pointers"))
    scroll_to(page, 8)
    cells = page.locator("aside .cell")
    status = figure(page).locator(".status")

    def store(cell, value):
        cells.nth(cell).dispatch_event("click")
        field = page.locator("aside .controls input")
        field.fill(value)
        field.dispatch_event("change")
        page.locator("aside .controls .primary").click()

    store(6, "0")
    expect(status).to_have_text("Output: Hi", timeout=20_000)
    store(13, "200")
    expect(status).to_contain_text("200 does not exist", timeout=20_000)


def test_address(visit):
    page = visit(lesson_path("cs-os-virtual-memory/translation"))
    scroll_past(page, "Splitting an address")
    field = figure(page).locator("input").first
    field.fill("0x00401fff")
    field.dispatch_event("change")
    expect(figure(page).locator(".watch")).to_contain_text("0x00401 = 1025")
    expect(figure(page).locator(".watch")).to_contain_text("0xFFF = 4095")


def test_tlb(visit):
    page = visit(lesson_path("cs-os-virtual-memory/tlb"))
    scroll_to(page, passages(page) - 1)
    status = figure(page).locator(".status")
    expect(status.filter(has_text="0x80001 evicted")).to_have_count(1, timeout=20_000)
    expect(status.filter(has_text="Misses: 5")).to_have_count(1)
    figure(page).locator(".controls button").nth(2).click()
    expect(status.filter(has_text="0x00400 evicted")).to_have_count(1)
    expect(status.filter(has_text="0x80001000")).to_have_count(1)


def test_figures_in_text(visit):
    """Readers can move the figures into the text on large screens too."""
    page = visit(lesson_path("cs-os-virtual-memory/translation"))
    expect(page.locator(".inline").first).to_be_hidden()
    page.get_by_role("button", name="In text").click()
    expect(page.locator(".inline").first).to_be_visible()
