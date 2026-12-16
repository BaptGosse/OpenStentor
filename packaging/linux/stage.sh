#!/bin/sh
# Installs a built OpenCaster into a staging tree. Shared by every package recipe.
# Usage: stage.sh BINARY DESTDIR [PREFIX]
# The freeze guard, built by `cargo build -p opencaster-device`, is taken from the folder of BINARY.
# GUARD=no leaves it out, for a package that cannot install a service.
# The man page and completions come from `opencaster man` and `opencaster completions`.
# If the binary does not provide them yet, the package still builds without them.
set -eu

bin=${1:?usage: stage.sh BINARY DESTDIR [PREFIX]}
dest=${2:?usage: stage.sh BINARY DESTDIR [PREFIX]}
prefix=${3:-/usr}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
id=io.github.baptgosse.OpenCaster
udevdir=${UDEVDIR:-$prefix/lib/udev/rules.d}
unitdir=${UNITDIR:-$prefix/lib/systemd/system}
libexec=$prefix/libexec/opencaster

install -Dm755 "$bin" "$dest$prefix/bin/opencaster"
install -Dm644 "$here/$id.desktop" "$dest$prefix/share/applications/$id.desktop"
install -Dm644 "$here/$id.metainfo.xml" "$dest$prefix/share/metainfo/$id.metainfo.xml"
install -Dm644 "$root/assets/icons/$id.svg" "$dest$prefix/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$root/assets/icons/$id-symbolic.svg" "$dest$prefix/share/icons/hicolor/symbolic/apps/$id-symbolic.svg"
install -Dm644 "$here/70-opencaster.rules" "$dest$udevdir/70-opencaster.rules"
install -Dm644 "$root/LICENSE" "$dest$prefix/share/licenses/opencaster/LICENSE"
install -Dm644 "$root/TRADEMARKS.md" "$dest$prefix/share/licenses/opencaster/TRADEMARKS.md"
install -Dm755 "$here/opencaster-protect" "$dest$libexec/opencaster-protect"

put() {
    install -Dm644 /dev/stdin "$1"
}

if [ "${GUARD:-yes}" != no ]; then
    install -Dm755 "$(dirname "$bin")/opencaster-guard" "$dest$libexec/opencaster-guard"
    install -Dm755 "$here/opencaster-guard-reload" "$dest$libexec/opencaster-guard-reload"
    install -Dm644 "$here/71-opencaster-guard.rules" "$dest$udevdir/71-opencaster-guard.rules"
    sed "s|@LIBEXEC@|$libexec|" "$here/opencaster-guard@.service.in" | put "$dest$unitdir/opencaster-guard@.service"
fi

if out=$("$bin" man 2>/dev/null) && [ -n "$out" ]; then
    printf '%s\n' "$out" | put "$dest$prefix/share/man/man1/opencaster.1"
else
    echo "stage.sh: 'opencaster man' not available, man page skipped" >&2
fi
if out=$("$bin" completions bash 2>/dev/null) && [ -n "$out" ]; then
    printf '%s\n' "$out" | put "$dest$prefix/share/bash-completion/completions/opencaster"
    if out=$("$bin" completions zsh 2>/dev/null) && [ -n "$out" ]; then
        printf '%s\n' "$out" | put "$dest$prefix/share/zsh/site-functions/_opencaster"
    fi
    if out=$("$bin" completions fish 2>/dev/null) && [ -n "$out" ]; then
        printf '%s\n' "$out" | put "$dest$prefix/share/fish/vendor_completions.d/opencaster.fish"
    fi
else
    echo "stage.sh: 'opencaster completions' not available, completions skipped" >&2
fi
