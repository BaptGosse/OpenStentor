#!/bin/sh
# Upgrade trial of one package format, inside a container of the system, as root.
# Installs the previous release when there is one, runs the program, upgrades to the new package, runs it again
# (the version must be the new one), removes the package and checks that the command is gone.
# Usage: upgrade.sh FAMILY VERSION OLD_DIR NEW_DIR
#   FAMILY  deb, rpm or arch
#   OLD_DIR holds the package of the previous release, or nothing: the upgrade is then not tried
#   NEW_DIR holds the package to try, among the files of other processors and of other formats
set -eu
family=${1:?family}
version=${2:?version}
# Whole paths: apt takes "folder/file.deb" for the name of a package.
old=$(cd "${3:?old folder}" && pwd)
new=$(cd "${4:?new folder}" && pwd)

fail() {
    echo "FAILED: $*" >&2
    exit 1
}

one() {
    # shellcheck disable=SC2086
    set -- $1
    [ -e "$1" ] || return 0
    echo "$1"
}

case $family in
    deb)
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -qq
        pattern='*_amd64.deb'
        add() { apt-get install -y "$@"; }
        remove() { apt-get purge -y openstentor; }
        ;;
    rpm)
        pattern='openstentor-[0-9]*.fc*.x86_64.rpm'
        add() { dnf -y install "$@"; }
        remove() { dnf -y remove openstentor; }
        ;;
    arch)
        pacman -Syu --noconfirm
        pattern='openstentor-[0-9]*x86_64.pkg.tar.zst'
        add() { pacman -U --noconfirm "$@"; }
        remove() { pacman -R --noconfirm openstentor; }
        ;;
    *) fail "unknown family $family" ;;
esac

try() {
    hash -r
    command -v openstentor > /dev/null || fail "openstentor is not installed"
    openstentor --version | tee /tmp/version
    openstentor --demo channels > /tmp/channels 2>&1 || { cat /tmp/channels; fail "--demo channels"; }
}

new_file=$(one "$new/$pattern")
[ -n "$new_file" ] || fail "no package $pattern in $new"
old_file=$(one "$old/$pattern")

if [ -n "$old_file" ]; then
    echo "== previous release: $old_file"
    add "$old_file"
    try
    echo "== upgrade to: $new_file"
    add "$new_file"
else
    echo "== no previous package: the upgrade is not tried"
    add "$new_file"
fi
try
grep -qF "$version" /tmp/version || fail "the version after the install is not $version"

echo "== remove"
remove
hash -r
if command -v openstentor > /dev/null; then
    fail "the command is still there after the removal"
fi
echo "upgrade trial passed ($family)"
