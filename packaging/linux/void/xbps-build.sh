#!/bin/sh
# Makes the xbps package of OpenStentor from the glibc or musl archive of the release, inside a Void container, as root.
# Usage: xbps-build.sh ARCHIVE VERSION XBPS_ARCH OUTPUT_DIR
#   XBPS_ARCH   x86_64, aarch64, x86_64-musl or aarch64-musl
#   OUTPUT_DIR  receives the package, the repository index and the public key (repo/)
# Signed with the key of the project when XBPS_PRIVATE_KEY (a PEM file) is given, else with a key made for this run.
# Nothing is compiled. The service of the guard is a runit one: `ln -s /etc/sv/openstentor-guard /var/service/`.
set -eu

archive=${1:?usage: xbps-build.sh ARCHIVE VERSION XBPS_ARCH OUTPUT_DIR}
version=${2:?usage: xbps-build.sh ARCHIVE VERSION XBPS_ARCH OUTPUT_DIR}
arch=${3:?usage: xbps-build.sh ARCHIVE VERSION XBPS_ARCH OUTPUT_DIR}
out=${4:?usage: xbps-build.sh ARCHIVE VERSION XBPS_ARCH OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
xbpsver=$(printf '%s' "$version" | tr '-' '_')

xbps-install -Syu xbps >/dev/null 2>&1 || :
xbps-install -Sy openssl tar gzip >/dev/null
work=$(mktemp -d)
tree=$work/tree
mkdir -p "$tree" "$out"
archive=$(realpath "$archive")
out=$(realpath "$out")
cd "$work"
tar -xzf "$archive" -C "$tree" --no-same-owner --exclude=usr/lib/systemd
[ ! -f "$tree/usr/share/man/man1/openstentor.1" ] || gzip -9 "$tree/usr/share/man/man1/openstentor.1"
install -Dm755 "$here/../openstentor-guard-supervisor" "$tree/usr/libexec/openstentor/openstentor-guard-supervisor"
install -Dm755 "$here/openstentor-guard.run" "$tree/etc/sv/openstentor-guard/run"

xbps-create -A "$arch" -n "openstentor-${xbpsver}_1" -s "Unofficial desktop companion for RODECaster Pro II consoles" \
    -D "ffmpeg>=0 pipewire>=0 udisks2>=0 xdg-utils>=0 zenity>=0 hicolor-icon-theme>=0 fontconfig>=0 libxkbcommon>=0" \
    -H "https://github.com/BaptGosse/OpenStentor" -l "MPL-2.0" -m "BaptGosse <baptgosse@users.noreply.github.com>" \
    -t "audio mixer" "$tree"
mkdir -p "$out/repo"
mv "openstentor-${xbpsver}_1.$arch.xbps" "$out/repo/"

if [ -n "${XBPS_PRIVATE_KEY:-}" ]; then
    key=$XBPS_PRIVATE_KEY
else
    key=$work/key.pem
    openssl genrsa -out "$key" 4096
fi
xbps-rindex -a "$out"/repo/*.xbps
xbps-rindex --privkey "$key" --signedby "BaptGosse" -s "$out/repo"
xbps-rindex --privkey "$key" --signedby "BaptGosse" -S "$out"/repo/*.xbps
ls -l "$out/repo"
