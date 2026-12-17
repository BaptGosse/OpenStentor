# Changelog

All notable changes to this project are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - unreleased

The first public version, a beta. It works with a RØDECaster Pro II on Linux first. Most of it is written and tested
against the built-in simulated console; what was tried on a real one is listed in the
[README](README.md#what-works-today).

### Added

- The Console page: the RØDECaster Pro II drawn live, with faders, mutes, listen keys, pads, the record key and
  level meters, a simple mode and an advanced mode.
- Channels: sources, microphone gain, 48 V with a warning, the gain assistant, and every voice processor with its
  curve, presets saved on the computer, and a comparison before and after.
- Pads: every pad type, sounds sent from the computer and converted to the console's format, trim and fades,
  boards to copy, move, swap, import and export, a sound library with preview, and the sound of a pad, a bank or
  the whole board saved to the computer, whole or cut at the limits of the pad (`openstentor pad save`).
- Mixes: the routing of every output, custom mixes, headphones, monitor and Bluetooth, ducker, emergency mute,
  output delay and multitrack options, and a line that says when the listen mode may hide a mix from the
  headphones or the speakers, with a key to turn it off.
- Recordings: record, pause, marker and stop, copy to the computer with a check of every file, multitrack
  tracks, export as FLAC or MP3, recording the console's USB multitrack on the computer.
- Shows: save the console to a file without credentials, a library with notes and tags, comparison, automatic
  backups, and a restore that previews every change, in stages, with an undo.
- Computer: which application plays on which console channel, rules remembered per application, combined sources
  and microphone noise reduction (Linux, through PipeWire).
- A light and a dark theme, and a "System" choice that follows the desktop (light when it says nothing), also with
  `--theme`.
- Settings: the console menus, the application, remote control, MIDI bindings, the freeze guard, "Under test"
  switches, and a diagnostics report without personal data.
- A connection that recovers from unplugging, a console restart and computer sleep, with a full resync, and one
  running instance.
- The freeze guard: a small service started by udev for each console, and a check that refuses to open a console
  that nothing protects, with a helper for the kernel setting (`openstentor-protect`).
- The command line (`openstentor`), a local JSON-RPC socket, WebSocket and OSC (off by default), MIDI input and
  output, shell completions and a manual page.
- Several consoles recognised and chosen from the window, and a RØDECaster Duo drawn and supported in the code.
- `--demo` and `--demo duo`: a simulated console that never touches your own data folders.
- Packages and builds: rpm, deb, Arch, AppImage, Nix, Flatpak manifest, archives for Linux (glibc and musl, five
  processor families), `.msi` and `.zip` for Windows, a universal `.dmg` for macOS, checksums with build provenance, and signed rpm, deb
  and Arch repositories that follow the release by a few days.
- The website, with guides and the test results page.

### Known limits

- Restoring a show, importing a board and deleting unused files are off until you switch them on in Settings,
  "Under test", because they have never been tried on a real console.
- Setting the level of a physical channel from the computer is refused unless you switch it on there: writing it once
  cut the sound of a real console.
- Windows and macOS builds have never been started on a real machine, and have no freeze protection of their own.
- The interface is in English only. Translations are in preparation.
- No Wi-Fi, Bluetooth or call settings yet, and no firmware update: that stays with RØDE's tools.
