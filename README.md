<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/openstentor-horizontal-dark-background.svg">
    <img src="assets/logo/openstentor-horizontal-light-background.svg" alt="OpenStentor" width="460">
  </picture>
</p>

<p align="center"><b>OpenStentor is a free, open-source application for the RØDECaster Pro II. It shows the console live and lets you control it from your computer.</b></p>

<p align="center"><i>Loud, clear and free as the air.</i></p>

<p align="center">
  <picture>
    <img src="assets/screenshots/dark/console.png" alt="The Console page of OpenStentor: the RØDECaster Pro II drawn from above, with its faders, pads and meters" width="100%">
  </picture>
</p>

<p align="center"><sub>Console drawn: RØDECaster Pro II, designed and made by RØDE. The display is not RØDE's: it was drawn for this project.</sub></p>

<p align="center"><a href="https://openstentor.baptgosse.eu">Website</a> | <a href="docs/install.md">Install</a> | <a href="docs/automation.md">Automation</a> | <a href="ROADMAP.md">Roadmap</a> | <a href="SUPPORT.md">Help</a></p>

OpenStentor is for people who podcast or stream with this console, and developers can script it. It is made for Linux
first, because RØDE has no app there. It is an independent project: see [Independence](#independence).

**Status: a beta (0.8.0).** Only part of it has been checked on a real console so far. Read
[what works today](#what-works-today) before you use it for a show.

## What it does

The window has one page for each part of the console. A switch at the bottom changes between the simple mode, with the
main controls in plain words, and the advanced mode, with every parameter and its exact value.

- **Console**: a live drawing of the console, seen from above. Faders, mutes, listen keys, pads,
  the record key and level meters follow the real one, and you can use them from the screen or the keyboard.
- **Channels**: the source of each channel, a name of your own for it, a screen to arrange the channels by dragging
  (it asks first when something would be heard at once), microphone gain, 48 V with a warning, the wireless
  microphones, and the voice processing: depth, sparkle and punch, or the equaliser, compressor, gate, de-esser and
  the others one by one, with curves.
- **Pads**: every pad type, sounds sent from your computer (converted for you), a recorder that puts what the
  console sends on a pad, trim and fades, boards you can copy, move, import and export, and a sound library with
  preview. A pad can also play a sound, press a keyboard shortcut or run a command on your computer. A second side,
  "On this computer", is a soundboard of tiles that play your sounds through the computer or through a channel of the
  console.
- **Mixes**: what each output plays: the routing, custom mixes you can save under a name, headphones, monitor,
  Bluetooth, ducker and emergency mute.
- **Recordings**: record, pause, mark and stop, then copy the files to your computer, checked file by file. The
  copies open on a waveform: listen from any place, cut the start, the end or a passage without touching the
  original, and export for podcasts or video sites with a title, a cover and chapters.
- **Shows**: save the whole console to a file, compare two shows, keep automatic backups, and restore with a
  preview of every change. A show holds no Wi-Fi password or account unless you ask.
- **Computer**: which application plays on which console channel, and one click to move it (Linux).
- **Broadcast**: send the console's mix, or one made on the computer, to an online radio (Icecast, SHOUTcast, AzuraCast)
  and to the local network (a link for the browser, VBAN, RTSP, NDI®). Bring in a guest with a VDO.Ninja link, and talk to
  a control room over an intercom.
- **OBS**: run OBS from the console, with nothing to install in OBS. A pad puts a scene on air and stays lit while it is
  seen, another one takes the preview, starts the stream or shows a source, and a fader sets the volume of an OBS source.
  The video pads of the console, made for a RØDECaster Video, can drive OBS instead. A dock shows the scenes and the pads
  inside OBS.
- **Settings**: the console menus, the application and its language, desktop notifications, keyboard shortcuts,
  remote control, MIDI bindings, the freeze guard and a diagnostics report without personal data.
- **About**: version, licences and the independence notice. A setup guide for a console that has just been plugged in
  opens by itself once, and again from Settings or About.

## What works today

"Proven" means tried by hand on a real RØDECaster Pro II with firmware 1.7.7, on Linux. "Under test" means
written, working against the built-in simulated console, and waiting for its check on a real one. Every check
is in the [test book](docs/tests/README.md), with the [results](docs/tests/results/hardware) of those run on a
real console.

| Function | State |
|----------|-------|
| Reading the console live: faders, mutes, colours, pads | Proven |
| Saving a show to your computer, credentials removed | Proven |
| The freeze, and the kernel setting that stops it | Proven |
| Channels, voice processing, mixes, headphones, ducker | Under test |
| Mute, listen, virtual faders and pads from the computer | Proven |
| Sending sounds to pads, boards, sound library | Proven |
| Recording control, copying recordings, multitrack export | Under test |
| A sample rate for exports (44.1 or 48 kHz) | Under test |
| Recording a sound onto a pad, cutting and exporting recordings | Proven |
| Backups, comparing shows, restoring a show | Under test, restoring is off until you switch it on |
| Application routing, virtual channels with effects, combined sources, noise reduction | Under test |
| Command line, local socket, WebSocket, OSC, MIDI | Under test |
| The freeze guard service of the packages | Under test |
| Importing boards, deleting unused files | Under test, off until you switch them on |
| Names for the channels, mix profiles saved on the computer | Under test |
| Pads that play a sound, press a keyboard shortcut or run a command on the computer | Under test; the shortcuts need a desktop with the RemoteDesktop portal (GNOME, KDE) |
| Reverb size and robot voice of an effect pad | Under test, off until you switch it on |
| Arranging the channels by dragging, a source chosen in the list of a channel, with the question when it would be heard at once | Under test, never run on a real console |
| The soundboard of the computer: tiles played by a click, a trigger pad, a shortcut, the command line or the local API | Under test |
| The setup guide of a new console | Under test, never run on a real console |
| A portable program for Windows, in one file | Under test |
| Wireless microphones, network, Bluetooth, calls and date shown, with what to do when nothing is connected | Under test, read only: nothing is changed |
| Changing the Wi-Fi, Bluetooth, CallMe and SIP settings, firmware check | Planned |
| The look without a graphics card | Under test |
| Playing recordings on the console, deleting them there | Proven |
| Notifications, global shortcuts, tray icon | Under test; the shortcuts need a desktop with the GlobalShortcuts portal (GNOME 48 and later, KDE) |
| Full keyboard and screen reader use, text size | Under test |
| On air on a SHOUTcast radio, RTSP on the local network | Proven |
| Icecast, AzuraCast, VBAN, NDI®, guests, intercom, mixes made on the computer | Under test |
| OBS from the pads and the faders, video pads that drive OBS, the dock for OBS | Under test; checked with OBS itself, with the simulated console |
| GoXLR and GoXLR Mini, through [GoXLR Utility](docs/goxlr.md) | Alpha, tried with a simulated GoXLR only |

| System | State |
|--------|-------|
| Linux, x86-64 | The console was proven here. Installed from the repositories on Fedora, Debian and Arch |
| Linux, ARM64, ARMv7, RISC-V, 32-bit x86, musl | Builds exist, never used with a console |
| Windows 10 and 11 | Installed and opened on a test machine, never used with a console |
| macOS 12 and later | Installed and opened on a test machine, never used with a console |
| FreeBSD 14 and 15 | Tried in a virtual machine, without a console. The console goes through `hidraw(4)`, written and never tried |
| OpenBSD, NetBSD, DragonFly | Tried in a virtual machine, without a console. They open with the simulated console only |
| RØDECaster Duo | Drawn and supported in the code, never tried on a real one |
| Two consoles at once | Written, never tried with two real consoles |
| Phones and tablets | Planned: [Android](https://github.com/BaptGosse/OpenStentor/issues/22) |

Details per system: [docs/platforms.md](docs/platforms.md). To make a release: [docs/releasing.md](docs/releasing.md). What comes next: [ROADMAP.md](ROADMAP.md).

## Install

**This is a beta (0.8.0).** Little of it has been confirmed on a real console, and the Windows, macOS and BSD files have
only been opened on test machines, without a console. Do not use it for the first time during a live show, and save your setup first.

**Linux, with your package manager.** This is the recommended way. The first command adds the signed repository, the second
installs the version that is already built. Updates then come with those of your system.

Fedora, Nobara:

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Debian, Ubuntu, Mint, Pop!_OS:

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

Arch, Manjaro, EndeavourOS:

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

openSUSE Leap 16.0, Tumbleweed:

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10:

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

**Windows, macOS, BSD, or a single file.** Everything is on the
[releases page](https://github.com/BaptGosse/OpenStentor/releases), with `SHA256SUMS` to check it:
`sha256sum -c SHA256SUMS --ignore-missing`.

- **Windows**: the `.msi` of your processor, or `openstentor-*-windows-setup.exe` for any of them. For a USB stick or a computer where you may not install, take
  `openstentor-*-windows-<processor>-portable.exe`, one file that keeps its settings beside itself, or the `.zip`, which
  also holds the command line program. None of them is signed
  yet, so Windows says "Windows protected your PC": choose "More info", then "Run anyway".
- **macOS**: open the `.dmg` and drag OpenStentor to Applications. It is not notarised yet: the first time, allow
  it in System Settings, Privacy and Security, "Open Anyway".
- **FreeBSD**: `sudo pkg add ./openstentor-*-freebsd14-amd64.pkg` (or `freebsd15`), then the steps of
  [docs/install.md](docs/install.md#freebsd). **OpenBSD, NetBSD, DragonFly**: the archive, unpacked at the root.
- **Any other Linux**: the AppImage, after `chmod +x OpenStentor-*.AppImage`. It cannot install the freeze guard: see
  [first start](#first-start).

**From source**, with Rust 1.92 or later: `cargo install --locked --git https://github.com/BaptGosse/OpenStentor openstentor`.
The libraries it needs, Nix, Flatpak and the archives: [docs/install.md](docs/install.md).

To look around without a console, run `openstentor --demo`: it opens a simulated one (`--demo duo` a Duo).

## First start

Plug the console in with a USB cable, switch it on and open OpenStentor, which finds it by itself.

The console can freeze when a program stops listening to it. Faders and mutes then stop answering until you restart
it. The Linux packages install a small guard service that keeps listening. You do not have to set it up or restart the
computer. OpenStentor refuses to open a console that nothing protects. The AppImage and Flatpak cannot install the
guard: use the archive beside them, or the kernel setting that `openstentor-protect` shows and applies after asking you.
[How it works, how to check it, how to remove it](docs/install.md#freeze-protection).

## Command line and automation

Every control of the console can be scripted: `openstentor channel 3 mute`, `openstentor pad press 1 4`,
`openstentor record start`, `openstentor watch`. It works with the application open or closed, and `--json` gives
machine-readable output. A local socket (JSON-RPC) is always there for your own programs. WebSocket and OSC are
off until you turn them on and listen on `127.0.0.1` by default, and the console's MIDI pads can start any
command. Completions and a manual page come with it (`openstentor completions bash`, `openstentor man`).
Everything is in [docs/automation.md](docs/automation.md), with OBS examples and a [Bitfocus Companion module](integrations/companion/README.md) for the Stream Deck.

## Privacy

OpenStentor sends nothing over the Internet unless you ask it to look for a new version: the button "Look for a new
version" in About, or the switch "Look once a day", which is off until you turn it on. A look is one ordinary request to
`openstentor.baptgosse.eu` for a small file that names the latest version. It carries the name `OpenStentor` and nothing
else, and nothing is downloaded or installed. There is no account and no telemetry. Otherwise the application only talks
to the console over USB and to your own programs on this machine. A show is saved without Wi-Fi, network
and account credentials unless you ask for them, and the diagnostics report holds no name, host name or serial
number. Never share a show that you saved with credentials.

## Languages and themes

The theme is System, Light or Dark (Settings, Appearance and language). System follows your desktop and is light
when the desktop says nothing; your own choice wins and is kept. The interface speaks English, French, German,
Dutch, Italian, Spanish, Simplified Chinese, Russian and Danish. It follows the language of your computer, and the
same place changes it at once. If you find a wrong word, please open an issue. Help from native speakers is
welcome: [CONTRIBUTING.md](CONTRIBUTING.md#translations). The Chinese interface needs a font with the Han characters on the
system.

## Accessibility

Settings, Appearance and language holds "More contrast" (System, On or Off) and "Size of the interface" (90 to 175 %;
Ctrl and plus, Ctrl and minus, Ctrl and 0). The application is made to be used with the keyboard alone: Tab, the arrow keys,
Space, Enter and Escape, and the Menu key or Shift and F10 for a context menu. Controls carry a name, a value and a state
for screen readers through Slint. Nothing has been tried with a screen reader yet, and some parts may still need a mouse:
please report them.

## Help and contributing

- A question or an idea: [Discussions](https://github.com/BaptGosse/OpenStentor/discussions) and [SUPPORT.md](SUPPORT.md).
- A bug: [open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) with your model, firmware,
  system, USB mode and the diagnostics report. Never attach a show or a console export.
- A security problem: [SECURITY.md](SECURITY.md), in private.
- Code, translations, tests on your console: [CONTRIBUTING.md](CONTRIBUTING.md). Everyone follows the
  [code of conduct](CODE_OF_CONDUCT.md).
- Guides about the console itself (Linux, pads, recordings): [openstentor.baptgosse.eu](https://openstentor.baptgosse.eu).

## Thanks

Several people had already shared their work on these consoles. The decibels of the faders come from the measurements of
AccessCaster, by Shaun Preece, and the framing of the USB messages follows rodecaster-protocol, by Yeradon. Thank you to
them, and to everyone else named in [CREDITS.md](CREDITS.md).

## Licence

OpenStentor is free software under the [Mozilla Public License 2.0](LICENSE). You can use it, change it and share it. The
files that come from here stay under this licence, and the files you add yourself are yours. The
name and the logo are not part of the licence: see [TRADEMARKS.md](TRADEMARKS.md). The interface is made with
[Slint](https://slint.dev), used under the Slint Royalty-free Desktop, Mobile, and Web Applications License.

## Independence

OpenStentor is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones.
RØDE and RØDECaster are trademarks of their owner, named here only to say what the software works with. Firmware
updates stay with RØDE's own tools. What belongs to RØDE, what belongs to this project and how to write to us about it:
[RODE.md](RODE.md).

## The name

<img src="assets/logo/openstentor-voice.svg" alt="" width="100%">

In the Iliad, Stentor is the herald whose voice is as loud as that of fifty men. "Open" is there because the code is
open. The page of the logo tells how it was drawn and has its files:
[openstentor.baptgosse.eu/brand](https://openstentor.baptgosse.eu/brand/).
