"""Checks which language readers get, and that German works throughout."""

import re

from playwright.sync_api import expect

from reader import answer, go, heading, lesson_path, log_in, module_path, ready


def path(page):
    return page.evaluate("location.pathname")


def test_start_page(visit):
    """`/` leads to the first browser language we have, also for variants."""
    page = visit("/", languages=("fr-FR", "de-AT", "en"))
    heading(page, re.compile("^Verstehen"))
    assert path(page) == "/de"
    assert page.evaluate("document.documentElement.lang") == "de"

    # A choice counts for more than the browser.
    page.locator(".language").select_option("en")
    heading(page, re.compile("^Understanding"))
    ready(page)
    go(page, "/")
    heading(page, re.compile("^Understanding"))
    assert path(page) == "/en"

    page = visit("/", languages=("fr",))
    heading(page, re.compile("^Understanding"))
    assert path(page) == "/en"


def test_path_decides(visit):
    """Everyone sees the same page at an address, and stays in its language."""
    page = visit(lesson_path("cs-base-shell/first-script", "de"))
    heading(page, re.compile("^Praxis"))
    page.get_by_role("link", name="Lektion über Pipes").click()
    heading(page, "Programme verbinden")
    assert path(page) == lesson_path("cs-base-shell/pipes", "de")
    page.locator(".crumbs a").first.click()
    heading(page, re.compile("^Verstehen"))
    assert path(page) == "/de"


def test_switching_keeps_progress(visit):
    page = visit(lesson_path("cs-base-shell/pipes", "de"))
    log_in(page, "Two Languages")
    for question, value in enumerate((1, 2, 1, "3", 2)):
        answer(page, question, value, "Richtig")
    expect(page.locator(".finish")).to_contain_text("abgeschlossen")
    page.locator(".language").first.select_option("en")
    heading(page, "Connecting programs")
    assert path(page) == lesson_path("cs-base-shell/pipes")
    expect(page.locator(".finish")).to_contain_text("have finished")


def test_german_pages(visit):
    page = visit("/de")
    expect(page.locator("main")).to_contain_text("Informatik")
    go(page, module_path("cs-base-shell", "de"))
    heading(page, "Die Kommandozeile")


def test_german_practical_lesson(visit):
    page = visit(lesson_path("cs-base-shell/first-script", "de"))
    heading(page, "Praxis: ein erstes Skript")
    for question, value in enumerate(("8", "22", "14", 1, 1)):
        answer(page, question, value, "Richtig")
    expect(page.locator(".finish")).to_contain_text("alle Fragen beantwortet")


def test_untranslated_lesson(visit):
    page = visit(lesson_path("cs-os-virtual-memory/tlb", "de"))
    heading(page, "The TLB")
    expect(page.locator(".note").first).to_contain_text("noch nicht übersetzt")
