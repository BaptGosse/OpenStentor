#!/bin/sh
# Adds a swap file on a Linux runner, on the disk with the most room: the interface needs about
# 12 GB of memory to build and the runner has 16 GB for everything.
# Usage: linux-swap.sh
set -eu

best=/
best_kb=$(df --output=avail -k / | tail -n 1 | tr -dc 0-9)
if mountpoint -q /mnt; then
    mnt_kb=$(df --output=avail -k /mnt | tail -n 1 | tr -dc 0-9)
    if [ "$mnt_kb" -gt "$best_kb" ]; then
        best=/mnt
        best_kb=$mnt_kb
    fi
fi
size=$((best_kb / 1024 / 1024 / 2))
if [ "$size" -gt 16 ]; then
    size=16
fi
file=${best%/}/more-swap
sudo fallocate -l "${size}G" "$file"
sudo chmod 600 "$file"
sudo mkswap "$file"
sudo swapon "$file"
free -m
df -h / /mnt
nproc
