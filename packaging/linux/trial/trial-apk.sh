#!/bin/sh
# Trial of the apk packages inside an Alpine container, as root.
# Usage: trial-apk.sh VERSION PACKAGE_DIR KEY PREVIOUS_DIR
#   PACKAGE_DIR  holds openstentor-*.apk and openstentor-openrc-*.apk for this processor
#   KEY          the public key that signed them: the packages are installed WITHOUT --allow-untrusted
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"

version=${1:?version}
packages=${2:?package folder}
key=${3:?public key}
previous=${4:-}
arch=$(uname -m)

apk add --no-cache bash coreutils findutils grep xvfb xvfb-run xauth libx11 libxkbcommon-x11 libxcursor libxi libxrandr font-dejavu desktop-file-utils openrc >/dev/null

main=$(ls "$packages"/openstentor-[0-9]*."$arch".apk)
openrc=$(ls "$packages"/openstentor-openrc-[0-9]*."$arch".apk)
if [ -n "$previous" ] && old=$(ls "$previous"/openstentor-[0-9]*."$arch".apk 2>/dev/null); then
    step "install the previous version, then update to this one"
    apk add --allow-untrusted "$old"
    openstentor --version
    # Each build signs with a key of its own under the same name: with this one in place, apk calls the previous package bad.
    cp "$key" /etc/apk/keys/
    apk add --upgrade "$main" "$openrc"
    [ "$(apk info -e openstentor | wc -l)" -eq 1 ] || fail "two versions are installed"
else
    step "no previous version of the apk exists: the update was not tried"
    cp "$key" /etc/apk/keys/
    apk add "$main" "$openrc"
fi
installed "$version"
step "the OpenRC service"
[ -x /etc/init.d/openstentor-guard ] || fail "the init script is missing"
[ -x /usr/libexec/openstentor/openstentor-guard-supervisor ] || fail "the supervisor of the guards is missing"
rc-service --list | grep -q openstentor-guard || fail "OpenRC does not see the service"
[ ! -e /usr/lib/systemd/system/openstentor-guard@.service ] || fail "a systemd unit was installed on a system without systemd"
apk verify "$main" "$openrc" || fail "apk verify: a signature is not trusted"
pages
step "remove"
apk del openstentor-openrc openstentor
removed
