#!/usr/bin/env bash
# proof.sh FILE.dmg FOLDER: installs the application from its disk image, opens it on both processors (Intel through
# Rosetta) and keeps the pictures. Fails when the application does not draw its window or does not stay open.
set -euo pipefail
image=${1:?disk image}
pictures=${2:?folder for the pictures}
mkdir -p "$pictures"

volume=$(mktemp -d)
hdiutil attach "$image" -nobrowse -readonly -mountpoint "$volume"
ditto "$volume/OpenStentor.app" /Applications/OpenStentor.app
hdiutil detach "$volume"
program=/Applications/OpenStentor.app/Contents/MacOS/openstentor

within() {
    local seconds=$1
    shift
    perl -e 'alarm shift; exec @ARGV or die "cannot start"' "$seconds" "$@"
}

for processor in arm64 x86_64; do
    within 30 arch "-$processor" "$program" --version
    for attempt in 1 2 3; do
        # On a machine that has just started, the window can be slower than its picture.
        within 90 arch "-$processor" "$program" --demo --page=console --screenshot "$pictures/own-$processor.png" || true
        [ -s "$pictures/own-$processor.png" ] && break
        echo "$processor: no picture at attempt $attempt"
        sleep 5
    done
    [ "$(wc -c < "$pictures/own-$processor.png")" -gt 20000 ] || { echo "$processor: the picture is empty" >&2; exit 1; }
done

for processor in arm64 x86_64; do
    arch "-$processor" "$program" --demo &
    opened=$!
    sleep 20
    kill -0 "$opened" || { echo "$processor: the application did not stay open" >&2; exit 1; }
    screencapture -x "$pictures/desktop-$processor.png" || echo "this machine refuses pictures of its desktop"
    kill "$opened"
    wait "$opened" || true
done
