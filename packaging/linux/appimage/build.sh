#!/bin/sh
# Builds OpenStentor-VERSION-ARCH.AppImage from a release binary.
# Usage: build.sh BINARY VERSION ARCH OUTPUT_DIR     (ARCH: x86_64 or aarch64)
#
# Downloads linuxdeploy and appimagetool at pinned versions and checks them against
# tools.sha256. Runs without FUSE (APPIMAGE_EXTRACT_AND_RUN). Display, GPU and audio libraries
# are taken from the host, as for every AppImage: the runtime tools (ffmpeg, pipewire-utils,
# udisks2, zenity or kdialog, xdg-utils) and the udev rule are NOT inside the image.
set -eu

bin=${1:?usage: build.sh BINARY VERSION ARCH OUTPUT_DIR}
version=${2:?usage: build.sh BINARY VERSION ARCH OUTPUT_DIR}
arch=${3:?usage: build.sh BINARY VERSION ARCH OUTPUT_DIR}
out=${4:?usage: build.sh BINARY VERSION ARCH OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
id=io.github.baptgosse.OpenStentor

mkdir -p "$out"
bin=$(realpath "$bin")
out=$(realpath "$out")

LINUXDEPLOY_TAG=1-alpha-20251107-1
APPIMAGETOOL_TAG=1.9.1

work=$(mktemp -d)
cd "$work"
curl -fsSLO "https://github.com/linuxdeploy/linuxdeploy/releases/download/$LINUXDEPLOY_TAG/linuxdeploy-$arch.AppImage"
curl -fsSLO "https://github.com/AppImage/appimagetool/releases/download/$APPIMAGETOOL_TAG/appimagetool-$arch.AppImage"
grep -e " linuxdeploy-$arch.AppImage\$" -e " appimagetool-$arch.AppImage\$" "$here/tools.sha256" | sha256sum -c -
chmod +x ./*.AppImage

export APPIMAGE_EXTRACT_AND_RUN=1
mkdir -p AppDir/usr/share/metainfo
for file in LICENSE TRADEMARKS.md; do
    install -Dm644 "$root/$file" "AppDir/usr/share/licenses/openstentor/$file"
done
notices=AppDir/usr/share/licenses/openstentor/THIRD-PARTY-NOTICES.txt
"$root/packaging/third-party-notices.py" "$work/$notices"
printf '\nThe libraries of the distribution that this AppImage contains keep their notices in\nusr/share/doc/PACKAGE/copyright.\n\n' >>"$notices"
cat "$root/packaging/licences/appimage-runtime.txt" >>"$notices"
install -Dm644 "$root/packaging/linux/$id.metainfo.xml" "AppDir/usr/share/metainfo/$id.appdata.xml"
./linuxdeploy-"$arch".AppImage --appdir AppDir \
    --executable "$bin" \
    --desktop-file "$root/packaging/linux/$id.desktop" \
    --icon-file "$root/assets/icons/$id.svg" \
    --icon-filename "$id"
# The licences of the libraries that linuxdeploy copied are in the copyright file of their package.
for library in AppDir/usr/lib/*.so*; do
    [ -e "$library" ] || continue
    package=$(dpkg-query -S "*/$(basename "$library")" | sed -n '1s/[:,].*//p')
    notice=/usr/share/doc/$package/copyright
    if [ -z "$package" ] || [ ! -s "$notice" ]; then
        echo "build.sh: no notice was found for $(basename "$library")" >&2
        exit 1
    fi
    install -Dm644 "$notice" "AppDir$notice"
    grep -oh '/usr/share/common-licenses/[A-Za-z0-9.+-]*[A-Za-z0-9+]' "$notice" | sort -u | while IFS= read -r common; do
        [ ! -f "$common" ] || install -Dm644 "$common" "AppDir$common"
    done
done
ARCH=$arch ./appimagetool-"$arch".AppImage AppDir "$out/OpenStentor-$version-$arch.AppImage"
echo "Written: $out/OpenStentor-$version-$arch.AppImage (work tree: $work)"
