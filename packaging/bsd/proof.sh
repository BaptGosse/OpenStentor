#!/bin/sh
# Tries the files that build.sh made, in the virtual machine that made them, without a console:
# install, --version, pages drawn with the simulated console and no graphics card, update, remove.
# Usage: proof.sh OS VERSION [--no-pages]
# The pictures are left in pictures/.
set -eu

os=${1:?usage: proof.sh OS VERSION [--no-pages]}
version=${2:?usage: proof.sh OS VERSION [--no-pages]}
pages=${3:-yes}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# shellcheck source=packaging/bsd/env.sh
. "$here/env.sh"
cd "$root"
work=$(mktemp -d "${TMPDIR:-/tmp}/openstentor-proof.XXXXXX")

crate=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)

says_version() {
    out=$("$1" --version)
    echo "$out"
    case $out in
        *"$crate"*) ;;
        *)
            echo "proof.sh: --version does not say $crate" >&2
            exit 1
            ;;
    esac
}

draw_pages() {
    if [ "$pages" = --no-pages ]; then
        return 0
    fi
    mkdir -p "$work/bin" pictures
    if ! command -v timeout > /dev/null 2>&1; then
        printf '#!/bin/sh\nshift\nexec "$@"\n' > "$work/bin/timeout"
        chmod +x "$work/bin/timeout"
    fi
    xvfb=Xvfb
    for candidate in /usr/local/bin/Xvfb /usr/X11R6/bin/Xvfb /usr/X11R7/bin/Xvfb /usr/pkg/bin/Xvfb; do
        if [ -x "$candidate" ]; then
            xvfb=$candidate
        fi
    done
    "$xvfb" :99 -screen 0 1920x1200x24 > "$work/xvfb.log" 2>&1 &
    sleep 3
    PATH="$work/bin:$PATH" DISPLAY=:99 bash tools/software-pages.sh "$1" pictures
}

freebsd() {
    repo=$work/repo
    mkdir -p "$repo" /usr/local/etc/pkg/repos
    cp dist/openstentor-"$version"-*.pkg "$repo"/
    printf 'local: { url: "file://%s", enabled: yes, signature_type: "none" }\n' "$repo" \
        > /usr/local/etc/pkg/repos/local.conf
    pkg repo "$repo"
    pkg update -f -r local
    pkg install -y -r local openstentor
    says_version /usr/local/bin/openstentor
    pkg info -l openstentor
    pw groupshow openstentor
    test -f /usr/local/etc/devd/openstentor.conf
    test -x /usr/local/libexec/openstentor-hidraw-access
    draw_pages /usr/local/bin/openstentor

    next="$version"_1
    NOTICES=/usr/local/share/licenses/openstentor-$version/THIRD-PARTY-NOTICES.txt \
        packaging/freebsd/pkg.sh /usr/local/bin/openstentor "$next" "$repo"
    pkg repo "$repo"
    pkg update -f -r local
    pkg upgrade -y -r local openstentor
    pkg info openstentor | grep -q "$next"
    says_version /usr/local/bin/openstentor

    pkg delete -y openstentor
    if pkg info -e openstentor || [ -e /usr/local/bin/openstentor ]; then
        echo "proof.sh: the package is still there after the removal" >&2
        exit 1
    fi
    echo "freebsd: installed, updated, removed"
}

archive() {
    file=$(ls dist/openstentor-"$version"-"$os"-*.tar.gz)
    tar -tzf "$file" > "$work/list"
    tar -xzf "$file" -C /
    says_version /usr/local/bin/openstentor
    draw_pages /usr/local/bin/openstentor
    tar -xzf "$file" -C /
    says_version /usr/local/bin/openstentor
    while read -r entry; do
        case $entry in
            usr/local/*)
                if [ -f "/$entry" ]; then
                    rm -f "/$entry"
                fi
                ;;
        esac
    done < "$work/list"
    if [ -e /usr/local/bin/openstentor ]; then
        echo "proof.sh: the program is still there after the removal" >&2
        exit 1
    fi
    echo "$os: extracted, extracted again over it, removed file by file"
}

case $os in
    freebsd) freebsd ;;
    *) archive ;;
esac
