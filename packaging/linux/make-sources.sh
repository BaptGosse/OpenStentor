#!/bin/sh
# Produces the source tarball and the vendored-crates tarball that the RPM, Debian and Arch
# recipes build offline from. Run from anywhere inside the repository.
# Usage: make-sources.sh VERSION OUTPUT_DIR     (OUTPUT_DIR must exist)
set -eu

version=${1:?usage: make-sources.sh VERSION OUTPUT_DIR}
out=${2:?usage: make-sources.sh VERSION OUTPUT_DIR}
root=$(git rev-parse --show-toplevel)
cd "$root"

git archive --format=tar.gz --prefix="openstentor-$version/" -o "$out/openstentor-$version.tar.gz" HEAD

stage=$(mktemp -d)
git archive --prefix="openstentor-$version/" HEAD | tar -x -C "$stage"
(
    cd "$stage/openstentor-$version"
    mkdir -p .cargo
    cargo vendor --locked vendor >.cargo/config.toml
)
tar -C "$stage" -czf "$out/openstentor-$version-vendor.tar.gz" "openstentor-$version/vendor" "openstentor-$version/.cargo"
echo "Written: $out/openstentor-$version.tar.gz and $out/openstentor-$version-vendor.tar.gz"
echo "Temporary tree left in $stage (delete it by hand when done)."
