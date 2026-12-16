<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/openstentor-horizontal-dark-background.svg">
    <img src="assets/logo/openstentor-horizontal-light-background.svg" alt="OpenStentor" width="460">
  </picture>
</p>

<p align="center"><b>OpenStentor is a free, native companion for the RØDECaster Pro II: see the console live and set it from your computer.</b></p>

<p align="center"><i>Loud, clear and free as the air.</i></p>

<p align="center">
  <picture>
    <img src="assets/screenshots/dark/console.png" alt="The Console page of OpenStentor: the RØDECaster Pro II drawn from above, with its faders, pads and meters" width="100%">
  </picture>
</p>

<p align="center"><sub>Console drawn: RØDECaster Pro II, designed and made by RØDE. The display is our own.</sub></p>

<p align="center"><a href="https://openstentor.baptgosse.eu">Website</a> | <a href="docs/install.md">Install</a> | <a href="docs/automation.md">Automation</a> | <a href="ROADMAP.md">Roadmap</a> | <a href="SUPPORT.md">Help</a></p>

OpenStentor is made for people who podcast and stream, and it is open to developers too. It runs on Linux
first, where RØDE has no app. It is an independent project: see [Independence](#independence).

**Status: first public version.** Read [what works today](#what-works-today) before you trust it with a show.
Little of it has been checked on a real console yet, and that section says which.

## What it does

The window has one page for each part of the console. A switch gives you the simple mode, which shows the
essential controls in plain words, or the advanced mode, which shows every parameter with its exact value.

- **Console**: the console drawn from above, with a display of our own, live. Faders, mutes, listen keys, pads,
  the record key and level meters follow the real one, and you can use them from the screen or the keyboard.
- **Channels**: the source of each channel, microphone gain, 48 V with a warning, and the voice processing:
  depth, sparkle and punch, or the equaliser, compressor, gate, de-esser and the others one by one, with curves.
- **Pads**: every pad type, sounds sent from your computer (converted for you), trim and fades, boards you can
  copy, move, import and export, and a sound library with preview.
- **Mixes**: who hears what. The routing of every output, custom mixes, headphones, monitor, Bluetooth, ducker
  and emergency mute.
- **Recordings**: record, pause, mark and stop, then copy the files to your computer, checked file by file.
- **Shows**: save the whole console to a file, compare two shows, keep automatic backups, and restore with a
  preview of every change. A show holds no Wi-Fi password or account unless you ask.
- **Computer**: which application plays on which console channel, and one click to move it (Linux).
- **Settings**: the console menus, the application, remote control, MIDI bindings, the freeze guard and a
  diagnostics report without personal data.
- **About**: version, licences and the independence notice.

## What works today

"Proven" means tried by hand on a real RØDECaster Pro II with firmware 1.7.7, on Linux. "Under test" means
written, working against the built-in simulated console, and waiting for its check on a real one. Every check
is in the [test book](docs/tests/README.md); two hardware lines of it have been run so far
([results](docs/tests/results/hardware)).

| Function | State |
|----------|-------|
| Reading the console live: faders, mutes, colours, pads | Proven |
| Saving a show to your computer, credentials removed | Proven |
| The freeze, and the kernel setting that stops it | Proven |
| Channels, voice processing, mixes, headphones, ducker | Under test |
| Mute, listen, virtual faders and pads from the computer | Under test |
| Sending sounds to pads, boards, sound library | Under test |
| Recording control, copying recordings, multitrack export | Under test |
| Backups, comparing shows, restoring a show | Under test, restoring is off until you switch it on |
| Application routing, combined sources, noise reduction | Under test |
| Command line, local socket, WebSocket, OSC, MIDI | Under test |
| The freeze guard service of the packages | Under test |
| Importing boards, deleting unused files | Under test, off until you switch them on |
| Wi-Fi, Bluetooth, CallMe and SIP settings, firmware check | Planned |
| Playing recordings on the console, rename and delete | Planned |
| Global shortcuts, pad actions, tray icon | Planned |
| Full keyboard and screen reader use, text size | Planned |

| System | State |
|--------|-------|
| Linux, x86-64 | The console was proven here. Packages are built, not yet installed from the repositories |
| Linux, ARM64, ARMv7, RISC-V, 32-bit x86, musl | Builds exist, never used with a console |
| Windows 10 and 11 | Builds exist, never started on a real machine |
| macOS 12 and later | Builds exist, never started on a real machine |
| RØDECaster Duo | Drawn and supported in the code, never tried on a real one |
| Two consoles at once | Written, never tried with two real consoles |
| Phones and tablets | Planned: [Android](https://github.com/BaptGosse/OpenStentor/issues/22) |

Details per system: [docs/platforms.md](docs/platforms.md). What comes next: [ROADMAP.md](ROADMAP.md).

## Install

**The packages are not out yet.** They come once the freeze guard, the pads and the restoring of shows have been
tried on a real console. Until then, [build from source](docs/install.md#building-from-source): the repositories and
files named below do not exist yet.

Fedora, Nobara and other rpm systems:

```sh
sudo dnf config-manager addrepo --from-repofile=https://openstentor.baptgosse.eu/rpm/openstentor.repo
sudo dnf install openstentor
```

Debian, Ubuntu, Mint and Pop!_OS:

```sh
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg https://openstentor.baptgosse.eu/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources https://openstentor.baptgosse.eu/deb/openstentor.sources
sudo apt update && sudo apt install openstentor
```

- **Arch, Manjaro, EndeavourOS**: two commands as well, with the fingerprint of the signing key to compare before
  you trust it: [docs/install.md](docs/install.md#arch-manjaro-endeavouros-x86-64-arm64).
- **AppImage** (any Linux): download it from the [releases](https://github.com/BaptGosse/OpenStentor/releases),
  then `chmod +x OpenStentor-*.AppImage` and run it. It cannot install the freeze guard: see [first start](#first-start).
- **Windows**: open the `.msi` from the releases. It is not signed yet, so Windows says "Windows protected your
  PC": choose "More info", then "Run anyway".
- **macOS**: open the `.dmg` and drag OpenStentor to Applications. It is not notarised yet: the first time, allow
  it in System Settings, Privacy and Security, "Open Anyway".
- **Nix, Flatpak, archives, source**: [docs/install.md](docs/install.md).

To look around without a console, run `openstentor --demo`: it opens a simulated one (`--demo duo` a Duo).

## First start

Plug the console in with a USB cable, switch it on and open OpenStentor: it finds the console by itself. The
console freezes when a program stops listening to it: faders and mutes stop answering until you restart it. The
Linux packages install a small guard service that keeps listening, with nothing to set up and no restart, and
OpenStentor refuses to open a console that nothing protects. The AppImage and Flatpak cannot install it: use the
archive beside them, or the kernel setting that `openstentor-protect` shows and applies after asking you.
[How it works, how to check it, how to remove it](docs/install.md#freeze-protection).

## Command line and automation

Every control of the console can be scripted: `openstentor channel 3 mute`, `openstentor pad press 1 4`,
`openstentor record start`, `openstentor watch`. It works with the application open or closed, and `--json` gives
machine-readable output. A local socket (JSON-RPC) is always there for your own programs. WebSocket and OSC are
off until you turn them on and listen on `127.0.0.1` by default, and the console's MIDI pads can start any
command. Completions and a manual page come with it (`openstentor completions bash`, `openstentor man`).
Everything is in [docs/automation.md](docs/automation.md), with OBS and Bitfocus Companion (Stream Deck) examples.

## Privacy

Nothing leaves your computer. OpenStentor has no account, no telemetry, no update check and no HTTP client: it
talks to the console over USB and to your own programs on this machine. A show is saved without Wi-Fi, network
and account credentials unless you ask for them, and the diagnostics report holds no name, host name or serial
number. Never share a show that you saved with credentials.

## Languages and themes

Today the interface is in English and dark. French, German, Dutch, Italian, Spanish, Simplified Chinese, Russian
and Danish are in preparation, and so is a light theme. Both will follow your system, with English and light when
the system says nothing, and your own choice will win and be kept.

## Help and contributing

- A question or an idea: [Discussions](https://github.com/BaptGosse/OpenStentor/discussions) and [SUPPORT.md](SUPPORT.md).
- A bug: [open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) with your model, firmware,
  system, USB mode and the diagnostics report. Never attach a show or a console export.
- A security problem: [SECURITY.md](SECURITY.md), in private.
- Code, translations, tests on your console: [CONTRIBUTING.md](CONTRIBUTING.md). Everyone follows the
  [code of conduct](CODE_OF_CONDUCT.md).
- Guides about the console itself (Linux, pads, recordings): [openstentor.baptgosse.eu](https://openstentor.baptgosse.eu).

## Thanks

OpenStentor owes much to people who shared their work on these consoles, first of all AccessCaster by Shaun Preece, whose
measurements give the decibels of the faders, and rodecaster-protocol by Yeradon, whose framing of the USB messages is
followed here. Everyone is named in [CREDITS.md](CREDITS.md). Thank you.

## Licence

OpenStentor is free software under the [Mozilla Public License 2.0](LICENSE). Use it, change it and share it; the
files that come from here stay free, whoever publishes them, and what you add in files of your own is yours. The
name and the logo are not part of the licence: see [TRADEMARKS.md](TRADEMARKS.md). The interface is made with
[Slint](https://slint.dev), used under the Slint Royalty-free Desktop, Mobile, and Web Applications License.

## Independence

OpenStentor is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones.
RØDE and RØDECaster are trademarks of their owner, named here only to say what the software works with. Firmware
updates stay with RØDE's own tools. What belongs to RØDE, what belongs to this project and how to write to us about it:
[RODE.md](RODE.md).

## The name

<img src="assets/logo/openstentor-voice.svg" alt="" width="100%">

In the Iliad, Stentor is the herald whose voice is as loud as that of fifty men. A console gives people a voice
and carries it far; this one is open to everybody.
