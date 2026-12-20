# Roadmap

The work is organised in epics. Each one is an issue with a checklist and a line that says what "done" means:
[all epics](https://github.com/BaptGosse/OpenStentor/issues?q=is%3Aissue+label%3Aepic). This page says what the
first version holds, and what comes after it, in the order the issues give. There are no dates: a function is
ready when it has passed its check on a real console, not before.

## Where it goes

OpenStentor wants to become a free audio mixer for every desktop system that knows the hardware in front of you. A
software mixer such as Voicemeeter treats a console as one more sound card. OpenStentor talks to the console itself, so
that you can use all of it, and adds on the computer what the hardware cannot do: mixes, effects on virtual channels,
network outputs, scenes of OBS on the pads.

The RØDECaster Pro II is the first console, and the Duo comes next. Others can follow. If you own another console and
want to help, [open an issue](https://github.com/BaptGosse/OpenStentor/issues) and say which one.

## The first version

A RØDECaster Pro II on Linux, with the whole interface, the command line and the packages. Almost everything in it
is written and runs against the simulated console. What was tried by hand on a real console is short, and the
README says which: [what works today](README.md#what-works-today). What is not proven stays behind a switch in
Settings, "Under test": restoring a show, importing a board, deleting unused files and writing the level of a
physical channel.

Version 0.8.0 adds a dock for OBS, the song each application plays and one line for each sound of a browser. Version 0.7.0 adds the Broadcast page (radio, network outputs, software mixes, OBS, guests, compositions), channels offered to other software, the console player and global shortcuts on every system. Version 0.5.0 adds a notice of new versions, the size of the interface, more contrast and the keyboard alone. Version 0.4.1 adds files for the systems that 0.4.0 left out. Version 0.4.0, a beta again, adds a soundboard on the computer, arranging the channels by dragging (with a question
before anything that would be heard at once), a setup guide for a console that has just been plugged in, and a
portable program for Windows. Version 0.3.0, still a beta, adds names for the channels, profiles of a mix, pads that play a sound, press a keyboard
shortcut or run a command on the computer, wireless microphones, help for the network and the phone, a sample rate at
export, the size of the reverb and the voice of the robot, and the look without a graphics card. Version 0.2.0 added
the interface in nine languages, a recorder that puts a sound on a pad, editing and export of the recordings copied to
the computer, desktop notifications and global keyboard shortcuts. All of it was written against the simulated
console, except what the README marks as proven on a real one.

## Next: prove it

This is the work that matters most. Each line of the [test book](docs/tests/README.md) gets its result, by the
campaign on GitHub and by tests on a real console (`docs/protocol/hardware-checks.md` lists what only a console can
settle). Anything that fails is fixed before anything new is added.

| Epic | What is left |
|------|--------------|
| [#17 Quality and performance](https://github.com/BaptGosse/OpenStentor/issues/17) | the full campaign, fuzzing of the decoder, recorded sessions replayed in tests, memory and start-up measured |
| [#1 Know every console value](https://github.com/BaptGosse/OpenStentor/issues/1) | remove every "unverified" notice once each value is settled |
| [#14 Linux packages](https://github.com/BaptGosse/OpenStentor/issues/14) | Flathub |
| [#19 Website and test results page](https://github.com/BaptGosse/OpenStentor/issues/19) | the home page with real screenshots made by the build, automated results read from machine-readable reports |
| [#18 Documentation and first public release](https://github.com/BaptGosse/OpenStentor/issues/18) | user guide with screenshots, troubleshooting, a last review before the release |

## Then: every system, every console

| Epic | What is left |
|------|--------------|
| [#15 Every system, every processor](https://github.com/BaptGosse/OpenStentor/issues/15) | the first real runs on Windows and macOS, a freeze protection for them, signed installers, Homebrew and winget, a Raspberry Pi 4 |
| [#20 RØDECaster Duo](https://github.com/BaptGosse/OpenStentor/issues/20) | every page checked with the simulated Duo, shows between a Pro II and a Duo, checks on a real Duo by someone who owns one |
| [#21 Two consoles at the same time](https://github.com/BaptGosse/OpenStentor/issues/21) | the switcher, names, own windows, storage attached to the right console, checks on two real consoles |
| [#16 Accessibility and languages](https://github.com/BaptGosse/OpenStentor/issues/16) | screen reader names, values and states, a native speaker's reading of each of the nine translations |

## Later: the rest of the console

| Epic | What is left |
|------|--------------|
| [#5 Inputs and microphones](https://github.com/BaptGosse/OpenStentor/issues/5) | line and instrument inputs, pairing wireless transmitters, channel colour, arranging the channels and the setup guide checked on a real console; the name of a channel is kept on the computer and not written to the console |
| [#7 Pads and soundboard](https://github.com/BaptGosse/OpenStentor/issues/7) | the drop of several files onto pads (written, to be tried on GNOME, KDE, Windows and macOS), the soundboard of the computer checked on a real console |
| [#8 Recordings](https://github.com/BaptGosse/OpenStentor/issues/8) | playing recordings on the console and deleting them there are done (tried on a real console); the card's health line and its safe eject are written and not tried on a real console, nor on Windows and macOS |
| [#9 Shows and backups](https://github.com/BaptGosse/OpenStentor/issues/9) | switching between the shows stored on the console, importing shows exported by the console |
| [#11 Console settings, network and calls](https://github.com/BaptGosse/OpenStentor/issues/11) | changing the Wi-Fi, Bluetooth, CallMe and SIP settings (they are shown today), RØDECaster Sync, the firmware check |
| [#12 Computer audio integration](https://github.com/BaptGosse/OpenStentor/issues/12) | pad sounds played from the computer, checked on a real console and on Windows and macOS |
| [#13 Automation and remote control](https://github.com/BaptGosse/OpenStentor/issues/13) | global shortcuts and shortcuts pressed by a pad written for Windows, macOS and X11 desktops without the portal but not yet run there (Wayland without the portal has no way), notifications with a button on Windows and macOS, all of it checked on real desktops |
| [#3 Beautiful interface](https://github.com/BaptGosse/OpenStentor/issues/3) | undo for the settings changed from OpenStentor |
| [#22 Android](https://github.com/BaptGosse/OpenStentor/issues/22) | a study on a real device, then a remote page for phones and tablets, or the console plugged into the device |

## Not planned

- Firmware updates: they stay with RØDE's own tools. OpenStentor links to them.
- RØDE's cloud services, accounts and subscriptions, and the video products.
- Anything that writes to the console without a known effect.

Have a wish that is not here? Open a [discussion](https://github.com/BaptGosse/OpenStentor/discussions) or see
[CONTRIBUTING.md](CONTRIBUTING.md).
