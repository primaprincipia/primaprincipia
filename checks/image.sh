#!/usr/bin/env bash
# Starts a container image, and checks that it serves a page with its files and
# stops cleanly. Everything else is checked without a container.
set -euo pipefail

container=$(podman run --detach --publish 127.0.0.1::8080 "$1")
trap 'podman logs "$container"; podman rm --force "$container" >/dev/null' EXIT
url="http://$(podman port "$container" 8080)"

get() {
    curl --silent --show-error --fail "$@"
}

get --retry 20 --retry-delay 1 --retry-all-errors "$url/api/health" >/dev/null

# Without the right hash.txt, the names of these files are wrong.
files=$(get "$url/en" | grep -oE '/pkg/[A-Za-z0-9_.-]+\.(css|js|wasm)' | sort -u)
for kind in css js wasm; do
    grep -q "\.$kind$" <<<"$files" || { echo "no $kind file in the page"; exit 1; }
done
for file in $files /favicon.svg; do
    get --output /dev/null "$url$file"
done

podman stop --time 10 "$container" >/dev/null
code=$(podman inspect --format '{{.State.ExitCode}}' "$container")
[ "$code" = 0 ] || { echo "stopped with exit code $code"; exit 1; }
echo "$1 works"
