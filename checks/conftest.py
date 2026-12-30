"""Starts the built server and opens its pages in a browser."""

import os
import socket
import sqlite3
import subprocess
import time
from contextlib import closing
from urllib.error import URLError
from urllib.request import urlopen

import pytest
from playwright.sync_api import expect

from content import ROOT
from provider import serve
from reader import ready

expect.set_options(timeout=10_000)

# Browser remarks about loading and scrolling, not about our code.
HARMLESS = (
    "The `integrity` attribute is currently ignored for preload",
    "was preloaded using link preload but not used",
    "preloaded with link preload was not used within a few seconds",
    "scroll-linked positioning effect",
    # Firefox, when a page is left while it still loads a font
    "status=2152398850",
)


def pytest_addoption(parser):
    parser.addoption("--server", default="target/release/backend", help="built server")
    parser.addoption("--site", default="target/site", help="folder with its files")


@pytest.fixture(scope="session")
def database_url(tmp_path_factory):
    # Never BUNNY_DATABASE_URL from outside, which could be the real one.
    path = tmp_path_factory.mktemp("database") / "test.sqlite"
    return os.environ.get("TEST_DATABASE_URL", f"file:{path}")


@pytest.fixture
def days_pass(database_url, base_url):
    """Moves everything that readers with this name have done into the past."""
    if not database_url.startswith("file:"):
        pytest.skip("the database isn't a file")

    def days_pass(name, days=1):
        with closing(sqlite3.connect(database_url.removeprefix("file:"), timeout=10)) as db:
            for table in ("finished_lesson", "card_answer"):
                db.execute(
                    f"UPDATE {table} SET at = at - ? WHERE user IN "
                    "(SELECT id FROM user WHERE name = ?)",
                    (days * 24 * 60 * 60, name),
                )
            db.commit()

    return days_pass


@pytest.fixture(scope="session")
def base_url(pytestconfig, database_url):
    server = ROOT / pytestconfig.getoption("--server")
    assert server.is_file(), f"no server at {server}, see `just check`"
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        address = f"127.0.0.1:{free.getsockname()[1]}"
    settings = {
        "LEPTOS_ENV": "PROD",
        "LEPTOS_HASH_FILES": "true",
        "LEPTOS_SITE_ADDR": address,
        "LEPTOS_SITE_ROOT": str(ROOT / pytestconfig.getoption("--site")),
        "RUST_LOG": "warn",
        "BUNNY_DATABASE_URL": database_url,
        "SITE_URL": f"http://{address}",
        "LOGIN_TEST_SERVER": serve(),
        "GITHUB_CLIENT_ID": "github",
        "GITHUB_CLIENT_SECRET": "secret",
        "GOOGLE_CLIENT_ID": "google",
        "GOOGLE_CLIENT_SECRET": "secret",
    }
    process = subprocess.Popen([server], env=os.environ | settings)
    url = f"http://{address}"
    for _ in range(100):
        assert process.poll() is None, "the server has stopped"
        try:
            urlopen(f"{url}/api/health").close()
            break
        except URLError:
            time.sleep(0.05)
    yield url
    process.terminate()
    assert process.wait(timeout=10) == 0


@pytest.fixture
def visit(new_context, browser_name):
    """Opens a path as a new reader. Fails the test if the page logs a problem,
    except for the `problems` that it should have."""
    found = []

    expected = list(HARMLESS)

    def console(message):
        if message.type in ("error", "warning") and not any(
            text in message.text for text in expected
        ):
            found.append(f"{message.type}: {message.text}")

    def visit(path, width=1280, height=800, phone=False, languages=("en",), status=200, problems=(), **options):
        if phone:
            width, height = 390, 844
            # Firefox can't emulate a phone, only its size.
            options["is_mobile"] = browser_name != "firefox"
        if len(languages) == 1:
            options["locale"] = languages[0]
        else:
            # A locale is only one language, and replaces this header.
            headers = {"Accept-Language": ",".join(languages)}
            options["extra_http_headers"] = headers
        expected.extend(problems)
        context = new_context(
            viewport={"width": width, "height": height},
            **options,
        )
        context.set_default_timeout(10_000)
        if status != 200:
            expected.append(f"the server responded with a status of {status}")
        page = context.new_page()
        page.on("console", console)
        page.on("pageerror", lambda error: found.append(f"exception: {error}"))
        assert page.goto(path).status == status
        ready(page)
        expect(page.locator("main")).to_be_visible()
        return page

    yield visit
    assert not found, "\n".join(found)
