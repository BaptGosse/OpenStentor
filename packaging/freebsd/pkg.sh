#!/bin/sh
# Makes the pkg of OpenStentor from a built program, with `pkg create`.
# Usage: pkg.sh BINARY VERSION OUTDIR
# The ABI of the package is the one of this system: FreeBSD:14:amd64, FreeBSD:15:amd64.
# The file is OUTDIR/openstentor-VERSION-freebsd14-amd64.pkg.
set -eu

bin=${1:?usage: pkg.sh BINARY VERSION OUTDIR}
version=${2:?usage: pkg.sh BINARY VERSION OUTDIR}
out=${3:?usage: pkg.sh BINARY VERSION OUTDIR}
here=$(cd "$(dirname "$0")" && pwd)
prefix=/usr/local
abi=$(pkg config ABI)
major=$(echo "$abi" | cut -d: -f2)
arch=$(echo "$abi" | cut -d: -f3)

work=$(mktemp -d "${TMPDIR:-/tmp}/openstentor-pkg.XXXXXX")
mkdir -p "$work/stage" "$out"
DEVD=yes "$here/stage.sh" "$bin" "$work/stage" "$prefix" "$version"
(cd "$work/stage$prefix" && find . -type f | sed 's|^\./||' | sort) > "$work/plist"

cat > "$work/manifest.json" <<JSON
{
  "name": "openstentor",
  "version": "$version",
  "origin": "audio/openstentor",
  "comment": "Unofficial desktop companion for RODECaster Pro II consoles",
  "maintainer": "baptgosse@users.noreply.github.com",
  "www": "https://github.com/BaptGosse/OpenStentor",
  "abi": "$abi",
  "prefix": "$prefix",
  "licenselogic": "single",
  "licenses": ["MPL20"],
  "categories": ["audio"],
  "desc": "OpenStentor controls a RODECaster Pro II from the computer: faders, pads, settings, shows and recordings. It is not made by RODE.",
  "scripts": {
    "pre-install": "if ! /usr/sbin/pw groupshow openstentor > /dev/null 2>&1; then /usr/sbin/pw groupadd openstentor; fi"
  },
  "messages": [
    {
      "message": "To reach a console: kldload hidraw (and hidraw_load=YES in /boot/loader.conf), pw groupmod openstentor -m YOUR_USER, sysrc openstentor_hidraw_enable=YES, then service devd restart and service openstentor_hidraw start. The window needs a font (pkg install dejavu), libxkbcommon and an X11 or Wayland session. Sound conversion needs ffmpeg, previews need pw-play (pipewire)."
    }
  ]
}
JSON

pkg create -M "$work/manifest.json" -p "$work/plist" -r "$work/stage" -o "$work"
built=$(find "$work" -maxdepth 1 -name "openstentor-$version.*" | head -n 1)
mv "$built" "$out/openstentor-$version-freebsd$major-$arch.pkg"
echo "$out/openstentor-$version-freebsd$major-$arch.pkg"
