#!/bin/sh
# Generates cargo-sources.json (every crate, pinned by Cargo.lock) with the official generator
# from flatpak-builder-tools. The file is large and is not committed.
# Usage: generate-sources.sh PATH_TO_flatpak-cargo-generator.py
#   git clone https://github.com/flatpak/flatpak-builder-tools   (then use
#   flatpak-builder-tools/cargo/flatpak-cargo-generator.py; it needs python3 with aiohttp and tomlkit)
set -eu
generator=${1:?usage: generate-sources.sh PATH_TO_flatpak-cargo-generator.py}
here=$(cd "$(dirname "$0")" && pwd)
python3 "$generator" "$here/../../../Cargo.lock" -o "$here/cargo-sources.json"
