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
| Linux, Mageia 10 | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | the rpm of Fedora, tried in a Mageia 10 container, without a console |
| Snap | x86-64 and ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft recipe built on GitHub, installed and run on the runner, without a console |
| Windows 10 and 11 | x86-64 | `x86_64-pc-windows-msvc` | on Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-compiled on Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | cross-compiled on Windows Server 2025 |
| macOS 12 and later | Apple silicon and Intel | both in one application | on macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | checked by the compiler only, no package |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | checked by the compiler only, no package |

No code depends on SSE, NEON or on the order of bytes in memory. 32-bit processors need 64-bit atomic
instructions, which ARMv7 and every x86 since the Pentium have; ARMv6 (Raspberry Pi 1 and Zero) is
not supported.

## What works where

"Written" means that the code exists and compiles, and was never tried with a console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: faders, pads, settings, shows | works | written | written | no access to the console; the demo works |
| Plugging and unplugging | told by the system | looked up every second | looked up every second | no |
| Freeze protection | guard or kernel, checked before opening | see [below](#freeze-protection) | see below | not applicable |
| Several consoles | yes | yes, storage refused while two are connected | same as Windows | no |
| Pad storage and SD card | udisks | written | written | no |
| Level meters | PipeWire | WASAPI, written | Core Audio, written | no |
| Recording the console's sound on the computer | PipeWire | no | no | no |
| Playing recordings | `pw-play` | the application itself | the application itself | `pw-play` when installed |
| Previews | `pw-play` | the application itself | `afplay` | `pw-play` when installed |
| Moving applications between console channels | yes | Windows settings only | not offered by macOS | no |
| Combined sources | yes | no | no | no |
| MIDI bindings | ALSA | WinMM, written | Core MIDI, written | no |
| Automation socket, single instance | Unix socket | named pipe | Unix socket | Unix socket |
| WebSocket and OSC | yes | yes | yes | yes |
| File dialog | zenity or kdialog | Windows | macOS | zenity or kdialog |
| Trash | freedesktop | Recycle Bin | Trash | freedesktop |
| Start at login | desktop entry | registry `Run` key, the startup task of the package in an MSIX | launch agent | desktop entry |
| Icon in the notification area, to stay open without a window | yes | no | no | no |
| Desktop notifications | the service of the desktop | a toast made by PowerShell, no button | `osascript`, no button | the service of the desktop |
| Global keyboard shortcuts | the GlobalShortcuts portal, where the desktop has it | none: the page gives the command to bind | none: the page gives the command to bind | the GlobalShortcuts portal, where the desktop has it |
| Sounds played by a pad | `pw-play`, on the usual output or a console channel | the application itself | `afplay` | `pw-play` when installed |
| Keyboard shortcuts pressed by a pad | the RemoteDesktop portal, where the desktop has it | none: the page says so | none: the page says so | the RemoteDesktop portal, where the desktop has it |
| Sound conversion | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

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

## Console storage

The console lends its pad storage and its SD card as USB disks. OpenStentor recognises them by their
identity and their folders, and never touches another disk.

- Linux: `lsblk` and `udisksctl`.
- Windows: the disk is found through WMI. It is then locked and dismounted with the documented volume
  controls, which fail when a program still has a file open. OpenStentor does not use "Eject": the
  storage is part of the same USB device as the control interface and the sound card, and Windows
  would switch all of it off. This goes through Windows PowerShell; a computer whose policy forbids
  `Add-Type` (constrained language mode, Windows in S mode) cannot use transfers.
- macOS: `diskutil`, and `system_profiler` for the USB identity of each disk. When it says nothing, the SD
  card is recognised by its name and folder only.

The console never takes its storage back while this computer still uses it: OpenStentor dismounts it first,
also when a previous run or the system mounted it, and asks when it cannot. macOS mounts the SD card for
writing; OpenStentor mounts it again read-only before it reads it. Windows cannot: there the card stays
writable for the other programs during a copy, and OpenStentor only reads it.

With two consoles connected, Windows and macOS refuse any storage until it has been tried there: see
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Where the code is

`crates/device/src/platform`, `app/src/platform` and `crates/computer/src/system` hold one file per
system with the same items in each. A new system is a new file there; the rest of the code never asks
which system it runs on. What a system lacks is an error whose text the interface shows.
