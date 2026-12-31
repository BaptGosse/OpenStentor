#!/bin/sh
# Trial of the rpm of one system, inside a container of that system, as root.
# Usage: trial-rpm.sh SYSTEM VERSION PACKAGE_DIR PREVIOUS_DIR
#   SYSTEM       suse, rhel or mageia (which takes the rpm of Fedora)
#   PACKAGE_DIR  holds the rpm to try (the one for this processor)
#   PREVIOUS_DIR holds the rpm of the previous release for this system, or nothing: the update is then not tried
# SOURCE is the source tree, for tools/software-pages.sh; PICTURES receives the pictures.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"

system=${1:?system}
version=${2:?version}
packages=${3:?package folder}
previous=${4:-}
arch=$(uname -m)

case $system in
    suse)
        zypper --non-interactive --gpg-auto-import-keys refresh >/dev/null
        zypper --non-interactive install --no-recommends bash xvfb-run xauth libX11-6 libxkbcommon-x11-0 libXcursor1 libXi6 libXrandr2 dejavu-fonts desktop-file-utils appstream-glib findutils tar >/dev/null
        add() { zypper --non-interactive install --no-recommends --allow-unsigned-rpm "$@"; }
        upgrade() { zypper --non-interactive install --no-recommends --allow-unsigned-rpm "$@"; }
        remove() { zypper --non-interactive remove "$@"; }
        ;;
    rhel)
        # RHEL 10 has no X server: the pages open on a window of Xwayland in a headless weston, both from EPEL and the system.
        dnf install -y epel-release >/dev/null
        # weston comes from EPEL, and what it needs (turbojpeg) from CRB, which Rocky Linux and CentOS Stream leave disabled.
        dnf config-manager --set-enabled crb
        export TRIAL_FFMPEG=optional
        dnf install -y --setopt=install_weak_deps=False xwayland-run weston xorg-x11-xauth libX11 libxkbcommon-x11 libXcursor libXi libXrandr dejavu-sans-fonts desktop-file-utils libappstream-glib findutils tar >/dev/null
        add() { dnf install -y --nogpgcheck --setopt=install_weak_deps=False "$@"; }
        upgrade() { dnf upgrade -y --nogpgcheck --setopt=install_weak_deps=False "$@"; }
        remove() { dnf remove -y "$@"; }
        ;;
    mageia)
        # The rpm of Fedora, as it is: the names of the packages it needs are the same on Mageia. No xvfb-run there: the
        # pages open on a bare Xvfb.
        dnf install -y --setopt=install_weak_deps=False bash x11-server-xvfb xauth fonts-ttf-dejavu desktop-file-utils findutils tar 'libX11.so.6()(64bit)' 'libxkbcommon-x11.so.0()(64bit)' 'libXcursor.so.1()(64bit)' 'libXi.so.6()(64bit)' 'libXrandr.so.2()(64bit)' >/dev/null
        add() { dnf install -y --nogpgcheck --setopt=install_weak_deps=False "$@"; }
        upgrade() { dnf upgrade -y --nogpgcheck --setopt=install_weak_deps=False "$@"; }
        remove() { dnf remove -y "$@"; }
        ;;
    *) fail "unknown system $system" ;;
esac

new=$(ls "$packages"/openstentor-*."$arch".rpm)
if [ -n "$previous" ] && old=$(ls "$previous"/openstentor-*."$arch".rpm 2>/dev/null); then
    step "install the previous version, then update to this one"
    add "$old"
    openstentor --version
    upgrade "$new"
    rpm -q openstentor
    [ "$(rpm -q openstentor | wc -l)" -eq 1 ] || fail "two versions are installed"
else
    step "no previous version of this package exists for $system: the update was not tried"
    add "$new"
fi
installed "$version"
if [ "$system" = rhel ]; then
    step "ffmpeg comes from EPEL, then the sounds can be converted"
    dnf install -y ffmpeg-free >/dev/null
    command -v ffmpeg >/dev/null || fail "ffmpeg-free brought no ffmpeg"
fi
pages
step "remove"
remove openstentor
removed
