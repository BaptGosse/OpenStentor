#!/bin/sh
# Installs what building and trying OpenStentor needs in a BSD virtual machine.
# Usage: prepare.sh OS        (freebsd, freebsd-nopages, openbsd, netbsd or dragonfly)
# FreeBSD only gets what the program needs to run and what the trial needs: it is compiled on Linux.
# The others also get the Rust toolchain, and a swap file except DragonFly, which builds without. What a package manager does not know is
# left out: the build then says what is missing.
set -u

os=${1:?usage: prepare.sh OS}
here=$(cd "$(dirname "$0")" && pwd)
. "$here/env.sh"

try() {
    "$@" || echo "prepare.sh: failed: $*" >&2
}

openbsd_pick() {
    found=$(pkg_info -Q "$1" 2> /dev/null | sed 's/ .*//' | head -n 1)
    echo "prepare.sh: pkg_info -Q $1: ${found:-nothing}" >&2
    if [ -n "$found" ]; then
        try pkg_add -I "$found"
    fi
}

case $os in
    freebsd)
        pkg install -y bash fontconfig freetype2 libxkbcommon xkeyboard-config libX11 libXcursor \
            libXi libXrandr libXext libXrender libxcb xorg-vfbserver dejavu ca_root_nss
        ;;
    freebsd-nopages)
        pkg install -y fontconfig libxkbcommon ca_root_nss
        ;;
    openbsd)
        for name in rust bash python%3 libxkbcommon curl; do
            try pkg_add -I "$name"
        done
        openbsd_pick xkeyboard-config
        openbsd_pick dejavu
        sh "$here/swap.sh" openbsd
        ;;
    netbsd)
        for name in mozilla-rootcerts-openssl rust bash python312 pkgconf fontconfig libxkbcommon \
            xkeyboard-config dejavu-ttf curl modular-xorg-server; do
            try pkg_add "$name"
        done
        try mozilla-rootcerts install
        sh "$here/swap.sh" netbsd
        ;;
    dragonfly)
        for name in rust bash python3 pkgconf fontconfig libxkbcommon xkeyboard-config dejavu curl \
            xorg-vfbserver libX11 libXcursor libXi libXrandr libXext libXrender libxcb; do
            try pkg install -y "$name"
        done
        ;;
    *)
        echo "prepare.sh: unknown system $os" >&2
        exit 2
        ;;
esac
