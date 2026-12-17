#!/usr/bin/env bash
# Builds one part of the static package repositories, signed, from a folder of packages.
#
# Usage: build.sh STEP --packages DIR --previous DIR --out DIR [--site DIR]
#   STEP      rpm, deb, arch, package, aur or check
#   --packages  folder (searched recursively) with the packages of one release
#   --previous  tree of the last publication, with rpm/, deb/ and arch/; may be missing or empty
#   --out       empty folder where the step writes its part (rpm/, deb/ or arch/; package: the .pkg.tar.zst
#               files of the release; aur: one folder per AUR package); check reads the assembled tree here
#   --site      check only: the rest of the site, counted in the size limit of GitHub Pages
#
# Environment:
#   REPOSITORY_SIGNING_KEY          armored private key (the signing subkey is enough); not read by check
#   REPOSITORY_SIGNING_PASSPHRASE   its passphrase, when it has one
#   GNUPGHOME                       an empty folder for the keyring; a new one is made when unset
#   RESIGN_OLD=yes                  sign again the packages of the previous tree (after a change of key)
#   ARCH_GUARD_HOOK                 the pacman hook of the freeze guard (default: packaging/linux/arch/)
#                                   the aur step also reads the source and vendored-crates archives of the release
#   every name of settings.env      overrides the value of that file
#
# Tools: rpm step: createrepo_c rpm rpm-build rpm-sign gnupg2 (Fedora).
#        deb step: apt-utils dpkg gnupg gpgv gzip xz-utils (Debian, Ubuntu).
#        arch step: pacman makepkg repo-add zstd gnupg util-linux (Arch Linux).
#        package and aur steps: makepkg (Arch Linux); they need no key and do not compile anything.
#        check: gnupg, coreutils, and rpm to look inside the rpm packages.
# The steps do not need each other: run each one where its tools are, then assemble the folders.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=packaging/repository/lib.sh
. "$here/lib.sh"
load_settings

usage() {
    sed -n '2,/^set -euo/p' "${BASH_SOURCE[0]}" | sed '$d' | sed 's/^# \{0,1\}//'
    exit 2
}

[ $# -ge 1 ] || usage
STEP=$1
shift
PACKAGES= PREVIOUS= OUT= SITE=
while [ $# -gt 0 ]; do
    case $1 in
        --packages) PACKAGES=${2:?--packages needs a folder}; shift 2 ;;
        --previous) PREVIOUS=${2:?--previous needs a folder}; shift 2 ;;
        --out) OUT=${2:?--out needs a folder}; shift 2 ;;
        --site) SITE=${2:?--site needs a folder}; shift 2 ;;
        *) usage ;;
    esac
done
[ -n "$OUT" ] || die "--out is required"
if [ "$STEP" != check ]; then
    [ -d "$PACKAGES" ] || die "--packages must be an existing folder"
fi

BASE=$REPOSITORY_BASE_URL
case $BASE in http://* | https://*) ;; *) die "REPOSITORY_BASE_URL must start with http:// or https://" ;; esac
[[ $BASE != */ ]] || die "REPOSITORY_BASE_URL must not end with a slash"
[[ $REPOSITORY_CONFIG_REVISION =~ ^[0-9]+$ ]] || die "REPOSITORY_CONFIG_REVISION must be a number"

prepare_out() {
    [ ! -e "$OUT/$1" ] || die "$OUT/$1 exists already: give an empty output folder"
    mkdir -p "$OUT/$1"
}

previous_has() {
    [ -n "$PREVIOUS" ] && [ -d "$PREVIOUS/$1" ]
}

list_files() {
    local folder=$1
    shift
    [ -d "$folder" ] || return 0
    find "$folder" -type f "$@" | sort
}

missing_arches() {
    local list=$1 arch
    shift
    for arch in $list; do
        printf '%s\n' "$@" | grep -qx "$arch" || printf '%s ' "$arch"
    done
}

# ---------------------------------------------------------------------------------------------
# rpm

rpm_repo_file() {
    local key=$1
    cat <<EOF
[$REPOSITORY_ID]
name=OpenStentor
baseurl=$BASE/rpm/\$basearch
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=$key
EOF
}

