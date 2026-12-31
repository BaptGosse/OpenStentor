#!/usr/bin/env bash
# Takes from the shared repository the packages that move a computer to it, for the former repository to give.
# Usage: shared-release.sh DIR     (DIR/release/ receives baptgosse-release for rpm, openstentor-release for deb and Arch)
#
# It refuses to go on unless the shared repository answers at its final address, serves OpenStentor for every
# required processor, and signed these packages with the key of settings.env: a computer that was moved to an
# address that does not serve yet would get no update. Needs curl and gpg, no secret.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings
need curl gpg

dir=${1:?usage: shared-release.sh DIR}/release
mkdir -p "$dir"
[ -z "$(ls -A "$dir")" ] || die "$dir must be empty"
work=$(mktemp -d)
mkdir -m 700 "$work/gnupg"

get() {
    curl -fsSL --retry 3 -o "$2" "$SHARED_BASE_URL/$1" || die "$SHARED_BASE_URL/$1 does not answer: publish the shared repository first (docs/repositories.md)"
}

get "rpm/$SHARED_RELEASE_PACKAGE_NAME.txt" "$work/description"
address=$(sed -n 's/^address //p' "$work/description")
revision=$(sed -n 's/^revision //p' "$work/description")
[ "$address" = "$SHARED_BASE_URL" ] || die "the shared repository gives the address $address, settings.env expects $SHARED_BASE_URL"
[[ $revision =~ ^[0-9]+$ ]] || die "$SHARED_RELEASE_PACKAGE_NAME has no revision"

for arch in $REQUIRED_RPM_ARCHES; do get "rpm/$arch/repodata/repomd.xml" "$work/repomd-$arch"; done
for arch in $REQUIRED_DEB_ARCHES; do
    get "deb/dists/stable/main/binary-$arch/Packages" "$work/Packages"
    grep -qx "Package: $PACKAGE_NAME" "$work/Packages" || die "the shared repository does not serve $PACKAGE_NAME for $arch yet"
done
for arch in $REQUIRED_ARCH_ARCHES; do get "arch/$arch/$REPOSITORY_ID.db" "$work/db-$arch"; done

get "rpm/$SHARED_REPOSITORY_ID.asc" "$work/key.asc"
fingerprint=$(gpg --homedir "$work/gnupg" --batch --show-keys --with-colons "$work/key.asc" | awk -F: '$1=="fpr"{print $10; exit}')
[ "$fingerprint" = "$REPOSITORY_KEY_FINGERPRINT" ] || die "the shared repository is signed with ${fingerprint:-no key}, settings.env expects $REPOSITORY_KEY_FINGERPRINT"
gpg --homedir "$work/gnupg" --batch --import "$work/key.asc" 2>/dev/null

take() {
    local from=$1 signature=$2 to=$3
    get "$from" "$work/package"
    get "$from$signature" "$work/signature"
    gpg --homedir "$work/gnupg" --batch --status-fd 1 --verify "$work/signature" "$work/package" 2>/dev/null | grep -q '^\[GNUPG:\] VALIDSIG' \
        || die "$SHARED_BASE_URL/$from is not signed by $REPOSITORY_KEY_FINGERPRINT"
    cp "$work/package" "$dir/$to"
}

take "rpm/$SHARED_RELEASE_PACKAGE_NAME.rpm" .asc "$SHARED_RELEASE_PACKAGE_NAME-$revision-1.noarch.rpm"
take "deb/$RELEASE_PACKAGE_NAME.deb" .asc "${RELEASE_PACKAGE_NAME}_${revision}_all.deb"
take "arch/$RELEASE_PACKAGE_NAME.pkg.tar.zst" .sig "$RELEASE_PACKAGE_NAME-$revision-1-any.pkg.tar.zst"
note "shared repository: revision $revision of the release packages, signed by $REPOSITORY_KEY_FINGERPRINT"
