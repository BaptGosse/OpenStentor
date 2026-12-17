#!/usr/bin/env bash
# Puts the MSIX packages of every processor in one bundle. With a certificate, the bundle is signed and
# goes to OUTPUT_DIR with its .appinstaller, which the site serves. Without one it cannot be installed
# by anybody: it goes to STORE_DIR, to be uploaded to the Microsoft Store, and never to the release.
# Usage: msix/bundle.sh PARTS_DIR VERSION OUTPUT_DIR STORE_DIR
#   PARTS_DIR holds openstentor-<version>-windows-<processor>.msix.
# Environment: MSIX_CERTIFICATE (a .pfx file, base64) and MSIX_CERTIFICATE_PASSWORD sign the bundle.
set -euo pipefail
export MSYS2_ARG_CONV_EXCL='*'

usage="usage: msix/bundle.sh PARTS_DIR VERSION OUTPUT_DIR STORE_DIR"
parts=${1:?$usage}
version=${2:?$usage}
out=${3:?$usage}
store=${4:?$usage}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../../.." && pwd)
sdk=$(ls -d "/c/Program Files (x86)/Windows Kits/10/bin/10."*/x64 | sort -V | tail -1)
work="$root/target/package/msix-bundle"
numbers=${version%%[-+~]*}
bundle="openstentor-$version-windows.msixbundle"

mkdir -p "$work" "$out" "$store"
cp "$parts/openstentor-$version-windows-"*.msix "$work/"
ls -l "$work"
"$sdk/makeappx.exe" bundle /d "$(cygpath -w "$work")" /bv "$numbers.0" /p "$(cygpath -w "$work/$bundle.unsigned")" /o

if [ -n "${MSIX_CERTIFICATE:-}" ]; then
    cp "$work/$bundle.unsigned" "$out/$bundle"
    pfx="$work/certificate.pfx"
    printf '%s' "$MSIX_CERTIFICATE" | base64 -d > "$pfx"
    "$sdk/signtool.exe" sign /fd SHA256 /f "$(cygpath -w "$pfx")" /p "${MSIX_CERTIFICATE_PASSWORD:?the password of the certificate}" \
        /tr http://timestamp.digicert.com /td SHA256 "$(cygpath -w "$out/$bundle")"
    sed -e "s|@VERSION@|$numbers.0|g" -e "s|@IDENTITY_NAME@|${MSIX_IDENTITY_NAME:?the identity of the package}|" \
        -e "s|@PUBLISHER@|${MSIX_PUBLISHER:?the publisher of the certificate}|" -e "s|@BUNDLE@|$bundle|g" \
        -e "s|@RELEASE@|v$version|g" "$here/openstentor.appinstaller.in" > "$out/openstentor-$version-windows.appinstaller"
else
    cp "$work/$bundle.unsigned" "$store/$bundle"
    echo "No certificate: the bundle is left unsigned, for the Microsoft Store only."
fi
ls -l "$out" "$store"
