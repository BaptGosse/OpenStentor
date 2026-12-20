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
| E14-93 | e2e | the job `Snap`: `snapcraft` build, `snap install --dangerous`, `snap connect openstentor:raw-usb`, pages, `snap remove --purge` | builds, `openstentor --version` answers in the snap, every page opens, removal is clean | to run |
| E14-94 | e2e | `snap run openstentor` with a console after `snap connect openstentor:raw-usb`, on a computer where the guard of the host runs | the console is found; without the connection the application says it is out of reach | to run |
| E14-95 | e2e | Gentoo container with the overlay `packaging/gentoo`: `pkgdev manifest`, `emerge media-sound/openstentor-bin`, then `media-sound/openstentor` | both install, the files are the ones of the other packages, OpenRC service listed; `pkgcheck scan` has no error | to run |

## Screenshots of the metainfo

`console.png`, `channels.png` and `pads.png` of `assets/screenshots/dark`, taken in demo mode at 1280x800 as
[the page of the screenshots](../../assets/screenshots/README.md) says. Take them again when one of these pages
changes.

## Repositories (rpm, deb, Arch)

Newcomers add `https://packages.baptgosse.eu`, built by BaptGosse/linux-packages, which has its own rehearsal. Here are the former
address, `https://openstentor.baptgosse.eu`, and the move of those who added it for the 0.2.0. The scripts are in
`packaging/repository/`, the workflow in `.github/workflows/repositories.yml`. The fingerprint of the key is
`81F9713FF802032E525D7450016A27829811841F` for both. Nothing below needs the real key, the real domain or a secret, except the lines that
say so.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E14-41 | static | `shellcheck -e SC2016,SC2153 packaging/repository/*.sh` | no warning | to run |
| E14-42 | static | `actionlint .github/workflows/repositories.yml .github/workflows/shared-repository.yml .github/workflows/aur.yml .github/workflows/pages.yml` | no error; every `uses:` is a 40-character SHA; `PUBLISH_SITE` still guards the deployment | to run |
| E14-43 | static | `packaging/repository/check-settings.sh` | passes: every file shows the one address and the one fingerprint, and no guide gives the former address | to run |
| E14-44 | static | `packaging/repository/set-setting.sh SHARED_BASE_URL https://example.org`, then `check-settings.sh`, `git diff --stat`, then `git checkout -- .` | the address changes in settings.env, README, docs and the site data only, the check passes; after the restore nothing is left | to run |
| E14-45 | static | `packaging/repository/shared-release.sh <empty folder>` while the shared repository does not answer | refuses, naming docs/repositories.md | to run |
| E14-46 | e2e | the full rehearsal below | the three clients end with the shared repository alone, and go on when the former address stops | to run |
| E14-47 | e2e | `build.sh rpm`, `deb` and `arch` on a folder without the ARM64 files | each stops with "the build of that processor is missing" | to run |
| E14-48 | e2e | `build.sh rpm`, `deb` and `arch` on a folder without `release/` | each stops with "run shared-release.sh first" | to run |
| E14-49 | e2e | `MAX_REPOSITORY_MB=10 build.sh check --out <tree>` | refuses, giving the size and the limit | to run |
| E14-50 | e2e | `grep -E '^(Origin|Label)' deb/dists/stable/Release` in the tree of the former repository | still `OpenStentor`: `apt-get update` fails when they change | to run |
| E14-51 | e2e | `build.sh check` on a tree where one `.sig` file is changed by one byte | refuses, naming the file | to run |
| E14-52 | e2e | `rpm -qlp` of the Arch package, `dpkg -c` of the deb, `rpm -ql` of the rpm of a release built with the freeze guard | each holds the service, the two udev rules and the reload script; the Arch one also `usr/share/libalpm/hooks/90-openstentor-guard.hook` | to run |
| E14-53 | e2e | install the package from the repository in a container of each system, with systemd absent | the install succeeds, the reload script does nothing and does not fail | to run |
| E14-54 | e2e | after install on a Fedora and a Debian VM, plug the console in | `openstentor-guard@hidraw*.service` is active without any command from the user | to run |
| E14-55 | e2e | `build.sh aur` on the files of a real release in an Arch container, then `makepkg --printsrcinfo` in `aur/openstentor` and `aur/openstentor-bin` | `.SRCINFO` equals the one made by the workflow; `pkgctl license check` passes; `makepkg -s` in `aur/openstentor-bin` builds and installs | to run |
| E14-56 | e2e | with the real key and the real address: the commands of each section of install.md on a fresh VM of each system | every install works, `dnf upgrade`, `apt upgrade`, `pacman -Syu` find the next release | to run |
| E14-57 | e2e | run Pages by hand after a Repositories run, then once more after a change of the site only | `/rpm/openstentor.repo`, `/deb/dists/stable/InRelease` and `/arch/x86_64/openstentor.db` answer in both cases | to run |
| E14-58 | e2e | create the release `repository-tree` with a damaged asset, then run Pages | the run stops with an error and deploys nothing | to run |
| E14-59 | e2e | run Repositories without the secret `REPOSITORY_SIGNING_KEY` | the three build jobs fail with "REPOSITORY_SIGNING_KEY is empty", nothing is published | to run |
| E14-60 | e2e | run the AUR workflow (Actions, AUR, tag of a release) while the AUR account does not exist | only that workflow fails, with "the AUR refused the key" for each of the two packages; the files are in the artifact `output-aur` | to run |
| E14-61 | unit | `bun test tests/repositories.test.ts` in `site/` | `tests/repositories.test.ts` passes | to run |
| E14-62 | static | the commands of the three sections of `docs/install.md` against the dnf5, apt and pacman manuals | every option exists | to run |
| E14-63 | hardware | **care**: on a real Fedora, Debian and Arch computer with a console, install through the repository, `openstentor info` | installs, the guard runs, boot parameters unchanged | to run |
| E14-96 | e2e | with the real key: a computer of each system that added the former repository for the 0.2.0, after the first run of Repositories that follows the move | one normal update later, its only address is the new one; `dnf` asked once to accept the key | to run |

