#!/bin/sh
# Builds opencaster_VERSION_ARCH.deb from a release binary with dpkg-deb (no debhelper).
# Usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR     (DEB_ARCH: amd64 or arm64)
set -eu

bin=${1:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
version=${2:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
arch=${3:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
out=${4:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)

tree=$(mktemp -d)
"$here/stage.sh" "$bin" "$tree" /usr
mkdir -p "$tree/DEBIAN"
install -Dm644 "$tree/usr/share/licenses/opencaster/LICENSE" "$tree/usr/share/doc/opencaster/copyright"

cat >"$tree/DEBIAN/control" <<CONTROL
Package: opencaster
Version: $version
Architecture: $arch
Maintainer: BaptGosse <baptgosse@users.noreply.github.com>
Section: sound
Priority: optional
Homepage: https://github.com/BaptGosse/OpenCaster
Depends: libc6, libfontconfig1, libxkbcommon0, ffmpeg, pipewire-bin, udisks2, xdg-utils, zenity | kdialog, hicolor-icon-theme
Recommends: pipewire-pulse
Description: Unofficial desktop companion for RODECaster Pro II consoles
 Mixer, pads, recordings and show backup for the RODECaster Pro II.
 Independent project, not affiliated with RODE.
 .
 The package installs a udev rule and never changes boot parameters. To add the
 kernel parameter that prevents console freezes, run
 "sudo /usr/libexec/opencaster/opencaster-protect" yourself.
CONTROL

cat >"$tree/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ] && command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger --subsystem-match=hidraw --attr-match=idVendor=19f7 || true
fi
exit 0
POSTINST
chmod 0755 "$tree/DEBIAN/postinst"

dpkg-deb --root-owner-group --build "$tree" "$out/opencaster_${version}_${arch}.deb"
echo "Written: $out/opencaster_${version}_${arch}.deb (work tree: $tree)"
