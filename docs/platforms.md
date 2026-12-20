# Systems and processors

The same application and the same pages everywhere. What differs comes from what each system lets a
program do, and is listed here.

The `Builds` workflow compiles and packages every line of the first table. Compiling proves nothing
about the console: so far only Linux on x86-64 was tried with a real one. Everything else is waiting
for the checks of [tests/15-platforms.md](tests/15-platforms.md).

## Targets

| System | Processor | Rust target | How it is built |
|--------|-----------|-------------|-----------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | natively on Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | natively on Ubuntu 22.04 for ARM |
| Linux, glibc 2.35 | ARMv7, hardware floating point | `armv7-unknown-linux-gnueabihf` | cross-compiled, started under QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | cross-compiled, started under QEMU |
| Linux, glibc 2.35 | 32-bit x86 with SSE2 | `i686-unknown-linux-gnu` | cross-compiled, started on the build machine |
| Linux, musl | x86-64 and ARM64 | Alpine's own | natively in Alpine 3.24 |
| Linux, openSUSE Leap 16.0 and Tumbleweed | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm built in a Leap 16.0 container, tried in Leap and Tumbleweed containers, without a console |
| Linux, RHEL 10 and its family | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm built in an AlmaLinux 10 container, tried in AlmaLinux, Rocky Linux and CentOS Stream containers, without a console |
| Linux, Alpine 3.24 (apk) | x86-64 and ARM64 | Alpine's own | apk made from the musl build, tried in an Alpine container, without a console |
| NixOS, Nix | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | built by Nix from `flake.nix`, tried on a Nix machine and in a NixOS virtual machine, without a console |
| Flatpak | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | built in the Flatpak sandbox from `Cargo.lock`, tried in that sandbox, without a console |
| Linux, Void (xbps) | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps made from the glibc and the musl archives, tried in Void containers, without a console |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild that repackages the glibc archive (Slackware -current), only installed, upgraded and removed in a container |
| Linux, Gentoo | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay with a source and a binary ebuild, not tried |
| Snap | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft recipe built on GitHub, installed and run on the runner, without a console |
| Windows 10 and 11 | x86-64 | `x86_64-pc-windows-msvc` | on Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-compiled on Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | cross-compiled on Windows Server 2025 |
| macOS 12 and later | Apple silicon and Intel | both in one application | on macOS 15 |
| FreeBSD 14 and 15 | x86-64 | `x86_64-unknown-freebsd` | in a virtual machine of each release, as a `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | cross-compiled on Linux, installed in an ARM64 virtual machine |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | in a virtual machine, as an archive; a failure there stops nothing else |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | checked by the compiler only, no package |

Mageia and OpenMandriva have no package: the rpm of Fedora needs the glibc 2.43 of Fedora 44, which Mageia 10 does not have, and a build for each of them is not offered.

No code depends on SSE, NEON or on the order of bytes in memory. 32-bit processors need 64-bit atomic
instructions, which ARMv7 and every x86 since the Pentium have; ARMv6 (Raspberry Pi 1 and Zero) is
not supported.

## What works where

"Written" means that the code exists and compiles, and was never tried with a console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: faders, pads, settings, shows | works | written | written | FreeBSD: written. The others: no access to the console, the demo works |
| Plugging and unplugging | told by the system | looked up every second | looked up every second | FreeBSD: looked up every two seconds. The others: no |
| Freeze protection | guard or kernel, checked before opening | see [below](#freeze-protection) | see below | FreeBSD: see below. The others: no console |
| Several consoles | yes | yes, storage refused while two are connected | same as Windows | FreeBSD: yes, storage refused while two are connected. The others: no |
| Pad storage and SD card; eject of the SD card | udisks | written | written | FreeBSD: the pad storage when it is mounted, not the card. The others: no |
| Level meters | PipeWire | WASAPI, written | Core Audio, written | no |
| Recording the console's sound on the computer (Recordings page, pads, every channel in its own file) | `pw-record` | the shared `cpal` stream, written | the same through Core Audio, written | no |
| Recording what the computer plays (pads) | `pw-record`, the monitor of the default output | WASAPI loopback of any output through `cpal` (the default one first), no permission asked; converted to stereo 48 kHz | macOS 14.6 and later: a process tap on the default output through `cpal`, with the "System Audio Recording Only" permission (System Settings, Privacy & Security, Screen & System Audio Recording); virtual loopback devices (BlackHole, Loopback, Soundflower, recognised by name) are offered too, and are the way before 14.6 (they are inputs, so the microphone permission applies). The pad panel lists each source and remembers the last one chosen | no |
| Playing recordings | `pw-play` | the application itself | the application itself | `pw-play` when installed |
| Previews | `pw-play` | the application itself | `afplay` | `pw-play` when installed |
| Moving applications between console channels | yes | Windows settings only | not offered by macOS | no |
| Combined sources | yes | no | no | no |
| Virtual channels: levels, effects, noise reduction | yes | written | written | where PipeWire is |
| A virtual channel as a microphone of other software | a source made with `pw-cat` | played into a virtual cable the user installed (VB-CABLE), written | the same (BlackHole, Loopback, Soundflower), written | where PipeWire is |
| MIDI bindings | ALSA | WinMM, written | Core MIDI, written | no |
| Automation socket, single instance | Unix socket | named pipe | Unix socket | Unix socket |
| WebSocket and OSC | yes | yes | yes | yes |
| File dialog | zenity or kdialog | Windows | macOS | zenity or kdialog |
| Trash | freedesktop | Recycle Bin | Trash | freedesktop |
| Start at login | desktop entry | registry `Run` key, the startup task of the package in an MSIX | launch agent | desktop entry |
| Icon in the notification area, to stay open without a window | yes | no | no | no |
| Desktop notifications | the service of the desktop | a toast made by PowerShell, no button | `osascript`, no button | the service of the desktop |
| Global keyboard shortcuts | the GlobalShortcuts portal, where the desktop has it; else keys chosen in OpenStentor on X11; none on Wayland without the portal (the page gives the command to bind) | keys chosen in OpenStentor | keys chosen in OpenStentor | the GlobalShortcuts portal, where the desktop has it |
| Sounds played by a pad | `pw-play`, on the usual output or a console channel | the application itself | `afplay` | `pw-play` when installed |
| Keyboard shortcuts pressed by a pad | the RemoteDesktop portal, where the desktop has it; else the X server on X11; none on Wayland without the portal | `enigo`, nothing to allow | `enigo`, with the Accessibility permission | the RemoteDesktop portal, where the desktop has it |
| Sound conversion | ffmpeg | ffmpeg | ffmpeg | ffmpeg |
| Sharing the mix on the local network (HTTP, RTP, VBAN) | `pw-record`; ffmpeg for MP3, Opus, AAC, FLAC | the console's sound devices through `cpal` (WASAPI), one stream for all outputs; 48 kHz only | the same through Core Audio; the microphone permission; 48 kHz only | `pw-record`, where PipeWire is |
| Playing the VBAN intercom into the console | `pw-cat` | `cpal` output device whose name carries the channel's name | the same | `pw-cat` where PipeWire is |
| Radio streaming and software mixes read the console | `pw-record` | the shared `cpal` stream | the same | `pw-record`, where PipeWire is |

## Freeze protection

Once a session is open, the console sends its updates and waits for the computer to take them. If
nothing reads any more, its faders and buttons stop answering until it is restarted.

On Linux this was observed. A small guard installed by the packages keeps reading, or the kernel itself with
a boot parameter; OpenStentor checks for each console that one of them does before opening it
([install.md](install.md#freeze-protection)).

On Windows and macOS:

- known: the official application runs there and can be closed, and neither system has a setting like
  the one of Linux;
- not known: whether the system goes on reading a vendor-defined interface that no program has open.
  Neither Microsoft nor Apple documents it, and it was not tried;
- what OpenStentor does: the first connection starts a reader that stays until the console is unplugged
  or OpenStentor quits. Reconnecting, sending sounds or changing show never leaves the console without
  a reader. Quitting does, like quitting the official application.

Check E15-30 settles the question. If the console freezes after OpenStentor quits, the remedy is to keep
OpenStentor running.

On FreeBSD, `hidraw(4)` reads the interrupt pipe only while its node is open, and a second open is refused
(`EBUSY`). Whether the console freezes when nothing reads it was not observed there. OpenStentor does what it
does on Windows and macOS: the first connection starts a reader that stays until the console is unplugged or
OpenStentor quits, so no other program can open the node meanwhile. Check E15-72 settles the question.

## Console storage

The console lends its pad storage and its SD card as USB disks. OpenStentor recognises them by their
identity and their folders, and never touches another disk.

- Linux: `lsblk` and `udisksctl`.
- Windows: the disk is found through WMI. It is then locked and dismounted with the documented volume
  controls, which fail when a program still has a file open. OpenStentor does not use "Eject": the
  storage is part of the same USB device as the control interface and the sound card, and Windows
  would switch all of it off. This goes through Windows PowerShell; a computer whose policy forbids
  `Add-Type` (constrained language mode, Windows in S mode) cannot use transfers.
- FreeBSD: `geom disk list` and `mount -p`; see [BSD](#bsd).
- macOS: `diskutil`, and `system_profiler` for the USB identity of each disk. When it says nothing, the SD
  card is recognised by its name and folder only.

The console never takes its storage back while this computer still uses it: OpenStentor dismounts it first,
also when a previous run or the system mounted it, and asks when it cannot. macOS mounts the SD card for
writing; OpenStentor mounts it again read-only before it reads it. Windows cannot: there the card stays
writable for the other programs during a copy, and OpenStentor only reads it.

With two consoles connected, Windows and macOS refuse any storage until it has been tried there: see
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Ejecting the SD card

When the card is lent to the computer and no copy runs, the Recordings page offers "Eject the card". Only the SD
card can be ejected: it comes through its own USB card reader. The pad storage never is, for the reason above.

- Linux: `udisksctl unmount`, then `udisksctl power-off` on the whole disk that holds the card (`/dev/sdb` for
  `/dev/sdb1`). When the system answers "busy", OpenStentor names the programs that have a file or their working
  folder on the card, read from `/proc`, and changes nothing.
- macOS: `diskutil eject` on the whole disk. The program that refuses, when `diskutil` names it, is told.
- Windows: the Shell "Eject" verb of the drive, then a wait of ten seconds for the drive to go. A drive that stays
  is reported as used by a program.

Then the card is given back to the console as after a copy. Nothing is ever written to the card.

### Card health

The line above the recordings says how much room is left and, when the computer has the card, what it can read
without writing: the file system, the size of its partition, the lock switch, and the "not closed properly" and
"errors" flags of the FAT or exFAT boot sector. The boot sector is read only when the system lets this user
read the disk and no program has the card mounted for writing, because Linux sets the flag itself while it
writes; most desktops give the user no access, and the line then rests on what the console reports. The size seen by
the computer is compared with the console's with a tolerance of 15 %.

## Level meters

On Linux the sound card gives the USB product id and the channel layout. Windows and macOS only give a
name, so the console is recognised by `RODECaster` in it, the chat device set aside. With the 20-channel
multitrack device each fader has its meter; with the stereo device only the main mix does. The
multitrack device of Windows may need the official driver; this was not checked.

macOS asks the user before an application may listen to a sound device.

## Sound of the applications

- Linux: OpenStentor moves applications through PipeWire.
- Windows: the user can give each application its own output in Settings, System, Sound, Volume mixer,
  and Windows remembers it. No documented interface lets a program do it.
- macOS: one output for the whole computer. Only applications with their own sound settings can use
  another device. A virtual sound driver would be needed to do more; OpenStentor does not install one.

`openstentor_computer::system::ROUTING` holds these explanations, the steps and the address of the settings
page, for the Computer page to show.

## Channels offered to other software

On Windows and macOS RØDE's driver gives the console's channels to other software, one device each in the
expanded mode (firmware 1.3.4). On Linux PipeWire shows the multitrack as one input whose ports are called `AUX0`
to `AUX19`, so a recorder or a DAW lists "Line 3" and not the name of the guest.

The switch "Offer each channel to other software" (Computer page, at the foot of Virtual channels, off by default and remembered)
makes a virtual microphone for each channel that carries something:

- the main mix, and each fader that has a source on it. A fader with nothing on it is silence and is left out.
  Pro II: main mix on channels 0 and 1, faders 1 to 6, virtual faders 1 to 3, each pair after the other. Duo: the
  same twenty channels with four faders then five virtual ones. In the stereo modes only the main mix exists.
  The older 16-channel layout gives mono inputs as one-channel microphones;
- `node.description` is what the page shows for the channel: "RØDECaster: Alice", "RØDECaster: Main mix". It follows
  renames and the arrangement of the faders within a few seconds. With two consoles the model comes first
  ("RØDECaster Duo: Alice");
- `node.name` is `openstentor.<console>.<channel>` (`openstentor.pro-ii.fader-1`, `openstentor.duo.virtual-fader-2`):
  it follows the place of the channel and never changes when a name does. With two consoles the console part also
  holds the USB device.

How: one `pw-loopback` process for each source, a child of the application. Its capture side asks for the channel's
own ports by name (`audio.position = [ AUX2 AUX3 ]`, `stream.dont-remix`) from the console's node and from no other
(`node.dont-fallback`); its playback side is the `Audio/Source`. One process each, rather than a filter chain or a
module loaded with `pw-cli`, because a source can be renamed or removed alone, a crash takes one source and not the
others, the process and its PipeWire client die with the application, and nothing has to be written: no file is
created under `~/.config/pipewire`, no stream is moved, no default is changed.

Every three seconds the application looks at the console's multitrack node. A source whose name changed is restarted
alone; one that stopped comes back after five seconds; all of them are stopped when the console goes away, when the
switch is turned off and when the application quits, and they come back with the same `node.name` when the console
does. A run that was killed leaves its `pw-loopback` processes: the next time the switch is turned on, those that own a
node starting with `openstentor.` and are not ours are stopped. Without `pw-loopback` (package `pipewire-utils` on
Fedora, `pipewire-bin` on Debian and Ubuntu, `pipewire` on Arch) the page says so.

On this computer's PipeWire (1.6.12) the console's card already splits the multitrack into sources called "RODECaster
Pro II Fader 1" and so on, in the order of the faders and not of what they carry; the 20-channel node
`alsa_input.hw_II_1` also exists. The sources offered here read that 20-channel node, which is the one the level
meters use. Checks E12-94 to E12-104 are written and not yet run, so the behaviour of the sources in OBS and a DAW
is unconfirmed.

### Virtual channels

A [virtual channel](virtual-channels.md) that asks for it is a source of its own, whatever the switch above says: one
`pw-cat` that plays the mix as an `Audio/Source` called "RØDECaster: name", with the node
`openstentor.<console>.mix-<number>`. With two consoles, only the mixes of the console that is shown are offered.

Windows and macOS let only a driver add a microphone, and OpenStentor installs none. Every two seconds it looks at the
sound outputs for a virtual cable, recognised by name ("CABLE Input", "BlackHole", "Loopback Audio", "Soundflower"), and
plays each offered channel into one, in order. The other program then chooses the other side of the cable ("CABLE Output",
"BlackHole 2ch"). The cable has to run at 48 kHz. This was written without a Windows or macOS computer and never tried.

## Drawing the window

The graphics card draws the window through OpenGL (ES 2.0 is enough). When it cannot, OpenStentor starts
again by itself with the software renderer. Choose it directly on an old graphics card, in a virtual
machine, over a remote desktop, or where OpenGL is itself emulated, which is slower than the software
renderer:

```
openstentor --renderer software
```

`--renderer gpu` forbids the fallback. The variable `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) does the same and turns the automatic fallback off.

