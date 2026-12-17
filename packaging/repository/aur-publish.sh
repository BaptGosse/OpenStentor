#!/usr/bin/env bash
# Pushes the AUR packages (openstentor and openstentor-bin) prepared by `build.sh aur`.
# Usage: aur-publish.sh AUR_DIR     (AUR_DIR holds one folder per package, each with PKGBUILD and .SRCINFO)
# Environment: AUR_SSH_PRIVATE_KEY, the private key of the AUR account.
#
# A package that cannot be pushed never stops the other: both are tried, then the script fails with
# the list of those that were not pushed and the reason. Without the key nothing is pushed and the
# script fails too, so that a missing secret is seen.
# AUR_REMOTE_BASE replaces ssh://aur@aur.archlinux.org, for a rehearsal with local repositories: the
# host key is then not read.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings

dir=${1:?usage: aur-publish.sh AUR_DIR}
packages=("$PACKAGE_NAME" "$PACKAGE_NAME-bin")
for package in "${packages[@]}"; do
    [ -s "$dir/$package/PKGBUILD" ] && [ -s "$dir/$package/.SRCINFO" ] || die "$dir/$package needs a PKGBUILD and a .SRCINFO (made by build.sh aur)"
done
[ -n "${AUR_SSH_PRIVATE_KEY:-}" ] || die "AUR_SSH_PRIVATE_KEY is not set: nothing was pushed to the AUR (the files are in $dir). See docs/repositories.md, section 5"
need git ssh ssh-keygen ssh-keyscan

work=$(mktemp -d)
chmod 700 "$work"
(umask 077 && printf '%s\n' "$AUR_SSH_PRIVATE_KEY" >"$work/id_aur")

remote=${AUR_REMOTE_BASE:-ssh://aur@aur.archlinux.org}
if [ -z "${AUR_REMOTE_BASE:-}" ]; then
    scanned=$(ssh-keyscan -t ed25519 aur.archlinux.org 2>/dev/null)
    [ -n "$scanned" ] || die "cannot read the host key of aur.archlinux.org"
    printf '%s\n' "$scanned" >"$work/scanned"
    seen=$(ssh-keygen -lf "$work/scanned" | awk '{print $2}')
    [ "$seen" = "$AUR_HOST_KEY_SHA256" ] || die "the host key of the AUR is $seen, settings.env expects $AUR_HOST_KEY_SHA256: compare with the fingerprints on https://aur.archlinux.org before changing it"
    cp "$work/scanned" "$work/known_hosts"
else
    : >"$work/known_hosts"
fi

export GIT_SSH_COMMAND="ssh -i $work/id_aur -o IdentitiesOnly=yes -o BatchMode=yes -o ConnectTimeout=20 -o UserKnownHostsFile=$work/known_hosts -o StrictHostKeyChecking=yes"
export GIT_TERMINAL_PROMPT=0

failures=()

publish_one() {
    local package=$1 repo=$work/repo-$1 log=$work/log-$1 version
    if ! git -c init.defaultBranch=master clone --quiet "$remote/$package.git" "$repo" >"$log" 2>&1; then
        if grep -q -i "permission denied" "$log"; then
            failures+=("$package: the AUR refused the key. The account does not exist yet, or its public key is not in My Account, SSH Public Key (docs/repositories.md, section 5)")
        else
            failures+=("$package: cannot reach the AUR repository: $(tr "\n" " " <"$log")")
        fi
        return 0
    fi
    cp -a "$dir/$package/." "$repo/"
    version=$(sed -n 's/^\tpkgver = //p' "$repo/.SRCINFO" | head -n 1)
    git -C "$repo" add -A .
    if git -C "$repo" diff --cached --quiet; then
        note "$package: the AUR already has this version"
        return 0
    fi
    git -C "$repo" -c user.name=BaptGosse -c user.email=baptgosse@users.noreply.github.com -c commit.gpgsign=false commit --quiet -m "Update to $version"
    if git -C "$repo" push --quiet origin HEAD:master >"$log" 2>&1; then
        note "pushed $package $version to the AUR"
    else
        failures+=("$package: the push was refused: $(tr "\n" " " <"$log")")
    fi
}

for package in "${packages[@]}"; do
    publish_one "$package"
done

if [ ${#failures[@]} -gt 0 ]; then
    {
        echo "AUR: not everything was pushed. The release and the repositories are not affected."
        printf -- '- %s\n' "${failures[@]}"
    } | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}" >&2
    exit 1
fi
