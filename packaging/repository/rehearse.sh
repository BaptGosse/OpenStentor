#!/usr/bin/env bash
# Full rehearsal of the repositories on this computer, with a throwaway key and containers.
#
# Usage: rehearse.sh WORKDIR PACKAGES GUARD_HOOK [SYSTEMS]
#   WORKDIR     empty folder, where everything is written (keyring, trees, logs)
#   PACKAGES    folder with the rpm, deb and linux tar.gz files of ONE release, as the Builds workflow makes them
#   GUARD_HOOK  the pacman hook of the freeze guard (packaging/linux/arch/90-openstentor-guard.hook)
#   SYSTEMS     among rpm deb arch (default: all three)
#
# It builds a first tree whose address is http://127.0.0.1:8081, serves it, installs from it in a
# container of each system, then publishes an update whose repository configuration points to
# http://127.0.0.1:8082, updates the container, and checks that it now uses the new address.
# Needs podman and python3. Nothing outside WORKDIR is changed; the containers are started with --rm.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"

[ $# -ge 3 ] || die "usage: rehearse.sh WORKDIR PACKAGES GUARD_HOOK [SYSTEMS]"
work=$(cd "$1" && pwd)
packages=$(cd "$2" && pwd)
hook=$(cd "$(dirname "$3")" && pwd)/$(basename "$3")
systems=${4:-rpm deb arch}
repo=$(cd "$here/../.." && pwd)

[ -z "$(ls -A "$work")" ] || die "$work must be empty"
need podman python3 gpg

load_settings
address_a=http://127.0.0.1:8081
address_b=http://127.0.0.1:8082
image_rpm=registry.fedoraproject.org/fedora:44
image_deb=docker.io/library/debian:stable-slim
image_arch=docker.io/library/archlinux:base-devel
mkdir -p "$work/log" "$work/gnupg"
chmod 700 "$work/gnupg"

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
    local fpr
    fpr=$(gpg --batch --list-keys --with-colons | awk -F: '$1=="fpr"{print $10; exit}')
    gpg --batch --pinentry-mode loopback --passphrase "$passphrase" --quick-add-key "$fpr" rsa3072 sign 1y 2>/dev/null
    REPOSITORY_SIGNING_KEY=$(gpg --batch --pinentry-mode loopback --passphrase "$passphrase" --armor --export-secret-subkeys "$fpr" 2>/dev/null)
    REPOSITORY_SIGNING_PASSPHRASE=$passphrase
    REPOSITORY_KEY_FINGERPRINT=$fpr
    export REPOSITORY_SIGNING_KEY REPOSITORY_SIGNING_PASSPHRASE REPOSITORY_KEY_FINGERPRINT
    unset GNUPGHOME
    note "rehearsal key $fpr (private key of the signing subkey only, in the environment)"
}

