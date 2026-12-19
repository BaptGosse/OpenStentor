PORTNAME=	openstentor
DISTVERSIONPREFIX=	v
DISTVERSION=	0.5.0
CATEGORIES=	audio

MAINTAINER=	baptgosse@users.noreply.github.com
COMMENT=	Unofficial desktop companion for RODECaster Pro II consoles
WWW=		https://github.com/BaptGosse/OpenStentor

LICENSE=	MPL20
LICENSE_FILE=	${WRKSRC}/LICENSE

ONLY_FOR_ARCHS=	aarch64 amd64
ONLY_FOR_ARCHS_REASON=	only tried on amd64, and compiled for arm64

RUN_DEPENDS=	ffmpeg:multimedia/ffmpeg

USES=		cargo desktop-file-utils
USE_GITHUB=	yes
GH_ACCOUNT=	BaptGosse
GH_PROJECT=	OpenStentor
GROUPS=		openstentor

CARGO_INSTALL_PATH=	app
CARGO_BUILD_ARGS=	-p openstentor
CARGO_INSTALL_ARGS=	-p openstentor

ID=		io.github.baptgosse.OpenStentor

post-install:
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/${ID}.desktop \
		${STAGEDIR}${PREFIX}/share/applications/${ID}.desktop
	${MKDIR} ${STAGEDIR}${PREFIX}/share/metainfo \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/symbolic/apps \
		${STAGEDIR}${PREFIX}/etc/devd ${STAGEDIR}${PREFIX}/etc/rc.d
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/${ID}.metainfo.xml \
		${STAGEDIR}${PREFIX}/share/metainfo/${ID}.metainfo.xml
	${INSTALL_DATA} ${WRKSRC}/assets/icons/${ID}.svg \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps/${ID}.svg
	${INSTALL_DATA} ${WRKSRC}/assets/icons/${ID}-symbolic.svg \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/symbolic/apps/${ID}-symbolic.svg
	${INSTALL_DATA} ${WRKSRC}/packaging/freebsd/openstentor.devd.conf \
		${STAGEDIR}${PREFIX}/etc/devd/openstentor.conf
	${INSTALL_SCRIPT} ${WRKSRC}/packaging/freebsd/openstentor-hidraw-access \
		${STAGEDIR}${PREFIX}/libexec/openstentor-hidraw-access
	${INSTALL_SCRIPT} ${WRKSRC}/packaging/freebsd/openstentor_hidraw.rc \
		${STAGEDIR}${PREFIX}/etc/rc.d/openstentor_hidraw

.include "Makefile.crates"

.include <bsd.port.mk>
