#!/usr/bin/env bash
# Makes the one-file installer of Windows: a wizard that carries the three MSI files, picks the one of the
# processor and runs it. Runs in Git Bash, with Inno Setup 6 installed.
# Usage: setup/build.sh MSI_DIR VERSION OUTPUT_DIR
set -euo pipefail

usage="usage: setup/build.sh MSI_DIR VERSION OUTPUT_DIR"
msis=${1:?$usage}
version=${2:?$usage}
out=${3:?$usage}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../../.." && pwd)
work="$root/target/package/setup"
export MSYS2_ARG_CONV_EXCL='*'

iscc=$(ls "/c/Program Files (x86)/Inno Setup 6/ISCC.exe" 2>/dev/null || ls "/c/Program Files/Inno Setup 6/ISCC.exe")
mkdir -p "$work" "$out"
msis=$(cd "$msis" && pwd)
out=$(cd "$out" && pwd)
python=$(command -v python || command -v python3)
"$python" "$(cygpath -w "$root/packaging/windows/license-rtf.py")" "$(cygpath -w "$root/LICENSE")" "$(cygpath -w "$work/license.rtf")"

# The Chinese messages are not among those Inno Setup 6 ships: taken from its source, at the release tag.
chinese="$work/ChineseSimplified.isl"
curl -fsSL -o "$(cygpath -w "$chinese")" \
    "https://raw.githubusercontent.com/jrsoftware/issrc/is-6_7_1/Files/Languages/Unofficial/ChineseSimplified.isl"
echo "7d544b9bb1d142cfa11f2e5d3cc8abe2e55f8e066c5124e3772675aa236e1278  $chinese" | sha256sum -c -

SETUP_VERSION=$version SETUP_NUMBERS=${version%%[-+~]*} SETUP_MSIS=$(cygpath -w "$msis") \
SETUP_ART=$(cygpath -w "$root/packaging/windows/art") SETUP_OUT=$(cygpath -w "$out") \
SETUP_LICENSE=$(cygpath -w "$work/license.rtf") SETUP_ICON=$(cygpath -w "$root/assets/icons/openstentor.ico") \
SETUP_CHINESE=$(cygpath -w "$chinese") "$iscc" "$(cygpath -w "$here/openstentor.iss")"
ls -l "$out"
