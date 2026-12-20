#!/bin/sh
# Installs what building and trying OpenStentor needs in a BSD virtual machine.
# Usage: prepare.sh OS        (freebsd, freebsd-nopages, openbsd, netbsd or dragonfly)
# FreeBSD only gets what the program needs to run and what the trial needs: it is compiled on Linux.
# The others also get the Rust toolchain, and a swap file except DragonFly, which builds without. What a package manager does not know is
# left out: the build then says what is missing.
set -u

os=${1:?usage: prepare.sh OS}
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/bsd/env.sh
. "$here/env.sh"

try() {
    "$@" || echo "prepare.sh: failed: $*" >&2
}

openbsd_pick() {
    all=$(pkg_info -Q "$1" 2> /dev/null | sed 's/ .*//')
    # The packages on one line.
    # shellcheck disable=SC2086
    echo "prepare.sh: pkg_info -Q $1:" $all >&2
    found=$(echo "$all" | grep -E "^(ttf-)?$1(-ttf|-fonts)?-[0-9]" | head -n 1)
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
        openbsd_pick dejavu
        try sh "$here/swap.sh" openbsd
        ;;
    netbsd)
        try pkg_add curl
        release=$(uname -r)
        machine=$(uname -m)
        for set in xbase xcomp xserver xfont; do
            try sh -c "curl -fsSL https://cdn.netbsd.org/pub/NetBSD/NetBSD-$release/$machine/binary/sets/$set.tar.xz | tar -xpf - -C /"
        done
        for name in rust bash python312 pkgconf fontconfig libxkbcommon xkeyboard-config dejavu-ttf; do
            try pkg_add "$name"
        done
        try ln -sf /usr/pkg/bin/python3.12 /usr/pkg/bin/python3
        try sh "$here/swap.sh" netbsd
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
