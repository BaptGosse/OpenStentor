<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/openstentor-horizontal-dark-background.svg">
    <img src="assets/logo/openstentor-horizontal-light-background.svg" alt="OpenStentor" width="460">
  </picture>
</p>

An open-source, native desktop companion for the RØDECaster Pro II. Linux first, macOS and
Windows planned.

> OpenStentor is an independent project. It is not affiliated with, endorsed by or supported by
> RØDE Microphones. RØDE and RØDECaster are trademarks of their respective owner.

**Status: early development.** Today OpenStentor can:

- show the console live: fader positions, source colours and mutes, physical and virtual faders;
- save the complete console state (a "show") to a file on your computer, with Wi-Fi, network and
  account credentials removed by default;
- do the same from the command line.

Restoring a saved show to the console, pad management and editing settings are next.

## Freeze protection (read this first)

Once a program has opened a session with the console, the console waits for each of its
updates to be read. If the program then closes the control interface and nothing reads from it
anymore, the console waits forever: faders and mute buttons stop responding until it is
restarted.

The packages (rpm, deb, Arch, NixOS) install a guard against this, with nothing to set up and no
restart: a tiny service that udev starts for each console that is plugged in, and that reads its control
interface until it is unplugged. It never writes to the console, has no network access and can open
nothing else. [How it works, how to check it, how to remove it](docs/install.md#freeze-protection).

OpenStentor refuses to open a console that nothing protects.

Without the guard (AppImage, Flatpak, systems without systemd), the kernel can do the same with the quirk
`HID_QUIRK_ALWAYS_POLL`. With the console plugged in, run the helper, which shows its plan, keeps the
entries of your other devices and asks before it changes anything, then restart your computer:

```sh
sudo packaging/linux/opencaster-protect apply
```

Or set the parameter yourself, as described in
[docs/install.md](docs/install.md#kernel-parameter). **Never more than four entries in all, every device
together**: the kernel ignores the rest, and on some systems USB keyboards stop working.

`opencaster info` tells you whether the protection is active.

## Installing from source

You need a recent Rust toolchain (1.92 or later) and the fontconfig development files:

- Fedora: `sudo dnf install cargo rust fontconfig-devel`
- Debian, Ubuntu: `sudo apt install cargo libfontconfig1-dev libxkbcommon-dev`

```sh
cargo build --release
./target/release/opencaster
```

To install it for every user under `/usr/local`, with the udev rules that let you talk to the console
without root and the freeze guard:

```sh
just install      # and just uninstall
```

## Usage

```
opencaster [--demo]                         Open the application
opencaster save-show [--demo] [--include-credentials] [--output DIR]
opencaster info [--demo]                    Console and freeze protection status
```

`--demo` replaces the console with a simulated one, handy to try the interface without hardware.
`--demo duo` simulates a RØDECaster Duo instead of a Pro II. The Duo is recognised and handled by the
same code, but nobody has tried OpenCaster on a real one yet: it is shown as "compatible, untested".
Shows are saved in `~/.local/share/opencaster/shows` on Linux (`OPENCASTER_SHOWS_DIR` overrides it).

## Sound files on pads

In the Pads page, a sound pad (or an empty slot) has an **Assign sound file…** button. OpenStentor
puts the console in transfer mode, waits for its storage to appear as a USB drive (mounting it with
`udisksctl` if the desktop did not), copies the file into the pad's folder, unmounts the drive and
takes the console out of transfer mode. The console's own controls are paused meanwhile; it is
always taken out of transfer mode, also after an error, a cancel or when OpenStentor closes.

- Files that are not already 48 kHz 24-bit stereo WAV are converted with `ffmpeg`
  (Fedora: `sudo dnf install ffmpeg-free`, Debian and Ubuntu: `sudo apt install ffmpeg`).
- The file dialog uses `zenity` or `kdialog`; without them, a path field is shown instead.
- Existing files on the console are never deleted or overwritten: a new file takes a free name.

## Show files

A show file is JSON:

| Field      | Content                                                                    |
|------------|----------------------------------------------------------------------------|
| `format`   | Always `opencaster-show`                                                   |
| `version`  | File format version, currently `1`                                         |
| `device`   | Console name reported over USB                                             |
| `firmware` | Firmware version, for example `1.7.7`                                      |
| `show`     | Name of the show active on the console                                     |
| `exported` | RFC 3339 timestamp                                                         |
| `redacted` | Properties that were blanked, as `NODE.property`                           |
| `state`    | Base64 of the complete state tree, in the console's own binary encoding    |

Blanked values keep their place in the tree so that every path stays valid. A show saved with
`--include-credentials` contains your Wi-Fi password and account credentials: keep it private.

## How it works

The console exposes its whole state as a JUCE `ValueTree` and keeps it in sync with
`ValueTreeSynchroniser` messages carried over a vendor-defined USB HID interface: each message is
prefixed with its little-endian length and split into 255-byte chunks sent as 256-byte reports
(report 3 to the console, report 4 from it). After a short handshake the console sends a full
snapshot of its state (about 870 nodes and 7,000 properties), then every change as it happens.

The workspace has three crates:

- `crates/protocol`: values, trees, sync messages and HID framing; no I/O;
- `crates/device`: transports (Linux hidraw), live session, freeze protection check, a simulated
  console that speaks the real protocol, and show snapshots with credential redaction;
- `app`: the Slint interface, the connection worker and the command line.

## Development

```sh
just check      # format check, clippy with warnings as errors, all tests
just coverage   # HTML coverage report (needs cargo-llvm-cov)
just deny       # licences, advisories and duplicate dependencies (needs cargo-deny)
```

The test suite covers:

- unit tests next to the code;
- property tests (`proptest`): encoding round trips, and decoding arbitrary bytes never panics;
- integration tests against the simulated console: handshake, live updates, writes, redaction;
- headless interface tests with Slint's testing backend, driving the window through its
  accessibility tree;
- an optional regression test on a real console capture: set `OPENCASTER_REAL_STATE` to a
  full-sync message saved from your console. Never commit such a file: it contains your
  credentials and serial number.

Continuous integration runs formatting, clippy, tests on Linux, macOS and Windows, a minimum Rust
version check, coverage and `cargo deny`.

## Licence

OpenStentor is free software under the [Mozilla Public License 2.0](LICENSE). In short: use it,
change it and share it as you like; the files that come from here stay free, changes included,
whoever publishes them; what you add in files of your own is yours, even sold. Anyone who sells a
product built on it must tell the buyers where to get this code, for free.

The name and the logo are not part of the licence: see [TRADEMARKS.md](TRADEMARKS.md).

The interface is made with [Slint](https://slint.dev), used under the Slint Royalty-free Desktop,
Mobile, and Web Applications License; the attribution is shown on the About page.

## The name

<img src="assets/logo/openstentor-voice.svg" alt="" width="100%">

In the Iliad, Stentor is the herald whose voice is as loud as that of fifty men. A console gives
people a voice and carries it far; this one is open to everybody.

The project was called OpenCaster until December 2026. The command, the packages and the folders
still carry that name in the code and change with the next version.
