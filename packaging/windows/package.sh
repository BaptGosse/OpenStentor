#!/usr/bin/env bash
# Makes the MSI, the portable archive and the portable program of Windows. Runs in Git Bash, with WiX 5 installed.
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
work="$root/target/package/$name-msi"

mkdir -p "$stage/bin" "$out" "$work"
cp "$binaries/openstentor-desktop.exe" "$stage/OpenStentor.exe"
cp "$binaries/openstentor.exe" "$stage/bin/openstentor.exe"
cp "$root/LICENSE" "$stage/LICENSE.txt"
cp "$root/TRADEMARKS.md" "$stage/TRADEMARKS.txt"
python=$(command -v python || command -v python3)
"$python" "$root/packaging/third-party-notices.py" "$stage/THIRD-PARTY-NOTICES.txt" "$TARGET"
ls -l "$stage" "$stage/bin"

7z a -tzip -mx=9 "$out/$name.zip" "$(cygpath -w "$stage")" >/dev/null

# The same program, alone in one file: its name makes it keep everything in OpenStentor-data beside it.
cp "$binaries/openstentor-desktop.exe" "$out/$name-portable.exe"

"$python" "$here/license-rtf.py" "$root/LICENSE" "$work/license.rtf"

# Languages of the installer: the nine of the site. Each one is built from the same files and the
# same pictures, then put in the English package as a transform that Windows picks by itself.
# The nine builds share one product code, or the transforms would change which product it is.
product_code=$("$python" -c "import sys, uuid; print(uuid.uuid5(uuid.NAMESPACE_URL, 'openstentor/' + sys.argv[1]).urn[9:].upper())" "$name-${GITHUB_SHA:-local}")
cultures="en-US:1033 fr-FR:1036 de-DE:1031 es-ES:3082 it-IT:1040 nl-NL:1043 ru-RU:1049 zh-CN:2052 da-DK:1030"
others=()
for entry in $cultures; do
    culture=${entry%%:*}
    lcid=${entry##*:}
    mkdir -p "$work/$culture"
    # An MSI version is made of numbers only: 1.2.0-beta.1 becomes 1.2.0.
    wix build "$(cygpath -w "$here/openstentor.wxs")" "$(cygpath -w "$here/ui.wxs")" \
        -arch "$msi_arch" -ext WixToolset.UI.wixext -culture "$culture" \
        -loc "$(cygpath -w "$here/loc/$culture.wxl")" \
        -d "Version=${version%%[-+~]*}" -d "ProductCode=$product_code" -d "Stage=$(cygpath -w "$stage")" \
        -d "Icon=$(cygpath -w "$root/assets/icons/openstentor.ico")" \
        -d "Art=$(cygpath -w "$here/art")" -d "License=$(cygpath -w "$work/license.rtf")" \
        -cc "$(cygpath -w "$work/cabs")" -pdbtype none -o "$(cygpath -w "$work/$culture/openstentor.msi")"
    # Before the transforms are made, so that every package and the transforms agree on the dialog.
    powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$here/fix-progress-dialog.ps1")" \
        -Msi "$(cygpath -w "$work/$culture/openstentor.msi")"
    if [ "$culture" != en-US ]; then
        wix msi transform -t language -o "$(cygpath -w "$work/$culture.mst")" \
            "$(cygpath -w "$work/en-US/openstentor.msi")" "$(cygpath -w "$work/$culture/openstentor.msi")"
        others+=("$lcid=$(cygpath -w "$work/$culture.mst")")
    fi
done
powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$here/embed-languages.ps1")" \
    -Base "$(cygpath -w "$work/en-US/openstentor.msi")" -Output "$(cygpath -w "$out/$name.msi")" \
    -Transforms "$(IFS=,; echo "${others[*]}")"
ls -l "$out"
