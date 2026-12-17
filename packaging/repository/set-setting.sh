#!/usr/bin/env bash
# Changes the address of the shared repository or the key fingerprint everywhere at once.
# Usage: set-setting.sh SHARED_BASE_URL https://example.org
#        set-setting.sh REPOSITORY_KEY_FINGERPRINT 0123456789ABCDEF0123456789ABCDEF01234567
# It rewrites settings.env and every file of SETTINGS_FILES. The address itself is decided in
# BaptGosse/linux-packages: change it there first.
# Run it from anywhere inside the repository, then commit.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings

name=${1:?usage: set-setting.sh SHARED_BASE_URL|REPOSITORY_KEY_FINGERPRINT VALUE}
new=${2:?usage: set-setting.sh SHARED_BASE_URL|REPOSITORY_KEY_FINGERPRINT VALUE}
root=$(cd "$here/../.." && pwd)

case $name in
    SHARED_BASE_URL)
        [[ $new =~ ^https?://[A-Za-z0-9.:-]+(/[A-Za-z0-9._~/-]*[A-Za-z0-9._~-])?$ ]] || die "not an address without a trailing slash: $new"
        old=$SHARED_BASE_URL
        ;;
    REPOSITORY_KEY_FINGERPRINT)
        is_fingerprint "$new" || die "a fingerprint is 40 hexadecimal digits in capitals, without spaces"
        old=$REPOSITORY_KEY_FINGERPRINT
        ;;
    *) die "only SHARED_BASE_URL and REPOSITORY_KEY_FINGERPRINT can be changed" ;;
esac
[ "$old" != "$new" ] || die "$name is already $new"
[ -n "$old" ] || die "the current value is empty"

pattern=$(escape_sed "$old")
replacement=$(escape_sed "$new")
for file in settings.env $SETTINGS_FILES; do
    if [ "$file" = settings.env ]; then path=$here/settings.env; else path=$root/$file; fi
    [ -f "$path" ] || die "$file is listed in SETTINGS_FILES and does not exist"
    sed -i "s|$pattern|$replacement|g" "$path"
done
note "$name is now $new in settings.env and in: $SETTINGS_FILES"
