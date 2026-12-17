#!/bin/sh
# Trial of the xbps package inside a Void container, as root.
# Usage: trial-xbps.sh VERSION REPO_DIR PREVIOUS_DIR
#   PREVIOUS_DIR holds the xbps package of the previous release, or nothing: the update is then not tried
#   REPO_DIR  the repository made by xbps-build.sh: the package, its index and its signature
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"

version=${1:?version}
repo=${2:?repository folder}
previous=${3:-}

export TRIAL_NOEXTRACT=/usr/lib/udev TRIAL_LIST="xbps-query -f openstentor"
xbps-install -Sy xbps >/dev/null 2>&1 || :
xbps-install -Syu >/dev/null 2>&1 || :
xbps-install -Sy bash util-linux xvfb-run xorg-server-xvfb xauth libX11 libxkbcommon-x11 libXcursor libXi libXrandr dejavu-fonts-ttf desktop-file-utils findutils >/dev/null
if [ -n "$previous" ] && ls "$previous"/openstentor-*.xbps >/dev/null 2>&1; then
    step "install the previous version, then update to this one"
    xbps-rindex -a "$previous"/openstentor-*.xbps
    xbps-install -y -R "$previous" openstentor
    openstentor --version
    xbps-install -y -u -R "$repo" openstentor
    [ "$(xbps-query -l | grep -c ' openstentor-')" -eq 1 ] || fail "two versions are installed"
else
    step "no previous version of the xbps package exists: the update was not tried"
    xbps-install -y -R "$repo" openstentor
fi
installed "$version"
step "the runit service"
[ -x /etc/sv/openstentor-guard/run ] || fail "the service is missing"
[ -x /usr/libexec/openstentor/openstentor-guard-supervisor ] || fail "the supervisor of the guards is missing"
[ ! -e /usr/lib/systemd/system/openstentor-guard@.service ] || fail "a systemd unit was installed on a system without systemd"
pages
step "remove"
xbps-remove -y openstentor
removed
