#!/usr/bin/env bash
# Rehearsal of the move from the repository of the 0.2.0 to the shared one, with a throwaway key and containers.
#
# Usage: rehearse.sh WORKDIR PACKAGES LINUX_PACKAGES [SYSTEMS]
#   WORKDIR         empty folder, where everything is written (keyring, trees, logs)
#   PACKAGES        folder with the rpm, deb, pkg.tar.zst and linux tar.gz files of the release v0.2.0
#   LINUX_PACKAGES  a checkout of BaptGosse/linux-packages
#   SYSTEMS         clients to try, among rpm deb arch (default: all three)
#
# It builds the former repository with the scripts of the tag v0.2.0 (http://127.0.0.1:8081), the shared one with
# the scripts of LINUX_PACKAGES (http://127.0.0.1:8082), then the former one again with the scripts of this folder.
# Each client installs with the commands of the 0.2.0, updates, and must then use the shared repository alone; it
# goes on when the former address stops. Then it follows the old commands again after the move, and the new ones
# while it still has the former repository: it must end in the same state. Needs podman, python3, curl, gpg and the tag v0.2.0. One container at a time, with --rm.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"

[ $# -ge 3 ] || die "usage: rehearse.sh WORKDIR PACKAGES LINUX_PACKAGES [SYSTEMS]"
work=$(cd "$1" && pwd)
packages=$(cd "$2" && pwd)
shared=$(cd "$3" && pwd)
systems=${4:-rpm deb arch}
repo=$(cd "$here/../.." && pwd)
[ -z "$(ls -A "$work")" ] || die "$work must be empty"
[ -x "$shared/scripts/build.sh" ] || die "$shared is not a checkout of linux-packages"
need podman python3 curl gpg

former=http://127.0.0.1:8081
new=http://127.0.0.1:8082
export SHARED_BASE_URL=$new
image_rpm=registry.fedoraproject.org/fedora:44
image_deb=docker.io/library/debian:stable-slim
image_arch=docker.io/library/archlinux:base-devel
mkdir -p "$work"/{log,gnupg,v0.2.0,none,cache/dnf,former-1,former-2,shared-1,shared-2,shared-packages/openstentor/{rpm,deb,arch},former-packages}
chmod 700 "$work/gnupg"
git -C "$repo" archive v0.2.0 packaging | tar -x -C "$work/v0.2.0"

pids=()
cleanup() {
    local pid
    for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
}
trap cleanup EXIT

make_key() {
    local passphrase=rehearsal-only
    export GNUPGHOME=$work/gnupg
    gpg --batch --pinentry-mode loopback --passphrase "$passphrase" --quick-generate-key "OpenStentor rehearsal key" rsa3072 cert 1y 2>/dev/null
    REPOSITORY_KEY_FINGERPRINT=$(gpg --batch --list-keys --with-colons | awk -F: '$1=="fpr"{print $10; exit}')
    gpg --batch --pinentry-mode loopback --passphrase "$passphrase" --quick-add-key "$REPOSITORY_KEY_FINGERPRINT" rsa3072 sign 1y 2>/dev/null
    REPOSITORY_SIGNING_KEY=$(gpg --batch --pinentry-mode loopback --passphrase "$passphrase" --armor --export-secret-subkeys "$REPOSITORY_KEY_FINGERPRINT" 2>/dev/null)
    REPOSITORY_SIGNING_PASSPHRASE=$passphrase
    export REPOSITORY_SIGNING_KEY REPOSITORY_SIGNING_PASSPHRASE REPOSITORY_KEY_FINGERPRINT
    gpgconf --kill gpg-agent
    unset GNUPGHOME
}

# in_container SYSTEM LOG SCRIPT ADDRESS REVISION COMMAND...
in_container() {
    local system=$1 log=$work/log/$2.log script=$3 address=$4 revision=$5 image tools
    shift 5
    case $system in
        rpm)
            image=$image_rpm
            tools='dnf -y -q --setopt=keepcache=1 install createrepo_c rpm-build rpm-sign gnupg2 findutils diffutils >/dev/null 2>&1'
            ;;
        deb)
            image=$image_deb
            tools='apt-get update -qq >/dev/null && apt-get install -y -qq --no-install-recommends apt-utils gnupg gpgv xz-utils >/dev/null 2>&1'
            ;;
        arch)
            image=$image_arch
            tools='pacman -Sy --noconfirm --needed base-devel zstd gnupg util-linux >/dev/null 2>&1'
            ;;
    esac
    podman run --rm --network=host --security-opt label=disable -v "$work:/work" -v "$packages:/packages:ro" \
        -v "$repo:/repo:ro" -v "$shared:/shared:ro" -v "$work/cache/dnf:/var/cache/libdnf5" \
        -e REPOSITORY_SIGNING_KEY -e REPOSITORY_SIGNING_PASSPHRASE -e REPOSITORY_KEY_FINGERPRINT \
        -e "REPOSITORY_BASE_URL=$address" -e "REPOSITORY_CONFIG_REVISION=$revision" -e "FORMER_REPOSITORIES=openstentor=$former" \
        -e ARCH_GUARD_HOOK=/repo/packaging/linux/arch/90-openstentor-guard.hook \
        "$image" bash -euo pipefail -c "$tools; \"\$@\"" _ "$script" "$@" >"$log" 2>&1 || die "see $log"
}

