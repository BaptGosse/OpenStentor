# Changelog

All notable changes to this project are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - unreleased

### Added

- More distributions, each with a trial in a container of its system on GitHub (install, `openstentor --version`, every
  page with the simulated console without a graphics card, update from the previous release, removal), tried without
  a console:
  - openSUSE Leap 16.0 and Tumbleweed: `openstentor-<version>-1.suse.<processor>.rpm`, x86-64 and ARM64, with the
    names of the packages of openSUSE.
  - RHEL 10, AlmaLinux, Rocky Linux and CentOS Stream: `openstentor-<version>-1.el10.<processor>.rpm`, built on
    AlmaLinux 10 against its libraries. RHEL has no ffmpeg: the package only recommends it (EPEL or RPM Fusion).
  - Alpine and postmarketOS: `openstentor-<version>-r0.<processor>.apk`, made from the musl build, and
    `openstentor-openrc-<version>-r0.<processor>.apk`, the OpenRC service of the freeze guard, which starts one guard
    for each console that is plugged in.
  - Nix: `flake.nix` is locked (`flake.lock`), has `nix run`, and a check that starts a NixOS machine with the module
    and looks for the program, the udev rule and the unit of the guard.
  - Flatpak: `OpenStentor-<version>-<processor>.flatpak` in each release, built offline from `Cargo.lock`, with only
    the permissions the application needs, and `flathub-manifest.sh` to make the submission to Flathub.
  - Void Linux: `openstentor-<version>_1.<processor>.xbps` for glibc and musl, with a runit service for the guard, and a
    template for void-packages. Slackware -current: a SlackBuild. Gentoo: an overlay with a source and a binary
    ebuild. Mageia 10: the rpm of Fedora installs as it is. Snap: `snap/snapcraft.yaml`, with `raw-usb` to connect by
    hand. Void, Slackware and Mageia have a trial in a container too, without a console.
- The download page finds a distribution by its name (Ubuntu, Zorin OS, Pop!_OS, Bazzite, AlmaLinux, openSUSE
  Tumbleweed, CachyOS, SteamOS, postmarketOS and more) and gives the file and the command of its family, and says when
  the base is too old. The same table is in the installation guide.
- The soundboard of this computer. The Pads page has a second side, "On this computer", beside "On the console":
  tiles of the look of the pads, as many as you want, in pages that you name. Each tile has a name, a colour, a
  sound of the library, a volume, and toggle, one shot or hold. Click or touch plays it, a playing tile shows how
  far it is and stops when pressed again, and Escape stops every sound. Sounds are added by dropping files on the
  board or from the library, and tiles are moved by dragging or with Ctrl and the arrow keys. A sound whose file is
  gone is marked and can be given another.
- The output of the board is chosen once (the usual output of the system, or a channel of the console, so that the
  sound reaches the stream). Nothing is written to the console.
- A tile can be played by a MIDI trigger pad of the console (through the binding of Settings, MIDI bindings), by a
  global keyboard shortcut where the desktop offers them, by the command line (`openstentor sound play NAME`, `sound
  stop`, `sound list`) and by the local API (`sound.play`, `sound.stop`, `sounds.list`, error `unknown_sound`).
- A tile can be sent to a pad of the console through the usual sending of sounds, and a sound pad whose sound is in
  the library can be added to the board from its menu.
- The board is kept in `soundboard.json` of the data folder, written to a temporary file then renamed. A file that
  cannot be read, or that a newer version wrote, is shown as far as it can be read and never overwritten.
- A tile only touches the binding of its pad while that binding is exactly the sound the tile put there. If the pad
  does something else by then, or its binding was removed, the tile lets go of the pad and says which action it
  does now. Taking a pad that already does something names the action that goes and offers "Undo". A pad is tied
  to its console, and two tiles never share one. A Hold tile on a pad that sends no release says so.
- A sound that was stopped while its file was still being converted does not start afterwards, and a held sound
  always ends when it is let go. A held tile cannot be dragged outside editing, and the key E, closing the board or
  editing lets it go. A name being typed is kept when another tile, the page or the board is opened. Dropping many
  files converts them one at a time. An error told over the network (WebSocket, OSC) never carries the path of a
  file.
- Arrange the channels. The key at the top of the Channels page opens the faders of the console in their order,
  physical then virtual, each with its number, colour, icon, source and the name you gave it, and beside them
  the sources that are on no fader. Drag a source onto a fader, or a fader onto
  another one to change places, or a fader onto the list of free sources to free it. The same works by pressing
  one and then pressing where it goes, and by keyboard, with names for screen readers.
