export PLAYWRIGHT_BROWSERS_PATH := justfile_directory() / "target/browsers"
export PYTHONDONTWRITEBYTECODE := "1"

# Serve locally and rebuild on changes
serve:
    trunk serve --open

test:
    cargo test

# Check the formatting, `cargo fmt` fixes it
format:
    cargo fmt --check

build:
    trunk build --release

# Install what the checks need into target
setup:
    python3 -m venv target/venv
    target/venv/bin/pip install --quiet -r checks/requirements.txt
    target/venv/bin/playwright install chromium firefox webkit

# Run all tests, and check the release build in browsers
check *browsers="chromium firefox webkit": format test
    trunk build --release --dist target/site
    target/venv/bin/pytest checks --numprocesses 6 --screenshot only-on-failure \
        --output target/checks {{ prepend("--browser ", browsers) }}
