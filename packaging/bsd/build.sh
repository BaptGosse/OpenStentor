#!/bin/sh
# Builds OpenStentor in a BSD virtual machine and makes its package.
# Usage: build.sh OS VERSION [PROGRAM]
# FreeBSD gets a pkg, the others an archive of the tree that stage.sh makes. PROGRAM is a program
# that was compiled elsewhere, for a processor that no virtual machine builds in a reasonable time.
# The files are left in dist/.
set -eu

os=${1:?usage: build.sh OS VERSION [PROGRAM]}
version=${2:?usage: build.sh OS VERSION [PROGRAM]}
program=${3:-}
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi

uname -a
if [ -z "$program" ]; then
    cargo --version
    cargo build --locked --profile fast -p openstentor --target-dir "$HOME/target"
    program=$HOME/target/fast/openstentor
fi
"$program" --version

mkdir -p dist
case $os in
    freebsd)
        packaging/freebsd/pkg.sh "$program" "$version" dist
        ;;
    *)
        arch=$(uname -m)
        case $arch in
            amd64) arch=x86_64 ;;
            arm64) arch=aarch64 ;;
        esac
        tree=$(mktemp -d "${TMPDIR:-/tmp}/openstentor-tree.XXXXXX")
        packaging/freebsd/stage.sh "$program" "$tree" /usr/local "$version"
        tar -czf "dist/openstentor-$version-$os-$arch.tar.gz" -C "$tree" usr
        ;;
esac
ls -l dist