# build_tree TREE SCRIPT ADDRESS REVISION PACKAGES PREVIOUS
build_tree() {
    local system
    note "== $1"
    for system in rpm deb arch; do
        in_container "$system" "$1-$system" "$2" "$3" "$4" "$system" --packages "$5" --previous "/work/$6" --out "/work/$1"
    done
    in_container rpm "$1-check" "$2" "$3" "$4" check --packages "$5" --previous "/work/$6" --out "/work/$1"
}

serve() {
    python3 -m http.server "$2" --bind 127.0.0.1 --directory "$1" >>"$work/log/http-$2.log" 2>&1 &
    pids+=($!)
    SERVER_PID=$!
    sleep 1
}

exec 3>&2
# Runs a command in the client. Its output goes to the log of the client; a failure stops the rehearsal.
client() {
    printf '\n$ %s\n' "$1"
    if ! podman exec "$CLIENT" bash -euo pipefail -c "$1"; then
        podman stop -t 1 "$CLIENT" >/dev/null 2>&1 || true
        printf 'error: %s failed on: %s\n' "$CLIENT" "$1" >&3
        exit 1
    fi
}

old_rpm="dnf config-manager addrepo --from-repofile=$former/rpm/openstentor.repo && dnf -y install openstentor"
old_deb="curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg $former/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources $former/deb/openstentor.sources && apt-get update && apt-get install -y openstentor"
new_rpm="dnf config-manager addrepo --overwrite --from-repofile=$new/rpm/baptgosse.repo && dnf -y install baptgosse-release openstentor"
new_deb="curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg $new/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources $new/deb/baptgosse.sources && apt-get update && apt-get install -y baptgosse-release openstentor"
only_rpm="ls /etc/yum.repos.d | grep -E '(openstentor|baptgosse).*\.repo\$' | tee /tmp/repos && [ \"\$(cat /tmp/repos)\" = baptgosse.repo ] && grep -x 'baseurl=$new/rpm/\$basearch' /etc/yum.repos.d/baptgosse.repo"
only_deb="ls /etc/apt/sources.list.d | grep -E '(openstentor|baptgosse).*\.sources\$' | tee /tmp/repos && [ \"\$(cat /tmp/repos)\" = baptgosse.sources ] && grep -x 'URIs: $new/deb' /etc/apt/sources.list.d/baptgosse.sources"
quiet_apt="apt-get update 2>&1 | tee /tmp/update && ! grep -E '^(W|E|N|Err)' /tmp/update"