build_release_rpm() {
    local work=$1 top=$1/rpmbuild
    mkdir -p "$top/SOURCES" "$top/SPECS" "$top/RPMS" "$top/BUILD" "$top/BUILDROOT" "$top/SRPMS"
    rpm_repo_file "file:///etc/pki/rpm-gpg/RPM-GPG-KEY-$REPOSITORY_ID" >"$top/SOURCES/$REPOSITORY_ID.repo"
    cp "$OUT/rpm/$REPOSITORY_ID.asc" "$top/SOURCES/RPM-GPG-KEY-$REPOSITORY_ID"
    cat >"$top/SPECS/release.spec" <<EOF
Name:           $RELEASE_PACKAGE_NAME
Version:        $REPOSITORY_CONFIG_REVISION
Release:        1
Summary:        Address and signing key of the OpenStentor repository
License:        $PACKAGE_LICENSE
URL:            https://github.com/$GITHUB_REPOSITORY
BuildArch:      noarch
Source0:        $REPOSITORY_ID.repo
Source1:        RPM-GPG-KEY-$REPOSITORY_ID

%description
The configuration of the OpenStentor repository: its address and the key that signs it. Updating this
package moves the computer to a new address or a new key without any other step.

%install
install -Dm644 %{SOURCE0} %{buildroot}%{_sysconfdir}/yum.repos.d/$REPOSITORY_ID.repo
install -Dm644 %{SOURCE1} %{buildroot}%{_sysconfdir}/pki/rpm-gpg/RPM-GPG-KEY-$REPOSITORY_ID

%files
%config %{_sysconfdir}/yum.repos.d/$REPOSITORY_ID.repo
%{_sysconfdir}/pki/rpm-gpg/RPM-GPG-KEY-$REPOSITORY_ID
EOF
    rpmbuild -bb --quiet --define "_topdir $top" --define '_binary_payload w19.zstdio' "$top/SPECS/release.spec" >&2
}

# Prints "name TAB version TAB arch" for an rpm.
rpm_identity() {
    rpm -qp --qf '%{NAME}\t%{VERSION}-%{RELEASE}\t%{ARCH}\n' "$1" 2>/dev/null || die "cannot read $1"
}

rpm_candidates() {
    local priority=$1 file name version arch a
    shift
    for file; do
        IFS=$TAB read -r name version arch < <(rpm_identity "$file")
        if [ "$arch" = noarch ]; then
            for a in $REQUIRED_RPM_ARCHES; do
                printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$a" "$version" "$file" "$priority"
            done
        else
            printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$arch" "$version" "$file" "$priority"
        fi
    done
}

rpm_sign_one() {
    local file=$1
    local -a opts=(--define "_gpg_name $KEY_FPR" --define "_gpg_path $GNUPGHOME")
    if [ -n "$PASSFILE" ]; then
        opts+=(--define "_gpg_sign_cmd_extra_args --batch --pinentry-mode loopback --passphrase-file $PASSFILE")
    fi
    rpmsign "${opts[@]}" --delsign "$file" >/dev/null 2>&1 || true
    rpmsign "${opts[@]}" --addsign "$file" >/dev/null || die "cannot sign $file"
}

# Every package must carry a signature that the given public key checks.
rpm_verify() {
    local key=$1 file db output
    shift
    db=$(mktemp -d)
    rpmkeys --dbpath "$db" --import "$key" >/dev/null 2>&1 || die "rpm cannot import $key"
    for file; do
        if ! output=$(rpmkeys --dbpath "$db" --define '_pkgverify_level signature' --checksig "$file" 2>&1); then
            die "unsigned or badly signed rpm: $file ($output)"
        fi
        case $output in *"signatures OK"* | *"signature OK"*) ;; *) die "no valid signature on $file ($output)" ;; esac
    done
}

