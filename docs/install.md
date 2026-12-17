# Installing OpenStentor

**This is a beta (0.3.0).** The packages are out, but little of the application has been confirmed on a real console, and the Windows, macOS and BSD files have only been opened on test machines, without a console. Do not use it for the first time during a live show, and save your setup first. The shortest way is the rpm, deb or Arch repository described below: OpenStentor is then updated with the system. Every file is also on the [releases page](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD and DragonFly](#openbsd-netbsd-and-dragonfly), or Linux below. What works on each system is in
[platforms.md](platforms.md).

## File names

Each release has one file per system and processor. The names never change form, so that a download
button can be computed from the system and the processor:

| System | Processor | Preferred file | Other files |
|--------|-----------|----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, any processor; `openstentor-<version>-windows-x86_64-portable.exe` and `openstentor-<version>-windows-x86_64.zip`, nothing to install |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | the same `-windows-setup.exe`; `-windows-aarch64-portable.exe` and `-windows-aarch64.zip` |
| Windows 10 | 32-bit x86 | `openstentor-<version>-windows-i686.msi` | the same `-windows-setup.exe`; `-windows-i686-portable.exe` and `-windows-i686.zip` |
| Windows 10, 11 | all three | `openstentor-<version>-windows.msixbundle`, only once it is signed | `openstentor-<version>-windows.appinstaller` beside it |
| macOS 12 and later | Apple silicon and Intel | `openstentor-<version>-macos-universal.dmg` | |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` and `-dragonfly-` in place of `-openbsd-` |
| Linux, glibc 2.35 and later | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.*.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst` |
| Linux, glibc 2.35 and later | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.*.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst` |
| Linux, glibc 2.35 and later | ARMv7 with hardware floating point | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 and later | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 and later | 32-bit x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 and later) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | |
| Linux, musl (Alpine 3.24 and later) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | |

`<version>` has no leading `v`. The archives of Linux hold a `usr` folder to unpack at the root:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 and 11 are the only Windows versions OpenStentor is built for: Rust has needed Windows 10 since 1.78, and the
program has never been tried on anything older.

Three ways to install it, with the same look and the same result:

- **The `.msi`** (preferred): open it and follow the wizard. It asks for the folder, whether to add a shortcut in the
  Start menu and on the desktop and the `openstentor` command in new terminals, and offers to open OpenStentor at the
  end. It speaks the language of Windows: English, French, German, Spanish, Italian, Dutch, Russian, Chinese
  (simplified) and Danish. An older version, the 0.1.0 included, is replaced and Installed apps keeps one entry.
- **The `-windows-setup.exe`**: one file for the three processors. It picks the right MSI, shows the same pages in the
  same languages, and installs it. Removing it is done in Installed apps, like the MSI, which it leaves as the only entry.
  It is about three times heavier, because it carries all three.

Two more need no installation, for a USB stick or a computer where you may not install:

- **The portable program**, `openstentor-<version>-windows-<processor>-portable.exe`: one file, to take when you want
  nothing else. Open it where it is. It keeps its settings, shows, recordings and cache in an `OpenStentor-data` folder
  beside itself, and writes nothing in `%APPDATA%`, `%LOCALAPPDATA%` or the registry. When it cannot write there (a
  read-only drive, Program Files) it says so and uses the usual folders. It cannot start with Windows, and its
  notifications come under the name of Windows PowerShell.
- **The `.zip`**: unpack it anywhere and open `OpenStentor.exe`; it also holds the command line program,
  `bin\openstentor.exe`. It uses `%APPDATA%\openstentor` like the MSI, unless a folder named `OpenStentor-data` stands
  beside `OpenStentor.exe`: create one to make it portable too, and the command line program follows it.

Silent installs, for scripts and for a fleet of computers:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Removing OpenStentor never deletes your shows, your sounds and your settings: they stay in `%APPDATA%\openstentor`, and the
wizard says so before it removes anything.

The files are not signed yet, the portable program included: Windows shows "Windows protected your PC"; choose "More info", then "Run anyway".

**MSIX.** The `.msixbundle` is the format of the Microsoft Store and of the "Install" button of Windows 11. It is not
offered to anybody until it is signed, because Windows refuses a package that is unsigned or signed by a stranger.
Once there is a certificate (secrets `MSIX_CERTIFICATE` and `MSIX_CERTIFICATE_PASSWORD`, variables `MSIX_IDENTITY_NAME`
and `MSIX_PUBLISHER`), the bundle is signed and comes with an `.appinstaller` that the site serves; a double click on it
installs the bundle and keeps it up to date. In the Store, Microsoft signs it. What changes against the MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Where the program lives | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, read-only |
| Shows, sounds, library | `%APPDATA%\openstentor` | `Documents\openstentor`, so that removing the package keeps them |
| Settings and caches | `%APPDATA%`, `%LOCALAPPDATA%` | the same folders, but private to the package and removed with it |
| Start at login | `Run` key of the registry | the startup task of the package (Settings, Apps, Startup) |
| `openstentor` command | `PATH` | an execution alias, no `PATH` change |

The first time the MSIX runs, it copies the shows and the library of `%APPDATA%\openstentor` into `Documents\openstentor`,
and leaves the originals where they were. Both formats can be installed side by side; keep one.

Converting sounds needs ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Open the `.dmg` and drag OpenStentor to Applications. The application is not notarised yet: the first
time, macOS refuses to open it; go to System Settings, Privacy and Security, and choose "Open
Anyway".

The level meters listen to the console's USB audio, so macOS asks for access to the microphone.
Nothing is recorded or sent; refuse and everything but the meters works. Converting sounds needs
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Take the `.pkg` of your release, 14 or 15: a package only installs on the release it was made for.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

It creates the group `openstentor`. To reach a console, load the driver, join the group and let the rule give
it the console. A console that is plugged in gets the group by itself; the script is for the ones that were there
when the machine started:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Log in again so that the group counts. If OpenStentor says that it is not allowed to open the console, the same
steps are on its page. The window needs a font, an X11 or Wayland session and `libxkbcommon`; converting sounds
needs ffmpeg and previews need `pw-play`. The pad storage is used when you mount it, for example
`sudo mount -t msdosfs /dev/da0s1 /mnt`, or when your desktop does; OpenStentor never mounts or formats a disk.
This was tried in a virtual machine, without a console: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD and DragonFly

Unpack the archive at the root, which puts the files in `/usr/local`:
`sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. The window needs a font, libxkbcommon and an
X11 session. These systems open the interface with the simulated console only (`openstentor --demo`): they have
no access to the console, and [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) says why. Tried in a
virtual machine, without a console.

## Linux

Goal: from download to a connected console in two minutes. Two steps:

1. install the package (short path below);
2. plug the console in and start OpenStentor.

The AppImage and the Flatpak need a third one, see [Freeze protection](#freeze-protection).

Packages are on the [releases page](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu and Arch
also have a [repository](#repositories): add it once, and the system then updates OpenStentor with everything else.
Every file is listed in `SHA256SUMS` and carries a build provenance attestation:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repositories

Two commands per system, then `dnf upgrade`, `apt upgrade` or `pacman -Syu` keep OpenStentor up to date. The
repositories are signed. The key of the project has this fingerprint, to compare before you trust it:

```
81F9713FF802032E525D7450016A27829811841F
```

The packages in the repositories are named `openstentor`. The repository files are small: the address
and the key are in a package, `openstentor-release`, that comes with the application, so a later change of
address or key reaches you with a normal update. For how this is built and published, see
[repositories.md](repositories.md).

### Fedora, Nobara, Bazzite and other rpm systems (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://openstentor.baptgosse.eu/rpm/openstentor.repo
sudo dnf install openstentor
```

`dnf` shows the key and its fingerprint the first time and asks to import it: compare it with the one above.
On dnf 4 (Fedora 40 and older, Red Hat family) the first command is
`sudo dnf config-manager --add-repo https://openstentor.baptgosse.eu/rpm/openstentor.repo`.
On Silverblue, Kinoite and Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/openstentor.repo https://openstentor.baptgosse.eu/rpm/openstentor.repo && rpm-ostree install openstentor`,
then restart.

Check the key without installing anything:
`curl -fsSL https://openstentor.baptgosse.eu/rpm/openstentor.asc | gpg --show-keys --fingerprint`.

Remove: `sudo dnf remove openstentor openstentor-release`. The key stays in the rpm database; to remove it too, find it
with `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` and give its name to `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg https://openstentor.baptgosse.eu/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources https://openstentor.baptgosse.eu/deb/openstentor.sources
sudo apt update && sudo apt install openstentor
```

The key is used for this repository only (`Signed-By` in the `.sources` file), never `apt-key`. `curl` is
`sudo apt install curl` if it is missing. Check the key: `gpg --show-keys --fingerprint /etc/apt/keyrings/openstentor.gpg`.

Remove: `sudo apt purge openstentor openstentor-release`. If `openstentor-release` was never installed, also
`sudo rm /etc/apt/sources.list.d/openstentor.sources /etc/apt/keyrings/openstentor.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://openstentor.baptgosse.eu/arch/openstentor.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://openstentor.baptgosse.eu/arch/openstentor-release.pkg.tar.zst
printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

The first command trusts only the key whose fingerprint you give: it fails if the downloaded key is another one.
`pacman.conf` cannot be changed by a package, so it only points to `/etc/pacman.d/openstentor-mirrorlist`, a file
that `openstentor-release` owns and updates.

Remove: `sudo pacman -Rns openstentor openstentor-release`, delete the two `[openstentor]` lines of
`/etc/pacman.conf`, then `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### Other distributions

AppImage, archives, Nix and Flatpak: see the next sections.

## Short path per distribution

The table installs one file you downloaded; it does not update itself. Prefer the repositories above when your system has one.

| Distribution | Command |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.*.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.*.rpm`, then restart |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` on ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` on ARM) |
| NixOS | see [Nix](#nix) |
| Any other distribution | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add fontconfig libxkbcommon mesa-gles ffmpeg pipewire-tools udisks2 xdg-utils zenity`, then unpack the `linux-musl` archive |
| Immutable or sandbox-only | Flatpak, with limits: see [Flatpak](#flatpak) |

The RPM and the deb pull their runtime tools in by themselves. The AppImage, Flatpak and Nix
(outside NixOS) need the tools listed below on the host.

The application speaks nine languages. The Chinese one needs a font with the Han characters on the system: most
desktops already have one, and the packages only suggest it. Without such a font, the Chinese characters may show as
empty squares: install one, for example Noto Sans CJK.

## From a version with the former name

The application was called OpenCaster before its first public version. <!-- FORMER name -->

1. Install OpenStentor. Its rpm, deb and Arch packages remove a package of the former name by themselves; on
   Windows the new `.msi` replaces the old one. On macOS, put the old application in the trash.
2. If the old version was installed by hand, run `packaging/linux/remove-former.sh` from the source tree, once
   with `sudo` for the files of the whole system and once without for those of your home folder. It shows the
   list and asks. Both can be installed meanwhile: two guards that read the same console do no harm.
3. Unplug the console and plug it in again, when you do not need it: the old guard ends there. Do not stop it
   while the console is plugged in.

At its first start OpenStentor copies the shows, settings and state of the old version, and leaves the originals
where they are. It opens shows, boards and voice presets saved by it. A kernel parameter set by the old helper
keeps working: `openstentor-protect` recognises it. Two things are not taken over: "Start at login", to switch on
again in Settings, and the microphone sources made on the Computer page, which go on working but are no longer
listed (files `60-*.conf` of `~/.config/pipewire/pipewire.conf.d`, to delete by hand).

## Runtime tools

OpenStentor calls these programs; the native packages depend on them.

| Tool | Package (Fedora / Debian / Arch) | Used for |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free or ffmpeg / ffmpeg / ffmpeg | converting recordings and pad sounds |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | console audio devices and meters |
| `udisksctl` | udisks2 / udisks2 / udisks2 | mounting the console storage |
| `zenity` or `kdialog` | zenity or kdialog | file dialogs |
| `xdg-open` | xdg-utils | opening links and folders |

## Access to the console (udev)

The packages install `70-openstentor.rules`, which tags the console's `hidraw` node `uaccess` so
the logged-in user can open it without being root. The package applies it at once, also to a console
that is already plugged in. For the AppImage and the Flatpak, install it once by hand:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(the file is in `packaging/linux/` of the source, and under `share/openstentor/udev/` in the Flatpak).

## Freeze protection

Once a program has talked to the console, the console reports every change to the computer and waits
until the report is read. If nothing reads its control interface any more, it waits forever: faders and
buttons stop answering until it is restarted. Something must keep reading.

### The guard

The packages install it, and there is nothing to set up: no command, no restart, no boot parameter.

1. `openstentor-guard` is a small program that does one thing: it reads the control interface of one
   console and throws everything away. It never writes to it.
2. A udev rule starts it as a service as soon as a RØDE console is plugged in, whatever its model and USB
   mode: `openstentor-guard@hidraw12.service`, one per console.
3. Linux gives each program its own copy of what the console sends, so the guard takes nothing from
   OpenStentor. It sleeps between two reports, without a timer.
4. It runs without any of the powers of root: no network, one device, read-only.
5. Before it opens a console, OpenStentor checks that a guard is listening to that very console, or that the
   kernel is (see below). Otherwise it does not open it, and says what to do.
6. The guard ends when the console is unplugged, and never before: an update does not restart it, and
   removing the package does not stop it.

What it rests on, moment by moment: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

To check it:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # one line per console, active (running)
```

To remove it, remove the package, then unplug the console once. To keep the package without the guard:
`sudo systemctl mask openstentor-guard@.service`, then unplug the console and plug it in again. Do not stop
the service while the console is plugged in: if a program has talked to the console, it freezes at the
next change.

| Installed from | Guard |
|----------------|-------|
| rpm, deb, Arch | yes, also for a console that is already plugged in |
| NixOS module | yes (`freezeProtection`) |
| archive `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, then `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| source | `just install`, then `just uninstall` to remove it |
| AppImage, Flatpak | no: they cannot install a service. Install the archive above beside them, or set the kernel parameter |

### Without systemd

udev cannot run a program that lasts, so your service manager has to start the guard. The simplest is the
kernel parameter below. Or take the guard from the archive and run this script as a service that is
started again when it ends, for example as `/etc/sv/openstentor-guard/run` with runit, or with
`supervisor=supervise-daemon` and `respawn_delay=2` with OpenRC:

```sh
#!/bin/sh
# Guards the first RØDE console found.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor recognises that guard like the other one. Nobody has tried it on these systems yet.

### Kernel parameter

The kernel can read the console by itself. It takes a boot parameter and a restart. For a Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

for a Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

and for both on one computer, which share the places, two USB modes each:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Setting the parameter replaces all of it: never use the line of one model on a computer that has both. The
guard covers every mode of every console.

The kernel takes **four entries in all**, every device together. It ignores the rest, and where `usbhid` is
a module (Debian, Ubuntu) a longer list keeps the driver from starting: USB keyboards and mice stop
working, with or without the guard. Earlier versions of this page gave seven to fourteen entries: if you
copied them, run the helper below before you restart. OpenStentor warns about such a list. A second `usbhid.quirks` is written over the first: keep one.

The four ids are the normal USB modes of the model. The second USB port, which takes no command, and the
mode of a firmware update are left out.

**No package changes boot parameters.** You do it, with the console plugged in and a helper that shows its
plan first:

```
sudo /usr/libexec/openstentor/openstentor-protect            # show the plan, change nothing
sudo /usr/libexec/openstentor/openstentor-protect apply      # show the plan, ask, apply
sudo /usr/libexec/openstentor/openstentor-protect undo       # remove only our entries
```

It keeps the entries of your other devices and gives the console the places left, its current USB id
first. A Pro II and a Duo share them, also when one of them is unplugged. With four other entries there is no place for the console, and it says so: use the guard.

It detects rpm-ostree, grubby, GRUB (`/etc/default/grub`) and systemd-boot (`/etc/kernel/cmdline`),
does nothing when already applied, never deletes a file (edited files get a `.openstentor.bak` copy),
and asks before acting (`--yes` to skip the question, `--method` to force a detection,
`--console pro-ii` or `--console duo` when the console is not plugged in). Restart afterwards: the kernel reads the
parameter only while it starts, and nothing applies it before. `openstentor info` reports whether the
protection is active, and warns when the next restart would lose it. The script is also in the source
tree (`packaging/linux/openstentor-protect`), for the AppImage, Flatpak and manual installs.

Parameter and guard can be used together. If you have the guard, you can take the parameter away with
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # try it
nix develop github:BaptGosse/OpenStentor      # development shell
```

On NixOS, add the flake as an input and enable the module. It installs the package, the udev rules and
the freeze guard (turn that off with `freezeProtection = false`). `kernelParameter = true` adds the kernel
parameter, for a Pro II, for a Duo with `console = "duo"` or for both with `console = "both"`; entries of other devices then go in
`otherQuirks`, not in a second `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

## Flatpak

The manifest is `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. It is built locally
for now (the crate list is generated, not committed):

```
git clone https://github.com/flatpak/flatpak-builder-tools
packaging/linux/flatpak/generate-sources.sh flatpak-builder-tools/cargo/flatpak-cargo-generator.py
cd packaging/linux/flatpak
flatpak-builder --user --install --force-clean build-dir io.github.baptgosse.OpenStentor.yml
```

What the sandbox grants: `--device=all` (the only way to reach `/dev/hidraw*`, and it exposes all
devices), Wayland/X11, GPU, the PipeWire socket, the UDisks2 system bus and `/run/media`.

What does not work: the sandbox cannot install the udev rule nor the freeze guard (do both on the host,
see above; start the Flatpak again after installing the guard), and the runtime has no `pw-dump`, `pw-record`, `pw-play`, `udisksctl`,
`ffmpeg`, `zenity` or `kdialog`, so audio capture and playback, recording import and the dialogs
that rely on those tools are unavailable. Prefer a native package or the AppImage when you can.

## Building from source

Rust 1.92 or later, plus the fontconfig and xkbcommon development files:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # optional, lays out the files
```

The release profile uses fat LTO, one codegen unit, and stripped symbols: the link
takes from a few minutes to half an hour and needs about 7 GB of free memory. For quick local builds use
`cargo build -p openstentor`.

## Uninstalling

Use your package manager (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`,
`pkg delete openstentor` on FreeBSD). The archives of the other BSDs have no remover: delete the files that
`tar -tzf` lists.
The guard of a console that is plugged in goes on until you unplug it, so that the console does not
freeze. If you had set the kernel parameter, run `openstentor-protect undo` before removing the package, or
from the source tree afterwards. Preferences and shows stay in `~/.config/openstentor` and
`~/.local/share/openstentor`; remove them by hand if you want to.
