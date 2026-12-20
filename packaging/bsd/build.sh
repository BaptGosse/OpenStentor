#!/bin/sh
# Builds OpenStentor in a BSD virtual machine and makes its package.
# Usage: build.sh OS VERSION [PROGRAM]
# FreeBSD gets a pkg, the others an archive of the tree that stage.sh makes. PROGRAM is a program
# that was compiled elsewhere (FreeBSD: see cross-freebsd.sh). Without it, the program is built here,
# in the biggest filesystem of the machine and with two jobs, because the interface needs memory
# (one on OpenBSD and on DragonFly, which filled its 32 GB of swap with two for version 0.7.0).
# The files are left in dist/.
set -eu

os=${1:?usage: build.sh OS VERSION [PROGRAM]}
version=${2:?usage: build.sh OS VERSION [PROGRAM]}
program=${3:-}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# shellcheck source=packaging/bsd/env.sh
. "$here/env.sh"
cd "$root"

uname -a
if [ -z "$program" ]; then
    space=$(big_dir)/openstentor-build
    mkdir -p "$space"
    export CARGO_HOME="$space/cargo"
    case $os in
        openbsd | dragonfly) export CARGO_BUILD_JOBS=1 ;;
        *) export CARGO_BUILD_JOBS=2 ;;
    esac
    df -h "$space"
    # The shells of these systems know them.
    # shellcheck disable=SC3045
    ulimit -a
    # shellcheck disable=SC3045
    ulimit -H -a
    cargo --version
    (
        while :; do
            date
            swapctl -s 2> /dev/null || swapinfo -k 2> /dev/null || true
            sleep 120
        done
    ) &
    watcher=$!
    trap 'kill "$watcher" 2> /dev/null || true' EXIT
    cargo build --locked --profile fast -p openstentor --target-dir "$space/target"
    kill "$watcher" 2> /dev/null || true
    program=$space/target/fast/openstentor
    df -h "$space"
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
