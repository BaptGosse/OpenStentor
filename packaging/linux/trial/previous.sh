#!/bin/sh
# Downloads, into FOLDER, the files that match GLOB of the newest published release older than VERSION, so that a
# trial can install the previous version first and then update. Nothing is downloaded when no release has such a
# file: the trial then says that the update was not tried. Run on the runner: needs gh and GH_TOKEN.
# Usage: previous.sh VERSION GLOB FOLDER
set -eu
version=${1:?version}
glob=${2:?glob}
folder=${3:?folder}
mkdir -p "$folder"
for tag in $(gh release list --exclude-drafts --limit 30 --json tagName --jq '.[].tagName'); do
    [ "$tag" != "v$version" ] || continue
    if gh release download "$tag" --dir "$folder" --pattern "$glob" 2>/dev/null; then
        echo "previous version: $tag"
        ls -l "$folder"
        exit 0
    fi
done
echo "no published release has a file that matches $glob"