- Nothing is written while you arrange. The changes are listed ("Fader 3: Music instead of Game"), and what would be
  heard as soon as it arrives is announced before applying, a microphone with its risk of feedback: a fader that is
  up and not muted, one whose place the console does not tell, a channel in listen mode, a source with its own level
  in a mix. What changes while the question is open is asked in its turn. The page also says what stays with the
  fader (gate, EQ, compressor, de-esser, preset, pan, mute) and what goes with the source (gain, 48 V, microphone
  type, colour, mix levels).
- The changes are then written one at a time, each once the console had time to answer the one before, in an order
  where a source is never on two faders. If the console refuses, changes meanwhile or disconnects, the rest is not
  written, the page says what was done and what was not, and the former arrangement can be brought back into the
  draft. One undo brings it back too, with the same question, and does nothing when the faders changed since.
- Keep an arrangement of the faders under a name, for each console (`fader-layouts.json` of the settings folder; a
  damaged file or one of a newer version is never overwritten), and bring it back later into the draft. "As on a new
  console" gives the assignment of the guides (Pro II: inputs 1 to 4, Bluetooth, pads, USB 1, USB 1 chat, USB 2; Duo:
  inputs 1 and 2, Bluetooth, pads, then the same three), and leaves a source where it is when it plays on a channel
  that has no fader.

- A setup guide for a person who has just plugged the console in, in six steps that can each be skipped, with "Back"
  and a way out at any time: the language and theme of the application; the console, its model and firmware and
  whether it is the version OpenStentor knows (with the help that already exists when no console is found); the
  microphones, with what is plugged into each input, the 48 V and the gain assistant; the headphone model of each
  output; the arrangement of the faders; then what was set and what was left as it was, a proposal to save the
  console as a show, and three places to go next. Each step writes through the controls of the page it borrows,
  with their questions (48 V is never turned on without asking first), their limits and their undo, and nothing is
  written by moving between steps. Starting a new show stays on the console: OpenStentor creates, erases and resets
  nothing there.
- The guide opens by itself once, at the first start on a computer with no preferences and no console ever met,
  when the first console answers and nothing else is open. It never opens by itself for somebody who already uses
  OpenStentor, nor again after it was shown. It opens again from Settings, Appearance and language, and from About.

### Changed

- The name you gave a channel now follows its source when that source is put on another channel, and comes back
  with it when it returns. Renaming a channel, or emptying its name, only changes the name of the source it plays.
- Taking back or making again a change of source on the Channels page asks first when the source would be heard at
  once, and does nothing when it would put one source on two channels.
- Choosing a source in the list of a channel, and linking or splitting a stereo pair, go through the same plan and the
  same question as arranging the channels. Nothing is asked when nothing can be heard (fader down or channel
  muted); when something can, the question names the source and the reason before anything is written, and is asked
  again if the console changed meanwhile. A source that is on another channel leaves it, or changes places with the
  one that was here, and the page says so, instead of playing on two channels. Undo goes through the arrangement.
- A raw write of `channelInputSource`, from the local API (`raw.set`) or the command line (`raw set`), says why it is
  refused without `unsafe` (`--unsafe`) when it would put a source on two channels or bring it where it is heard at
  once.
- The demonstration console reads its physical faders as a real one does: their own level stays at 0 and their place
  shows in the source they play.

## [0.3.0] - 2026-12-17

### Confirmed on a real console

- Muting, listening, the virtual faders, the pads, sending sounds to pads, boards, the sound library, recording a
  sound onto a pad, and cutting and exporting recordings, with a RØDECaster Pro II on firmware 1.7.7.

### Added

- Names for the channels. Press the title of the Channels page, type "Alice" or "Guest", press Enter: the name
  is shown wherever the channel is named (the bar at the top, the Console page, Channels, Mixes, the recorder of
  the pads, the Computer page, the messages, the MIDI bindings, the command line and the files of a recording
  made channel by channel). It is kept on this computer, for each console and each channel, and never written
  to the console. Emptying it gives the name of the source back. The name belongs to the source the channel
  played when you gave it: with another source on the channel the name waits (one line says so) and comes back
  with the first source. A long name is cut with "…" and its tooltip tells it whole.
- The command line and the local API find a channel by the name you gave it: `openstentor channel Alice mute`.
  A number always means the position. `channels.list` has a `title` field with the name, and a name given to one
  channel and played by another is `ambiguous_channel`.
