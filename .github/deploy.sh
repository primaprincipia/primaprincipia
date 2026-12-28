#!/usr/bin/env bash
# Deploys an image to Bunny Magic Containers, and waits until the site runs it.
#
#     APP=<app id> SITE=<address> BUNNY_TOKEN=<token> .github/deploy.sh <commit>
#
# This also goes back to an older version, because every one has its own image.
set -euo pipefail

version=$1
api=${API:-https://api.bunny.net/mc}/apps/$APP

# The token comes from a file, so that it doesn't show up in the process list.
bunny() {
    curl --silent --show-error --fail-with-body --max-time 30 \
        --header @<(echo "AccessKey: $BUNNY_TOKEN") "$@"
}

containers=$(bunny "$api" | jq '.containerTemplates')
[ "$(jq length <<<"$containers")" = 1 ] || { echo "expected one container in the app"; exit 1; }
id=$(jq --raw-output '.[0].id' <<<"$containers")

echo "deploying $version"
body=$(jq --null-input --arg id "$id" --arg tag "$version" '{id: $id, imageTag: $tag}')
bunny --request PATCH --json "$body" --output /dev/null "$api/containers/$id"

# Old and new containers run side by side for a while, so one answer from the
# new version isn't enough. Bunny gives up on a broken image after 10 minutes.
seen=0
deadline=$((SECONDS + ${TIMEOUT:-720}))
while [ "$seen" -lt 5 ]; do
    if [ "$SECONDS" -ge "$deadline" ]; then
        echo "the site still answers with version '${running:-}'"
        exit 1
    fi
    running=$(curl --silent --fail --max-time 10 "$SITE/api/version" || true)
    if [ "$running" = "$version" ]; then
        seen=$((seen + 1))
    else
        seen=0
    fi
    sleep "${PAUSE:-3}"
done
echo "$SITE runs $version"
