# The server and its files, as built by `cargo leptos build --release`. Nothing
# is compiled here, so that the image has exactly what the checks have tested.

# Has glibc and libgcc, but no shell. Its glibc must not be older than what the
# server was built against.
FROM gcr.io/distroless/cc-debian13:nonroot

LABEL org.opencontainers.image.title="Prima Principia"
LABEL org.opencontainers.image.source="https://github.com/primaprincipia/primaprincipia"

# The server looks for hash.txt next to itself.
COPY target/release/backend target/release/hash.txt /app/
COPY target/site /app/site

ENV LEPTOS_ENV=PROD
ENV LEPTOS_HASH_FILES=true
ENV LEPTOS_SITE_ADDR=0.0.0.0:8080
ENV LEPTOS_SITE_ROOT=/app/site
# Where GitHub and Google lead back to after a login.
ENV SITE_URL=https://primaprincipia.org

# The commit, which /api/version tells.
ARG VERSION=unknown
ENV VERSION=$VERSION

EXPOSE 8080
CMD ["/app/backend"]
