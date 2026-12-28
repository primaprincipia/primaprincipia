# Settings for `just serve`, such as those for logging in. Not in the repository.
set dotenv-load

export PLAYWRIGHT_BROWSERS_PATH := justfile_directory() / "target/browsers"
export PYTHONDONTWRITEBYTECODE := "1"

# Serve on http://localhost:3000 and rebuild on changes
serve:
    cargo leptos watch

test:
    cargo test

# Check the formatting, `cargo fmt` fixes it
format:
    cargo fmt --check

build:
    cargo leptos build --release

# Build the container image, and check that it runs
image: build
    podman build --tag primaprincipia .
    checks/image.sh primaprincipia

# Install what the checks need into target
setup:
    python3 -m venv target/venv
    target/venv/bin/pip install --quiet -r checks/requirements.txt
    target/venv/bin/playwright install chromium firefox webkit

# Run all tests, and check the release build in browsers
check *browsers="chromium firefox webkit": format test build
    target/venv/bin/pytest checks --numprocesses 6 --screenshot only-on-failure \
        --output target/checks {{ prepend("--browser ", browsers) }}