- Pads, MIDI trigger: a pad can act on this computer. The editor of the pad has "On this computer": nothing,
  play a sound, press a keyboard shortcut, run a command, or do an action of OpenStentor. The choice is a
  binding of Settings, MIDI bindings, found by the message of the pad, so it shows there and can be edited
  there. A sound comes from the library, plays on the usual output or on a channel of the console (so that it
  reaches the stream), with a volume, toggle, one shot or hold, and a key that stops every sound; several play
  together. A shortcut is recorded by pressing it and pressed through the RemoteDesktop portal of the desktop,
  which asks once. Two pads that send the same message are told, with a free number to use. The page says
  everything the pad runs: the bindings that answer it besides its own, an action that stayed on the message it
  sent before, and that nothing runs while "Run the bindings" is off, which only you turn on. "Nothing" has an
  undo on the page. It only works while OpenStentor runs, and the editor says so with a link to the background
  setting. None of it has been tried on a real console yet.
- Settings, MIDI bindings: an action "Stop all sounds of this computer", and the sounds and shortcuts set from
  a pad are listed and kept as they are. A binding made from a pad answers its console only.
- Mix profiles on the Mixes page: save what an output plays under a name and bring it back on any output. A
  question lists every source with its level in dB before anything is written, those that become louder than now
  first and marked, and it is asked again if the mix changes meanwhile. Only values the page already writes are
  written, with the same consents, and no own level goes past the top of the scale. The page says that the
  output plays the profile once the console has it whole; when only a part got there it says which, and its Undo
  takes the mix back in both cases, even after a disconnection.
- Wireless microphones: Settings has a "Wireless microphones" section and the Channels page a card, for the
  channel that plays Wireless 1 or 2. Each receiver says whether a transmitter is paired and connected, its
  battery, whether it is muted and whether it records, as far as the console sends them, and what to do when none
  is there. Nothing has been read from a real transmitter yet, so the meaning of these values is the best reading
  of their names; the signal figures are shown as sent in advanced mode because their scale is not known. The
  serial numbers stay hidden until "Show the serial numbers" is pressed, and never reach a log or an export.
  Nothing is written, and pairing is left to the console.
- Settings, Network and Bluetooth: a first line says what the console is connected through, a sentence says what
  to do when nothing is (no cable and Wi-Fi off, Wi-Fi not joined, password refused, no phone connected), and
  the Wi-Fi signal line says that the console does not send it. Names and addresses stay hidden until asked and
  passwords are never read.
- Settings, Calls: each line reads Free, Connecting, In a call or Call about to end, and the account says
  "None" when none is filled in. In advanced mode the figures of a busy line are shown as the console sends them.
  Nothing is written.
- Settings, Behaviour: Date and time says that the console does not send the date, the time or whether it sets
  them by itself; the daylight saving is shown in advanced mode. The 24 hour clock and the clock on the home
  screen can be chosen, but have never been written to a real console: they stay locked until Settings, Under
  test, "Clock format and home screen clock", is switched on, and until then the restore of a show leaves them as
  they are and says so. The time zone and the theme are shown and not
  changed, because only one zone is named and the theme numbers have no known meaning.
- A sample rate for exports in advanced mode: as recorded (the default), 44.1 or 48 kHz. Opus is always written
  at 48 kHz and MP3 never above it; a WAV is only copied as it is when its rate does not change.
- Pads, effects: the reverb size (five, named 1 to 5) and the robot type (three, named 1 to 3) can be chosen, and
  the robot level is shown. Choosing them has never been tried on a real console: it stays off until
  Settings, Under test, "Reverb size and robot voice", is switched on. The robot level is only shown by the
  pad editor, because what it does is not known; copying, moving or swapping a pad, a new effect pad and a board
  import still carry its value along, and a board import refuses any value outside the range of its property.
- Faders: a unity mark at 0 dB on the faders drawn in Mixes, Computer and the Console page, with a second one
  facing it; both thicken when the cap is on it, and the lowest mark turns long and red when the fader is at
  zero. Nothing is written.
- Mixes, Settings: the output delay of the main mix has "-100 ms" and "+100 ms" keys beside the field, which
  goes by the millisecond up to 2 seconds. The console keeps a single delay, so there is none per output.
- Pads: the bar that shows how far a sound has played now has a track, so that it reads as progress on the
  Pads page and on the Console page.

### Changed

- Settings: "Console name" is now "Console model", since the console only sends its model and not a name given
  by a person.

### Fixed

- Settings: changing a setting no longer brings back the folders of sounds and the interface mode of when
  OpenStentor was started. A preferences file that cannot be read is left alone, with a message, instead of being
  replaced by the defaults at the next change.
- Settings, MIDI bindings: opening and saving a binding no longer cuts the arguments of its program at every
  space. An argument with spaces is written between double quotes.
- Mixes, Undo: moving a fader no longer stops the undo of a source that has its own level. When a mix was really
  changed since, Undo keeps the step and asks, with the levels it would bring back, instead of dropping it.