### Full rehearsal, step by step

Needs `podman`, `python3`, the tag `v0.2.0` and a checkout of BaptGosse/linux-packages. Everything stays in the work folder; the
key is thrown away with it. The packages are the files of the release 0.2.0.

1. `gh release download v0.2.0 -R BaptGosse/OpenStentor --dir packages --pattern '*.rpm' --pattern '*.deb' --pattern '*.pkg.tar.zst' --pattern 'openstentor-0.2.0-linux-x86_64.tar.gz' --pattern 'openstentor-0.2.0-linux-aarch64.tar.gz'`.
2. `mkdir work && packaging/repository/rehearse.sh work packages <linux-packages>`. It:
   1. makes a throwaway key (primary and signing subkey, with a passphrase);
   2. builds the former repository with the scripts of the tag `v0.2.0`, address `http://127.0.0.1:8081`;
   3. builds the shared one with the scripts of linux-packages, address `http://127.0.0.1:8082`, twice: the second one has a newer release package;
   4. takes the release packages from the shared one with `shared-release.sh`, and builds the former repository again with the scripts of today;
   5. for each system, starts a container, installs with the commands of the 0.2.0, then serves the new tree at the former address
      and makes a normal update (`dnf upgrade`, `apt-get upgrade`, `pacman -Syu`): one repository must be left, the shared one;
   6. makes the shared repository publish, updates again, stops the former address, and updates once more;
   7. removes everything, then follows the commands of the 0.2.0 again: the same single repository must be left.
3. Read `work/log/client-rpm.log`, `client-deb.log` and `client-arch.log`. The script stops at the first command that fails.

## Update notice

