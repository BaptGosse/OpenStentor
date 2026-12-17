#!/bin/sh
# Compiles OpenStentor for FreeBSD on ARM64 from a Linux machine, with clang and the libraries
# of the release: no virtual machine builds this in a reasonable time.
# Usage: cross-arm64.sh RELEASE WORKDIR PROGRAM      (RELEASE: 14.5)
# Needs clang, lld, curl, tar with xz and zstd, python3 and the Rust target aarch64-unknown-freebsd.
# The sysroot is the base system of the release plus the packages that the program links to.
set -eu

release=${1:?usage: cross-arm64.sh RELEASE WORKDIR PROGRAM}
work=${2:?usage: cross-arm64.sh RELEASE WORKDIR PROGRAM}
program=${3:?usage: cross-arm64.sh RELEASE WORKDIR PROGRAM}
root=$(cd "$(dirname "$0")/../.." && pwd)
major=${release%%.*}
target=aarch64-unknown-freebsd
sysroot=$work/sysroot
repo=https://pkg.freebsd.org/FreeBSD:$major:aarch64/latest

mkdir -p "$sysroot" "$work/packages" "$(dirname "$program")"
curl -fsSL -o "$work/base.txz" "https://download.freebsd.org/releases/arm64/aarch64/$release-RELEASE/base.txz"
tar -xf "$work/base.txz" -C "$sysroot" ./lib ./usr/lib ./usr/include

curl -fsSL -o "$work/packagesite.pkg" "$repo/packagesite.pkg"
tar -xf "$work/packagesite.pkg" -C "$work" packagesite.yaml
python3 -I - "$work/packagesite.yaml" "$work/wanted" <<'PY'
import json
import sys

catalog = {}
for line in open(sys.argv[1], encoding="utf-8"):
    entry = json.loads(line)
    catalog[entry["name"]] = entry
wanted, queue = [], ["fontconfig"]
while queue:
    name = queue.pop()
    if name in wanted or name not in catalog:
        continue
    wanted.append(name)
    queue.extend(catalog[name].get("deps", {}))
open(sys.argv[2], "w", encoding="utf-8").write("\n".join(catalog[n]["path"] for n in wanted) + "\n")
PY
while read -r path; do
    curl -fsSL -o "$work/packages/$(basename "$path")" "$repo/$path"
    tar -xf "$work/packages/$(basename "$path")" -C "$sysroot" --exclude='+*'
done < "$work/wanted"

export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR="$sysroot"
export PKG_CONFIG_LIBDIR="$sysroot/usr/local/libdata/pkgconfig"
export CC_aarch64_unknown_freebsd=clang
export CFLAGS_aarch64_unknown_freebsd="--target=aarch64-unknown-freebsd$major --sysroot=$sysroot"
export CARGO_TARGET_AARCH64_UNKNOWN_FREEBSD_LINKER=clang
export CARGO_TARGET_AARCH64_UNKNOWN_FREEBSD_RUSTFLAGS="-C link-arg=--target=aarch64-unknown-freebsd$major -C link-arg=--sysroot=$sysroot -C link-arg=-fuse-ld=lld -L native=$sysroot/usr/local/lib"
export CARGO_TARGET_DIR="$work/target"

cd "$root"
cargo build --locked --profile fast -p openstentor --target "$target"
install -m 755 "$work/target/$target/fast/openstentor" "$program"
