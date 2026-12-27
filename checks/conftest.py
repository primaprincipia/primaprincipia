"""Serves the built site and opens its pages in a browser."""

import json
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest
from playwright.sync_api import expect

from content import ROOT

expect.set_options(timeout=10_000)

# Browser remarks about loading and scrolling, not about our code.
HARMLESS = (
    "The `integrity` attribute is currently ignored for preload",
    "was preloaded using link preload but not used",
    "scroll-linked positioning effect",
)


def pytest_addoption(parser):
    parser.addoption("--site", default="target/site", help="folder of the built site")


@pytest.fixture(scope="session")
def base_url(pytestconfig):
    site = ROOT / pytestconfig.getoption("--site")
    assert (site / "index.html").is_file(), f"no site in {site}, see `just check`"

    class Handler(SimpleHTTPRequestHandler):
        def __init__(self, *args):
            super().__init__(*args, directory=str(site))

        def translate_path(self, path):
            # Every path that isn't a file is a page of the app.
            file = Path(super().translate_path(path))
            return str(file if file.is_file() else site / "index.html")

        def do_GET(self):
            # Always send whole files. WebKit reports a failed integrity check
            # when a reload gets "304 Not Modified", although all is well.
            del self.headers["If-Modified-Since"]
            super().do_GET()

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_port}"
    server.shutdown()


@pytest.fixture
def visit(new_context, browser_name):
    """Opens a path as a new reader. Fails the test if the page logs a problem."""
    problems = []

    def console(message):
        if message.type in ("error", "warning") and not any(
            text in message.text for text in HARMLESS
        ):
            problems.append(f"{message.type}: {message.text}")

    def visit(path, width=1280, height=800, phone=False, languages=("en",), **options):
        if phone:
            width, height = 390, 844
            # Firefox can't emulate a phone, only its size.
            options["is_mobile"] = browser_name != "firefox"
        context = new_context(
            viewport={"width": width, "height": height},
            locale=languages[0],
            **options,
        )
        context.set_default_timeout(10_000)
        if len(languages) > 1:
            context.add_init_script(
                "Object.defineProperty(navigator, 'languages',"
                f" {{ get: () => {json.dumps(languages)} }})"
            )
        page = context.new_page()
        page.on("console", console)
        page.on("pageerror", lambda error: problems.append(f"exception: {error}"))
        page.goto(path)
        expect(page.locator("main")).to_be_visible()
        return page

    yield visit
    assert not problems, "\n".join(problems)
