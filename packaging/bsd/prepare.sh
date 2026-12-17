#!/bin/sh
# Installs what building and trying OpenStentor needs in a BSD virtual machine.
# Usage: prepare.sh OS        (freebsd, openbsd, netbsd or dragonfly)
# What a package manager does not know is left out: the build then says what is missing.
set -u

os=${1:?usage: prepare.sh OS}

try() {
    "$@" || echo "prepare.sh: failed: $*" >&2
}

case $os in
    freebsd)
        pkg install -y bash curl python3 pkgconf fontconfig freetype2 libxkbcommon xkeyboard-config \
            libX11 libXcursor libXi libXrandr libxcb xorg-vfbserver dejavu ca_root_nss
        ;;
    openbsd)
        for name in rust bash python%3 pkgconf libxkbcommon xkeyboard-config dejavu-fonts curl; do
            try pkg_add -I "$name"
        done
        ;;
    netbsd)
        try pkgin -y update
        for name in mozilla-rootcerts-openssl rust bash python312 pkgconf fontconfig libxkbcommon \
            xkeyboard-config dejavu-ttf curl modular-xorg-server; do
            try pkgin -y install "$name"
        done
        ;;
    dragonfly)
        for name in rust bash python3 pkgconf fontconfig libxkbcommon xkeyboard-config dejavu curl \
            xorg-vfbserver; do
            try pkg install -y "$name"
        done
        ;;
    *)
        echo "prepare.sh: unknown system $os" >&2
        exit 2
        ;;
esac

if [ "$os" = freebsd ]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
