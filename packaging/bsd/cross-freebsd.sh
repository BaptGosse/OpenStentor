#!/bin/sh
# Compiles OpenStentor for FreeBSD from a Linux machine, with clang and the libraries of the
# release: the interface needs about 12 GB of memory to build, which a virtual machine does not
# have, and one of ARM64 would take hours.
# Usage: cross-freebsd.sh ARCH RELEASE WORKDIR PROGRAM      (ARCH: amd64 or arm64; RELEASE: 14.5)
# Needs clang, lld, curl, tar with xz and zstd, python3 and the Rust target of the processor.
# The sysroot is the base system of the release plus the packages that the program links to.
set -eu

arch=${1:?usage: cross-freebsd.sh ARCH RELEASE WORKDIR PROGRAM}
release=${2:?usage: cross-freebsd.sh ARCH RELEASE WORKDIR PROGRAM}
work=${3:?usage: cross-freebsd.sh ARCH RELEASE WORKDIR PROGRAM}
program=${4:?usage: cross-freebsd.sh ARCH RELEASE WORKDIR PROGRAM}
root=$(cd "$(dirname "$0")/../.." && pwd)
major=${release%%.*}
case $arch in
    amd64)
        target=x86_64-unknown-freebsd
        isa=amd64/amd64
        pkgarch=amd64
        ;;
    arm64)
        target=aarch64-unknown-freebsd
        isa=arm64/aarch64
        pkgarch=aarch64
        ;;
    *)
        echo "cross-freebsd.sh: unknown processor $arch" >&2
        exit 2
        ;;
esac
sysroot=$work/sysroot
repo=https://pkg.freebsd.org/FreeBSD:$major:$pkgarch/latest
under=$(echo "$target" | tr '-' '_')
upper=$(echo "$under" | tr '[:lower:]' '[:upper:]')

mkdir -p "$sysroot" "$work/packages" "$(dirname "$program")"
curl -fsSL -o "$work/base.txz" "https://download.freebsd.org/releases/$isa/$release-RELEASE/base.txz"
tar -xf "$work/base.txz" -C "$sysroot" ./lib ./usr/lib ./usr/include ./usr/libdata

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
export PKG_CONFIG_LIBDIR="$sysroot/usr/local/libdata/pkgconfig:$sysroot/usr/local/lib/pkgconfig:$sysroot/usr/libdata/pkgconfig"
export "CC_$under=clang"
export "CFLAGS_$under=--target=${target}$major --sysroot=$sysroot"
export "CARGO_TARGET_${upper}_LINKER=clang"
export "CARGO_TARGET_${upper}_RUSTFLAGS=-C link-arg=--target=${target}$major -C link-arg=--sysroot=$sysroot -C link-arg=-fuse-ld=lld -L native=$sysroot/usr/local/lib"
export CARGO_TARGET_DIR="$work/target"

cd "$root"
cargo build --locked --profile fast -p openstentor --target "$target"
install -m 755 "$work/target/$target/fast/openstentor" "$program"