- Mixes: nobody starts to hear themselves by surprise. Copying an output to one that leaves its own source out
  (Chat, Bluetooth, a caller), in "everything except itself" or in its own choice, keeps that source off and says
  so, and so do resetting it and bringing a profile back, however many times. Switching that source on,
  "Everything", the button of the Check tab and an Undo that would bring it back ask first.
- Mixes: when the console does not take a source off its fader, only the steps of that drag are dropped instead of
  being sent at the next action. A source switched off meanwhile is switched off, and mutes, the ducker and the
  other settings no longer wait behind it.
- Mixes: "now has its own choice of sources" and "Listening is off" are said once the console has it, no longer
  when the key is pressed.
- Without a graphics card the drawn console, its knobs, its record key and its keys keep their round shape and
  flat colours instead of square gradients.
  On Windows without OpenGL 2 the flat colours are used too when the system itself draws the window with the
  processor, not only after `--renderer software`.
- The dot of the chosen source is in the centre of its circle in the pad recorder.
- Pad recorder: when the console is read again, the source you chose stays chosen even if two channels have
  the same name.

### Known limits

- Gain reduction is not shown, in Broadcast metering or elsewhere: the console sends no value for what the
  compressor, the gate and the de-esser take away. The test book has a line that looks for one.

## [0.2.0] - 2026-12-17

### Added

- Nine languages for the application: it follows the language of the computer, which Settings, Appearance and
  language can change at once; `--language CODE` sets it for one session. The texts are in `translations/`, the
  translators' guide is [docs/translating-app.md](docs/translating-app.md).
- Pads: record a sound on the computer from what the console sends over USB (the main mix, one channel, or on Linux
  the sound of the computer), cut it, name it and put it on a pad.
- Desktop notifications, few and each with its switch in Settings, Notifications: the console went away during a
  recording, the recording space is nearly full (less than 15 minutes, once), a recording ended (with its length
  and a button that opens the copy), a long copy or export finished while the window is not in front, and the
  console is back (off at first). Nothing is said about what you have just done in the window, and only the
  first two speak while a recording runs. Linux uses the service of the desktop, which a Flatpak may call;
  Windows shows a toast and macOS uses `osascript`.
- Global keyboard shortcuts: start or stop recording, marker, mute everything (a second press puts back what
  was muted), mute a channel, a pad of the bank shown, listen. Where the desktop has the GlobalShortcuts portal
  (GNOME 48 and later, KDE) you choose the keys in its dialog; none is set at first. Elsewhere Settings says
  so and gives the command of each action with a Copy key.
- The command line: `record toggle`, `mute-all [on|off|toggle]` and `pad shown N`.
- The icon of the notification area says a recording, everything muted or a console away, in the words of your
  language, and its menu starts or stops the recording, mutes everything and adds a marker. Settings says plainly
  that GNOME shows no icon without its extension.
- Recordings on this computer open on a calm detail view: the waveform, computed once in the background and kept in
  the cache folder, listening from any place, jumps of 15 and 30 seconds, a speed from 1x to 2x that keeps the pitch,
  and the markers of the recording shown on the waveform and in a list.
- Cuts that never touch the original: cut the start, the end, or a passage in the middle, with a short list kept
  beside the copy, undo and redo; playback jumps over what is cut and the export applies the cuts with a short fade
  at each join.
- Export with a volume made for the place it goes to (podcast apps, mono podcast, video sites, or as recorded, with
  the peaks under -1 dB, measured then applied in two passes), the title, author, show and cover written in the
  file, the markers as chapters where the format has them, several recordings in one go, a progress bar, Cancel and
  a check of the room left on the disk.
- Rename a copy on the computer (its cuts and cover follow it) and move it to the desktop's trash.

- Windows: an installer with an interface of its own in nine languages, which replaces 0.1.0 and keeps your shows, and
  `openstentor-<version>-windows-setup.exe`, one file for x86-64, ARM64 and 32-bit computers. MSIX packages are ready
  for the Microsoft Store and not published yet.

### Changed

- The rpm, deb and Arch packages suggest a font with the Chinese characters, without installing it,
  and the Flatpak may talk to the desktop's notification and tray services.

### Fixed

- Windows: the application of 0.1.0 closed as soon as it was opened. Its main thread now has the room it needs.
- The recordings already on the computer can be opened, cut and exported while no console is connected.
- The name of an empty pad is no longer cut.

### Known limits

- Still a beta. Pad recording, editing and export, notifications and shortcuts were written and tried against the
  simulated console; none of it has been seen on a real console yet.
- GNOME shows the icon of the notification area only with its extension "AppIndicator and KStatusNotifierItem
  Support"; the global shortcuts need the GlobalShortcuts portal (GNOME 48 and later, KDE).
- The Chinese interface needs a font with the Han characters on the system.

## [0.1.0] - 2026-12-17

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
