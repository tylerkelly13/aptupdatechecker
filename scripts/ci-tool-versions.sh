#!/bin/sh
# Print the CI image's cargo tools as `crate@version`, one per line, using
# the versions locked in Cargo.lock (they are dev-dependencies there).
# Used by .github/workflows/Dockerfile to install them, and by check.yml to
# compute the image's content tag.
set -eu
lock=${1:-Cargo.lock}
for crate in cargo-tarpaulin cargo-deb cargo-deny cargo-machete; do
    version=$(awk -v name="name = \"$crate\"" \
        '$0 == name { getline; gsub(/version = |"/, ""); print; exit }' "$lock")
    if [ -z "$version" ]; then
        echo "$crate not found in $lock" >&2
        exit 1
    fi
    echo "$crate@$version"
done
