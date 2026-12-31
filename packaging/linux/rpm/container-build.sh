#!/bin/sh
# Builds the rpm of Fedora, of openSUSE or of RHEL 10 and its family inside a container of that system, as root, at the root of
# the sources. The same openstentor.spec for all, built offline from the vendored crates.
# Usage: VERSION=0.4.0 container-build.sh fedora|suse|rhel      the rpm goes to dist/
#   sources/openstentor-VERSION.tar.gz and sources/openstentor-VERSION-vendor.tar.gz are the ones of the release.
# The file names carry the system: openstentor-VERSION-1.fc44.ARCH.rpm, openstentor-VERSION-1.suse.ARCH.rpm and openstentor-VERSION-1.el10.ARCH.rpm.
set -eu

system=${1:?usage: container-build.sh fedora|suse|rhel}
: "${VERSION:?}"
top=$HOME/rpmbuild

case $system in
    suse)
        zypper --non-interactive install --no-recommends rpm-build cargo rust gcc python3 fontconfig-devel libxkbcommon-devel desktop-file-utils appstream-glib systemd-rpm-macros tar gzip
        set -- --define "dist .suse"
        ;;
    fedora | rhel)
        dnf install -y rpm-build cargo rust gcc python3 pkgconf-pkg-config fontconfig-devel libxkbcommon-devel desktop-file-utils libappstream-glib systemd-rpm-macros tar gzip
        set --
        ;;
    *) echo "unknown system $system" >&2; exit 1 ;;
esac
cargo --version

mkdir -p "$top/SOURCES" "$top/SPECS" dist
cp -n "sources/openstentor-$VERSION.tar.gz" "sources/openstentor-$VERSION-vendor.tar.gz" "$top/SOURCES/"
sed "s/^Version:.*/Version:        $VERSION/" packaging/linux/rpm/openstentor.spec >"$top/SPECS/openstentor.spec"
rpmbuild -bb --define "_topdir $top" "$@" "$top/SPECS/openstentor.spec"
cp -n "$top"/RPMS/*/openstentor-*.rpm dist/
ls -l dist
