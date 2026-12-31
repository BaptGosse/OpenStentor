#!/bin/sh
# Builds openstentor_VERSION_ARCH.deb from a release binary with dpkg-deb (no debhelper).
# Usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR     (DEB_ARCH: amd64, arm64, armhf, riscv64 or i386)
# The freeze guard is taken from the folder of BINARY, see stage.sh.
set -eu

bin=${1:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
version=${2:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
arch=${3:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
out=${4:?usage: deb-build.sh BINARY VERSION DEB_ARCH OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)

# Only the versions of this program: Debian has an unrelated package of that name, version 3.
FORMER="opencaster (<< 0.2)"

tree=$(mktemp -d)
"$here/stage.sh" "$bin" "$tree" /usr
install -Dm644 "$here/deb-needrestart.conf" "$tree/etc/needrestart/conf.d/openstentor-guard.conf"
mkdir -p "$tree/DEBIAN"
echo /etc/needrestart/conf.d/openstentor-guard.conf >"$tree/DEBIAN/conffiles"
install -Dm644 "$tree/usr/share/licenses/openstentor/LICENSE" "$tree/usr/share/doc/openstentor/copyright"

cat >"$tree/DEBIAN/control" <<CONTROL
Package: openstentor
Version: $version
Architecture: $arch
Maintainer: BaptGosse <baptgosse@users.noreply.github.com>
Section: sound
Priority: optional
Homepage: https://github.com/BaptGosse/OpenStentor
Depends: libc6, libfontconfig1, libxkbcommon0, ffmpeg, pipewire-bin, udisks2, xdg-utils, zenity | kdialog, hicolor-icon-theme
Recommends: pipewire-pulse, baptgosse-release | openstentor-release
Suggests: fonts-noto-cjk
Conflicts: $FORMER
Replaces: $FORMER
Description: Unofficial desktop companion for RODECaster Pro II consoles
 Mixer, pads, recordings and show backup for the RODECaster Pro II.
 Independent project, not affiliated with RODE.
 .
 The package installs a udev rule and a small guard, started when a console is
 plugged in, that keeps it from freezing. It never changes boot parameters.
CONTROL

# The guard is never restarted by an update nor stopped by a removal: a console with an open session
# and no reader freezes. A running guard ends when its console is unplugged.
cat >"$tree/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
    /usr/libexec/openstentor/openstentor-guard-reload || true
fi
exit 0
POSTINST
cat >"$tree/DEBIAN/postrm" <<'POSTRM'
#!/bin/sh
set -e
if [ "$1" = remove ]; then
    [ ! -d /run/systemd/system ] || systemctl daemon-reload || true
    [ ! -e /run/udev/control ] || udevadm control --reload || true
fi
exit 0
POSTRM
chmod 0755 "$tree/DEBIAN/postinst" "$tree/DEBIAN/postrm"

dpkg-deb --root-owner-group --build "$tree" "$out/openstentor_${version}_${arch}.deb"
echo "Written: $out/openstentor_${version}_${arch}.deb (work tree: $tree)"
