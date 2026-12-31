#!/bin/sh
# Makes the folder to submit to Flathub for a release: the manifest, with the source archive of the release in place
# of the local tree, and the list of crates. Flathub builds from there, without network.
# Usage: flathub-manifest.sh VERSION GENERATOR OUTPUT_DIR
#   VERSION    0.4.0
#   GENERATOR  flatpak-builder-tools/cargo/flatpak-cargo-generator.py (python3 with aiohttp and tomlkit)
# The sha256 of openstentor-VERSION.tar.gz is read from the release, which must be published.
set -eu

version=${1:?usage: flathub-manifest.sh VERSION GENERATOR OUTPUT_DIR}
generator=${2:?usage: flathub-manifest.sh VERSION GENERATOR OUTPUT_DIR}
out=${3:?usage: flathub-manifest.sh VERSION GENERATOR OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
id=io.github.baptgosse.OpenStentor
url=https://github.com/BaptGosse/OpenStentor/releases/download/v$version/openstentor-$version.tar.gz

mkdir -p "$out"
sha=$(curl -fsSL "$url" | sha256sum | cut -d' ' -f1)
awk -v url="$url" -v sha="$sha" '
    /^      - type: dir$/ { print "      - type: archive"; print "        url: " url; print "        sha256: " sha; getline; next }
    { print }' "$here/$id.yml" >"$out/$id.yml"
python3 "$generator" "$here/../../../Cargo.lock" -o "$out/cargo-sources.json"
echo "Written: $out/$id.yml and $out/cargo-sources.json (source sha256 $sha)"
