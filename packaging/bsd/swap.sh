#!/bin/sh
# Adds a swap file in a BSD virtual machine: building the interface needs about 12 GB of memory.
# Usage: swap.sh OS        (openbsd, netbsd or dragonfly)
# The file takes a third of the room left on the biggest filesystem, 20 GB at most.
set -eu

os=${1:?usage: swap.sh OS}
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/bsd/env.sh
. "$here/env.sh"

echo "== memory and disks"
df -h
sysctl hw.physmem hw.ncpu 2> /dev/null || true

dir=$(big_dir)
kb=$(df -Pk "$dir" | awk 'NR == 2 { print $4 }')
mb=$((kb / 1024 / 3))
if [ "$mb" -gt 20480 ]; then
    mb=20480
fi
if [ "$mb" -lt 1024 ]; then
    echo "swap.sh: only $mb MB to give to the swap on $dir, none added" >&2
    exit 0
fi
file=$dir/openstentor-swap
dd if=/dev/zero bs=1048576 count="$mb" > "$file"
chmod 600 "$file"
case $os in
    dragonfly) vnconfig -e vn0 "$file" swap ;;
    *) swapctl -a "$file" ;;
esac
echo "== swap of $mb MB in $file"
swapctl -l 2> /dev/null || swapinfo 2> /dev/null || true
