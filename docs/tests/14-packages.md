# Epic 14: Linux packages

Nothing here has been run. Build on a clean machine or container of each family; never on the
console owner's daily system for the boot helper.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E14-01 | static | `desktop-file-validate packaging/linux/io.github.baptgosse.OpenStentor.desktop` | no output | to run |
| E14-02 | static | `appstreamcli validate --pedantic --no-net packaging/linux/io.github.baptgosse.OpenStentor.metainfo.xml` | valid (screenshots only pedantic notes) | to run |
| E14-03 | static | `appstreamcli validate packaging/linux/io.github.baptgosse.OpenStentor.metainfo.xml` once screenshots are published | valid, URLs reachable | to run |
| E14-04 | static | `shellcheck packaging/linux/openstentor-protect packaging/linux/openstentor-guard-reload packaging/linux/stage.sh packaging/linux/remove-former.sh packaging/linux/deb-build.sh packaging/linux/make-sources.sh packaging/linux/appimage/build.sh packaging/linux/flatpak/generate-sources.sh assets/icons/render-png.sh` | no warning | to run |
| E14-05 | static | `rpmspec -P packaging/linux/rpm/openstentor.spec` | expands without error | to run |
| E14-06 | static | `actionlint .github/workflows/builds.yml` | no error | to run |
| E14-07 | static | every `uses:` in builds.yml is a 40-character commit SHA, `permissions` minimal | yes | to run |
| E14-08 | static | `nix flake check` and `nix flake lock --no-update-lock-file` (the committed flake.lock was computed by hand: its narHash must be accepted) | passes, no change to the lock | to run |
| E14-09 | static | `assets/icons/render-png.sh <dir>`, view 16 px and 256 px on light and dark backgrounds | readable, flat, no soft edges | to run |
| E14-10 | static | symbolic icon at 16 px in a GNOME and a KDE panel, light and dark theme | recoloured, readable | to run |
| E14-11 | e2e | `packaging/linux/make-sources.sh 0.1.0 <dir>` | source and vendor tarballs written | to run |
| E14-12 | e2e | `rpmbuild -bb` of the spec in a `fedora:44` container, x86_64 and aarch64 | RPM builds offline, `rpm -qlp` lists binary, desktop, metainfo, icons, udev rule, libexec helper | to run |
| E14-13 | e2e | the RPM builds when `openstentor man` / `completions` do not exist yet | build succeeds, man and completions absent from the file list | to run |
| E14-14 | e2e | `sudo dnf install ./openstentor-*.rpm` on a clean Fedora VM | installs with dependencies, icon and menu entry appear, boot parameters unchanged (`cat /proc/cmdline`, `grubby --info=DEFAULT`) | to run |
| E14-15 | e2e | `packaging/linux/deb-build.sh` on Ubuntu 22.04 and Debian 12 containers, then `apt install ./*.deb`, `dpkg -L openstentor`, `lintian` | installs, runs `openstentor --demo`, boot parameters unchanged | to run |
| E14-16 | e2e | the workflow `Arch source build` (Actions, Run workflow) for `arch/PKGBUILD`, and `makepkg -si` with `arch/git/PKGBUILD` in an Arch container | both build, `pkgver` of the git package is sane, `namcap` shows only the `libexec` notes | to run |
| E14-17 | e2e | `packaging/linux/appimage/build.sh`, run the AppImage on Fedora, Ubuntu LTS and Arch | starts in `--demo`, checksums of the tools verified | to run |
| E14-18 | e2e | Flatpak: generate sources, `flatpak-builder`, `flatpak run io.github.baptgosse.OpenStentor --demo` | starts in demo mode | to run |
| E14-19 | e2e | `nix build`, `nix develop -c cargo check`, NixOS VM with the module | package builds, the rules are in `/etc/udev/rules.d`, the unit in `/etc/systemd/system` points to the store; switching the system does not restart a running guard; `freezeProtection = false` removes it; with `kernelParameter = true`, `/proc/cmdline` has four entries at most, `console = "duo"` gives those of the Duo, `otherQuirks` are kept, a second `usbhid.quirks` is refused | to run |
| E14-20 | e2e | trigger the Builds workflow by hand on a fork with version `0.0.0-test` and the draft box ticked | every file of `docs/install.md`, `SHA256SUMS`, attestation, DRAFT release only | to run |
| E14-21 | e2e | `gh attestation verify` on one artifact and `sha256sum -c SHA256SUMS` | verified | to run |
| E14-22 | e2e | release binary size and start time with the new profile versus `lto = "thin"` | smaller, no slower; note both sizes | to run |
| E14-23 | e2e | the udev rule number is below 73 and the node gets an ACL after replug | `getfacl /dev/hidrawN` lists the user | to run |
| E14-24 | hardware | **care** (boot parameters): `sudo openstentor-protect` (status) in a Fedora VM and a Debian VM with GRUB | prints the plan, changes nothing | to run |
| E14-25 | hardware | **care**: `apply` on Fedora (grubby), Debian (GRUB), systemd-boot VM, Silverblue VM (rpm-ostree) | plan shown, asked, applied, restart shows the quirk in `/proc/cmdline` | to run |
| E14-26 | hardware | **care**: `apply` twice | second run says nothing to do | to run |
| E14-27 | hardware | **care**: start with `usbhid.quirks=0x1234:0x5678:0x00000010`, then `apply`, then `undo` | merged value has four entries and keeps the other one, undo restores exactly the first value | to run |
| E14-28 | hardware | `apply` without a terminal and without `--yes` | refuses, nothing changed | to run |
| E14-29 | hardware | `openstentor info` after restart with and without the quirk | reports active / inactive correctly | to run |
| E14-30 | hardware | from download to a connected console on a fresh Fedora and a fresh Ubuntu install, timed | under two minutes of user time | to run |
| E14-31 | static | `udevadm verify packaging/linux/71-openstentor-guard.rules` | no error | to run |
| E14-32 | static | unit made by `stage.sh`, then `systemd-analyze verify` and `systemd-analyze security --offline=yes` on it | no error, exposure under 2 | to run |
| E14-33 | e2e | rpm, deb and Arch package in a VM: install, `rpm -ql`, `dpkg -L` or `pacman -Ql` | guard, reload script, unit and both rules are there; `openstentor-guard` is under 2 MB and links only to the C library (`ldd`) | to run |
| E14-34 | e2e | VM with an invented console (`uhid` device of vendor 19F7 is not enough: USB gadget `g_hid` with nine interfaces, or the console passed to the VM), install the package while it is plugged in | the guard starts during the installation, without unplugging | to run |
| E14-35 | e2e | same VM: update the package, then `needrestart -r a` on Debian or Ubuntu after a libc update | the guard keeps the same process number | to run |
| E14-36 | e2e | same VM: remove the package | the guard goes on until the console is unplugged, then nothing of it is left but, at most, an empty folder in `/run` until the restart | to run |
| E14-37 | e2e | Fedora VM in enforcing mode: install, plug in, `ausearch -m avc -ts recent` | no denial about `openstentor-guard` or `hidraw` | to run |
| E14-38 | e2e | Flatpak with the guard installed on the host | the console connects, protection "guarded"; the same with the kernel parameter only | to run |
| E14-39 | e2e | `just install`, then `just uninstall` in a VM | same results as the packages, files under `/usr/local` and `/etc` | to run |
| E14-40 | e2e | `time` between the plug and the active unit, `systemd-analyze blame` style: `systemctl show -p ExecMainStartTimestampMonotonic,ActiveEnterTimestampMonotonic` | well under a second; the program itself is ready in milliseconds | to run |
| E14-65 | e2e | in a Fedora, a Debian and an Arch VM: install a package built before the new name, then the new one; on Debian, install as well the unrelated package that Debian has under that name, version 3.2 | the old package is removed by the new one; the guard that runs is not stopped; the package of Debian stays | to run |
| E14-66 | e2e | VM: `just install` from a source before the new name, then `packaging/linux/remove-former.sh` with and without `sudo`, answering no, then yes | nothing without a yes; then no file of the old version is left but shows and settings; the running guard goes on | to run |
| E14-67 | e2e | Windows: install an `.msi` made before the new name, then the new one | one entry in the installed applications, one folder, `openstentor` in the PATH | to run |
| E14-68 | static | `packaging/third-party-notices.py notices.txt` for each target of the Builds workflow | every component has a text; with one line of `EXCEPTIONS` taken out, it stops and names the crates | to run |
| E14-69 | e2e | open the rpm, the deb, the Arch package, the AppImage, the archives, the Flatpak, the `.msi`, the `.zip` and the `.dmg` of a release | each has `LICENSE`, `TRADEMARKS` and `THIRD-PARTY-NOTICES.txt`; the AppImage also has `usr/share/doc/*/copyright` for every library of `usr/lib` | to run |
| E14-70 | e2e | About page of each installed package | it names the file of the notices where it really is, and the Slint mark is visible | to run |
| E14-71 | e2e | `build.sh package` on the Linux archives of a release in `archlinux:base-devel`, then `namcap` on each file and `pacman -U` of the x86_64 one | `openstentor-<version>-1-x86_64.pkg.tar.zst` and `-aarch64` exist; `openstentor --version` and `openstentor --demo channels` run; the guard hook line is shown at install; `pacman -Rns` removes it; the aarch64 binaries are ELF aarch64 | to run |
| E14-72 | e2e | the job `Arch packages` of Builds on a tag | `dist-arch` holds both files, and the draft release lists them with their checksums and attestations | to run |
| E14-73 | e2e | `aur-publish.sh` on `out/aur` with `AUR_REMOTE_BASE=file://<folder of two bare repositories>`, twice, then with one of them missing | first run pushes both; second says the AUR already has the version; the third pushes one, lists the other, and exits non-zero | to run |
| E14-74 | e2e | the first real push to the AUR, with the account and the key | `openstentor` and `openstentor-bin` appear on aur.archlinux.org with the same version as the release; `yay -S openstentor-bin` installs | to run |
| E14-75 | e2e | the jobs `RPM openSUSE`, `Trial openSUSE Leap 16.0` and `Trial openSUSE Tumbleweed` of Builds (system `more`), x86-64 and ARM64 | the rpm `openstentor-<version>-1.suse.<arch>.rpm` installs with `zypper` on both, `openstentor --version` answers, every page opens without a graphics card, the update from the previous release is tried when it has such a file, the removal leaves no file; tried in a container, without a console | to run |
| E14-76 | e2e | the jobs `RPM RHEL 10 family` and `Trial AlmaLinux 10`, `Rocky Linux 10`, `CentOS Stream 10` | the rpm `openstentor-<version>-1.el10.<arch>.rpm` installs with `dnf` without ffmpeg, then with `ffmpeg-free` of EPEL; pages open through `xwfb-run` and weston; removal clean; tried in a container, without a console | to run |
| E14-77 | e2e | the jobs `apk` and `Trial Alpine`: install `openstentor` and `openstentor-openrc` with the public key of the run in `/etc/apk/keys` (no `--allow-untrusted`) | signature verified by `apk verify`, no systemd unit installed, `rc-service --list` shows `openstentor-guard`, pages open, `apk del` leaves nothing; tried in a container, without a console | to run |
| E14-78 | e2e | Alpine VM with OpenRC and eudev, a console plugged in: `rc-update add openstentor-guard default`, `rc-service openstentor-guard start` | one `openstentor-guard` process per console; `openstentor info` says the console is guarded; stopping the service leaves the guards running; unplugging ends them | to run |
| E14-79 | e2e | postmarketOS on a phone or in qemu: `apk add` the packages, run the same checks as E14-77 and E14-78 | same results (the trial of Builds runs in Alpine only) | to run |
| E14-80 | e2e | the job `Nix` on x86-64 and ARM64: `nix flake metadata --no-update-lock-file`, `nix build`, `nix run`, `nix profile install` then `remove`, every page without a graphics card | the lock is complete, the program answers `--version`, the pages open, the profile is clean | to run |
| E14-81 | e2e | `nix build .#checks.x86_64-linux.module` (NixOS virtual machine with `programs.openstentor.enable = true`) | the program, a udev rule with `19f7` and `uaccess`, and the unit `openstentor-guard@` pointing to the store are there | to run |
| E14-82 | e2e | the job `Flatpak` on x86-64 and ARM64: offline build from `cargo-sources.json`, bundle, `trial-flatpak.sh` | the bundle installs, `flatpak run ... --version` answers, the files are inside, the pages open, the removal leaves only `~/.var/app` | to run |
| E14-83 | e2e | on the Flatpak: `flatpak info --show-permissions io.github.baptgosse.OpenStentor` | only the permissions of the manifest: no `filesystem=home`, no system bus | to run |
| E14-84 | static | `flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/linux/flatpak/<manifest made by flathub-manifest.sh>` | no error other than the `--device=all` warning, which the submission explains | to run |
| E14-85 | e2e | `previous.sh` and the update steps of the trials on the release after 0.4.0, which is the first with files for openSUSE, RHEL, Alpine and Flatpak | each trial installs the previous file, then the new one, one version installed, the guard not restarted | to run |
| E14-86 | e2e | `bun test tests/downloads.test.ts` in `site/`, then type a name of each family on the download page | the same names, the right family, the command of that system, and `bun test` compares both | to run |
| E14-87 | e2e | the job `Void` of Builds, glibc and musl, x86-64 and ARM64: `xbps-build.sh`, `trial-xbps.sh` | the package is made and signed, installs from the repository without `--allow-untrusted`, the program answers, every page opens, the update from the previous release, the runit service and its supervisor are there, removal is clean (the udev rules are checked in the package list, the image of Void does not extract them); tried in a container, without a console | to run |
| E14-88 | e2e | Void VM with runit and a console plugged in: `ln -s /etc/sv/openstentor-guard /var/service/` | one `openstentor-guard` process per console, `openstentor info` says guarded | to run |
| E14-89 | e2e | the job `Slackware`: `openstentor.SlackBuild` then `trial-slackware.sh` in a -current container | the txz is made, installpkg, upgradepkg and removepkg work, the files are there; the program is not run in the base image | to run |
| E14-90 | e2e | Slackware -current VM with the desktop libraries: install the txz, run `openstentor --version`, `/etc/rc.d/rc.openstentor-guard start` with a console | the program runs, one guard per console | to run |
| E14-91 | e2e | the job `Trial Mageia 10 with the rpm of Fedora`, x86-64 and ARM64 | the rpm of Fedora installs with `dnf`, the program answers, the pages open on Xvfb, removal is clean | to run |
| E14-92 | e2e | OpenMandriva Cooker container: `dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` | installs, or the missing names are written in the guide | to run |
| E14-93 | e2e | the job `Snap`: `snapcraft` build, `snap install --dangerous`, `snap connect openstentor:raw-usb`, pages, `snap remove --purge` | builds, `openstentor --version` answers in the snap, every page opens, removal is clean | to run |
| E14-94 | e2e | `snap run openstentor` with a console after `snap connect openstentor:raw-usb`, on a computer where the guard of the host runs | the console is found; without the connection the application says it is out of reach | to run |
| E14-95 | e2e | Gentoo container with the overlay `packaging/gentoo`: `pkgdev manifest`, `emerge media-sound/openstentor-bin`, then `media-sound/openstentor` | both install, the files are the ones of the other packages, OpenRC service listed; `pkgcheck scan` has no error | to run |

