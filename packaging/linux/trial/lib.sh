#!/bin/sh
# Checks shared by the trials of the packages, run inside a container of the system the package is for.
# Sourced by trial-*.sh; nothing is written outside the container and the folder of the pictures.
#
#   installed VERSION [PREFIX]   the program answers, and every file of the package is where it belongs
#   removed [PREFIX]             not one file of the package is left
#   pages                        every page opens with the simulated console, without a graphics card

id=io.github.baptgosse.OpenStentor

files_of() {
    p=$1
    cat <<LIST
$p/bin/openstentor
$p/libexec/openstentor/openstentor-guard
$p/libexec/openstentor/openstentor-guard-reload
$p/libexec/openstentor/openstentor-protect
$p/lib/udev/rules.d/70-openstentor.rules
$p/lib/udev/rules.d/71-openstentor-guard.rules
$p/share/applications/$id.desktop
$p/share/metainfo/$id.metainfo.xml
$p/share/icons/hicolor/scalable/apps/$id.svg
$p/share/icons/hicolor/symbolic/apps/$id-symbolic.svg
$p/share/licenses/openstentor/LICENSE
$p/share/licenses/openstentor/TRADEMARKS.md
$p/share/licenses/openstentor/THIRD-PARTY-NOTICES.txt
LIST
}

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'TRIAL FAILED: %s\n' "$*" >&2; exit 1; }

installed() {
    version=${1:?version}
    prefix=${2:-/usr}
    step "the program answers"
    if [ "${TRIAL_RUN:-required}" = optional ] && ldd "$prefix/bin/openstentor" 2>&1 | grep -q "not found"; then
        echo "the libraries of a desktop are not in this image: the program was not run"
    else
        answer=$(openstentor --version) || fail "openstentor --version"
        echo "$answer"
        case $answer in *"$version"*) ;; *) fail "the version is not $version" ;; esac
    fi
    step "the files of the package"
    for f in $(files_of "$prefix"); do
        # The container image of Void keeps udev rules from being extracted: its package list shows them instead.
        case $f in
            "${TRIAL_NOEXTRACT:-/nowhere}"*)
                $TRIAL_LIST | grep -qx "$f" || fail "not in the package: $f"
                continue
                ;;
        esac
        [ -s "$f" ] || fail "missing or empty: $f"
    done
    [ -x "$prefix/bin/openstentor" ] || fail "openstentor is not executable"
    [ -x "$prefix/libexec/openstentor/openstentor-guard" ] || fail "the guard is not executable"
    if [ -z "${TRIAL_NOEXTRACT:-}" ]; then
        grep -q 'TAG+="uaccess"' "$prefix/lib/udev/rules.d/70-openstentor.rules" || fail "the udev rule gives no access"
    fi
    if command -v desktop-file-validate >/dev/null 2>&1; then
        desktop-file-validate "$prefix/share/applications/$id.desktop" || fail "the desktop entry is not valid"
    fi
    if command -v appstreamcli >/dev/null 2>&1; then
        appstreamcli validate --no-net "$prefix/share/metainfo/$id.metainfo.xml" || fail "the metainfo is not valid"
    fi
    echo "all files are there"
    [ -z "${TRIAL_NO_TOOLS:-}" ] || return 0
    step "the tools the program calls"
    for tool in pw-dump pw-record pw-play udisksctl xdg-open; do
        command -v "$tool" >/dev/null 2>&1 || fail "the package did not bring $tool"
    done
    if command -v ffmpeg >/dev/null 2>&1; then echo "ffmpeg: there"; else echo "ffmpeg: not installed (${TRIAL_FFMPEG:-required})"; [ "${TRIAL_FFMPEG:-required}" = optional ] || fail "the package did not bring ffmpeg"; fi
    command -v zenity >/dev/null 2>&1 || command -v kdialog >/dev/null 2>&1 || fail "the package brought no file dialog"
}

removed() {
    prefix=${1:-/usr}
    step "nothing is left after the removal"
    left=
    for f in $(files_of "$prefix"); do
        [ ! -e "$f" ] || left="$left $f"
    done
    [ -z "$left" ] || fail "left behind:$left"
    for f in $prefix/libexec/openstentor/openstentor-guard-supervisor /etc/init.d/openstentor-guard /etc/sv/openstentor-guard/run; do
        [ ! -e "$f" ] || fail "left behind: $f"
    done
    # The shell remembers where it found the program when the previous version was run.
    hash -r
    if command -v openstentor >/dev/null 2>&1; then fail "the program is still on the PATH"; fi
    echo "clean"
}

pages() {
    [ "${TRIAL_PAGES:-yes}" = yes ] || { echo "pages skipped"; return 0; }
    if [ "${TRIAL_RUN:-required}" = optional ] && ldd "$(command -v openstentor)" 2>&1 | grep -q "not found"; then
        echo "pages skipped: the libraries of a desktop are not in this image"
        return 0
    fi
    step "every page, without a graphics card"
    [ -n "${PICTURES:-}" ] || PICTURES=$(mktemp -d)
    mkdir -p "$PICTURES"
    if command -v xvfb-run >/dev/null 2>&1; then
        xvfb-run -a -s "-screen 0 1920x1200x24" bash "${SOURCE:?}/tools/software-pages.sh" "$(command -v openstentor)" "$PICTURES" || fail "a page did not open"
    elif command -v Xvfb >/dev/null 2>&1; then
        Xvfb :99 -screen 0 1920x1200x24 >/dev/null 2>&1 &
        sleep 2
        DISPLAY=:99 bash "${SOURCE:?}/tools/software-pages.sh" "$(command -v openstentor)" "$PICTURES" || fail "a page did not open"
    else
        xwfb-run -c weston -- bash "${SOURCE:?}/tools/software-pages.sh" "$(command -v openstentor)" "$PICTURES" || fail "a page did not open"
    fi
}
