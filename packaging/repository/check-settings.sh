#!/usr/bin/env bash
# Checks that the files of SETTINGS_FILES show the address and the fingerprint of settings.env, and no other.
# Usage: check-settings.sh [--for-release]
# With --for-release, a fingerprint that is not set yet is an error.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings
root=$(cd "$here/../.." && pwd)

if [ "${1:-}" = --for-release ]; then
    is_fingerprint "$REPOSITORY_KEY_FINGERPRINT" || die "REPOSITORY_KEY_FINGERPRINT is not set: create the key first (docs/repositories.md)"
fi
host=${REPOSITORY_BASE_URL#*://}
host=${host%%/*}
status=0
for file in $SETTINGS_FILES; do
    path=$root/$file
    [ -f "$path" ] || { note "$file does not exist"; status=1; continue; }
    if ! grep -qF "$REPOSITORY_BASE_URL" "$path"; then
        note "$file does not show $REPOSITORY_BASE_URL"
        status=1
    fi
    if ! grep -qF "$REPOSITORY_KEY_FINGERPRINT" "$path"; then
        note "$file does not show the fingerprint $REPOSITORY_KEY_FINGERPRINT"
        status=1
    fi
    while IFS= read -r found; do
        other=${found#*://}
        other=${other%%/*}
        if [ "$other" != "$host" ]; then
            note "$file shows another address: $found"
            status=1
        fi
    done < <(grep -oE 'https?://[A-Za-z0-9.-]*openstentor[A-Za-z0-9.-]*[^ )`"'"'"'<>]*' "$path" || true)
done
[ "$status" = 0 ] || die "run set-setting.sh instead of editing the files by hand"
note "settings: every file shows $REPOSITORY_BASE_URL"