## BSD

Every BSD file was tried in a virtual machine, without a console: installed, started with `--version`, every
page drawn with the simulated console and no graphics card, updated and removed (`.github/workflows/bsd.yml`).
No BSD has seen a real console.

### FreeBSD

The console goes through `hidraw(4)`, read in `sys/dev/hid/hidraw.c` of FreeBSD 15.

- The module `hidraw` has to be loaded (`kldload hidraw`). The kernel of 14.2 and later has the USB part of the
  HID stack (`usbhid`); the earlier ones were not looked at.
- `/dev/hidrawN` opens once (a second open gives `EBUSY`) and belongs to root, group `operator`, mode 0600. The
  package creates the group `openstentor`, and a `devd` rule gives it the nodes of vendor `19f7`. A script does the
  same for the nodes that are there when the machine starts ([install.md](install.md#freebsd)).
- Reports are read and written as on Linux: one `read(2)` for each report, and the first byte of a write is the
  report number. The writes to the console are the ones of Linux, from the same code, in the same order and at
  the same pace.
- FreeBSD refuses a write before sending it when it has more bytes than the output report holds (`ENOBUFS`) or
  when the interface has no interrupt output pipe (`ENODEV`); it does not fall back to a control transfer as
  Linux does. Nothing reaches the console then, and OpenStentor says so.
- The consoles come from the device tree (`sysctl dev.hidraw dev.hidbus dev.usbhid`): USB id, serial number,
  version and port. The report descriptor is not read, which takes an `ioctl`: only the USB ids of the table are
  recognised, and a USB device that shows several HID interfaces is refused instead of guessed. The nodes of
  `/dev` are looked at every two seconds. Unplugging ends the reads with `EIO`; OpenStentor connects again when
  the console comes back.
- Pad storage: used when it is mounted, by you (`mount -t msdosfs`) or by your desktop. OpenStentor never mounts
  a disk, never formats one, and only unmounts the volume it was given (`umount`, which needs the right to). The
  disk is recognised by its description in `geom disk list` and by its folder, never by its USB id: storage is
  refused while two consoles are connected. The SD card is exFAT, which FreeBSD reads through a port only, and
  it gives no label: it is not offered.
- Sound: previews and the sounds of pads play with `pw-play` when PipeWire is installed. Level meters, recording
  the console's sound and moving applications between channels need what PipeWire only tells with ALSA, on
  Linux: the pages say "not available on this system". The OSS plugin of PipeWire was not tried.
- Folders, trash, notifications and portals follow the freedesktop conventions, through D-Bus where the desktop
  has it.

### OpenBSD, NetBSD and DragonFly

They compile, and the window opens with the simulated console (`openstentor --demo`). The console itself is not
offered; the application says "This system cannot reach the console yet." It was not started, because a wrong
guess writes to a real console:

- OpenBSD and NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) attach one `uhid` node for each report number
  of an interface. The console uses four (1 to 4), so a transport would open four nodes and write without the
  report number, which the node adds itself. None of this was tried, and without an `ioctl` nothing tells which
  node is which console.
- DragonFly keeps the former `uhid(4)` of FreeBSD, which was not read here.

## Where the code is

`crates/device/src/platform`, `app/src/platform` and `crates/computer/src/system` hold one file per
system with the same items in each. A new system is a new file there; the rest of the code never asks
which system it runs on. What a system lacks is an error whose text the interface shows.