## Screenshots of the metainfo

`console.png`, `channels.png` and `pads.png` of `assets/screenshots/dark`, taken in demo mode at 1280x800 as
[the page of the screenshots](../../assets/screenshots/README.md) says. Take them again when one of these pages
changes.

## Repositories (rpm, deb, Arch)

The scripts are in `packaging/repository/`, the workflow in `.github/workflows/repositories.yml`. The address
is `https://openstentor.baptgosse.eu` and the key fingerprint reads `81F9713FF802032E525D7450016A27829811841F` until the key exists.
Nothing below needs the real key, the real domain or a secret, except the lines that say so.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E14-41 | static | `shellcheck packaging/repository/build.sh packaging/repository/lib.sh packaging/repository/rehearse.sh packaging/repository/set-setting.sh packaging/repository/check-settings.sh packaging/repository/aur-publish.sh` | no warning | to run |
| E14-42 | static | `actionlint .github/workflows/repositories.yml .github/workflows/pages.yml` | no error; every `uses:` is a 40-character SHA; `PUBLISH_SITE` still guards the deployment | to run |
| E14-43 | static | `packaging/repository/check-settings.sh` | passes: every file shows the one address and the one fingerprint | to run |
| E14-44 | static | `packaging/repository/set-setting.sh REPOSITORY_BASE_URL https://example.org`, then `check-settings.sh`, `git diff --stat`, then `git checkout -- .` | the address changes in settings.env, docs and the site data only, the revision goes up by one, the check passes; after the restore nothing is left | to run |
| E14-45 | static | `check-settings.sh --for-release` while the fingerprint is `81F9713FF802032E525D7450016A27829811841F` | refuses, naming docs/repositories.md | to run |
| E14-46 | e2e | the full rehearsal below | rpm, deb and Arch containers install from address A, update, then use address B | to run |
| E14-47 | e2e | `build.sh rpm`, `deb` and `arch` on a folder without the ARM64 files | each stops with "the build of that processor is missing" | to run |
| E14-48 | e2e | `rpm_verify` of `build.sh` on an unsigned rpm of the release | refuses with "unsigned or badly signed rpm" | to run |
| E14-49 | e2e | `MAX_REPOSITORY_MB=10 build.sh check --out <tree>` | refuses, giving the size and the limit | to run |
| E14-50 | e2e | build three trees in a row with revisions 1, 2, 3, each one given the previous tree | the third holds the release package 2 and 3 only, for every system | to run |
| E14-51 | e2e | `build.sh check` on a tree where one `.sig` file is changed by one byte | refuses, naming the file | to run |
| E14-52 | e2e | `rpm -qlp` of the Arch package, `dpkg -c` of the deb, `rpm -ql` of the rpm of a release built with the freeze guard | each holds the service, the two udev rules and the reload script; the Arch one also `usr/share/libalpm/hooks/90-openstentor-guard.hook` | to run |
| E14-53 | e2e | install the package from the repository in a container of each system, with systemd absent | the install succeeds, the reload script does nothing and does not fail | to run |
| E14-54 | e2e | after install on a Fedora and a Debian VM, plug the console in | `openstentor-guard@hidraw*.service` is active without any command from the user | to run |
| E14-55 | e2e | `build.sh aur` on the files of a real release in an Arch container, then `makepkg --printsrcinfo` in `aur/openstentor` and `aur/openstentor-bin` | `.SRCINFO` equals the one made by the workflow; `pkgctl license check` passes; `makepkg -s` in `aur/openstentor-bin` builds and installs | to run |
| E14-56 | e2e | with the real key: run Repositories on a fork for `v0.0.0-test`, then the four commands of each section of install.md on a fresh VM of each system | every install works, `dnf upgrade`, `apt upgrade`, `pacman -Syu` find a second release | to run |
| E14-57 | e2e | run Pages by hand after a Repositories run, then once more after a change of the site only | `/rpm/openstentor.repo`, `/deb/dists/stable/InRelease` and `/arch/x86_64/openstentor.db` answer in both cases | to run |
| E14-58 | e2e | create the release `repository-tree` with a damaged asset, then run Pages | the run stops with an error and deploys nothing | to run |
| E14-59 | e2e | run Repositories without the secret `REPOSITORY_SIGNING_KEY` | the three build jobs fail with "REPOSITORY_SIGNING_KEY is empty", nothing is published | to run |
| E14-60 | e2e | run the AUR workflow (Actions, AUR, tag of a release) while the AUR account does not exist | only that job fails, with "the AUR refused the key" for each of the two packages; the files are in the artifact `output-aur`; Repositories and Pages are green | to run |
| E14-61 | unit | `bun test` in `site/` | `tests/repositories.test.ts` passes | to run |
| E14-62 | static | the commands of the three sections of `docs/install.md` against the dnf5, apt and pacman manuals | every option exists | to run |
| E14-63 | hardware | **care**: on a real Fedora, Debian and Arch computer with a console, install through the repository, `openstentor info` | installs, the guard runs, boot parameters unchanged | to run |

