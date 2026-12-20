# Copyright 2026 BaptGosse
# Distributed under the terms of the MPL-2.0 license

EAPI=8

inherit systemd udev xdg

DESCRIPTION="Unofficial desktop companion for RØDECaster Pro II consoles (binary)"
HOMEPAGE="https://github.com/BaptGosse/OpenStentor"
SRC_URI="
	amd64? ( https://github.com/BaptGosse/OpenStentor/releases/download/v${PV}/openstentor-${PV}-linux-x86_64.tar.gz )
	arm64? ( https://github.com/BaptGosse/OpenStentor/releases/download/v${PV}/openstentor-${PV}-linux-aarch64.tar.gz )
"
S="${WORKDIR}"

LICENSE="MPL-2.0 Apache-2.0 BSD BSD-2 ISC MIT OFL-1.1 Unicode-3.0 ZLIB"
SLOT="0"
KEYWORDS="-* ~amd64 ~arm64"
RESTRICT="mirror strip"

RDEPEND="
	>=sys-libs/glibc-2.35
	media-libs/fontconfig
	x11-libs/libxkbcommon
	media-video/ffmpeg
	media-video/pipewire
	sys-fs/udisks:2
	x11-misc/xdg-utils
	x11-themes/hicolor-icon-theme
	|| ( gnome-extra/zenity kde-apps/kdialog )
	virtual/udev
	!media-sound/openstentor
"

QA_PREBUILT="usr/bin/openstentor usr/libexec/openstentor/openstentor-guard"

src_install() {
	insinto /usr
	doins -r usr/share
	dobin usr/bin/openstentor
	exeinto /usr/libexec/openstentor
	doexe usr/libexec/openstentor/*
	doexe "${FILESDIR}/openstentor-guard-supervisor"
	udev_dorules usr/lib/udev/rules.d/70-openstentor.rules usr/lib/udev/rules.d/71-openstentor-guard.rules
	systemd_dounit usr/lib/systemd/system/openstentor-guard@.service
	newinitd "${FILESDIR}/openstentor-guard.initd" openstentor-guard
}

pkg_postinst() {
	udev_reload
	xdg_pkg_postinst
	elog "With systemd the guard of each console starts by itself. With OpenRC, keep the console from freezing with:"
	elog "  rc-update add openstentor-guard default && rc-service openstentor-guard start"
}

pkg_postrm() {
	udev_reload
	xdg_pkg_postrm
}
