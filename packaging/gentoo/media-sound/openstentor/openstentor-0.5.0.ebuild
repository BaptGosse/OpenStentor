# Copyright 2026 BaptGosse
# Distributed under the terms of the MPL-2.0 license

EAPI=8

inherit systemd udev xdg

DESCRIPTION="Unofficial desktop companion for RØDECaster Pro II consoles"
HOMEPAGE="https://github.com/BaptGosse/OpenStentor"
SRC_URI="
	https://github.com/BaptGosse/OpenStentor/releases/download/v${PV}/${P}.tar.gz
	https://github.com/BaptGosse/OpenStentor/releases/download/v${PV}/${P}-vendor.tar.gz
"

LICENSE="MPL-2.0 Apache-2.0 BSD BSD-2 ISC MIT OFL-1.1 Unicode-3.0 ZLIB"
SLOT="0"
KEYWORDS="~amd64 ~arm64"
RESTRICT="mirror"

RDEPEND="
	media-libs/fontconfig
	x11-libs/libxkbcommon
	media-video/ffmpeg
	media-video/pipewire
	sys-fs/udisks:2
	x11-misc/xdg-utils
	x11-themes/hicolor-icon-theme
	|| ( gnome-extra/zenity kde-apps/kdialog )
	virtual/udev
"
DEPEND="
	media-libs/fontconfig
	x11-libs/libxkbcommon
"
BDEPEND="
	>=virtual/rust-1.92
	dev-lang/python
	virtual/pkgconfig
"

QA_FLAGS_IGNORED="usr/bin/openstentor usr/libexec/openstentor/openstentor-guard"

src_compile() {
	export CARGO_HOME="${WORKDIR}/cargo-home"
	cargo build --release --frozen --offline -p openstentor -p openstentor-device || die "cargo build failed"
}

src_install() {
	export CARGO_HOME="${WORKDIR}/cargo-home" CARGO_NET_OFFLINE=true
	UDEVDIR="$(get_udevdir)/rules.d" UNITDIR="$(systemd_get_systemunitdir)" \
		packaging/linux/stage.sh target/release/openstentor "${D}" /usr || die "staging failed"
	newinitd packaging/linux/alpine/openstentor-guard.initd openstentor-guard
	exeinto /usr/libexec/openstentor
	doexe packaging/linux/openstentor-guard-supervisor
}

pkg_postinst() {
	udev_reload
	xdg_pkg_postinst
	elog "The udev rule gives the user at the screen access to the console."
	elog "With systemd the guard of each console starts by itself. With OpenRC, keep the console from freezing with:"
	elog "  rc-update add openstentor-guard default && rc-service openstentor-guard start"
}

pkg_postrm() {
	udev_reload
	xdg_pkg_postrm
}
