%global debug_package %{nil}
%global FORMER_NAME opencaster

# One recipe for Fedora, openSUSE (Tumbleweed and Leap) and RHEL 10 with its family. "--with rustup" builds with a
# Rust toolchain that is already on the PATH, for a system whose own Rust is older than the one OpenStentor needs.
%bcond_with rustup
%{!?_metainfodir:%global _metainfodir %{_datadir}/metainfo}
%{!?_udevrulesdir:%global _udevrulesdir %{_prefix}/lib/udev/rules.d}

Name:           openstentor
Version:        0.8.0
Release:        1%{?dist}
Summary:        Unofficial desktop companion for RØDECaster Pro II consoles

License:        MPL-2.0
URL:            https://github.com/BaptGosse/OpenStentor
Source0:        %{url}/releases/download/v%{version}/openstentor-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/openstentor-%{version}-vendor.tar.gz

%if %{without rustup}
BuildRequires:  cargo >= 1.92
BuildRequires:  rust >= 1.92
%endif
BuildRequires:  gcc
BuildRequires:  python3
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  desktop-file-utils
%if 0%{?suse_version}
BuildRequires:  appstream-glib
%else
BuildRequires:  libappstream-glib
%endif
BuildRequires:  systemd-rpm-macros

Requires:       udisks2
Requires:       xdg-utils
Requires:       (zenity or kdialog)
Requires:       hicolor-icon-theme
%if 0%{?suse_version}
Requires:       /usr/bin/ffmpeg
Requires:       pipewire-tools
Suggests:       google-noto-sans-cjk-fonts
%else
%if 0%{?rhel}
# RHEL and its family do not ship ffmpeg: it comes from EPEL or RPM Fusion, so it is only recommended here.
Recommends:     /usr/bin/ffmpeg
Requires:       pipewire-utils
Suggests:       google-noto-sans-cjk-ttc-fonts
%else
Requires:       /usr/bin/ffmpeg
Requires:       pipewire-utils
Recommends:     openstentor-release
Suggests:       google-noto-sans-cjk-vf-fonts
%endif
%endif
# Only the versions of this program: an unrelated one has the same name, with higher versions.
Obsoletes:      %{FORMER_NAME} < 0.2
%{?systemd_requires}

%description
OpenStentor controls a RØDECaster Pro II from your desktop: mixer, pads, recordings and backup
of your shows. Independent project, not affiliated with RØDE.

The package installs a udev rule that gives the logged-in user access to the console, and a small
guard, started when a console is plugged in, that keeps it from freezing. It does not change any
boot parameter.

%prep
%autosetup -n openstentor-%{version}
tar -xzf %{SOURCE1} --strip-components=1

%build
export CARGO_HOME=%{_builddir}/cargo-home
# Fedora's flags ask for debug information and a single code generation unit; with them, the
# interface needs more memory than a build machine of GitHub has. The later flags win.
export RUSTFLAGS="%{?build_rustflags} -Cdebuginfo=0 -Ccodegen-units=16"
# The interface alone needs most of the memory of such a machine: two crates at a time at most.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
cargo build --release --frozen --offline -p openstentor -p openstentor-device

%install
export CARGO_HOME=%{_builddir}/cargo-home CARGO_NET_OFFLINE=true
UDEVDIR=%{_udevrulesdir} UNITDIR=%{_unitdir} \
    packaging/linux/stage.sh target/release/openstentor %{buildroot} %{_prefix}

for f in %{_mandir}/man1/openstentor.1 \
         %{_datadir}/bash-completion/completions/openstentor \
         %{_datadir}/zsh/site-functions/_openstentor \
         %{_datadir}/fish/vendor_completions.d/openstentor.fish; do
    if [ -e "%{buildroot}$f" ]; then echo "$f*" >> optional.files; fi
done
touch optional.files

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.baptgosse.OpenStentor.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/io.github.baptgosse.OpenStentor.metainfo.xml || :

# The guard is never restarted by an update nor stopped by a removal: a console with an open session
# and no reader freezes. A running guard ends when its console is unplugged.
%post
%{_prefix}/libexec/openstentor/openstentor-guard-reload >/dev/null 2>&1 || :

%postun
if [ "$1" -eq 0 ]; then
    systemctl daemon-reload >/dev/null 2>&1 || :
    udevadm control --reload >/dev/null 2>&1 || :
fi

%files -f optional.files
%license %{_datadir}/licenses/openstentor/LICENSE
%license %{_datadir}/licenses/openstentor/TRADEMARKS.md
%license %{_datadir}/licenses/openstentor/THIRD-PARTY-NOTICES.txt
%{_bindir}/openstentor
%{_prefix}/libexec/openstentor/
%{_udevrulesdir}/70-openstentor.rules
%{_udevrulesdir}/71-openstentor-guard.rules
%{_unitdir}/openstentor-guard@.service
%{_datadir}/applications/io.github.baptgosse.OpenStentor.desktop
%{_metainfodir}/io.github.baptgosse.OpenStentor.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.baptgosse.OpenStentor.svg
%{_datadir}/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenStentor-symbolic.svg

%changelog
* Sun Dec 20 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.8.0-1
- A dock for OBS, the song of each application, one line for each sound of a browser, and the small windows

* Sun Dec 20 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.7.0-1
- The Broadcast page (radio, network outputs, software mixes, guests), the OBS page (scenes, compositions), the console player and global shortcuts

* Fri Dec 18 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.5.0-1
- A notice of new versions, the size of the interface, more contrast and the keyboard alone

* Fri Dec 18 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.4.1-1
- The rpm of RHEL 10, AlmaLinux, Rocky Linux and CentOS Stream is in the release

* Thu Dec 17 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.4.0-1
- The same recipe builds the rpm of openSUSE and of RHEL 10 with its family, with the names of their packages

* Thu Dec 17 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.3.0-1
- Names for the channels, mix profiles, pads that play a sound or press a shortcut on the computer
- Wireless microphones, network and phone help, sample rate at export, reverb size and robot voice (under test)

* Thu Dec 17 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.2.0-1
- Nine languages, pad recorder, editing and export of recordings, notifications, global shortcuts
- Recommends a font with the Chinese characters

* Wed Dec 16 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.1.0-1
- First package
