"""Checks which language readers get, and that German works throughout."""

from playwright.sync_api import expect

from reader import answer, heading, lesson_path, module_path


def test_browser_language(visit):
    """The first language we have is used, also for regional variants."""
    page = visit(lesson_path("cs-shell/pipes"), languages=("fr-FR", "de-AT", "en"))
    heading(page, "Programme verbinden")
    assert page.evaluate("document.documentElement.lang") == "de"
    expect(page.locator(".crumb").first).to_have_text("Lektion 3 von 5")


def test_switching_keeps_progress(visit):
    page = visit(lesson_path("cs-shell/pipes"), languages=("de",))
    for question, value in enumerate((1, 2, 1, "3", 2)):
        answer(page, question, value, "Richtig")
    expect(page.locator(".finish")).to_contain_text("abgeschlossen")
    page.locator(".language").first.select_option("en")
    heading(page, "Connecting programs")
    expect(page.locator(".finish")).to_contain_text("have finished")


def test_german_pages(visit):
    page = visit("/", languages=("de",))
    expect(page.locator("main")).to_contain_text("Informatik")
    page.goto(module_path("cs-shell"))
    heading(page, "Die Shell")


def test_german_practical_lesson(visit):
    page = visit(lesson_path("cs-shell/first-script"), languages=("de",))
    heading(page, "Praxis: ein erstes Skript")
    for question, value in enumerate(("8", "22", "14", 1, 1)):
        answer(page, question, value, "Richtig")
    expect(page.locator(".finish")).to_contain_text("abgeschlossen")


def test_untranslated_lesson(visit):
    page = visit(lesson_path("cs-virtual-memory/tlb"), languages=("de",))
    heading(page, "The TLB")
    expect(page.locator(".note").first).to_contain_text("noch nicht übersetzt")
