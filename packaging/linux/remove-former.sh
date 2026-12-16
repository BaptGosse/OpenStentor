#!/bin/sh
# Removes the program files that a version with the former name of OpenStentor left on this computer, when
# it was installed by hand (archive, `just install` or `just install-user`).
#
#   packaging/linux/remove-former.sh          the files in your home folder
#   sudo packaging/linux/remove-former.sh     the ones installed for every user
#
# It shows the list and asks first. Shows and settings are never touched, nor files that belong to a package.
# A guard that runs is not stopped: it ends when its console is unplugged.
set -eu

FORMER_NAME=opencaster
FORMER_ID=io.github.baptgosse.OpenCaster

program_files() {
    cat <<LIST
$1/bin/$FORMER_NAME
$1/libexec/$FORMER_NAME/$FORMER_NAME-guard
$1/libexec/$FORMER_NAME/$FORMER_NAME-guard-reload
$1/libexec/$FORMER_NAME/$FORMER_NAME-protect
$1/lib/udev/rules.d/70-$FORMER_NAME.rules
$1/lib/udev/rules.d/71-$FORMER_NAME-guard.rules
$1/lib/systemd/system/$FORMER_NAME-guard@.service
$1/share/applications/$FORMER_ID.desktop
$1/share/metainfo/$FORMER_ID.metainfo.xml
$1/share/icons/hicolor/scalable/apps/$FORMER_ID.svg
$1/share/icons/hicolor/symbolic/apps/$FORMER_ID-symbolic.svg
$1/share/licenses/$FORMER_NAME/LICENSE
$1/share/licenses/$FORMER_NAME/LICENSE-MIT
$1/share/licenses/$FORMER_NAME/LICENSE-APACHE
$1/share/licenses/$FORMER_NAME/TRADEMARKS.md
$1/share/man/man1/$FORMER_NAME.1
$1/share/bash-completion/completions/$FORMER_NAME
$1/share/zsh/site-functions/_$FORMER_NAME
$1/share/fish/vendor_completions.d/$FORMER_NAME.fish
LIST
}

candidates() {
    if [ "$(id -u)" -eq 0 ]; then
        program_files /usr/local
        program_files /usr
        cat <<LIST
/etc/udev/rules.d/70-$FORMER_NAME.rules
/etc/udev/rules.d/71-$FORMER_NAME-guard.rules
/etc/systemd/system/$FORMER_NAME-guard@.service
/etc/needrestart/conf.d/$FORMER_NAME-guard.conf
/usr/share/libalpm/hooks/90-$FORMER_NAME-guard.hook
LIST
    else
        program_files "${HOME:?}/.local"
        echo "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$FORMER_NAME.desktop"
    fi
}

owned() {
    { command -v rpm && rpm -qf "$1"; } >/dev/null 2>&1 && return 0
    { command -v dpkg && dpkg -S "$1"; } >/dev/null 2>&1 && return 0
    { command -v pacman && pacman -Qo "$1"; } >/dev/null 2>&1
}

files=$(candidates | while IFS= read -r file; do
    [ -f "$file" ] || continue
    if owned "$file"; then
        echo "$file belongs to a package: remove that package instead." >&2
    else
        printf '%s\n' "$file"
    fi
done)
if [ -z "$files" ]; then
    echo "Nothing of the former version was found."
    exit 0
fi
printf 'These files will be removed:\n%s\nGo on? [y/N] ' "$files"
read -r answer
case $answer in y | Y | yes) ;; *) echo "Nothing was removed."; exit 0 ;; esac
printf '%s\n' "$files" | while IFS= read -r file; do
    rm -f -- "$file"
done
if [ "$(id -u)" -eq 0 ]; then
    [ ! -d /run/systemd/system ] || systemctl daemon-reload || :
    [ ! -e /run/udev/control ] || udevadm control --reload || :
fi
echo "Done."