wanted() {
    case " $systems " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

# build_tree TREE ADDRESS REVISION PREVIOUS
build_tree() {
    local tree=$work/$1 previous=$work/$4
    export REPOSITORY_BASE_URL=$2 REPOSITORY_CONFIG_REVISION=$3
    mkdir -p "$tree" "$previous"
    local common=(--rm --network=host --security-opt label=disable
        -v "$packages:/packages:ro" -v "$previous:/previous:ro" -v "$tree:/tree" -v "$repo:/repo:ro" -v "$hook:/hook:ro"
        -e REPOSITORY_SIGNING_KEY -e REPOSITORY_SIGNING_PASSPHRASE -e REPOSITORY_BASE_URL -e REPOSITORY_CONFIG_REVISION
        -e REPOSITORY_KEY_FINGERPRINT -e PACKAGE_NAME -e ARCH_GUARD_HOOK=/hook)
    local build=(/repo/packaging/repository/build.sh)
    local args=(--packages /packages --previous /previous --out /tree)
    wanted rpm || note "== $1: rpm skipped"
    ! wanted rpm || note "== $1: rpm"
    ! wanted rpm || podman run "${common[@]}" "$image_rpm" bash -c 'dnf -y -q install createrepo_c rpm-build rpm-sign gnupg2 findutils >/dev/null && "$@"' _ "${build[@]}" rpm "${args[@]}" >"$work/log/$1-rpm.log" 2>&1
    wanted deb || note "== $1: deb skipped"
    ! wanted deb || note "== $1: deb"
    ! wanted deb || podman run "${common[@]}" "$image_deb" bash -c 'apt-get update -qq >/dev/null && apt-get install -y -qq --no-install-recommends apt-utils gnupg gpgv xz-utils >/dev/null && "$@"' _ "${build[@]}" deb "${args[@]}" >"$work/log/$1-deb.log" 2>&1
    wanted arch || note "== $1: arch skipped"
    ! wanted arch || note "== $1: arch"
    ! wanted arch || podman run "${common[@]}" "$image_arch" bash -c 'pacman -Sy --noconfirm --needed base-devel zstd gnupg util-linux >/dev/null 2>&1 && "$@"' _ "${build[@]}" arch "${args[@]}" >"$work/log/$1-arch.log" 2>&1
    wanted rpm && wanted deb && wanted arch || { note "== $1: check skipped (needs the three systems)"; return 0; }
    note "== $1: check"
    podman run "${common[@]}" "$image_rpm" bash -c 'dnf -y -q install rpm gnupg2 findutils >/dev/null && "$@"' _ "${build[@]}" check "${args[@]}" >"$work/log/$1-check.log" 2>&1
}

serve() {
    python3 -m http.server "$2" --bind 127.0.0.1 --directory "$1" >"$work/log/http-$2.log" 2>&1 &
    pids+=($!)
    SERVER_PID=$!
}

client() {
    podman exec "$1" bash -c "$2"
}

try_system() {
    local system=$1 name=oc-try-$1 image
    case $system in rpm) image=$image_rpm ;; deb) image=$image_deb ;; arch) image=$image_arch ;; esac
    note "== client $system: start"
    podman run -d --rm --name "$name" --network=host --security-opt label=disable "$image" sleep 3600 >/dev/null
    ln -sfn "$work/tree1" "$work/live-a"
    serve "$work/live-a" 8081
    local server_a=$SERVER_PID
    serve "$work/live-b" 8082
    sleep 1
    {
        case $system in
            rpm)
                client "$name" "dnf config-manager addrepo --from-repofile=$address_a/rpm/openstentor.repo && dnf -y install $PACKAGE_NAME openstentor-release && rpm -q $PACKAGE_NAME openstentor-release && grep -E '^(baseurl|gpgkey)=' /etc/yum.repos.d/openstentor.repo; ls /etc/yum.repos.d/ | grep -i openstentor"
                ln -sfn "$work/tree2" "$work/live-a"
                client "$name" "dnf -y --refresh upgrade && rpm -q openstentor-release && grep -E '^(baseurl|gpgkey)=' /etc/yum.repos.d/openstentor.repo"
                kill "$server_a"
                client "$name" "dnf -y --refresh makecache && dnf -q repoinfo openstentor | grep -i -E 'base url|repo-baseurl|baseurl'; dnf -q list --available '$PACKAGE_NAME' | tail -n 2"
                ;;
            deb)
                client "$name" "apt-get update -qq && apt-get install -y -qq curl ca-certificates >/dev/null && curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg $address_a/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources $address_a/deb/openstentor.sources && apt-get update && apt-get install -y -qq $PACKAGE_NAME openstentor-release >/dev/null && dpkg -s $PACKAGE_NAME openstentor-release | grep -E '^(Package|Version|Status)' && grep URIs /etc/apt/sources.list.d/openstentor.sources"
                ln -sfn "$work/tree2" "$work/live-a"
                client "$name" "apt-get update && apt-get upgrade -y && dpkg -s openstentor-release | grep ^Version && grep URIs /etc/apt/sources.list.d/openstentor.sources"
                kill "$server_a"
                client "$name" "apt-get update && apt-cache policy $PACKAGE_NAME | head -n 8"
                ;;
            arch)
                client "$name" "pacman-key --init >/dev/null 2>&1 && pacman-key --populate archlinux >/dev/null 2>&1 && curl -fsSL $address_a/arch/openstentor.asc | pacman-key --add - && pacman-key --lsign-key $REPOSITORY_KEY_FINGERPRINT && pacman -Sy --noconfirm >/dev/null 2>&1; pacman -U --noconfirm $address_a/arch/openstentor-release.pkg.tar.zst && printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' >> /etc/pacman.conf && pacman -Syu --noconfirm $PACKAGE_NAME && pacman -Q $PACKAGE_NAME openstentor-release && cat /etc/pacman.d/openstentor-mirrorlist && openstentor --version && openstentor --demo channels | head -n 3 && pacman -Qkk $PACKAGE_NAME && pacman -Si $PACKAGE_NAME | grep -E '^(Repository|Name|Version|Licenses|Depends On|Conflicts With|Replaces)'"
                ln -sfn "$work/tree2" "$work/live-a"
                client "$name" "pacman -Syu --noconfirm && pacman -Q openstentor-release && cat /etc/pacman.d/openstentor-mirrorlist"
                kill "$server_a"
                client "$name" "pacman -Sy --noconfirm && pacman -Si $PACKAGE_NAME | head -n 3 && pacman -Rns --noconfirm $PACKAGE_NAME openstentor-release && ! pacman -Q $PACKAGE_NAME"
                ;;
        esac
    } >"$work/log/try-$system.log" 2>&1 || {
        podman stop "$name" >/dev/null 2>&1 || true
        die "the $system rehearsal failed, see $work/log/try-$system.log"
    }
    podman stop "$name" >/dev/null
    kill "${pids[@]}" 2>/dev/null || true
    pids=()
    note "== client $system: done, see $work/log/try-$system.log"
}

make_key
build_tree tree1 "$address_a" 1 none
mkdir -p "$work/none"
build_tree tree2 "$address_b" 2 tree1
ln -sfn "$work/tree2" "$work/live-b"
for system in $systems; do
    try_system "$system"
done
note "rehearsal finished: logs in $work/log"
