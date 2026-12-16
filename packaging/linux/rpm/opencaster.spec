Name:           opencaster
Version:        0.1.0
Release:        1%{?dist}
Summary:        Unofficial desktop companion for RØDECaster Pro II consoles

License:        MPL-2.0
URL:            https://github.com/BaptGosse/OpenCaster
Source0:        %{url}/releases/download/v%{version}/opencaster-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/opencaster-%{version}-vendor.tar.gz

BuildRequires:  cargo >= 1.92
BuildRequires:  rust >= 1.92
BuildRequires:  gcc
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib
BuildRequires:  systemd-rpm-macros

Requires:       /usr/bin/ffmpeg
Requires:       pipewire-utils
Requires:       udisks2
Requires:       xdg-utils
Requires:       (zenity or kdialog)
Requires:       hicolor-icon-theme
%{?systemd_requires}

%description
OpenCaster controls a RØDECaster Pro II from your desktop: mixer, pads, recordings and backup
of your shows. Independent project, not affiliated with RØDE.

The package installs a udev rule that gives the logged-in user access to the console, and a small
guard, started when a console is plugged in, that keeps it from freezing. It does not change any
boot parameter.

%prep
%autosetup -n opencaster-%{version}
tar -xzf %{SOURCE1} --strip-components=1

%build
export CARGO_HOME=%{_builddir}/cargo-home
cargo build --release --frozen --offline -p opencaster -p opencaster-device

%install
UDEVDIR=%{_udevrulesdir} UNITDIR=%{_unitdir} \
    packaging/linux/stage.sh target/release/opencaster %{buildroot} %{_prefix}

for f in %{_mandir}/man1/opencaster.1 \
         %{_datadir}/bash-completion/completions/opencaster \
         %{_datadir}/zsh/site-functions/_opencaster \
         %{_datadir}/fish/vendor_completions.d/opencaster.fish; do
    if [ -e "%{buildroot}$f" ]; then echo "$f*" >> optional.files; fi
done
touch optional.files

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.baptgosse.OpenCaster.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/io.github.baptgosse.OpenCaster.metainfo.xml || :

# The guard is never restarted by an update nor stopped by a removal: a console with an open session
# and no reader freezes. A running guard ends when its console is unplugged.
%post
%{_libexecdir}/opencaster/opencaster-guard-reload >/dev/null 2>&1 || :

%postun
if [ "$1" -eq 0 ]; then
    systemctl daemon-reload >/dev/null 2>&1 || :
    udevadm control --reload >/dev/null 2>&1 || :
fi

%files -f optional.files
%license %{_datadir}/licenses/opencaster/LICENSE
%license %{_datadir}/licenses/opencaster/TRADEMARKS.md
%{_bindir}/opencaster
%{_libexecdir}/opencaster/
%{_udevrulesdir}/70-opencaster.rules
%{_udevrulesdir}/71-opencaster-guard.rules
%{_unitdir}/opencaster-guard@.service
%{_datadir}/applications/io.github.baptgosse.OpenCaster.desktop
%{_metainfodir}/io.github.baptgosse.OpenCaster.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.baptgosse.OpenCaster.svg
%{_datadir}/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenCaster-symbolic.svg

%changelog
* Wed Dec 16 2026 BaptGosse <baptgosse@users.noreply.github.com> - 0.1.0-1
- First package