### Full rehearsal, step by step

Needs `podman` and `python3`. Everything stays in the work folder; the key is thrown away with it. The packages
are the files of one run of Builds (`gh run download <id> -R BaptGosse/OpenStentor`): the rpm, deb and
`linux-<processor>.tar.gz` files, whatever their subfolders.

1. `mkdir -p /tmp/try/packages /tmp/try/work`, then put the files of the run in `/tmp/try/packages` (with `ln` or `cp -n`).
2. The pacman hook of the freeze guard is `packaging/linux/arch/90-openstentor-guard.hook`.
3. `packaging/repository/rehearse.sh /tmp/try/work /tmp/try/packages packaging/linux/arch/90-openstentor-guard.hook`. It:
   1. makes a throwaway key (primary and signing subkey, with a passphrase) in `/tmp/try/work/gnupg`;
   2. builds the tree `tree1` with the address `http://127.0.0.1:8081` and the revision 1: the rpm step in a
      Fedora 44 container, the deb step in Debian stable, the Arch step in `archlinux:base-devel`, then the check;
   3. builds `tree2` from `tree1` with the address `http://127.0.0.1:8082` and the revision 2;
   4. for each system, starts a container with `--network=host`, serves `tree1` on 8081, runs the two
      commands of `docs/install.md` with that address, installs the application and the release package;
   5. makes `tree2` the content of 8081 (the old address keeps working and carries the update), updates the container
      (`dnf --refresh upgrade`, `apt update && apt upgrade`, `pacman -Syu`), and prints the address that the system now uses;
   6. stops the server of 8081 and refreshes the metadata again: the system works from 8082 alone.
4. Read `/tmp/try/work/log/try-rpm.log`, `try-deb.log`, `try-arch.log`: after the update the `baseurl`, the
   `URIs` or the `Server` line show port 8082.
5. To try the failures: remove the `aarch64` files from a copy of the packages (E14-47), run `check` with a tiny
   `MAX_REPOSITORY_MB` (E14-49), change a byte of a `.sig` file (E14-51).
6. Stop: the script ends the servers and the containers itself. Delete `/tmp/try` by hand when done.
