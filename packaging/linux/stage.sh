#!/bin/sh
# Installs a built OpenStentor into a staging tree. Shared by every package recipe.
# Usage: stage.sh BINARY DESTDIR [PREFIX]
# The freeze guard, built by `cargo build -p openstentor-device`, is taken from the folder of BINARY.
# GUARD=no leaves it out, for a package that cannot install a service.
# The notices of the third-party code are made here with Python and Cargo, for TARGET or for this computer.
# NOTICES names a file that is already made.
# The man page and completions come from `openstentor man` and `openstentor completions`.
# If the binary does not provide them yet, the package still builds without them.
set -eu

bin=${1:?usage: stage.sh BINARY DESTDIR [PREFIX]}
dest=${2:?usage: stage.sh BINARY DESTDIR [PREFIX]}
prefix=${3:-/usr}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
id=io.github.baptgosse.OpenStentor
udevdir=${UDEVDIR:-$prefix/lib/udev/rules.d}
unitdir=${UNITDIR:-$prefix/lib/systemd/system}
libexec=$prefix/libexec/openstentor

install -Dm755 "$bin" "$dest$prefix/bin/openstentor"
install -Dm644 "$here/$id.desktop" "$dest$prefix/share/applications/$id.desktop"
install -Dm644 "$here/$id.metainfo.xml" "$dest$prefix/share/metainfo/$id.metainfo.xml"
install -Dm644 "$root/assets/icons/$id.svg" "$dest$prefix/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$root/assets/icons/$id-symbolic.svg" "$dest$prefix/share/icons/hicolor/symbolic/apps/$id-symbolic.svg"
install -Dm644 "$here/70-openstentor.rules" "$dest$udevdir/70-openstentor.rules"
install -Dm644 "$root/LICENSE" "$dest$prefix/share/licenses/openstentor/LICENSE"
install -Dm644 "$root/TRADEMARKS.md" "$dest$prefix/share/licenses/openstentor/TRADEMARKS.md"
notices=$dest$prefix/share/licenses/openstentor/THIRD-PARTY-NOTICES.txt
if [ -n "${NOTICES:-}" ]; then
    install -Dm644 "$NOTICES" "$notices"
else
    "$root/packaging/third-party-notices.py" "$notices" ${TARGET:+"$TARGET"}
    chmod 644 "$notices"
fi
install -Dm755 "$here/openstentor-protect" "$dest$libexec/openstentor-protect"

put() {
    install -Dm644 /dev/stdin "$1"
}

if [ "${GUARD:-yes}" != no ]; then
    install -Dm755 "$(dirname "$bin")/openstentor-guard" "$dest$libexec/openstentor-guard"
    install -Dm755 "$here/openstentor-guard-reload" "$dest$libexec/openstentor-guard-reload"
    install -Dm644 "$here/71-openstentor-guard.rules" "$dest$udevdir/71-openstentor-guard.rules"
    sed "s|@LIBEXEC@|$libexec|" "$here/openstentor-guard@.service.in" | put "$dest$unitdir/openstentor-guard@.service"
fi

if text=$("$bin" man 2>/dev/null) && [ -n "$text" ]; then
    printf '%s\n' "$text" | put "$dest$prefix/share/man/man1/openstentor.1"
else
    echo "stage.sh: 'openstentor man' not available, man page skipped" >&2
fi
if text=$("$bin" completions bash 2>/dev/null) && [ -n "$text" ]; then
    printf '%s\n' "$text" | put "$dest$prefix/share/bash-completion/completions/openstentor"
    if text=$("$bin" completions zsh 2>/dev/null) && [ -n "$text" ]; then
        printf '%s\n' "$text" | put "$dest$prefix/share/zsh/site-functions/_openstentor"
    fi
    if text=$("$bin" completions fish 2>/dev/null) && [ -n "$text" ]; then
        printf '%s\n' "$text" | put "$dest$prefix/share/fish/vendor_completions.d/openstentor.fish"
    fi
else
    echo "stage.sh: 'openstentor completions' not available, completions skipped" >&2
fi