Issue #14. Code: `app/src/update.rs`, `app/src/pages/app_settings/updates.rs`, the command `check-update` in
`app/src/cli.rs`, `crates/ui/ui/pages/settings/update.slint`; on the site `site/src/lib/server/version.ts` and
`site/src/routes/version.json`. A look is one request to `https://openstentor.baptgosse.eu/version.json`; nothing is
downloaded or run. The simulated looks of `--demo` never use the network: `--state update=NAME` with `latest`, `new`,
`package`, `offline`, `no-answer` or `unreadable`; `--state update-looked` presses the button at start, `--state
update-banner` makes the daily look at start.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E14-97 | unit | `cargo test -p openstentor update::tests::versions_are_compared_as_numbers` and `update::tests::only_plain_numbers_with_dots_are_a_version` | 0.10.0 is newer than 0.9.0, 1.2 equals 1.2.0; a version with a letter, a sign, an empty part, a space, five numbers or ten digits is refused | to run |
| E14-98 | unit | `cargo test -p openstentor update::tests::a_bad_answer_is_refused` and `update::tests::an_answer_over_four_kilobytes_is_refused_even_when_it_is_valid` | an empty answer, a page of HTML, a missing, null or numeric version, a pre-release and an answer of 4097 bytes are refused; one of exactly 4096 bytes is read | to run |
| E14-99 | unit | `cargo test -p openstentor update::tests::an_address_that_is_not_https_is_refused_before_anything_is_sent` | http, ftp, file, a relative address and an empty one are refused without a request | to run |
| E14-100 | unit | `cargo test -p openstentor update::tests::the_way_the_program_was_installed_is_read_from_where_it_runs` and `update::tests::what_the_person_put_there_is_offered_a_download` | `/usr/bin`, `/nix/store`, a Homebrew prefix or Cellar, `SNAP` and `FLATPAK_ID` are packages; `/usr/local/bin`, `/opt`, a home folder, a Windows path and an AppImage (even from `/usr/bin`) are not | to run |
| E14-101 | unit | `cargo test -p openstentor update::tests::the_application_looks_by_itself_once_a_day_at_most`, `it_never_looks_at_the_moment_of_opening`, `it_does_not_look_when_it_was_not_asked_or_while_a_recording_runs` and `a_clock_set_back_does_not_hold_the_next_look_off_for_ever` | with a given clock: no look before a minute, none within 24 hours of the last, none with the switch off or during a recording, one after a day, and a last look in the far future does not hold the next one off | to run |
| E14-102 | unit | `cargo test -p openstentor update::tests::the_memory_survives_a_run_and_a_damaged_file_is_forgotten`, `the_sentence_names_the_package_manager_instead_of_a_download` and `a_simulated_look_never_needs_the_network_and_names_its_states` | the day of the last look and the version told are kept; a damaged file is forgotten; the sentence says the package manager brings it for a packaged program; the simulation names its six states | to run |
| E14-103 | unit | `cargo test -p openstentor cli::tests::the_look_for_a_new_version` and `prefs::tests::the_daily_look_for_a_new_version_is_off_until_chosen` | `check-update` and `--check-update` are the same command, simulated with `--demo`; the daily look is off in a new file and in an old one | to run |
| E14-104 | unit | `bun test tests/version.test.ts` in `site/` | the file names the latest published release and its day, nothing else; empty while no release is known; a tag that is not plain numbers gives none | to run |
| E14-105 | static | `bun run check` and `bun test` in `site/`, then `bun run build` and `bun test tests/version.test.ts` | `build/version.json` exists beside `robots.txt`, as `{"version":"X.Y.Z","date":"YYYY-MM-DD"}` | to run |
| E14-106 | static | `just deny` | `ureq`, `rustls` with `ring` and `webpki-roots` pass the licences (CDLA-Permissive-2.0 is allowed for the roots) and the advisories | to run |
| E14-107 | static | `cargo build --release --locked -p openstentor` for Linux glibc and musl (x86-64, i686, ARM64, armhf, RISC-V), Windows (x64, ARM64, x86), macOS, FreeBSD, OpenBSD, NetBSD and DragonFly | `ring` builds everywhere without cmake or nasm | to run |
| E14-108 | e2e | `openstentor --demo --page about --state update=latest --state update-looked --size 1280x800 --screenshot /tmp/update-latest.png`, then `update=new`, `update=package`, `update=offline`, `update=no-answer`, `update=unreadable` | About, Updates: "You have the latest version."; "OpenStentor 0.5.0 is out." with the button "Open the download page"; the same sentence with "The package manager of your system will bring it." and no button; and the three sentences "Could not look for a new version: ..." (no network, the site did not answer, the answer cannot be read); the window stays usable meanwhile | to run |
| E14-109 | e2e | `openstentor --demo --page console --state update=new --state update-banner --size 1280x800 --screenshot /tmp/update-banner.png`, then `update=package` | a quiet line across the window with the sentence, the button "Open the download page" and "Not now"; for a package, the sentence and "Not now" only; no window opens by itself | to run |
| E14-110 | e2e | `openstentor --demo --page settings --state section=18 --state update=new --state update-looked`, in light and dark, at 900x600 | Settings, About: the button, the sentence, the switch "Look once a day" off, and under it the line that says nothing is sent but an ordinary request to openstentor.baptgosse.eu; nothing cut; the search finds "update" and "daily" | to run |
| E14-111 | e2e | `openstentor --demo --state update=new --state update-banner --language fr`, then de, nl, it, es, zh, ru, da and `qps` | the sentences, buttons and the line under the switch are translated and fit | to run |
| E14-112 | e2e | `openstentor --demo --state update=offline check-update; echo $?`, then `update=new`, `update=latest` and `--json` | the result is printed, exit 0 when the look was made whether or not there is something new, non-zero only for the three failures; with a newer version for a download, the address of the download page follows | to run |
| E14-113 | e2e | with temporary configuration and state folders (`XDG_CONFIG_HOME`, `XDG_STATE_HOME`), the daily switch on and the last look written a day back in `update.json`, start a recording on the simulated console before the first minute is over | no look and no line while the recording runs; after it, one look, one line | to run |
| E14-114 | hardware | on a real computer with the network: `openstentor check-update` against the site once a release exists, then with the network cable out, then with the site name pointed at nothing in `/etc/hosts` (undo afterwards) | "You have the latest version." or the sentence for a newer one, exit 0; "there is no network" and "the site did not answer" with a non-zero exit; the request seen in a proxy carries the user agent `OpenStentor` and no other identifying header | to run |
| E14-115 | hardware | on a machine each, with the daily switch on and a newer version on the site: the rpm, the deb and the Arch package from the repositories of packages.baptgosse.eu; the same files installed by hand; the Nix package; the AppImage | the three packages from a repository say that the package manager of the system will bring it, without a download button; the files installed by hand, the Nix package and the AppImage offer the download page | to run |
