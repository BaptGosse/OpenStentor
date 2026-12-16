#!/bin/sh
# Prepares an Ubuntu x86_64 build machine to compile OpenStentor for another processor: cross
# compiler, libraries of that processor, and QEMU to run the result.
# Usage: cross-setup.sh DEB_ARCH GNU_TRIPLE      for example: cross-setup.sh armhf arm-linux-gnueabihf
# Meant for a disposable machine: it changes the package sources.
set -eu

arch=${1:?usage: cross-setup.sh DEB_ARCH GNU_TRIPLE}
gnu=${2:?usage: cross-setup.sh DEB_ARCH GNU_TRIPLE}
# shellcheck source=/dev/null
. /etc/os-release

sudo dpkg --add-architecture "$arch"
if [ "$arch" != i386 ]; then
    sudo sed -i 's/^deb \(\[[^]]*\] \)\{0,1\}/deb [arch=amd64,i386] /' /etc/apt/sources.list
    for suite in "$VERSION_CODENAME" "$VERSION_CODENAME-updates" "$VERSION_CODENAME-security"; do
        echo "deb [arch=$arch] http://ports.ubuntu.com/ubuntu-ports $suite main universe"
    done | sudo tee /etc/apt/sources.list.d/ports.list >/dev/null
fi
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
    "gcc-$gnu" "libc6-dev-$arch-cross" pkg-config "libfontconfig1-dev:$arch" "libgcc-s1:$arch" \
    qemu-user-static binfmt-support
