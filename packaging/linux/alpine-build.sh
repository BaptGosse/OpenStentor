#!/bin/sh
# Builds and packages OpenStentor for musl, inside an Alpine container at the root of the sources.
# Usage: VERSION=0.1.0 ARCH=x86_64 alpine-build.sh      the result goes to dist/
# The program is linked to musl dynamically: a static one could not load the display libraries.
set -eu

: "${VERSION:?}" "${ARCH:?}"
apk add --no-cache cargo rust gcc musl-dev pkgconf fontconfig-dev coreutils tar python3 jemalloc
export CARGO_TARGET_DIR=/tmp/target
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
set -- build --release --locked -p openstentor -p openstentor-device
# The allocator of musl makes the compiler several times slower: it runs with the one that the official
# compiler has on glibc. The program itself does not change.
LD_PRELOAD=/usr/lib/libjemalloc.so.2 cargo "$@" || cargo "$@"
/tmp/target/release/openstentor --version
packaging/linux/stage.sh /tmp/target/release/openstentor /tmp/tree /usr
tar -C /tmp/tree --owner=0 --group=0 -czf "dist/openstentor-$VERSION-linux-musl-$ARCH.tar.gz" usr
ls -l /tmp/target/release/openstentor
