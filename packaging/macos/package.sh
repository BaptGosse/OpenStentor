#!/usr/bin/env bash
# Makes the universal OpenStentor.app and its disk image from the two release binaries.
# Usage: package.sh VERSION OUTPUT_DIR
#
# Without MACOS_SIGNING_IDENTITY the application is signed for this computer only (ad hoc): the
# user has to allow it once in the security settings. With the signing variables it is signed
# with that certificate, and notarised when APPLE_ID, APPLE_TEAM_ID and APPLE_APP_PASSWORD are
# set too.
set -euo pipefail

version=${1:?usage: package.sh VERSION OUTPUT_DIR}
out=${2:?usage: package.sh VERSION OUTPUT_DIR}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
stage=$(mktemp -d)
app="$stage/OpenStentor.app"
image="$out/openstentor-$version-macos-universal.dmg"
identity=${MACOS_SIGNING_IDENTITY:-}

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out"
lipo -create -output "$app/Contents/MacOS/openstentor" \
    "$root/target/aarch64-apple-darwin/release/openstentor" \
    "$root/target/x86_64-apple-darwin/release/openstentor"
lipo -info "$app/Contents/MacOS/openstentor"
sed "s/@VERSION@/${version%%[-+~]*}/" "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp "$root/assets/icons/openstentor.icns" "$app/Contents/Resources/openstentor.icns"
cp "$root/LICENSE" "$root/TRADEMARKS.md" "$app/Contents/Resources/"
"$root/packaging/third-party-notices.py" "$app/Contents/Resources/THIRD-PARTY-NOTICES.txt" \
    aarch64-apple-darwin x86_64-apple-darwin

if [ -n "$identity" ]; then
    keychain="$stage/signing.keychain-db"
    password=$(uuidgen)
    security create-keychain -p "$password" "$keychain"
    security unlock-keychain -p "$password" "$keychain"
    echo "${MACOS_CERTIFICATE:?}" | base64 --decode > "$stage/certificate.p12"
    security import "$stage/certificate.p12" -k "$keychain" -P "${MACOS_CERTIFICATE_PASSWORD:?}" -T /usr/bin/codesign
    security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
    security list-keychains -d user -s "$keychain" login.keychain-db
    codesign --force --timestamp --options runtime --entitlements "$here/entitlements.plist" \
        --sign "$identity" "$app"
else
    codesign --force --sign - "$app"
fi
codesign --verify --strict --verbose=2 "$app"
"$app/Contents/MacOS/openstentor" --version

ln -s /Applications "$stage/Applications"
mkdir "$stage/image"
mv "$app" "$stage/Applications" "$stage/image/"
for attempt in 1 2 3; do
    if hdiutil create -volname OpenStentor -srcfolder "$stage/image" -ov -format UDZO "$image"; then
        break
    fi
    [ "$attempt" -lt 3 ]
    sleep 5
done

if [ -n "$identity" ] && [ -n "${APPLE_ID:-}" ]; then
    codesign --force --timestamp --sign "$identity" "$image"
    xcrun notarytool submit "$image" --apple-id "$APPLE_ID" --team-id "${APPLE_TEAM_ID:?}" \
        --password "${APPLE_APP_PASSWORD:?}" --wait
    xcrun stapler staple "$image"
fi
ls -l "$out"
