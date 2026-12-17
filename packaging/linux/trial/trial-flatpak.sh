#!/bin/bash
# Trial of the Flatpak bundle, on a machine that has Flatpak, xvfb and the Flathub remote (the user installation).
# Usage: trial-flatpak.sh VERSION BUNDLE PREVIOUS_DIR PICTURES
#   PREVIOUS_DIR holds the bundle of the previous release, or nothing: the update is then not tried
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
id=io.github.baptgosse.OpenStentor
version=${1:?version}
bundle=${2:?bundle}
previous=${3:-}
pictures=${4:?pictures folder}
mkdir -p "$pictures"
fail() { printf 'TRIAL FAILED: %s\n' "$*" >&2; exit 1; }
step() { printf '\n== %s\n' "$*"; }

old=
if [ -d "$previous" ]; then old=$(ls "$previous"/OpenStentor-*.flatpak 2>/dev/null | head -n 1 || true); fi
if [ -n "$old" ]; then
    step "install the previous version, then update to this one"
    flatpak install --user -y --noninteractive --bundle "$old"
    flatpak run "$id" --version
    flatpak install --user -y --noninteractive --bundle "$bundle"
else
    step "no previous bundle exists: the update was not tried"
    flatpak install --user -y --noninteractive --bundle "$bundle"
fi
[ "$(flatpak list --user --app --columns=application | grep -c "^$id$")" -eq 1 ] || fail "the application is not installed exactly once"

step "the program answers"
answer=$(flatpak run "$id" --version)
echo "$answer"
case $answer in *"$version"*) ;; *) fail "the version is not $version" ;; esac

step "the files inside"
flatpak run --command=sh "$id" -c '
    set -e
    for f in /app/bin/openstentor \
             /app/share/applications/io.github.baptgosse.OpenStentor.desktop \
             /app/share/metainfo/io.github.baptgosse.OpenStentor.metainfo.xml \
             /app/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenStentor.svg \
             /app/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenStentor-symbolic.svg \
             /app/share/openstentor/udev/70-openstentor.rules \
             /app/share/licenses/openstentor/LICENSE \
             /app/share/licenses/openstentor/TRADEMARKS.md \
             /app/share/licenses/openstentor/THIRD-PARTY-NOTICES.txt; do
        [ -s "$f" ] || { echo "missing: $f"; exit 1; }
    done' || fail "a file is missing"
[ -e "$HOME/.local/share/flatpak/exports/share/applications/$id.desktop" ] || fail "the desktop entry is not exported"

step "every page, without a graphics card"
wrapper=$(mktemp)
installation=${XDG_DATA_HOME:-$HOME/.local/share}/flatpak
printf '#!/bin/sh\nFLATPAK_USER_DIR=%s\nexport FLATPAK_USER_DIR\nexec flatpak run --filesystem=%s %s "$@"\n' "$installation" "$pictures" "$id" >"$wrapper"
chmod 755 "$wrapper"
xvfb-run -a -s "-screen 0 1920x1200x24" dbus-run-session -- bash "$root/tools/software-pages.sh" "$wrapper" "$pictures" || fail "a page did not open"

step "remove"
flatpak uninstall --user -y --noninteractive "$id"
if flatpak list --user --app --columns=application | grep -q "^$id$"; then fail "the application is still installed"; fi
[ ! -e "$HOME/.local/share/flatpak/exports/share/applications/$id.desktop" ] || fail "the desktop entry is left behind"
echo "clean (the data of the application stays in ~/.var/app, as Flatpak does until --delete-data)"
