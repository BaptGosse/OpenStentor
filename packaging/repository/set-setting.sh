#!/usr/bin/env bash
# Changes the address or the key fingerprint everywhere at once.
# Usage: set-setting.sh REPOSITORY_BASE_URL https://example.org
#        set-setting.sh REPOSITORY_KEY_FINGERPRINT 0123456789ABCDEF0123456789ABCDEF01234567
#        set-setting.sh REPOSITORY_CONFIG_REVISION next      (the key was renewed, the address stays)
# It rewrites settings.env and every file of SETTINGS_FILES, and counts the change in
# REPOSITORY_CONFIG_REVISION, so that the next release carries a newer configuration package.
# Run it from anywhere inside the repository, then commit.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings

name=${1:?usage: set-setting.sh REPOSITORY_BASE_URL|REPOSITORY_KEY_FINGERPRINT VALUE}
new=${2:?usage: set-setting.sh REPOSITORY_BASE_URL|REPOSITORY_KEY_FINGERPRINT VALUE}
root=$(cd "$here/../.." && pwd)

case $name in
    REPOSITORY_BASE_URL)
        [[ $new =~ ^https?://[A-Za-z0-9.:-]+(/[A-Za-z0-9._~/-]*[A-Za-z0-9._~-])?$ ]] || die "not an address without a trailing slash: $new"
        old=$REPOSITORY_BASE_URL
        ;;
    REPOSITORY_KEY_FINGERPRINT)
        is_fingerprint "$new" || die "a fingerprint is 40 hexadecimal digits in capitals, without spaces"
        old=$REPOSITORY_KEY_FINGERPRINT
        ;;
    REPOSITORY_CONFIG_REVISION)
        [ "$new" = next ] || die "the only value is: next"
        sed -i "s|^REPOSITORY_CONFIG_REVISION=.*|REPOSITORY_CONFIG_REVISION=$((REPOSITORY_CONFIG_REVISION + 1))|" "$here/settings.env"
        note "REPOSITORY_CONFIG_REVISION is now $((REPOSITORY_CONFIG_REVISION + 1)): the next run builds a newer $RELEASE_PACKAGE_NAME"
        exit 0
        ;;
    *) die "only REPOSITORY_BASE_URL, REPOSITORY_KEY_FINGERPRINT and REPOSITORY_CONFIG_REVISION can be changed" ;;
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

if [ "$old" != NOT-SET-YET ]; then
    revision=$((REPOSITORY_CONFIG_REVISION + 1))
    sed -i "s|^REPOSITORY_CONFIG_REVISION=.*|REPOSITORY_CONFIG_REVISION=$revision|" "$here/settings.env"
    note "REPOSITORY_CONFIG_REVISION is now $revision: the next release carries a newer $RELEASE_PACKAGE_NAME"
fi
note "$name is now $new in settings.env and in: $SETTINGS_FILES"
