#!/bin/sh
# Produces the source tarball and the vendored-crates tarball that the RPM, Debian and Arch
# recipes build offline from. Run from anywhere inside the repository.
# Usage: make-sources.sh VERSION OUTPUT_DIR     (OUTPUT_DIR must exist)
set -eu

version=${1:?usage: make-sources.sh VERSION OUTPUT_DIR}
out=${2:?usage: make-sources.sh VERSION OUTPUT_DIR}
root=$(git rev-parse --show-toplevel)
cd "$root"

git archive --format=tar.gz --prefix="opencaster-$version/" -o "$out/opencaster-$version.tar.gz" HEAD

stage=$(mktemp -d)
git archive --prefix="opencaster-$version/" HEAD | tar -x -C "$stage"
(
    cd "$stage/opencaster-$version"
    mkdir -p .cargo
    cargo vendor --locked vendor >.cargo/config.toml
)
tar -C "$stage" -czf "$out/opencaster-$version-vendor.tar.gz" "opencaster-$version/vendor" "opencaster-$version/.cargo"
echo "Written: $out/opencaster-$version.tar.gz and $out/opencaster-$version-vendor.tar.gz"
echo "Temporary tree left in $stage (delete it by hand when done)."
