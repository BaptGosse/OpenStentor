#!/usr/bin/env bash
# The last control of a release: are the essential files there, did the Windows proof pass, what is left out?
# Usage: release-files.sh VERSION FILES JOBS
#   FILES  the names of the files, one on each line
#   JOBS   the jobs of the run that made them, one on each line: name, tab, conclusion
# Ends with 1 when something essential is missing. `release.yml` runs it before the publication and `builds.yml` at the end of a
# rehearsal: what one finds, the other finds. The report goes to the summary of the job, `left_out` to its outputs.
set -euo pipefail
v=${1:?version}
files=${2:?files}
jobs=${3:?jobs}
arch_v=${v//-/_}
report=$(mktemp)

has() { grep -qE -e "$1" "$files"; }
quote() { printf '%s' "$1" | sed 's/[.+]/\\&/g'; }
q=$(quote "$v")
qa=$(quote "$arch_v")

# Essential: the release is not published without one of them. Name=regular expression.
essential="
Debian and Ubuntu package, x86-64=^openstentor_${q}_amd64\.deb\$
Debian and Ubuntu package, ARM64=^openstentor_${q}_arm64\.deb\$
Fedora package, x86-64=^openstentor-${q}-[0-9]+\.fc[0-9]+\.x86_64\.rpm\$
Fedora package, ARM64=^openstentor-${q}-[0-9]+\.fc[0-9]+\.aarch64\.rpm\$
Arch package, x86-64=^openstentor-${qa}-[0-9]+-x86_64\.pkg\.tar\.zst\$
Arch package, ARM64=^openstentor-${qa}-[0-9]+-aarch64\.pkg\.tar\.zst\$
Linux archive, x86-64=^openstentor-${q}-linux-x86_64\.tar\.gz\$
Linux archive, ARM64=^openstentor-${q}-linux-aarch64\.tar\.gz\$
AppImage, x86-64=^OpenStentor-${q}-x86_64\.AppImage\$
AppImage, ARM64=^OpenStentor-${q}-aarch64\.AppImage\$
Windows installer=^openstentor-${q}-windows-setup\.exe\$
Windows MSI, x86-64=^openstentor-${q}-windows-x86_64\.msi\$
macOS disk image=^openstentor-${q}-macos-universal\.dmg\$
Flatpak, x86-64=^OpenStentor-${q}-x86_64\.flatpak\$
Flatpak, ARM64=^OpenStentor-${q}-aarch64\.flatpak\$
Checksums=^SHA256SUMS\$
"
# Secondary: a missing one is named in the notes and does not block the release. Name=regular expressions separated by spaces.
secondary="
openSUSE=\.suse\.[a-z0-9_]+\.rpm\$
RHEL 10 and its family=\.el10\.[a-z0-9_]+\.rpm\$
Alpine (x86-64)=^openstentor-[0-9].*\.x86_64\.apk\$
Alpine (ARM64)=^openstentor-[0-9].*\.aarch64\.apk\$
Void Linux (x86-64)=\.x86_64(-musl)?\.xbps\$
Void Linux (ARM64)=\.aarch64(-musl)?\.xbps\$
Slackware=\.txz\$
Snap=\.snap\$
Linux, 32-bit, ARMv7 and RISC-V=_i386\.deb\$ _armhf\.deb\$ _riscv64\.deb\$
Linux musl archives=-linux-musl-
Windows ARM64, 32-bit and portable=^openstentor-${q}-windows-(aarch64|i686)\.msi\$ -portable\.exe\$
FreeBSD=-freebsd
OpenBSD=-openbsd
NetBSD=-netbsd
DragonFly BSD=-dragonfly
"

{
  echo "### Essential files"
  while IFS='=' read -r name pattern; do
    [ -n "$name" ] || continue
    name=${name#"${name%%[![:space:]]*}"}
    if has "$pattern"; then
      echo "- found: $name"
    else
      echo "- **MISSING: $name**"
    fi
  done <<< "$essential"

  echo
  echo "### Windows proof"
  if awk -F'\t' '$1 ~ /Install, open, upgrade, remove/ && $2 == "success" { found = 1 } END { exit !found }' "$jobs"; then
    echo "- passed"
  else
    echo "- **NOT PASSED**"
    grep -F 'Install, open, upgrade, remove' "$jobs" || echo "- the job did not run"
  fi

  echo
  echo "### Jobs that did not pass"
  awk -F'\t' '$2 != "" && $2 != "success" && $2 != "skipped" { print "- " $1 ": " $2 }' "$jobs"
} > "$report"
tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}" < "$report"
failed=0
if grep -q 'MISSING\|NOT PASSED' "$report"; then failed=1; fi

left=
while IFS='=' read -r name patterns; do
  [ -n "$name" ] || continue
  name=${name#"${name%%[![:space:]]*}"}
  found=0
  for pattern in $patterns; do
    has "$pattern" && found=1
  done
  [ "$found" = 1 ] || left="${left:+$left, }$name"
done <<< "$secondary"
echo "left_out=$left" >> "${GITHUB_OUTPUT:-/dev/null}"
echo "Not in this release: ${left:-nothing}" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
[ "$failed" = 0 ] || { echo "An essential file or proof is missing: nothing can be published." >&2; exit 1; }
