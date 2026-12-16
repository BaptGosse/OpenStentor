# Epic 14: Linux packages

Nothing here has been run. Build on a clean machine or container of each family; never on the
console owner's daily system for the boot helper.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E14-01 | static | `desktop-file-validate packaging/linux/io.github.baptgosse.OpenCaster.desktop` | no output | to run |
| E14-02 | static | `appstreamcli validate --pedantic --no-net packaging/linux/io.github.baptgosse.OpenCaster.metainfo.xml` | valid (screenshots only pedantic notes) | to run |
| E14-03 | static | `appstreamcli validate packaging/linux/io.github.baptgosse.OpenCaster.metainfo.xml` once screenshots are published | valid, URLs reachable | to run |
| E14-04 | static | `shellcheck packaging/linux/opencaster-protect packaging/linux/opencaster-guard-reload packaging/linux/stage.sh packaging/linux/deb-build.sh packaging/linux/make-sources.sh packaging/linux/appimage/build.sh packaging/linux/flatpak/generate-sources.sh assets/icons/render-png.sh` | no warning | to run |
| E14-05 | static | `rpmspec -P packaging/linux/rpm/opencaster.spec` | expands without error | to run |
| E14-06 | static | `actionlint .github/workflows/release.yml` | no error | to run |
| E14-07 | static | every `uses:` in release.yml is a 40-character commit SHA, `permissions` minimal | yes | to run |
| E14-08 | static | `nix flake check` and `nix flake lock` (commit the generated flake.lock) | passes | to run |
| E14-09 | static | `assets/icons/render-png.sh <dir>`, view 16 px and 256 px on light and dark backgrounds | readable, flat, no soft edges | to run |
| E14-10 | static | symbolic icon at 16 px in a GNOME and a KDE panel, light and dark theme | recoloured, readable | to run |
| E14-11 | e2e | `packaging/linux/make-sources.sh 0.1.0 <dir>` | source and vendor tarballs written | to run |
| E14-12 | e2e | `rpmbuild -bb` of the spec in a `fedora:44` container, x86_64 and aarch64 | RPM builds offline, `rpm -qlp` lists binary, desktop, metainfo, icons, udev rule, libexec helper | to run |
| E14-13 | e2e | the RPM builds when `opencaster man` / `completions` do not exist yet | build succeeds, man and completions absent from the file list | to run |
| E14-14 | e2e | `sudo dnf install ./opencaster-*.rpm` on a clean Fedora VM | installs with dependencies, icon and menu entry appear, boot parameters unchanged (`cat /proc/cmdline`, `grubby --info=DEFAULT`) | to run |
| E14-15 | e2e | `packaging/linux/deb-build.sh` on Ubuntu 22.04 and Debian 12 containers, then `apt install ./*.deb`, `dpkg -L opencaster`, `lintian` | installs, runs `opencaster --demo`, boot parameters unchanged | to run |
| E14-16 | e2e | `makepkg -si` with `arch/PKGBUILD` and `arch/git/PKGBUILD` in an Arch container | both build, `pkgver` of the git package is sane, `namcap` clean | to run |
| E14-17 | e2e | `packaging/linux/appimage/build.sh`, run the AppImage on Fedora, Ubuntu LTS and Arch | starts in `--demo`, checksums of the tools verified | to run |
| E14-18 | e2e | Flatpak: generate sources, `flatpak-builder`, `flatpak run io.github.baptgosse.OpenCaster --demo` | starts in demo mode | to run |
| E14-19 | e2e | `nix build`, `nix develop -c cargo check`, NixOS VM with the module | package builds, the rules are in `/etc/udev/rules.d`, the unit in `/etc/systemd/system` points to the store; switching the system does not restart a running guard; `freezeProtection = false` removes it; with `kernelParameter = true`, `/proc/cmdline` has four entries at most, `console = "duo"` gives those of the Duo, `otherQuirks` are kept, a second `usbhid.quirks` is refused | to run |
| E14-20 | e2e | trigger the release workflow by hand on a fork with version `0.0.0-test` | 4 + 2 + 2 + 2 artifacts, `SHA256SUMS`, attestation, DRAFT release only | to run |
| E14-21 | e2e | `gh attestation verify` on one artifact and `sha256sum -c SHA256SUMS` | verified | to run |
| E14-22 | e2e | release binary size and start time with the new profile versus `lto = "thin"` | smaller, no slower; note both sizes | to run |
| E14-23 | e2e | the udev rule number is below 73 and the node gets an ACL after replug | `getfacl /dev/hidrawN` lists the user | to run |
| E14-24 | hardware | **care** (boot parameters): `sudo opencaster-protect` (status) in a Fedora VM and a Debian VM with GRUB | prints the plan, changes nothing | to run |
| E14-25 | hardware | **care**: `apply` on Fedora (grubby), Debian (GRUB), systemd-boot VM, Silverblue VM (rpm-ostree) | plan shown, asked, applied, restart shows the quirk in `/proc/cmdline` | to run |
| E14-26 | hardware | **care**: `apply` twice | second run says nothing to do | to run |
| E14-27 | hardware | **care**: start with `usbhid.quirks=0x1234:0x5678:0x00000010`, then `apply`, then `undo` | merged value has four entries and keeps the other one, undo restores exactly the first value | to run |
| E14-28 | hardware | `apply` without a terminal and without `--yes` | refuses, nothing changed | to run |
| E14-29 | hardware | `opencaster info` after restart with and without the quirk | reports active / inactive correctly | to run |
| E14-30 | hardware | from download to a connected console on a fresh Fedora and a fresh Ubuntu install, timed | under two minutes of user time | to run |
| E14-31 | static | `udevadm verify packaging/linux/71-opencaster-guard.rules` | no error | to run |
| E14-32 | static | unit made by `stage.sh`, then `systemd-analyze verify` and `systemd-analyze security --offline=yes` on it | no error, exposure under 2 | to run |
| E14-33 | e2e | rpm, deb and Arch package in a VM: install, `rpm -ql`, `dpkg -L` or `pacman -Ql` | guard, reload script, unit and both rules are there; `opencaster-guard` is under 2 MB and links only to the C library (`ldd`) | to run |
| E14-34 | e2e | VM with an invented console (`uhid` device of vendor 19F7 is not enough: USB gadget `g_hid` with nine interfaces, or the console passed to the VM), install the package while it is plugged in | the guard starts during the installation, without unplugging | to run |
| E14-35 | e2e | same VM: update the package, then `needrestart -r a` on Debian or Ubuntu after a libc update | the guard keeps the same process number | to run |
| E14-36 | e2e | same VM: remove the package | the guard goes on until the console is unplugged, then nothing of it is left but, at most, an empty folder in `/run` until the restart | to run |
| E14-37 | e2e | Fedora VM in enforcing mode: install, plug in, `ausearch -m avc -ts recent` | no denial about `opencaster-guard` or `hidraw` | to run |
| E14-38 | e2e | Flatpak with the guard installed on the host | the console connects, protection "guarded"; the same with the kernel parameter only | to run |
| E14-39 | e2e | `just install`, then `just uninstall` in a VM | same results as the packages, files under `/usr/local` and `/etc` | to run |
| E14-40 | e2e | `time` between the plug and the active unit, `systemd-analyze blame` style: `systemctl show -p ExecMainStartTimestampMonotonic,ActiveEnterTimestampMonotonic` | well under a second; the program itself is ready in milliseconds | to run |

## Screenshots to take (AppStream placeholders)

Demo mode, light and dark, 1600x900, saved under `docs/screenshots/`: `mixer.png`, `pads.png`,
`advanced.png`. Then replace the placeholder captions in the metainfo and remove the TODO.
