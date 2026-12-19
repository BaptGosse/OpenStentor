#!/usr/bin/env bash
# Checks that the files of SETTINGS_FILES show the address of the shared repository and the fingerprint of
# settings.env, and that none of them sends a newcomer to the former repository.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings
root=$(cd "$here/../.." && pwd)

is_fingerprint "$REPOSITORY_KEY_FINGERPRINT" || die "REPOSITORY_KEY_FINGERPRINT must be 40 hexadecimal digits in capitals"
status=0
for file in $SETTINGS_FILES; do
    path=$root/$file
    [ -f "$path" ] || { note "$file does not exist"; status=1; continue; }
    if ! grep -qF "$SHARED_BASE_URL" "$path"; then
        note "$file does not show $SHARED_BASE_URL"
        status=1
    fi
    if ! grep -qF "$REPOSITORY_KEY_FINGERPRINT" "$path"; then
        note "$file does not show the fingerprint $REPOSITORY_KEY_FINGERPRINT"
        status=1
    fi
    case " $FORMER_ADDRESS_FILES " in *" $file "*) continue ;; esac
    if grep -nF -e "$REPOSITORY_BASE_URL/rpm/" -e "$REPOSITORY_BASE_URL/deb/" -e "$REPOSITORY_BASE_URL/arch/" "$path" >&2; then
        note "$file gives the address of the former repository"
        status=1
    fi
done
[ "$status" = 0 ] || die "run set-setting.sh instead of editing the files by hand"
note "settings: every file shows $SHARED_BASE_URL"
