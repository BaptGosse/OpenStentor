#!/bin/sh
# Trial of the Slackware package inside a Slackware container, as root.
# Usage: trial-slackware.sh VERSION PACKAGE_DIR PREVIOUS_DIR
# The image holds the base system only: when the libraries of a desktop are missing, the program is not run and the
# trial says so; the package is installed, upgraded and removed all the same.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
export TRIAL_RUN=optional TRIAL_FFMPEG=optional TRIAL_NO_TOOLS=yes

version=${1:?version}
packages=${2:?package folder}
previous=${3:-}
pkgversion=$(printf '%s' "$version" | tr '-' '_')

new=$(ls "$packages"/openstentor-"$pkgversion"-*.txz)
if [ -n "$previous" ] && old=$(ls "$previous"/openstentor-*.txz 2>/dev/null); then
    step "install the previous version, then upgrade to this one"
    installpkg "$old"
    upgradepkg "$new"
else
    step "no previous version of the package exists: the upgrade was not tried"
    installpkg "$new"
fi
[ "$(ls /var/log/packages | grep -c '^openstentor-')" -eq 1 ] || fail "two versions are installed"
installed "$version"
[ -x /etc/rc.d/rc.openstentor-guard ] || fail "the rc script of the guard is missing"
[ -x /usr/libexec/openstentor/openstentor-guard-supervisor ] || fail "the supervisor of the guards is missing"
pages
step "remove"
removepkg openstentor
removed
