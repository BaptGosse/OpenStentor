# Installing OpenCaster on Linux

Goal: from download to a connected console in two minutes. Three steps on every distribution:

1. install the package (short path below);
2. run `sudo /usr/libexec/opencaster/opencaster-protect apply` once, then restart (freeze protection);
3. plug the console in and start OpenCaster.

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
the logged-in user can open it without being root. The package reloads udev; unplug and replug the
console if it was already connected. For the AppImage and the Flatpak, install it once by hand:

```
sudo install -Dm644 70-opencaster.rules /etc/udev/rules.d/70-opencaster.rules
sudo udevadm control --reload-rules
```

(the file is in `packaging/linux/` of the source, and under `share/opencaster/udev/` in the Flatpak).

## Freeze protection

When a program stops reading from the console's control interface, the console waits forever and
its faders and buttons stop answering until it is restarted. The kernel parameter

```
usbhid.quirks=0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x004e:0x00000400,0x19f7:0x004f:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0072:0x00000400,0x19f7:0x0073:0x00000400,0x19f7:0x0078:0x00000400,0x19f7:0x0079:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400
```

keeps the interface drained, for every USB id of the Pro II and of the Duo in every USB mode.
OpenCaster refuses to open the console without it.
**No package changes boot parameters.** You do it, with a helper that shows its plan first:

```
sudo /usr/libexec/opencaster/opencaster-protect            # show the plan, change nothing
sudo /usr/libexec/opencaster/opencaster-protect apply      # show the plan, ask, apply
sudo /usr/libexec/opencaster/opencaster-protect undo       # remove only our entries
```

It detects rpm-ostree, grubby, GRUB (`/etc/default/grub`) and systemd-boot (`/etc/kernel/cmdline`),
merges with an existing `usbhid.quirks` value, does nothing when already applied, never deletes a
file (edited files get a `.opencaster.bak` copy), and asks before acting (`--yes` to skip the
question, `--method` to force a detection). Restart afterwards; `opencaster info` reports whether
the protection is active. The script is also in the source tree
(`packaging/linux/opencaster-protect`), for the AppImage, Flatpak and manual installs.

## Nix

```
nix run github:BaptGosse/OpenCaster          # try it
nix develop github:BaptGosse/OpenCaster      # development shell
```

On NixOS, add the flake as an input and enable the module. It installs the package and the udev
rule and sets the kernel parameter (turn that off with `freezeProtection = false`):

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

What does not work: the sandbox cannot install the udev rule nor the kernel parameter (do both on
the host, see above), and the runtime has no `pw-dump`, `pw-record`, `pw-play`, `udisksctl`,
`ffmpeg`, `zenity` or `kdialog`, so audio capture and playback, recording import and the dialogs
that rely on those tools are unavailable. Prefer a native package or the AppImage when you can.

## Building from source

Rust 1.92 or later, plus the fontconfig and xkbcommon development files:

```
cargo build --release --locked -p opencaster
packaging/linux/stage.sh target/release/opencaster "$PWD/stage" /usr   # optional, lays out the files
```

The release profile uses fat LTO, one codegen unit, stripped symbols and `panic = "abort"`: the link
takes a few minutes and uses several gigabytes of memory. For quick local builds use
`cargo build -p opencaster`.

## Uninstalling

Use your package manager (`dnf remove opencaster`, `apt remove opencaster`, `pacman -R opencaster`).
To undo the kernel parameter run `opencaster-protect undo` before removing the package, or from the
source tree afterwards. Preferences and shows stay in `~/.config/opencaster` and
`~/.local/share/opencaster`; remove them by hand if you want to.
