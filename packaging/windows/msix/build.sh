#!/usr/bin/env bash
# Makes the MSIX package of one processor. Runs in Git Bash on a Windows machine with the Windows SDK.
# Usage: msix/build.sh STAGE_DIR VERSION ARCH MSIX_ARCH OUTPUT_DIR
#   STAGE_DIR holds OpenStentor.exe, bin/openstentor.exe, LICENSE.txt and THIRD-PARTY-NOTICES.txt.
# Environment: MSIX_IDENTITY_NAME, MSIX_PUBLISHER and MSIX_PUBLISHER_DISPLAY_NAME carry what the
# Microsoft Store gave for the application; without them the package is the one of the tests.
set -euo pipefail
export MSYS2_ARG_CONV_EXCL='*'

usage="usage: msix/build.sh STAGE_DIR VERSION ARCH MSIX_ARCH OUTPUT_DIR"
stage=${1:?$usage}
version=${2:?$usage}
arch=${3:?$usage}
msix_arch=${4:?$usage}
out=${5:?$usage}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../../.." && pwd)
identity=${MSIX_IDENTITY_NAME:-OpenStentor}
publisher=${MSIX_PUBLISHER:-CN=OpenStentor contributors}
publisher_display=${MSIX_PUBLISHER_DISPLAY_NAME:-OpenStentor contributors}
sdk=$(ls -d "/c/Program Files (x86)/Windows Kits/10/bin/10."*/x64 | sort -V | tail -1)
layout="$root/target/package/msix-$arch"

# A package version has four numbers and the Store wants the last one to be zero.
numbers=${version%%[-+~]*}
package_version="$numbers.0"

mkdir -p "$layout/bin" "$layout/Assets" "$out"
cp "$stage/OpenStentor.exe" "$layout/OpenStentor.exe"
cp "$stage/bin/openstentor.exe" "$layout/bin/openstentor.exe"
cp "$stage/LICENSE.txt" "$stage/THIRD-PARTY-NOTICES.txt" "$stage/TRADEMARKS.txt" "$layout/"
cp "$here/../art/msix/"*.png "$layout/Assets/"
sed -e "s|@IDENTITY_NAME@|$identity|" -e "s|@PUBLISHER@|$publisher|" \
    -e "s|@PUBLISHER_DISPLAY_NAME@|$publisher_display|" -e "s|@VERSION@|$package_version|" \
    -e "s|@ARCH@|$msix_arch|" "$here/AppxManifest.xml.in" > "$layout/AppxManifest.xml"

config="$root/target/package/msix-$arch.priconfig.xml"
"$sdk/makepri.exe" createconfig /cf "$(cygpath -w "$config")" /dq en-US /pv 10.0.0 /o
"$sdk/makepri.exe" new /pr "$(cygpath -w "$layout")" /cf "$(cygpath -w "$config")" \
    /mn "$(cygpath -w "$layout/AppxManifest.xml")" /of "$(cygpath -w "$layout/resources.pri")" /o
"$sdk/makeappx.exe" pack /d "$(cygpath -w "$layout")" /p "$(cygpath -w "$out/openstentor-$version-windows-$arch.msix")" /o
ls -l "$out"