step_rpm() {
    need rpm rpmsign rpmkeys rpmbuild createrepo_c gpg
    setup_gpg
    prepare_out rpm
    local dir=$OUT/rpm work arch path target
    work=$(mktemp -d)
    export_public_key "$dir"
    build_release_rpm "$work"

    local -a fresh=() old=()
    mapfile -t fresh < <(list_files "$PACKAGES" -name '*.rpm' ! -name '*.src.rpm'; list_files "$work/rpmbuild/RPMS" -name '*.rpm')
    if previous_has rpm; then
        mapfile -t old < <(list_files "$PREVIOUS/rpm" -name '*.rpm')
    fi
    [ ${#fresh[@]} -gt 0 ] || die "no rpm package in $PACKAGES"
    {
        rpm_candidates 2 "${fresh[@]}"
        if [ ${#old[@]} -gt 0 ]; then rpm_candidates 1 "${old[@]}"; fi
    } >"$work/candidates.tsv"

    mkdir -p "$work/signed"
    local -a kept=()
    while IFS=$TAB read -r arch path; do
        mkdir -p "$dir/$arch"
        cp -n "$path" "$dir/$arch/"
        target=$dir/$arch/$(basename "$path")
        kept+=("$target")
        case $path in
            "$PREVIOUS"/*) ;;
            *) rpm_sign_one "$target" ;;
        esac
    done < <(keep_newest <"$work/candidates.tsv")

    local file
    if [ "${RESIGN_OLD:-no}" = yes ]; then
        for file in "${kept[@]}"; do
            (rpm_verify "$dir/$REPOSITORY_ID.asc" "$file") >/dev/null 2>&1 || rpm_sign_one "$file"
        done
    fi
    rpm_verify "$dir/$REPOSITORY_ID.asc" "${kept[@]}"

    for arch in $REQUIRED_RPM_ARCHES; do
        compgen -G "$dir/$arch/$PACKAGE_NAME-[0-9]*.rpm" >/dev/null || die "no $PACKAGE_NAME rpm for $arch: the build of that processor is missing"
    done
    for path in "$dir"/*/; do
        arch=$(basename "$path")
        createrepo_c --quiet "$path" >&2
        sign_detached "$path/repodata/repomd.xml" "$path/repodata/repomd.xml.asc" armor
    done
    rpm_repo_file "$BASE/rpm/$REPOSITORY_ID.asc" >"$dir/$REPOSITORY_ID.repo"
    note "rpm: $(find "$dir" -name '*.rpm' | wc -l) packages in $dir"
}

# ---------------------------------------------------------------------------------------------
# deb

deb_sources_file() {
    cat <<EOF
Types: deb
URIs: $BASE/deb
Suites: stable
Components: main
Signed-By: /etc/apt/keyrings/$REPOSITORY_ID.gpg
EOF
}

build_release_deb() {
    local tree=$1/release-deb out=$2
    mkdir -p "$tree/DEBIAN" "$tree/etc/apt/sources.list.d" "$tree/etc/apt/keyrings" "$out"
    deb_sources_file >"$tree/etc/apt/sources.list.d/$REPOSITORY_ID.sources"
    cp "$OUT/deb/$REPOSITORY_ID.gpg" "$tree/etc/apt/keyrings/$REPOSITORY_ID.gpg"
    chmod 0644 "$tree/etc/apt/sources.list.d/$REPOSITORY_ID.sources" "$tree/etc/apt/keyrings/$REPOSITORY_ID.gpg"
    echo "/etc/apt/sources.list.d/$REPOSITORY_ID.sources" >"$tree/DEBIAN/conffiles"
    cat >"$tree/DEBIAN/control" <<EOF
Package: $RELEASE_PACKAGE_NAME
Version: $REPOSITORY_CONFIG_REVISION
Architecture: all
Maintainer: BaptGosse <baptgosse@users.noreply.github.com>
Section: misc
Priority: optional
Homepage: https://github.com/$GITHUB_REPOSITORY
Description: Address and signing key of the OpenStentor repository
 The configuration of the OpenStentor repository: its address and the key that
 signs it. Updating this package moves the computer to a new address or a new
 key without any other step.
EOF
    dpkg-deb --root-owner-group --build "$tree" "$out/${RELEASE_PACKAGE_NAME}_${REPOSITORY_CONFIG_REVISION}_all.deb" >&2
}

deb_candidates() {
    local priority=$1 file name version arch
    shift
    for file; do
        IFS=$TAB read -r name version arch < <(dpkg-deb -W --showformat='${Package}\t${Version}\t${Architecture}\n' "$file")
        printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$arch" "$version" "$file" "$priority"
    done
}

step_deb() {
    need dpkg-deb apt-ftparchive gpg gpgv gzip xz
    setup_gpg
    prepare_out deb
    local dir=$OUT/deb work arch path name
    work=$(mktemp -d)
    export_public_key "$dir"
    build_release_deb "$work" "$work/release"

    local -a fresh=() old=()
    mapfile -t fresh < <(list_files "$PACKAGES" -name '*.deb'; list_files "$work/release" -name '*.deb')
    if previous_has deb; then
        mapfile -t old < <(list_files "$PREVIOUS/deb/pool" -name '*.deb')
    fi
    [ ${#fresh[@]} -gt 0 ] || die "no deb package in $PACKAGES"
    {
        deb_candidates 2 "${fresh[@]}"
        if [ ${#old[@]} -gt 0 ]; then deb_candidates 1 "${old[@]}"; fi
    } >"$work/candidates.tsv"

    local -a arches=()
    while IFS=$TAB read -r arch path; do
        name=$(dpkg-deb -f "$path" Package)
        mkdir -p "$dir/pool/main/${name:0:1}/$name"
        cp -n "$path" "$dir/pool/main/${name:0:1}/$name/"
        if [ "$arch" != all ]; then arches+=("$arch"); fi
    done < <(keep_newest <"$work/candidates.tsv")
    # shellcheck disable=SC2206
    arches+=($REQUIRED_DEB_ARCHES)
    mapfile -t arches < <(printf '%s\n' "${arches[@]}" | sort -u)

    local suite=$dir/dists/stable packages
    for arch in "${arches[@]}"; do
        packages=$suite/main/binary-$arch
        mkdir -p "$packages"
        (cd "$dir" && apt-ftparchive --arch "$arch" packages pool) >"$packages/Packages" 2>/dev/null
        grep -q "^Package: $PACKAGE_NAME\$" "$packages/Packages" || die "no $PACKAGE_NAME deb for $arch: the build of that processor is missing"
        gzip -9 -n -c "$packages/Packages" >"$packages/Packages.gz"
        xz -9 -c "$packages/Packages" >"$packages/Packages.xz"
    done
    for arch in $REQUIRED_DEB_ARCHES; do
        [ -s "$suite/main/binary-$arch/Packages" ] || die "no Packages file for $arch"
    done
    apt-ftparchive \
        -o APT::FTPArchive::Release::Origin=OpenStentor \
        -o APT::FTPArchive::Release::Label=OpenStentor \
        -o APT::FTPArchive::Release::Suite=stable \
        -o APT::FTPArchive::Release::Codename=stable \
        -o "APT::FTPArchive::Release::Architectures=${arches[*]}" \
        -o APT::FTPArchive::Release::Components=main \
        -o "APT::FTPArchive::Release::Description=OpenStentor packages" \
        release "$suite" >"$work/Release"
    cp "$work/Release" "$suite/Release"
    gpg "${GPG_OPTS[@]}" --local-user "$KEY_FPR" --clearsign --output "$suite/InRelease" "$suite/Release" || die "cannot sign the Release file"
    sign_detached "$suite/Release" "$suite/Release.gpg" armor
    gpgv --keyring "$dir/$REPOSITORY_ID.gpg" "$suite/InRelease" >"$work/gpgv.log" 2>&1 || die "InRelease is not signed by the exported key: $(tr '\n' ' ' <"$work/gpgv.log")"
    deb_sources_file >"$dir/$REPOSITORY_ID.sources"
    note "deb: $(find "$dir/pool" -name '*.deb' | wc -l) packages in $dir"
}

# ---------------------------------------------------------------------------------------------
# arch

arch_candidates() {
    local priority=$1 file base stem arch release version name a
    shift
    for file; do
        base=$(basename "$file")
        stem=${base%.pkg.tar.zst}
        arch=${stem##*-}
        stem=${stem%-*}
        release=${stem##*-}
        stem=${stem%-*}
        version=${stem##*-}
        name=${stem%-*}
        if [ "$arch" = any ]; then
            for a in $REQUIRED_ARCH_ARCHES; do
                printf '%s\t%s\t%s-%s\t%s\t%s\n' "$name" "$a" "$version" "$release" "$file" "$priority"
            done
        else
            printf '%s\t%s\t%s-%s\t%s\t%s\n' "$name" "$arch" "$version" "$release" "$file" "$priority"
        fi
    done
}

arch_as_builder() {
    if [ "$(id -u)" = 0 ]; then
        runuser -u builder -- "$@"
    else
        "$@"
    fi
}

find_tarball() {
    local found
    found=$(find "$PACKAGES" -type f -name "$PACKAGE_NAME-$1-linux-$2.tar.gz" | head -n 1)
    [ -n "$found" ] || die "no $PACKAGE_NAME-$1-linux-$2.tar.gz in $PACKAGES"
    printf '%s\n' "$found"
}

render_bin_pkgbuild() {
    local variant=$1 version=$2 hook=$3
    shift 3
    local arches=("$@") pkgname=$PACKAGE_NAME arch tarball sum
    local pkgver=${version//-/_}
    local former="'opencaster<0.2'" # FORMER name
    [ "$variant" = aur ] && pkgname=$PACKAGE_NAME-bin
    {
        echo "# Maintainer: BaptGosse <baptgosse@users.noreply.github.com>"
        echo "pkgname=$pkgname"
        echo "pkgver=$pkgver"
        echo "pkgrel=1"
        echo "pkgdesc='Unofficial desktop companion for RØDECaster Pro II consoles'"
        echo "arch=(${arches[*]})"
        echo "url='https://github.com/$GITHUB_REPOSITORY'"
        echo "license=('$PACKAGE_LICENSE')"
        echo "depends=(glibc gcc-libs fontconfig libxkbcommon ffmpeg pipewire udisks2 xdg-utils hicolor-icon-theme)"
        echo "optdepends=('zenity: file dialogs on GNOME and others'"
        echo "            'kdialog: file dialogs on KDE'"
        echo "            'pipewire-pulse: audio for applications that expect PulseAudio')"
        if [ "$variant" = aur ]; then
            echo "provides=($PACKAGE_NAME=$pkgver)"
            echo "conflicts=($PACKAGE_NAME $former)"
        else
            echo "replaces=($former)"
            echo "conflicts=($former)"
        fi
        echo "options=(!strip !debug)"
        echo "source=(\"$PACKAGE_NAME-$version-guard.hook::https://raw.githubusercontent.com/$GITHUB_REPOSITORY/v$version/packaging/linux/arch/90-openstentor-guard.hook\")"
        sum=$(sha256sum "$hook" | cut -d' ' -f1)
        echo "sha256sums=('$sum')"
        for arch in "${arches[@]}"; do
            tarball=$PACKAGE_NAME-$version-linux-$arch.tar.gz
            echo "source_$arch=(\"$tarball::https://github.com/$GITHUB_REPOSITORY/releases/download/v$version/$tarball\")"
            sum=$(sha256sum "$(find_tarball "$version" "$arch")" | cut -d' ' -f1)
            echo "sha256sums_$arch=('$sum')"
        done
        cat <<EOF

package() {
  cd "\$srcdir"
  install -d "\$pkgdir/usr"
  cp -a usr/. "\$pkgdir/usr/"
  install -Dm644 "$PACKAGE_NAME-$version-guard.hook" "\$pkgdir/usr/share/libalpm/hooks/90-openstentor-guard.hook"
}
EOF
    }
}

render_release_pkgbuild() {
    local sums=$1
    cat <<EOF
# Maintainer: BaptGosse <baptgosse@users.noreply.github.com>
pkgname=$RELEASE_PACKAGE_NAME
pkgver=$REPOSITORY_CONFIG_REVISION
pkgrel=1
pkgdesc='Address and signing key of the OpenStentor repository'
arch=(any)
url='https://github.com/$GITHUB_REPOSITORY'
license=('$PACKAGE_LICENSE')
install=$REPOSITORY_ID.install
backup=(etc/pacman.d/$REPOSITORY_ID-mirrorlist)
source=($REPOSITORY_ID.gpg $REPOSITORY_ID-trusted $REPOSITORY_ID-revoked $REPOSITORY_ID-mirrorlist $REPOSITORY_ID.install)
sha256sums=($sums)

package() {
  install -Dm644 $REPOSITORY_ID.gpg "\$pkgdir/usr/share/pacman/keyrings/$REPOSITORY_ID.gpg"
  install -Dm644 $REPOSITORY_ID-trusted "\$pkgdir/usr/share/pacman/keyrings/$REPOSITORY_ID-trusted"
  install -Dm644 $REPOSITORY_ID-revoked "\$pkgdir/usr/share/pacman/keyrings/$REPOSITORY_ID-revoked"
  install -Dm644 $REPOSITORY_ID-mirrorlist "\$pkgdir/etc/pacman.d/$REPOSITORY_ID-mirrorlist"
}
EOF
}

# Runs makepkg for one folder as the unprivileged user, for the processor CARCH.
arch_makepkg() {
    local folder=$1 carch=$2 conf=$3
    arch_as_builder bash -c 'cd "$1" && makepkg --config "$2" --nodeps --noconfirm --nocheck --force >&2' _ "$folder" "$conf" \
        || die "makepkg failed in $folder for $carch"
}

guard_hook() {
    local hook=${ARCH_GUARD_HOOK:-$here/../linux/arch/90-openstentor-guard.hook}
    [ -s "$hook" ] || die "the pacman hook of the freeze guard is missing ($hook): the package would not start the guard"
    printf '%s\n' "$hook"
}

# Sets WORK (a scratch folder the builder can write) and CONF (a makepkg.conf that stores packages in WORK/built).
arch_workspace() {
    WORK=$(mktemp -d)
    chmod 755 "$WORK"
    if [ "$(id -u)" = 0 ]; then
        id builder >/dev/null 2>&1 || useradd --create-home builder
        chown builder "$WORK"
    fi
    CONF=$WORK/makepkg.conf
    mkdir -p "$WORK/built"
    chmod 777 "$WORK/built"
    {
        cat /etc/makepkg.conf
        echo "PKGDEST=$WORK/built"
        echo "PACKAGER='OpenStentor repositories <baptgosse@users.noreply.github.com>'"
    } >"$CONF"
    chmod 644 "$CONF"
}

# Fills VERSIONS (version to processors) from the Linux archives of PACKAGES, and NEWEST with the highest version.
arch_versions() {
    local -a tarballs=()
    mapfile -t tarballs < <(list_files "$PACKAGES" -name "$PACKAGE_NAME-*-linux-*.tar.gz" ! -name "*-linux-musl-*")
    [ ${#tarballs[@]} -gt 0 ] || die "no $PACKAGE_NAME-VERSION-linux-ARCH.tar.gz in $PACKAGES"
    declare -gA VERSIONS=()
    local tarball base arch version
    for tarball in "${tarballs[@]}"; do
        base=$(basename "$tarball" .tar.gz)
        base=${base#"$PACKAGE_NAME"-}
        arch=${base##*-linux-}
        version=${base%-linux-*}
        case $arch in x86_64 | aarch64) VERSIONS[$version]+="$arch " ;; esac
    done
    [ ${#VERSIONS[@]} -gt 0 ] || die "no x86_64 or aarch64 archive in $PACKAGES"
    NEWEST=$(printf '%s\n' "${!VERSIONS[@]}" | sort -V | tail -n 1)
}

# Makes the package of every version and processor of VERSIONS into WORK/built.
arch_bin_packages() {
    local hook=$1 version arch build
    for version in "${!VERSIONS[@]}"; do
        for arch in ${VERSIONS[$version]}; do
            build=$WORK/build-$version-$arch
            mkdir -p "$build"
            cp "$(find_tarball "$version" "$arch")" "$build/"
            cp "$hook" "$build/$PACKAGE_NAME-$version-guard.hook"
            render_bin_pkgbuild repo "$version" "$hook" "$arch" >"$build/PKGBUILD"
            sed "s/^CARCH=.*/CARCH=\"$arch\"/" "$CONF" >"$build/makepkg.conf"
            chmod -R a+rX "$build"
            chown -R builder "$build" 2>/dev/null || true
            arch_makepkg "$build" "$arch" "$build/makepkg.conf"
        done
    done
}

# The package of the release, unsigned, for each processor: what Builds attaches to the release.
step_package() {
    need makepkg bsdtar sha256sum zstd
    [ -z "$(ls -A "$OUT" 2>/dev/null)" ] || die "$OUT must be empty"
    mkdir -p "$OUT"
    local hook arch
    hook=$(guard_hook)
    arch_workspace
    arch_versions
    VERSIONS=([$NEWEST]="${VERSIONS[$NEWEST]}")
    for arch in $REQUIRED_ARCH_ARCHES; do
        case " ${VERSIONS[$NEWEST]}" in *" $arch "*) ;; *) die "no $PACKAGE_NAME-$NEWEST-linux-$arch.tar.gz in $PACKAGES" ;; esac
    done
    arch_bin_packages "$hook"
    for arch in $REQUIRED_ARCH_ARCHES; do
        compgen -G "$WORK/built/$PACKAGE_NAME-${NEWEST//-/_}-*-$arch.pkg.tar.zst" >/dev/null || die "no package made for $arch"
    done
    cp -n "$WORK"/built/*.pkg.tar.zst "$OUT/"
    note "package: $(find "$OUT" -name '*.pkg.tar.zst' | wc -l) files in $OUT"
}

step_arch() {
    need makepkg repo-add zstd gpg sha256sum bsdtar
    setup_gpg
    prepare_out arch
    local dir=$OUT/arch arch path name version hook
    export_public_key "$dir"
    hook=$(guard_hook)
    arch_workspace
    local work=$WORK conf=$CONF
    arch_versions
    arch_bin_packages "$hook"

    local release=$work/build-release
    mkdir -p "$release"
    gpg --batch --export "$KEY_FPR" >"$release/$REPOSITORY_ID.gpg"
    echo "$KEY_FPR:4:" >"$release/$REPOSITORY_ID-trusted"
    : >"$release/$REPOSITORY_ID-revoked"
    {
        echo "# Address of the OpenStentor repository. The package $RELEASE_PACKAGE_NAME updates it."
        echo "Server = $BASE/arch/\$arch"
    } >"$release/$REPOSITORY_ID-mirrorlist"
    cat >"$release/$REPOSITORY_ID.install" <<EOF
post_install() {
  pacman-key --populate $REPOSITORY_ID
  pacman-key --lsign-key $KEY_FPR
}

post_upgrade() {
  post_install
}
EOF
    local sums
    sums=$(for f in "$REPOSITORY_ID.gpg" "$REPOSITORY_ID-trusted" "$REPOSITORY_ID-revoked" "$REPOSITORY_ID-mirrorlist" "$REPOSITORY_ID.install"; do
        printf "'%s' " "$(sha256sum "$release/$f" | cut -d' ' -f1)"
    done)
    render_release_pkgbuild "$sums" >"$release/PKGBUILD"
    sed "s/^CARCH=.*/CARCH=\"x86_64\"/" "$conf" >"$release/makepkg.conf"
    chmod -R a+rX "$release"
    chown -R builder "$release" 2>/dev/null || true
    arch_makepkg "$release" any "$release/makepkg.conf"

    local -a fresh=() old=()
    mapfile -t fresh < <(list_files "$work/built" -name '*.pkg.tar.zst')
    if previous_has arch; then
        mapfile -t old < <(list_files "$PREVIOUS/arch" -path "$PREVIOUS/arch/*/*.pkg.tar.zst")
    fi
    {
        arch_candidates 2 "${fresh[@]}"
        if [ ${#old[@]} -gt 0 ]; then arch_candidates 1 "${old[@]}"; fi
    } >"$work/candidates.tsv"

    while IFS=$TAB read -r arch path; do
        mkdir -p "$dir/$arch"
        cp -n "$path" "$dir/$arch/"
        case $path in
            "$PREVIOUS"/*)
                if [ "${RESIGN_OLD:-no}" = yes ]; then
                    sign_detached "$dir/$arch/$(basename "$path")" "$dir/$arch/$(basename "$path").sig"
                else
                    [ ! -e "$path.sig" ] || cp -n "$path.sig" "$dir/$arch/"
                    [ -e "$dir/$arch/$(basename "$path").sig" ] || die "$path has no signature file"
                fi
                ;;
            *) sign_detached "$dir/$arch/$(basename "$path")" "$dir/$arch/$(basename "$path").sig" ;;
        esac
    done < <(keep_newest <"$work/candidates.tsv")

    for arch in $REQUIRED_ARCH_ARCHES; do
        compgen -G "$dir/$arch/$PACKAGE_NAME-[0-9]*-$arch.pkg.tar.zst" >/dev/null || die "no $PACKAGE_NAME package for $arch: the build of that processor is missing"
    done

    local -a latest=()
    for arch in "$dir"/*/; do
        arch=$(basename "$arch")
        latest=()
        while IFS=$TAB read -r target path; do
            if [ "$target" = "$arch" ]; then latest+=("$path"); fi
        done < <(arch_candidates 1 "$dir/$arch"/*.pkg.tar.zst | keep_latest)
        (cd "$dir/$arch" && repo-add --quiet "$REPOSITORY_ID.db.tar.zst" "${latest[@]##*/}" >&2)
        local table
        for table in db files; do
            cp --remove-destination "$dir/$arch/$REPOSITORY_ID.$table.tar.zst" "$dir/$arch/$REPOSITORY_ID.$table"
            sign_detached "$dir/$arch/$REPOSITORY_ID.$table.tar.zst" "$dir/$arch/$REPOSITORY_ID.$table.tar.zst.sig"
            cp "$dir/$arch/$REPOSITORY_ID.$table.tar.zst.sig" "$dir/$arch/$REPOSITORY_ID.$table.sig"
        done
    done

    local newest_release first_arch
    read -r first_arch _ <<<"$REQUIRED_ARCH_ARCHES"
    newest_release=$(list_files "$dir/$first_arch" -name "$RELEASE_PACKAGE_NAME-*-any.pkg.tar.zst" | sort -V | tail -n 1)
    [ -n "$newest_release" ] || die "the release package is missing from the repository"
    cp "$newest_release" "$dir/$RELEASE_PACKAGE_NAME.pkg.tar.zst"
    cp "$newest_release.sig" "$dir/$RELEASE_PACKAGE_NAME.pkg.tar.zst.sig"

    {
        echo "[$REPOSITORY_ID]"
        echo "Include = /etc/pacman.d/$REPOSITORY_ID-mirrorlist"
    } >"$dir/pacman.conf"

    note "arch: $(find "$dir" -name '*.pkg.tar.zst' | wc -l) packages in $dir"
}

find_asset() {
    local found
    found=$(find "$PACKAGES" -type f -name "$1" | head -n 1)
    [ -n "$found" ] || die "no $1 in $PACKAGES"
    printf '%s\n' "$found"
}

# The PKGBUILD of the source package: the committed one, with the version and the checksums of the release.
render_source_pkgbuild() {
    local version=$1 sums=$2 template=$here/../linux/arch/PKGBUILD
    [ -s "$template" ] || die "$template is missing"
    [[ $version != *-* ]] || die "the PKGBUILD of the source package does not handle the pre-release version $version"
    awk -v version="$version" -v sums="$sums" '
        /^pkgver=/ { print "pkgver=" version; n++; next }
        /^pkgrel=/ { print "pkgrel=1"; next }
        /^sha256sums=/ { print "sha256sums=(" sums ")"; s++; next }
        { print }
        END { if (n != 1 || s != 1) exit 1 }' "$template" || die "$template must hold one pkgver= and one sha256sums= line"
}

# The two AUR packages of the newest release, one folder each: PKGBUILD, .SRCINFO and the licence files.
# No key is needed: nothing is signed, nothing is pushed here (aur-publish.sh does that).
step_aur() {
    need makepkg sha256sum awk
    prepare_out aur
    local aur=$OUT/aur arch hook version sums folder
    hook=$(guard_hook)
    arch_workspace
    arch_versions
    version=$NEWEST
    for arch in $REQUIRED_ARCH_ARCHES; do
        case " ${VERSIONS[$version]}" in *" $arch "*) ;; *) die "no $PACKAGE_NAME-$version-linux-$arch.tar.gz in $PACKAGES" ;; esac
    done
    sums="'$(sha256sum "$(find_asset "$PACKAGE_NAME-$version.tar.gz")" | cut -d' ' -f1)' '$(sha256sum "$(find_asset "$PACKAGE_NAME-$version-vendor.tar.gz")" | cut -d' ' -f1)'"
    mkdir -p "$aur/$PACKAGE_NAME" "$aur/$PACKAGE_NAME-bin"
    render_source_pkgbuild "$version" "$sums" >"$aur/$PACKAGE_NAME/PKGBUILD"
    # shellcheck disable=SC2086
    render_bin_pkgbuild aur "$version" "$hook" $REQUIRED_ARCH_ARCHES >"$aur/$PACKAGE_NAME-bin/PKGBUILD"
    for folder in "$aur/$PACKAGE_NAME" "$aur/$PACKAGE_NAME-bin"; do
        cp -r "$here/../linux/arch/aur/." "$folder/"
        chmod 777 "$folder"
        chmod 666 "$folder/PKGBUILD"
        arch_as_builder bash -c 'cd "$1" && makepkg --printsrcinfo > .SRCINFO' _ "$folder" || die "cannot write .SRCINFO in $folder"
    done
    note "aur: $PACKAGE_NAME and $PACKAGE_NAME-bin $version in $aur"
}

# ---------------------------------------------------------------------------------------------
# check

step_check() {
    need gpg du awk sort
    local tree=$OUT home arch good=0 file fpr
    [ -d "$tree" ] || die "$tree is not a folder"
    local part
    for part in rpm deb arch; do
        [ -d "$tree/$part" ] || die "$part/ is missing from the tree"
    done
    home=$(mktemp -d)
    chmod 700 "$home"

    for file in "$tree/rpm/$REPOSITORY_ID.asc" "$tree/arch/$REPOSITORY_ID.asc"; do
        [ -s "$file" ] || die "$file is missing"
    done
    [ -s "$tree/deb/$REPOSITORY_ID.gpg" ] || die "$tree/deb/$REPOSITORY_ID.gpg is missing"
    local first=
    for file in "$tree/rpm/$REPOSITORY_ID.asc" "$tree/arch/$REPOSITORY_ID.asc" "$tree/deb/$REPOSITORY_ID.gpg"; do
        fpr=$(gpg --homedir "$home" --batch --show-keys --with-colons "$file" | awk -F: '$1=="fpr"{print $10; exit}')
        is_fingerprint "$fpr" || die "no key in $file"
        [ -n "$first" ] || first=$fpr
        [ "$fpr" = "$first" ] || die "the three public keys differ: $file is $fpr, expected $first"
    done
    if is_fingerprint "${REPOSITORY_KEY_FINGERPRINT:-}"; then
        [ "$first" = "$REPOSITORY_KEY_FINGERPRINT" ] || die "the repositories are signed with $first, settings.env says $REPOSITORY_KEY_FINGERPRINT"
    else
        note "warning: REPOSITORY_KEY_FINGERPRINT is not set in settings.env"
    fi
    gpg --homedir "$home" --batch --import "$tree/rpm/$REPOSITORY_ID.asc" >/dev/null 2>&1

    local now soon
    now=$(date +%s)
    soon=$((now + 90 * 86400))
    while IFS=: read -r kind _ _ _ _ _ _ expires _; do
        case $kind in pub | sub)
            if [ -n "$expires" ] && [ "$expires" -lt "$now" ]; then die "a key of the repository has expired"; fi
            if [ -n "$expires" ] && [ "$expires" -lt "$soon" ]; then note "warning: a key of the repository expires within 90 days: renew it (docs/repositories.md)"; fi
            ;;
        esac
    done < <(gpg --homedir "$home" --batch --list-keys --with-colons)

    verify_file() {
        local sig=$1 data=$2
        [ -s "$sig" ] || die "$sig is missing"
        gpg --homedir "$home" --batch --status-fd 1 --verify "$sig" "$data" 2>/dev/null | grep -q '^\[GNUPG:\] VALIDSIG' || die "bad signature: $sig"
        good=$((good + 1))
    }

    local arches
    arches=$(find "$tree/rpm" -mindepth 1 -maxdepth 1 -type d -printf '%f\n')
    # shellcheck disable=SC2046,SC2086
    [ -z "$(missing_arches "$REQUIRED_RPM_ARCHES" $arches)" ] || die "rpm: missing processors: $(missing_arches "$REQUIRED_RPM_ARCHES" $arches)"
    for arch in $REQUIRED_RPM_ARCHES; do
        compgen -G "$tree/rpm/$arch/$PACKAGE_NAME-[0-9]*.rpm" >/dev/null || die "rpm: no $PACKAGE_NAME package for $arch"
        verify_file "$tree/rpm/$arch/repodata/repomd.xml.asc" "$tree/rpm/$arch/repodata/repomd.xml"
    done
    if command -v rpmkeys >/dev/null 2>&1; then
        local -a every=()
        mapfile -t every < <(list_files "$tree/rpm" -name '*.rpm')
        rpm_verify "$tree/rpm/$REPOSITORY_ID.asc" "${every[@]}"
        note "rpm: every package carries a valid signature"
    else
        note "warning: rpmkeys is not installed, the signatures inside the rpm packages were not looked at"
    fi

    for arch in $REQUIRED_DEB_ARCHES; do
        grep -q "^Package: $PACKAGE_NAME\$" "$tree/deb/dists/stable/main/binary-$arch/Packages" 2>/dev/null || die "deb: no $PACKAGE_NAME package for $arch"
        grep -q "main/binary-$arch/Packages" "$tree/deb/dists/stable/Release" || die "deb: $arch is not in the Release file"
    done
    verify_file "$tree/deb/dists/stable/Release.gpg" "$tree/deb/dists/stable/Release"
    gpg --homedir "$home" --batch --status-fd 1 --verify "$tree/deb/dists/stable/InRelease" 2>/dev/null | grep -q '^\[GNUPG:\] VALIDSIG' || die "bad signature: InRelease"
    good=$((good + 1))

    for arch in $REQUIRED_ARCH_ARCHES; do
        compgen -G "$tree/arch/$arch/$PACKAGE_NAME-[0-9]*-$arch.pkg.tar.zst" >/dev/null || die "arch: no $PACKAGE_NAME package for $arch"
        for file in "$tree/arch/$arch"/*.pkg.tar.zst; do
            verify_file "$file.sig" "$file"
        done
        for file in db files; do
            verify_file "$tree/arch/$arch/$REPOSITORY_ID.$file.sig" "$tree/arch/$arch/$REPOSITORY_ID.$file"
        done
    done
    note "check: $good signatures verified with the published key $first"
    check_size "$tree" "$SITE"
}

case $STEP in
    rpm) step_rpm ;;
    deb) step_deb ;;
    arch) step_arch ;;
    package) step_package ;;
    aur) step_aur ;;
    check) step_check ;;
    *) usage ;;
esac
