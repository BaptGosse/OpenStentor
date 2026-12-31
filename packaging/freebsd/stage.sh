#!/bin/sh
# Installs a built OpenStentor into a staging tree on a BSD system. Shared by the pkg and the archives.
# Usage: stage.sh BINARY DESTDIR [PREFIX] [VERSION]
# DEVD=yes adds the rules that give the group openstentor the console (FreeBSD).
# The notices of the third-party code are made with Python and Cargo, or taken from NOTICES.
# The man page and completions come from `openstentor man` and `openstentor completions`.
set -eu

bin=${1:?usage: stage.sh BINARY DESTDIR [PREFIX] [VERSION]}
dest=${2:?usage: stage.sh BINARY DESTDIR [PREFIX] [VERSION]}
prefix=${3:-/usr/local}
version=${4:-}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
id=io.github.baptgosse.OpenStentor
licences=share/licenses/openstentor${version:+-$version}

put() {
    mkdir -p "$(dirname "$dest$prefix/$3")"
    install -m "$1" "$2" "$dest$prefix/$3"
}

put 755 "$bin" bin/openstentor
put 644 "$root/packaging/linux/$id.desktop" "share/applications/$id.desktop"
put 644 "$root/packaging/linux/$id.metainfo.xml" "share/metainfo/$id.metainfo.xml"
put 644 "$root/assets/icons/$id.svg" "share/icons/hicolor/scalable/apps/$id.svg"
put 644 "$root/assets/icons/$id-symbolic.svg" "share/icons/hicolor/symbolic/apps/$id-symbolic.svg"
put 644 "$root/LICENSE" "$licences/LICENSE"
put 644 "$root/TRADEMARKS.md" "$licences/TRADEMARKS.md"
if [ -n "${NOTICES:-}" ]; then
    put 644 "$NOTICES" "$licences/THIRD-PARTY-NOTICES.txt"
else
    notices=$(mktemp "${TMPDIR:-/tmp}/openstentor-notices.XXXXXX")
    "$root/packaging/third-party-notices.py" "$notices" ${TARGET:+"$TARGET"}
    put 644 "$notices" "$licences/THIRD-PARTY-NOTICES.txt"
fi

if [ "${DEVD:-no}" = yes ]; then
    put 644 "$here/openstentor.devd.conf" etc/devd/openstentor.conf
    put 755 "$here/openstentor-hidraw-access" libexec/openstentor-hidraw-access
    put 555 "$here/openstentor_hidraw.rc" etc/rc.d/openstentor_hidraw
fi

generated=$(mktemp "${TMPDIR:-/tmp}/openstentor-generated.XXXXXX")
if "$bin" man > "$generated" 2>/dev/null && [ -s "$generated" ]; then
    put 644 "$generated" share/man/man1/openstentor.1
else
    echo "stage.sh: 'openstentor man' not available, man page skipped" >&2
fi
for shell in bash:share/bash-completion/completions/openstentor zsh:share/zsh/site-functions/_openstentor fish:share/fish/vendor_completions.d/openstentor.fish; do
    if "$bin" completions "${shell%%:*}" > "$generated" 2>/dev/null && [ -s "$generated" ]; then
        put 644 "$generated" "${shell#*:}"
    else
        echo "stage.sh: no ${shell%%:*} completions, skipped" >&2
    fi
done
