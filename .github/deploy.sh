#!/usr/bin/env bash
# Deploys an image to Bunny Magic Containers, waits until the site runs it, and
# then clears old pages from the CDN.
#
#     APP=<app id> ZONE=<pull zone id> SITE=<address> BUNNY_TOKEN=<token> \
#         .github/deploy.sh <commit>
#
# This also goes back to an older version, because every one has its own image.
set -euo pipefail

version=$1
bunny=${API:-https://api.bunny.net}
api=$bunny/mc/apps/$APP
zone=$bunny/pullzone/$ZONE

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

# Old and new containers run side by side for a while, and either may answer. So
# the update has to be over for Bunny, and only the new version may answer for
# half a minute. Bunny gives up on a broken image after 10 minutes.
seen=0
deadline=$((SECONDS + ${TIMEOUT:-900}))
while [ "$seen" -lt 10 ]; do
    if [ "$SECONDS" -ge "$deadline" ]; then
        echo "not done: the app is '$status', and the last answer came from '$running'"
        exit 1
    fi
    sleep "${PAUSE:-3}"
    status=$(bunny "$api" | jq --raw-output '.status' || true)
    # Versions before this address existed answer with an error.
    running=$(curl --silent --fail --max-time 10 "$SITE/api/version" || echo unknown)
    if [ "$status" = active ] && [ "$running" = "$version" ]; then
        seen=$((seen + 1))
    else
        seen=0
    fi
done
echo "$SITE runs $version"

# Only now, or else the CDN would get old pages again. The server sets this tag
# on everything except files with a hash in their name.
bunny --request POST --json '{"CacheTag": "changing"}' --output /dev/null "$zone/purgeCache"
echo "cleared the CDN"
