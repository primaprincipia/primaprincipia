# Serve locally and rebuild on changes
serve:
    trunk serve --open

test:
    cargo test

build:
    trunk build --release
