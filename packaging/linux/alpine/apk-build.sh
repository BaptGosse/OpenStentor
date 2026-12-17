#!/bin/sh
# Makes the apk packages of OpenStentor from the musl archive of the release, inside Alpine, as root.
# Usage: apk-build.sh ARCHIVE VERSION ARCH OUTPUT_DIR
#   ARCHIVE      openstentor-VERSION-linux-musl-ARCH.tar.gz
#   VERSION      0.4.0, or 0.4.0-rc.1 (written 0.4.0_rc1 for apk)
#   OUTPUT_DIR   receives openstentor-VERSION-r0.ARCH.apk, openstentor-openrc-VERSION-r0.ARCH.apk and the public key
# Signed with the key of the project when APK_PRIVATE_KEY (a file) and APK_KEY_NAME are given, else with a key made
# for this run, which only this run trusts. Nothing is compiled.
set -eu

archive=${1:?usage: apk-build.sh ARCHIVE VERSION ARCH OUTPUT_DIR}
version=${2:?usage: apk-build.sh ARCHIVE VERSION ARCH OUTPUT_DIR}
arch=${3:?usage: apk-build.sh ARCHIVE VERSION ARCH OUTPUT_DIR}
out=${4:?usage: apk-build.sh ARCHIVE VERSION ARCH OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
apkver=$(printf '%s' "$version" | sed -E 's/-(alpha|beta|rc)\.?/_\1/')

apk add --no-cache alpine-sdk fontconfig libgcc >/dev/null
adduser -D builder
addgroup builder abuild
home=/home/builder
mkdir -p "$home/.abuild" "$home/pkg" "$out"
if [ -n "${APK_PRIVATE_KEY:-}" ]; then
    name=${APK_KEY_NAME:?APK_KEY_NAME names the public key}
    cp "$APK_PRIVATE_KEY" "$home/.abuild/$name.rsa"
    openssl rsa -in "$home/.abuild/$name.rsa" -pubout -out "$home/.abuild/$name.rsa.pub"
    echo "PACKAGER_PRIVKEY=$home/.abuild/$name.rsa" >"$home/.abuild/abuild.conf"
else
    name=openstentor-run
    openssl genrsa -out "$home/.abuild/$name.rsa" 4096
    openssl rsa -in "$home/.abuild/$name.rsa" -pubout -out "$home/.abuild/$name.rsa.pub"
    echo "PACKAGER_PRIVKEY=$home/.abuild/$name.rsa" >"$home/.abuild/abuild.conf"
fi
echo "PACKAGER=\"BaptGosse <baptgosse@users.noreply.github.com>\"" >>"$home/.abuild/abuild.conf"

cp "$archive" "$home/pkg/openstentor-$apkver-linux-musl-$arch.tar.gz"
cp "$here/openstentor.post-install" "$here/openstentor.post-upgrade" "$here/openstentor.post-deinstall" "$home/pkg/"
cp "$here/openstentor-guard.initd" "$here/../openstentor-guard-supervisor" "$home/pkg/"
sums=$(cd "$home/pkg" && sha512sum "openstentor-$apkver-linux-musl-$arch.tar.gz" openstentor-guard.initd openstentor-guard-supervisor | sed 's/^\([0-9a-f]*\)  \(.*\)$/\1  \2/')
sed -e "s/@VERSION@/$apkver/" "$here/APKBUILD" | awk -v sums="$sums" '/^sha512sums=/ { print "sha512sums=\"" sums "\""; next } { print }' >"$home/pkg/APKBUILD"
cp "$home/.abuild/$name.rsa.pub" /etc/apk/keys/
chown -R builder:builder "$home"

su builder -c "cd $home/pkg && CARCH=$arch abuild -F -d -P $home/repo"
for apk in "$home"/repo/*/"$arch"/*.apk; do
    base=$(basename "$apk" .apk)
    cp "$apk" "$out/$base.$arch.apk"
done
cp "$home/.abuild/$name.rsa.pub" "$out/$name.rsa.pub"
ls -l "$out"
