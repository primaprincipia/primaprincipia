# Copies the downloads of each module to files/<id>, so that their links stay
# the same when a module moves. Trunk runs this for every build.
set -eu
cd "$TRUNK_SOURCE_DIR/.."
for folder in content/*/topics/*/*/files; do
    [ -d "$folder" ] || continue
    id=$(sed -n 's/^id: //p' "$folder/../module.md")
    mkdir -p "$TRUNK_STAGING_DIR/files/$id"
    cp -R "$folder/." "$TRUNK_STAGING_DIR/files/$id/"
done