try_system() {
    local system=$1 image server old_arch
    CLIENT=openstentor-move-$1
    case $system in rpm) image=$image_rpm ;; deb) image=$image_deb ;; arch) image=$image_arch ;; esac
    note "== client $system"
    ln -sfn "$work/former-1" "$work/live-former"
    ln -sfn "$work/shared-1" "$work/live-shared"
    serve "$work/live-former" 8081
    server=$SERVER_PID
    podman run -d --rm --name "$CLIENT" --network=host --security-opt label=disable "$image" sleep 3600 >/dev/null
    {
        case $system in
            rpm)
                client "$old_rpm && rpm -q openstentor openstentor-release-1 && grep '^baseurl=$former/' /etc/yum.repos.d/openstentor.repo"
                ln -sfn "$work/former-2" "$work/live-former"
                client "dnf -y --refresh upgrade && rpm -q baptgosse-release-2 && ! rpm -q openstentor-release && $only_rpm"
                client "dnf --refresh upgrade </dev/null"
                ln -sfn "$work/shared-2" "$work/live-shared"
                client "dnf -y --refresh upgrade && rpm -q baptgosse-release-3"
                kill "$server"
                client "dnf -y --refresh upgrade && dnf -y reinstall openstentor && $only_rpm"
                client "dnf -y --setopt=clean_requirements_on_remove=False remove openstentor baptgosse-release && ! ls /etc/yum.repos.d | grep -E '(openstentor|baptgosse).*\.repo\$'"
                ln -sfn "$work/shared-1" "$work/live-shared"
                serve "$work/live-former" 8081
                server=$SERVER_PID
                client "$old_rpm && rpm -q openstentor && $only_rpm"
                client "dnf -y remove --setopt=clean_requirements_on_remove=False baptgosse-release && dnf config-manager addrepo --from-repofile=$former/rpm/openstentor.repo && dnf -y --refresh upgrade && dnf -q list --available baptgosse-release"
                ln -sfn "$work/former-1" "$work/live-former"
                client "dnf -y --refresh install openstentor-release-1 && rpm -q openstentor-release && $new_rpm && $only_rpm && dnf -y --refresh upgrade"
                ;;
            deb)
                client "apt-get update -qq && apt-get install -y -qq curl ca-certificates >/dev/null 2>&1"
                client "$old_deb && dpkg -s openstentor-release | grep -x 'Version: 1' && grep -x 'URIs: $former/deb' /etc/apt/sources.list.d/openstentor.sources"
                ln -sfn "$work/former-2" "$work/live-former"
                client "$quiet_apt && apt-get upgrade -y && dpkg -s openstentor-release | grep -x 'Version: 2' && $only_deb && $quiet_apt"
                ln -sfn "$work/shared-2" "$work/live-shared"
                client "$quiet_apt && apt-get upgrade -y && dpkg -s openstentor-release | grep -x 'Version: 3'"
                kill "$server"
                client "$quiet_apt && apt-get install -y --reinstall openstentor && $only_deb"
                client "apt-get install -y baptgosse-release && ! dpkg -s openstentor-release 2>/dev/null | grep '^Status: install ok' && apt-get purge -y openstentor-release && $only_deb && $quiet_apt"
                client "apt-get purge -y openstentor baptgosse-release && ! ls /etc/apt/sources.list.d | grep -E '(openstentor|baptgosse).*\.sources\$'"
                ln -sfn "$work/shared-1" "$work/live-shared"
                serve "$work/live-former" 8081
                server=$SERVER_PID
                client "$old_deb && dpkg -s openstentor-release | grep -x 'Version: 2' && $only_deb && $quiet_apt"
                client "apt-get purge -y openstentor openstentor-release"
                ln -sfn "$work/former-1" "$work/live-former"
                client "$old_deb && dpkg -s openstentor-release | grep -x 'Version: 1' && $new_deb && $only_deb && $quiet_apt && apt-get upgrade -y"
                ;;
            arch)
                old_arch="curl -fsSL $former/arch/openstentor.asc | pacman-key --add - && pacman-key --lsign-key $REPOSITORY_KEY_FINGERPRINT && pacman -U --noconfirm $former/arch/openstentor-release.pkg.tar.zst && printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' >>/etc/pacman.conf && pacman -Syu --noconfirm openstentor"
                client "pacman-key --init >/dev/null 2>&1 && pacman-key --populate archlinux >/dev/null 2>&1 && cp /etc/pacman.conf /root/pacman.conf"
                client "$old_arch && pacman -Q openstentor-release | grep -x 'openstentor-release 1-1'"
                ln -sfn "$work/former-2" "$work/live-former"
                client "pacman -Syu --noconfirm && pacman -Q openstentor-release | grep -x 'openstentor-release 2-1' && grep -x 'Server = $new/arch/\$arch' /etc/pacman.d/openstentor-mirrorlist"
                ln -sfn "$work/shared-2" "$work/live-shared"
                client "pacman -Syu --noconfirm && pacman -Q openstentor-release | grep -x 'openstentor-release 3-1'"
                kill "$server"
                client "pacman -Syu --noconfirm && rm -f /var/cache/pacman/pkg/openstentor-0.2.0-1-x86_64.pkg.tar.zst && pacman -S --noconfirm openstentor"
                client "pacman -U --noconfirm $new/arch/baptgosse-release.pkg.tar.zst && printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' >>/etc/pacman.conf && pacman -Syu --noconfirm openstentor"
                client "pacman -Rn --noconfirm openstentor openstentor-release baptgosse-release && cp /root/pacman.conf /etc/pacman.conf && pacman -Sy --noconfirm"
                ln -sfn "$work/shared-1" "$work/live-shared"
                serve "$work/live-former" 8081
                server=$SERVER_PID
                client "$old_arch && pacman -Q openstentor-release | grep -x 'openstentor-release 2-1' && grep -x 'Server = $new/arch/\$arch' /etc/pacman.d/openstentor-mirrorlist"
                ;;
        esac
    } >"$work/log/client-$system.log" 2>&1
    podman stop -t 1 "$CLIENT" >/dev/null 2>&1
    kill "$server" 2>/dev/null || true
    note "   done, see $work/log/client-$system.log"
}

make_key
note "rehearsal key $REPOSITORY_KEY_FINGERPRINT"
cp "$packages"/*.rpm "$work/shared-packages/openstentor/rpm/"
cp "$packages"/*.deb "$work/shared-packages/openstentor/deb/"
cp "$packages"/*.pkg.tar.zst "$work/shared-packages/openstentor/arch/"
: >"$work/shared-packages/accepted.tsv"
cp "$packages"/*.rpm "$packages"/*.deb "$packages"/*.pkg.tar.zst "$work/former-packages/"

build_tree former-1 /work/v0.2.0/packaging/repository/build.sh "$former" 1 /packages none
build_tree shared-1 /shared/scripts/build.sh "$new" 2 /work/shared-packages none
build_tree shared-2 /shared/scripts/build.sh "$new" 3 /work/shared-packages shared-1
ln -sfn "$work/shared-1" "$work/live-shared"
serve "$work/live-shared" 8082
"$here/shared-release.sh" "$work/former-packages"
build_tree former-2 /repo/packaging/repository/build.sh "$former" 0 /work/former-packages former-1
for system in $systems; do try_system "$system"; done
note "rehearsal finished: logs in $work/log"
