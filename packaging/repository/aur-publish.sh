#!/usr/bin/env bash
# Pushes PKGBUILD and .SRCINFO of the -bin package to the AUR.
# Usage: aur-publish.sh AUR_DIR     (AUR_DIR holds PKGBUILD and .SRCINFO, made by build.sh arch)
# Environment: AUR_SSH_PRIVATE_KEY, the private key of the AUR account. Without it, nothing is pushed
# and the script succeeds, so that the workflow works before the account exists.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings

dir=${1:?usage: aur-publish.sh AUR_DIR}
[ -s "$dir/PKGBUILD" ] && [ -s "$dir/.SRCINFO" ] || die "$dir needs a PKGBUILD and a .SRCINFO"
if [ -z "${AUR_SSH_PRIVATE_KEY:-}" ]; then
    note "AUR_SSH_PRIVATE_KEY is not set: the AUR package is not pushed. Files are in $dir."
    exit 0
fi
need git ssh ssh-keygen ssh-keyscan

work=$(mktemp -d)
chmod 700 "$work"
(umask 077 && printf '%s\n' "$AUR_SSH_PRIVATE_KEY" >"$work/id_aur")

scanned=$(ssh-keyscan -t ed25519 aur.archlinux.org 2>/dev/null)
[ -n "$scanned" ] || die "cannot read the host key of aur.archlinux.org"
printf '%s\n' "$scanned" >"$work/scanned"
seen=$(ssh-keygen -lf "$work/scanned" | awk '{print $2}')
[ "$seen" = "$AUR_HOST_KEY_SHA256" ] || die "the host key of the AUR is $seen, settings.env expects $AUR_HOST_KEY_SHA256: check the fingerprint on the AUR wiki before changing it"
cp "$work/scanned" "$work/known_hosts"

export GIT_SSH_COMMAND="ssh -i $work/id_aur -o IdentitiesOnly=yes -o UserKnownHostsFile=$work/known_hosts -o StrictHostKeyChecking=yes"
package=$PACKAGE_NAME-bin
git clone "ssh://aur@aur.archlinux.org/$package.git" "$work/repo"
cp "$dir/PKGBUILD" "$work/repo/PKGBUILD"
cp "$dir/.SRCINFO" "$work/repo/.SRCINFO"
cd "$work/repo"
version=$(sed -n 's/^\tpkgver = //p' .SRCINFO | head -n 1)
git add PKGBUILD .SRCINFO
if git diff --cached --quiet; then
    note "the AUR already has this version"
    exit 0
fi
git -c user.name=BaptGosse -c user.email=baptgosse@users.noreply.github.com -c commit.gpgsign=false commit -m "Update to $version"
git push origin HEAD:master
note "pushed $package $version to the AUR"
