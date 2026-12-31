#!/usr/bin/env bash
# software-pages.sh PROGRAM [FOLDER]: opens every page without the graphics card, the way a virtual machine, a remote
# desktop or an old computer does, with the simulated console. Fails when one of them does not open.
set -uo pipefail
program=$(realpath "${1:?the built program}")
pictures=${2:-$(mktemp -d)}
mkdir -p "$pictures"
home=$(mktemp -d)
export XDG_CONFIG_HOME=$home/config XDG_DATA_HOME=$home/data XDG_CACHE_HOME=$home/cache XDG_STATE_HOME=$home/state
failed=0
open_page() {
    local name=$1
    shift
    if ! timeout 60 "$program" --demo --renderer=software "$@" --screenshot "$pictures/$name.png" > "$home/out" 2>&1; then
        echo "FAILED: $name ($*): $(grep -aE 'panicked|already|rror' "$home/out" | head -n 2 | tr '\n' ' ')"
        failed=1
    fi
}
for page in console channels pads mixes recordings shows computer broadcast settings about; do
    for language in en fr ru; do
        for size in 1280x800 900x600; do
            open_page "$page-$language-$size" --page="$page" --language "$language" --size "$size"
        done
    done
    open_page "$page-advanced" --page="$page" --advanced --size 1280x800
    open_page "$page-busy" --page="$page" --busy --size 1280x800
done
open_page console-duo --demo=duo --page=console --size 900x600
for state in record recording recorded library; do
    OPENSTENTOR_PADS_STATE=$state open_page "pads-$state" --page=pads --language fr --size 900x600
done
for state in tracks cuts export ticked rename; do
    OPENSTENTOR_RECORDINGS_STATE=$state open_page "recordings-$state" --page=recordings --language fr --size 900x600
done
for section in $(seq 1 17); do
    open_page "settings-$section" --page=settings --state "section=$section" --language de --size 900x600
done
echo "$(find "$pictures" -name '*.png' | wc -l) pages opened"
exit "$failed"
