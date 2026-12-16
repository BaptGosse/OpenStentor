#!/usr/bin/env bash
# Functions shared by the scripts of packaging/repository. Source it, do not run it.

REPOSITORY_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
TAB=$'\t'

die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

note() {
    printf '%s\n' "$*" >&2
}

need() {
    local tool
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed (see the header of build.sh for the tools of each step)"
    done
}

load_settings() {
    local line key value
    while IFS= read -r line || [ -n "$line" ]; do
        case $line in '' | '#'*) continue ;; esac
        key=${line%%=*}
        value=${line#*=}
        [[ $key =~ ^[A-Z_0-9]+$ ]] || die "settings.env: bad line: $line"
        value=${value#\"}
        value=${value%\"}
        if [ -z "${!key+x}" ]; then
            printf -v "$key" '%s' "$value"
        fi
        export "${key?}"
    done <"$REPOSITORY_DIR/settings.env"
}

is_fingerprint() {
    [[ ${1:-} =~ ^[0-9A-F]{40}$ ]]
}

escape_sed() {
    printf '%s' "$1" | sed 's/[][\.*^$|/&]/\\&/g'
}

setup_gpg() {
    need gpg
    [ -n "${REPOSITORY_SIGNING_KEY:-}" ] || die "REPOSITORY_SIGNING_KEY is empty: give the armored private key in the environment"
    if [ -z "${GNUPGHOME:-}" ]; then
        GNUPGHOME=$(mktemp -d)
        note "GNUPGHOME was not set: the key is imported into $GNUPGHOME, which stays after the run"
    fi
    export GNUPGHOME
    chmod 700 "$GNUPGHOME"
    GPG_OPTS=(--batch --yes --no-tty)
    PASSFILE=
    if [ -n "${REPOSITORY_SIGNING_PASSPHRASE:-}" ]; then
        PASSFILE=$GNUPGHOME/passphrase
        (umask 077 && printf '%s' "$REPOSITORY_SIGNING_PASSPHRASE" >"$PASSFILE")
        GPG_OPTS+=(--pinentry-mode loopback --passphrase-file "$PASSFILE")
    fi
    printf '%s\n' "$REPOSITORY_SIGNING_KEY" | gpg "${GPG_OPTS[@]}" --import 2>/dev/null || die "the signing key cannot be imported"
    local secrets
    secrets=$(gpg --batch --list-secret-keys --with-colons | awk -F: '$1=="sec"||$1=="sec#"{n++} END{print n+0}')
    [ "$secrets" = 1 ] || die "the keyring holds $secrets secret keys, exactly one is expected: use an empty GNUPGHOME"
    KEY_FPR=$(gpg --batch --list-secret-keys --with-colons | awk -F: '$1=="fpr"{print $10; exit}')
    is_fingerprint "$KEY_FPR" || die "cannot read the fingerprint of the signing key"
    if is_fingerprint "${REPOSITORY_KEY_FINGERPRINT:-}" && [ "$KEY_FPR" != "$REPOSITORY_KEY_FINGERPRINT" ]; then
        die "the signing key is $KEY_FPR but settings.env expects $REPOSITORY_KEY_FINGERPRINT"
    fi
    if ! gpg --batch --list-secret-keys --with-colons "$KEY_FPR" | awk -F: '$1=="ssb"&&$12~/s/{ok=1} $1=="sec"&&$12~/s/{ok=1} END{exit !ok}'; then
        die "the key has no signing key with its private part"
    fi
    trap 'gpgconf --kill gpg-agent >/dev/null 2>&1 || true' EXIT
}

sign_detached() {
    local file=$1 out=$2 armor=${3:-}
    local -a opts=("${GPG_OPTS[@]}" --local-user "$KEY_FPR" --detach-sign --output "$out")
    [ -z "$armor" ] || opts+=(--armor)
    gpg "${opts[@]}" "$file" || die "cannot sign $file"
}

export_public_key() {
    local dir=$1
    gpg --batch --export --armor "$KEY_FPR" >"$dir/$REPOSITORY_ID.asc"
    gpg --batch --export "$KEY_FPR" >"$dir/$REPOSITORY_ID.gpg"
    [ -s "$dir/$REPOSITORY_ID.asc" ] || die "cannot export the public key"
}

# Reads "name TAB arch TAB version TAB path TAB priority" lines, prints "arch TAB path" for the
# KEEP_VERSIONS highest versions of each name and architecture. For one version, the highest priority wins.
keep_newest() {
    sort -t "$TAB" -k1,1 -k2,2 -k3,3Vr -k5,5nr | awk -F '\t' -v keep="${KEEP_VERSIONS:-2}" '
        { key = $1 "\t" $2
          if (key != lastkey) { count = 0; lastkey = key; lastversion = "" }
          if ($3 == lastversion) next
          lastversion = $3; count++
          if (count <= keep) print $2 "\t" $4 }'
}

# Same selection, but only the highest version of each name and architecture.
keep_latest() {
    KEEP_VERSIONS=1 keep_newest
}

check_size() {
    local tree=$1 extra=${2:-} used=0 other=0 limit
    limit=$((MAX_REPOSITORY_MB * 1024 * 1024))
    local part
    for part in rpm deb arch; do
        if [ -d "$tree/$part" ]; then
            used=$((used + $(du -sb "$tree/$part" | cut -f1)))
        fi
    done
    if [ -n "$extra" ] && [ -d "$extra" ]; then
        other=$(du -sb "$extra" | cut -f1)
    fi
    note "size: repositories $((used / 1048576)) MB, limit $MAX_REPOSITORY_MB MB; the rest of the site $((other / 1048576)) MB"
    [ "$used" -le "$limit" ] || die "the repositories take $((used / 1048576)) MB, more than the $MAX_REPOSITORY_MB MB allowed (GitHub Pages stops at 1 GB)"
    [ $((used + other)) -le $((1000 * 1024 * 1024)) ] || die "the site and the repositories together take $(((used + other) / 1048576)) MB, GitHub Pages stops at 1 GB"
}
