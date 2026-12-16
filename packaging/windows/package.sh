#!/usr/bin/env bash
# Makes the MSI and the portable archive of Windows. Runs in Git Bash, with WiX 5 installed.
# Usage: TARGET=x86_64-pc-windows-msvc package.sh BINARY_DIR VERSION ARCH MSI_ARCH OUTPUT_DIR
set -euo pipefail

usage="usage: package.sh BINARY_DIR VERSION ARCH MSI_ARCH OUTPUT_DIR"
binaries=${1:?$usage}
version=${2:?$usage}
arch=${3:?$usage}
msi_arch=${4:?$usage}
out=${5:?$usage}
: "${TARGET:?the Rust target of the programs}"
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
name="openstentor-$version-windows-$arch"
stage="$root/target/package/$name"

mkdir -p "$stage/bin" "$out"
cp "$binaries/openstentor-desktop.exe" "$stage/OpenStentor.exe"
cp "$binaries/openstentor.exe" "$stage/bin/openstentor.exe"
cp "$root/LICENSE" "$stage/LICENSE.txt"
cp "$root/TRADEMARKS.md" "$stage/TRADEMARKS.txt"
python=$(command -v python || command -v python3)
"$python" "$root/packaging/third-party-notices.py" "$stage/THIRD-PARTY-NOTICES.txt" "$TARGET"
ls -l "$stage" "$stage/bin"

7z a -tzip -mx=9 "$out/$name.zip" "$(cygpath -w "$stage")" >/dev/null

# An MSI version is made of numbers only: 1.2.0-beta.1 becomes 1.2.0.
wix build "$(cygpath -w "$here/openstentor.wxs")" -arch "$msi_arch" \
    -d "Version=${version%%[-+~]*}" -d "Stage=$(cygpath -w "$stage")" \
    -d "Icon=$(cygpath -w "$root/assets/icons/openstentor.ico")" \
    -pdbtype none -o "$(cygpath -w "$out/$name.msi")"
ls -l "$out"
