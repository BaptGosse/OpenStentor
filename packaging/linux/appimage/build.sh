#!/bin/sh
# Builds OpenCaster-VERSION-ARCH.AppImage from a release binary.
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
id=io.github.baptgosse.OpenCaster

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
install -Dm644 "$root/packaging/linux/$id.metainfo.xml" "AppDir/usr/share/metainfo/$id.appdata.xml"
./linuxdeploy-"$arch".AppImage --appdir AppDir \
    --executable "$bin" \
    --desktop-file "$root/packaging/linux/$id.desktop" \
    --icon-file "$root/assets/icons/$id.svg" \
    --icon-filename "$id"
ARCH=$arch ./appimagetool-"$arch".AppImage AppDir "$out/OpenCaster-$version-$arch.AppImage"
echo "Written: $out/OpenCaster-$version-$arch.AppImage (work tree: $work)"
