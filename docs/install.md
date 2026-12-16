# Installing OpenCaster on Linux

Goal: from download to a connected console in two minutes. Two steps:

1. install the package (short path below);
2. plug the console in and start OpenCaster.

The AppImage and the Flatpak need a third one, see [Freeze protection](#freeze-protection).

Packages are on the [releases page](https://github.com/BaptGosse/OpenCaster/releases) for x86_64
and aarch64. Nothing is published to a distribution repository yet (Copr and the AUR are planned).
Every file is listed in `SHA256SUMS` and carries a build provenance attestation:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenCaster
```

## Short path per distribution

| Distribution | Command |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./opencaster-<version>-1.*.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./opencaster-<version>-1.*.rpm`, then restart |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./opencaster_<version>_amd64.deb` (`arm64` on ARM) |
| Arch, Manjaro, EndeavourOS | download `packaging/linux/arch/PKGBUILD` (or `git/PKGBUILD` for the development version), then `makepkg -si` |
| NixOS | see [Nix](#nix) |
| Any other distribution | AppImage: `chmod +x OpenCaster-<version>-x86_64.AppImage && ./OpenCaster-<version>-x86_64.AppImage` |
| Immutable or sandbox-only | Flatpak, with limits: see [Flatpak](#flatpak) |

The RPM and the deb pull their runtime tools in by themselves. The AppImage, Flatpak and Nix
(outside NixOS) need the tools listed below on the host.

## Runtime tools

OpenCaster calls these programs; the native packages depend on them.

| Tool | Package (Fedora / Debian / Arch) | Used for |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free or ffmpeg / ffmpeg / ffmpeg | converting recordings and pad sounds |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | console audio devices and meters |
| `udisksctl` | udisks2 / udisks2 / udisks2 | mounting the console storage |
| `zenity` or `kdialog` | zenity or kdialog | file dialogs |
| `xdg-open` | xdg-utils | opening links and folders |

## Access to the console (udev)

The packages install `70-opencaster.rules`, which tags the console's `hidraw` node `uaccess` so
the logged-in user can open it without being root. The package applies it at once, also to a console
that is already plugged in. For the AppImage and the Flatpak, install it once by hand:

```
sudo install -Dm644 70-opencaster.rules /etc/udev/rules.d/70-opencaster.rules
sudo udevadm control --reload-rules
```

(the file is in `packaging/linux/` of the source, and under `share/opencaster/udev/` in the Flatpak).

## Freeze protection

Once a program has talked to the console, the console reports every change to the computer and waits
until the report is read. If nothing reads its control interface any more, it waits forever: faders and
buttons stop answering until it is restarted. Something must keep reading.

### The guard

The packages install it, and there is nothing to set up: no command, no restart, no boot parameter.

1. `opencaster-guard` is a small program that does one thing: it reads the control interface of one
   console and throws everything away. It never writes to it.
2. A udev rule starts it as a service as soon as a RØDE console is plugged in, whatever its model and USB
   mode: `opencaster-guard@hidraw12.service`, one per console.
3. Linux gives each program its own copy of what the console sends, so the guard takes nothing from
   OpenCaster. It sleeps between two reports, without a timer.
4. It runs without any of the powers of root: no network, one device, read-only.
5. Before it opens a console, OpenCaster checks that a guard is listening to that very console, or that the
   kernel is (see below). Otherwise it does not open it, and says what to do.
6. The guard ends when the console is unplugged, and never before: an update does not restart it, and
   removing the package does not stop it.

What it rests on, moment by moment: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

To check it:

```
opencaster info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'opencaster-guard@*'        # one line per console, active (running)
```

To remove it, remove the package, then unplug the console once. To keep the package without the guard:
`sudo systemctl mask opencaster-guard@.service`, then unplug the console and plug it in again. Do not stop
the service while the console is plugged in: if a program has talked to the console, it freezes at the
next change.

| Installed from | Guard |
|----------------|-------|
| rpm, deb, Arch | yes, also for a console that is already plugged in |
| NixOS module | yes (`freezeProtection`) |
| archive `opencaster-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf opencaster-*-linux-*.tar.gz -C /`, then `sudo /usr/libexec/opencaster/opencaster-guard-reload` |
| source | `just install`, then `just uninstall` to remove it |
| AppImage, Flatpak | no: they cannot install a service. Install the archive above beside them, or set the kernel parameter |

### Without systemd

udev cannot run a program that lasts, so your service manager has to start the guard. The simplest is the
kernel parameter below. Or take the guard from the archive and run this script as a service that is
started again when it ends, for example as `/etc/sv/opencaster-guard/run` with runit, or with
`supervisor=supervise-daemon` and `respawn_delay=2` with OpenRC:

```sh
#!/bin/sh
# Guards the first RØDE console found.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/opencaster/opencaster-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenCaster recognises that guard like the other one. Nobody has tried it on these systems yet.

### Kernel parameter

The kernel can read the console by itself. It takes a boot parameter and a restart. For a Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

for a Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

The kernel takes **four entries in all**, every device together. It ignores the rest, and where `usbhid` is
a module (Debian, Ubuntu) a longer list keeps the driver from starting: USB keyboards and mice stop
working. Earlier versions of this page gave seven to fourteen entries: if you copied them, run the helper
below before you restart. A second `usbhid.quirks` is written over the first: keep one.

The four ids are the normal USB modes of the model. The second USB port, which takes no command, and the
mode of a firmware update are left out.

**No package changes boot parameters.** You do it, with the console plugged in and a helper that shows its
plan first:

```
sudo /usr/libexec/opencaster/opencaster-protect            # show the plan, change nothing
sudo /usr/libexec/opencaster/opencaster-protect apply      # show the plan, ask, apply
sudo /usr/libexec/opencaster/opencaster-protect undo       # remove only our entries
```

It keeps the entries of your other devices and gives the console the places left, its current USB id
first. With four other entries there is no place for the console, and it says so: use the guard.

It detects rpm-ostree, grubby, GRUB (`/etc/default/grub`) and systemd-boot (`/etc/kernel/cmdline`),
does nothing when already applied, never deletes a file (edited files get a `.opencaster.bak` copy),
and asks before acting (`--yes` to skip the question, `--method` to force a detection, `--console
pro-ii` or `--console duo` when the console is not plugged in). Restart afterwards: the kernel reads the
parameter only while it starts, and nothing applies it before. `opencaster info` reports whether the
protection is active, and warns when the next restart would lose it. The script is also in the source
tree (`packaging/linux/opencaster-protect`), for the AppImage, Flatpak and manual installs.

Parameter and guard can be used together. If you have the guard, you can take the parameter away with
`undo`.

## Nix

```
nix run github:BaptGosse/OpenCaster          # try it
nix develop github:BaptGosse/OpenCaster      # development shell
```

On NixOS, add the flake as an input and enable the module. It installs the package, the udev rules and
the freeze guard (turn that off with `freezeProtection = false`). `kernelParameter = true` adds the kernel
parameter, for a Pro II or for a Duo with `console = "duo"`; entries of other devices then go in
`otherQuirks`, not in a second `usbhid.quirks`:

```nix
{
  imports = [ opencaster.nixosModules.default ];
  programs.opencaster.enable = true;
}
```

## Flatpak

The manifest is `packaging/linux/flatpak/io.github.baptgosse.OpenCaster.yml`. It is built locally
for now (the crate list is generated, not committed):

```
git clone https://github.com/flatpak/flatpak-builder-tools
packaging/linux/flatpak/generate-sources.sh flatpak-builder-tools/cargo/flatpak-cargo-generator.py
cd packaging/linux/flatpak
flatpak-builder --user --install --force-clean build-dir io.github.baptgosse.OpenCaster.yml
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
cargo build --release --locked -p opencaster -p opencaster-device
packaging/linux/stage.sh target/release/opencaster "$PWD/stage" /usr   # optional, lays out the files
```

The release profile uses fat LTO, one codegen unit, stripped symbols and `panic = "abort"`: the link
takes a few minutes and uses several gigabytes of memory. For quick local builds use
`cargo build -p opencaster`.

## Uninstalling

Use your package manager (`dnf remove opencaster`, `apt remove opencaster`, `pacman -R opencaster`).
The guard of a console that is plugged in goes on until you unplug it, so that the console does not
freeze. If you had set the kernel parameter, run `opencaster-protect undo` before removing the package, or
from the source tree afterwards. Preferences and shows stay in `~/.config/opencaster` and
`~/.local/share/opencaster`; remove them by hand if you want to.
