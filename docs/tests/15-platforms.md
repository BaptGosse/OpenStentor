# Epic 15: Every system, every processor

Who runs a hardware line: anybody who has the machine named in it and a RØDECaster Pro II. Nothing
here needs a paid certificate. Keep the official application closed. On Windows and macOS start with
E15-25 to E15-30, in that order: they tell whether the console is safe there.

## Without a console

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E15-01 | static | `actionlint .github/workflows/builds.yml` | no error | to run |
| E15-02 | static | `shellcheck packaging/linux/cross-setup.sh packaging/linux/alpine-build.sh packaging/windows/package.sh packaging/macos/package.sh` | no warning | to run |
| E15-03 | static | `cargo deny check` | the licences of the crates are allowed on every target, 0BSD of `recvmsg` and `doctest-file` included (Windows, through `interprocess`) | to run |
| E15-04 | unit | `cargo test -p openstentor-device platform` | programs, free space, volumes of Windows and macOS recognised from samples, strangers left alone | to run |
| E15-05 | unit | `cargo test -p openstentor platform` | languages, private files, trash, start at login, socket; on Windows the named pipe | to run |
| E15-06 | unit | `cargo test -p openstentor-computer system` | each system says what it allows | to run |
| E15-07 | unit | `cargo test -p openstentor --lib meters` | sound devices recognised by name | to run |
| E15-08 | e2e | Builds workflow on a version tag | every file of docs/install.md in one draft release, nothing published | to run |
| E15-09 | e2e | `openstentor --demo --renderer software` on Linux, every page | same pages, readable, no artefact | to run |
| E15-10 | e2e | `LIBGL_ALWAYS_SOFTWARE=0 __EGL_VENDOR_LIBRARY_FILENAMES=/nonexistent openstentor --demo` (no OpenGL at all) | one line on the terminal, then the window drawn by the processor | to run |
| E15-11 | e2e | Windows 11 x86-64: install the MSI, open OpenStentor from the Start menu with `--demo` added to the shortcut | icon of OpenStentor in the Start menu, the task bar and the window; no console window behind it | to run |
| E15-12 | e2e | same machine: `openstentor --version` and `openstentor --demo info` in a new terminal | the text is printed | to run |
| E15-13 | e2e | same machine: remove it from the Windows settings | files, shortcut and `PATH` entry gone, shows kept | to run |
| E15-14 | e2e | Windows 11 ARM64, then Windows 10 32-bit: portable archive, `OpenStentor.exe` | starts | to run |
| E15-15 | e2e | macOS on Apple silicon, then on Intel (12 or later): open the disk image, drag, open | refused once, then "Open Anyway" works; icon in the Dock; `file` says both processors | to run |
| E15-16 | e2e | Raspberry Pi 4, 64-bit then 32-bit system: `openstentor --demo`, then with `--renderer software`; time to the window, memory, processor use when idle and while faders move | opens in under 5 s, smooth enough to use; note the figures of both renderers | to run |
| E15-17 | e2e | RISC-V board or QEMU machine with a desktop: `openstentor --demo` | opens | to run |
| E15-18 | e2e | Alpine desktop: `linux-musl` archive, `openstentor --demo` | opens, fonts visible | to run |
| E15-19 | e2e | Debian 12 32-bit x86: `.deb`, `openstentor --demo` | opens | to run |
| E15-20 | e2e | FreeBSD: `cargo build -p openstentor`, `openstentor --demo`, then without `--demo` and without a console | the demo works; without it the page says that no console was found | to run |
| E15-21 | e2e | Windows and macOS: start OpenStentor twice | the first window comes to the front, no second one | to run |
| E15-22 | e2e | Windows: from another account of the same computer, `openstentor --demo info` with `OPENSTENTOR_SOCKET` set to the pipe of the first account | access denied | to run |
| E15-23 | e2e | Windows and macOS: Computer page | says what the system allows; its button opens the sound settings | to run |
| E15-24 | e2e | Windows and macOS: switch off animations in the system, start OpenStentor | no animation | to run |
| E15-48 | unit | `cargo test -p openstentor-device volumes`, `cargo test -p openstentor-device place` | with two consoles the storage of Windows and macOS is refused and left alone, a copy stops when a second console appears, containers and locations are read, a container that everything shares is no place; what a previous run left mounted is released, a volume in use or a disk that may be the card is never said to be free, the card is mounted again read-only | to run |
| E15-49 | unit | `cargo test -p openstentor --lib dialogs`, `cargo test -p openstentor --lib freedesktop` | every file dialog has a title and its kinds of files; zenity and kdialog get the right arguments | to run |
| E15-50 | unit | `cargo test -p openstentor --test all computer_page::a_system_that_chooses` | the Computer page keeps the explanation of the system | to run |
| E15-51 | e2e | Windows and macOS: open each file dialog (sound, several sounds, folder of sounds, board, show, voice preset, folder of the recordings) | the dialog of the system, with the right kinds of files; cancelling changes nothing | to run |
| E15-52 | e2e | Windows and macOS: Recordings page, `On this computer`; play a recording from the middle, then try to record the console's sound | plays from there and stops at once; the page says that recording on the computer is for Linux only | to run |
| E15-53 | e2e | Every system: Settings, start at login, on then off, with a restart of the session in between; then the same with `--demo` | starts with the session, then no longer; the demonstration never changes it | to run |
| E15-57 | unit | `cargo test -p openstentor --lib portable` | the name `-portable.exe` in any case, or a folder `OpenStentor-data` beside the program, turns the mode on; `bin` follows the program above on Windows only; a place that cannot be written is refused with its reason; a file that is not found counts as missing only while the portable folder is there | to run |
| E15-58 | unit | `cargo test -p openstentor --lib paths` | the folders of the portable mode are named after their use and keep `demo` apart | to run |
| E15-59 | static | `actionlint .github/workflows/builds.yml .github/workflows/windows-proof.yml` | no error | to run |
| E15-60 | e2e | Windows 11: Windows proof workflow with `only` set to `portable` | the portable program opens from a folder of its own; `OpenStentor-data` appears beside it; nothing new in `%APPDATA%`, `%LOCALAPPDATA%` or the registry; picture `portable-01-folder-beside` | to run |
| E15-61 | e2e | Windows: unpack the `.zip`, start `OpenStentor.exe` with `--demo`, then create `OpenStentor-data` beside it and start again; run `bin\openstentor.exe --demo info` | the first start writes in `%APPDATA%\openstentor`, the second in `OpenStentor-data`, and the command line program uses the same folder | to run |
| E15-62 | e2e | Windows: put the portable program in a folder where you have no right to write (read-only drive, or Program Files) and start it | a warning says that it cannot write there and why; the usual folders are used; nothing is lost | to run |
| E15-63 | e2e | Windows: portable program, Settings | the folders show `Portable folder` and its button opens it; one sentence says that everything is kept beside the program; Start at login is off, unavailable, and says why | to run |
| E15-64 | e2e | Windows: portable program, make a notification appear (lose the demo console, or a copy ends) | the notification appears under the name of Windows PowerShell; no key is made in `HKCU\Software\Classes\AppUserModelId` | to run |
| E15-81 | unit | `cargo test -p openstentor shows::tests::what_the_portable_folder` and `cargo test -p openstentor api::socket::tests::the_copy_that_answers` | what lies in the portable folder goes to its `Trash`, the rest to the trash of the desktop; the copy that answers is named when it keeps its files elsewhere, an older one by its version | to run |
| E15-82 | e2e | Windows: the portable program on a USB stick; delete a show and a recording; make more than 20 automatic backups (connect a console or open the demo again and again, with a change each time) | both are in `OpenStentor-data\Trash` and the questions say so; no message says that the automatic backup failed, and 20 backups stay | to run |
| E15-83 | e2e | Windows: leave an installed OpenStentor running with its window closed, then start the portable program; then a folder `OpenStentor-data` beside `OpenStentor.exe` of the `.zip`, and `bin\openstentor.exe channels` | the window of the installed copy opens and a message names the copy that runs, the folder of the portable one and how to quit the other; the command names the copy that answers on its error output, and its answer is unchanged | to run |
| E15-84 | e2e | Windows: portable program on a USB stick with tiles on the soundboard and a kept arrangement; pull the stick out before opening the Pads page, open it, put the stick back, add a tile | the page says that the file cannot be read and is left alone; after a restart the former tiles and arrangements are all there | to run |
| E15-65 | e2e | Windows: MSI wizard to the progress page, in each of the nine languages | the line "Status: Creating shortcuts" and its label are whole, the bar is under them | to run |
| E15-66 | e2e | Windows: read the table `Control` of the final MSI for `ProgressDlg` (`WindowsInstaller.Installer`, then install in French) | `ActionText` and `StatusLabel` are 15 high, `ProgressBar` is at 118 or lower, and the French transform still applies | to run |
| E15-67 | unit | `bun test tests/downloads.test.ts` in `site/` | `tests/downloads.test.ts` passes: the portable program and the `.zip` are found for x86-64, ARM64 and 32-bit x86, and never offered in place of an installer | to run |

## Windows and macOS with a console

Run them on Windows 11 x86-64 and on a Mac with Apple silicon first, then on the other processors.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E15-25 | hardware | Console plugged in by USB 1, start OpenStentor | connected within 3 s, name and firmware right, same state as the console | to run |
| E15-26 | hardware | Move a fader, mute a channel and change bank on the console | OpenStentor follows at once | to run |
| E15-27 | hardware | Mute a channel, then move a virtual fader from OpenStentor. Undo: the same again | the console follows | to run |
| E15-28 | hardware | Unplug USB 1, wait 5 s, plug it in again | OpenStentor says it, then reconnects by itself | to run |
| E15-29 | hardware | Let the computer sleep for a minute, then wake it up | reconnected, the console answers | to run |
| E15-30 | hardware | **care** Restarting the console may be needed. Quit OpenStentor, then move faders, mute and press pads on the console for 30 s | note whether the console still answers; this decides what docs/platforms.md says about the freeze | to run |
| E15-31 | hardware | Same as E15-30 with the official application instead of OpenStentor | same result as E15-30 | to run |
| E15-32 | hardware | Open the official application while OpenStentor runs | both work, or OpenStentor says that another program uses the console | to run |
| E15-33 | hardware | List the sound devices in the system settings and note their exact names and numbers of channels, in stereo and in multitrack mode | names recognised by `kind_from_name`; add the missing ones to its test | to run |
| E15-34 | hardware | Speak in microphone 1, play music on the computer | the meters of these strips move in multitrack mode, the main meter in stereo mode | to run |
| E15-35 | hardware | macOS: refuse the microphone at the first start | everything else works, no meter, no repeated question | to run |
| E15-36 | hardware | Press a pad set to MIDI with a binding | the binding runs | to run |
| E15-37 | hardware | Preview a pad sound on the computer, stop it halfway | heard on the usual output, stops at once | to run |
| E15-38 | hardware | **care** Writes to the pad storage; use a spare pad. Send a WAV file, then an MP3, to it. Undo: clear the pad | the storage appears, is released, the pad plays; the control interface and the sound card stay connected all along | to run |
| E15-39 | hardware | **care** Same as E15-38 with another USB disk plugged in and a file of it open | that disk is neither read, dismounted nor ejected | to run |
| E15-40 | hardware | **care** Windows: start E15-38 with a file of the console's drive open in another program | OpenStentor says that a program still uses the volume and tries again; nothing is lost | to run |
| E15-41 | hardware | List and copy a recording from the SD card | right files, the card is given back to the console | to run |
| E15-54 | hardware | **care** Windows and macOS: start E15-38 with a large file, end OpenStentor from the task manager or the Activity Monitor during the copy, start it again. Undo: clear the pad | the storage is dismounted first, then the console leaves the transfer mode by itself; nothing to repair on its disk | to run |
| E15-55 | hardware | **care** Same as E15-54, with a file of the console's disk open in another program when OpenStentor starts again | OpenStentor asks instead of taking the storage back; once the program is closed, `Give back` works | to run |
| E15-56 | hardware | macOS: E15-41, then `mount` in a terminal during the copy | the card is mounted `read-only` | to run |

## Two consoles on Windows and macOS

Without both models, two consoles of the same model do. E15-44 and E15-45 only read. Do E15-46 and E15-47
with a build whose `TRIED_WITH_SEVERAL` is `true` for that system, and publish that value only if both pass.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E15-44 | hardware | Both consoles plugged in, on two ports, then on the two ports of one hub | two consoles in the navigation, each with its own name, state and level meters; unplugging one does not disturb the other | to run |
| E15-45 | hardware | Note what the system gives for each console, its pad storage and its card reader while it is lent. Windows: `Get-PnpDeviceProperty -KeyName DEVPKEY_Device_ContainerId` on the HID, `USBSTOR` and `SWD\MMDEVAPI` nodes. macOS: `system_profiler SPUSBDataType -json` and the identifiers of `system_profiler SPAudioDataType` | the console, its pad storage and its sound card have the same container or location, and the two consoles have different ones; say where the card reader is | to run |
| E15-46 | hardware | **care** Writes to the pad storage; use a spare pad of each console. With the refusal in place, send a sound to a pad while both are connected; then with the test build, send a different sound to each console. Undo: clear the pads | refused first, with the reason and the advice to unplug the other console; then each sound is on the console it was sent to | to run |
| E15-47 | hardware | **care** Test build: unplug one console during its copy while the other one lends its storage too | the copy stops with an error, nothing is written on the other console, whose disk is neither dismounted nor read | to run |

## Linux on other processors with a console

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E15-42 | hardware | Raspberry Pi 4 or 5 with the `.deb`: E15-25 to E15-28, then E15-34 | same as on x86-64; note the processor use while the meters move | to run |
| E15-43 | hardware | Alpine with the udev rule installed: E15-25 to E15-28 | same | to run |

## BSD, tried in a virtual machine, without a console

The virtual machines of `.github/workflows/bsd.yml` do E15-70 to E15-80 that need no console. The lines with a
console need a computer with FreeBSD 14.2 or later, or 15, and nothing has been tried yet: see
[platforms.md](../platforms.md#bsd).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E15-70 | static | `actionlint .github/workflows/bsd.yml .github/workflows/builds.yml` and `shellcheck -s sh packaging/bsd/*.sh packaging/freebsd/stage.sh packaging/freebsd/pkg.sh packaging/freebsd/openstentor-hidraw-access` | no warning | to run |
| E15-71 | unit | `cargo test -p openstentor-device bsd`, `cargo test -p openstentor-device volumes`, `cargo test -p openstentor-device remedy` | the device tree of FreeBSD read from samples, a device with two HID interfaces refused, refused writes told apart from an unplugging, disks and mounts of FreeBSD read, the steps of the remedy | to run |
| E15-72 | hardware | **care** FreeBSD 14 and 15, console plugged in: `kldload hidraw`, join the group, start OpenStentor, open a session, quit OpenStentor, wait a minute, start it again | the console keeps answering the faders and pads all along; if it freezes after OpenStentor quits, say so, the remedy is to keep OpenStentor running | to run |
| E15-73 | hardware | FreeBSD: with the console in each USB mode, `sysctl dev.hidraw dev.hidbus dev.usbhid` and `usbconfig -d ugenN.M dump_all_config_desc` | one HID interface of vendor `19f7` for each USB device, and whether it has an interrupt output endpoint | to run |
| E15-74 | hardware | **care** FreeBSD: `openstentor info` against the console, the first write of every session | the answer comes; if FreeBSD refuses the write, OpenStentor says "FreeBSD refused to write to the console" and the console is not disturbed | to run |
| E15-75 | hardware | FreeBSD: unplug the console while OpenStentor runs, plug it back | disconnected within two seconds, then connected again by itself, the console answering | to run |
| E15-76 | hardware | FreeBSD: `ls -l /dev/hidraw*` before and after plugging the console, with the package installed and the rule active | the node of the console is group `openstentor`, mode 0660; the other HID nodes are unchanged. Again after the three commands of the page "OpenStentor is not allowed to open the console", a restart of the computer and a replug | to run |
| E15-77 | hardware | **care** FreeBSD: mount the pad storage by hand, send a sound to a spare pad, let OpenStentor give it back. Undo: clear the pad | the volume is used, `umount` works or OpenStentor says to unmount by hand, nothing is formatted | to run |
| E15-78 | e2e | Start `bsd.yml` by hand on every system | a `.pkg` for FreeBSD 14 and 15 on x86-64, one for ARM64, an archive for each of the three others, and the pictures of the pages | to run |
| E15-79 | e2e | Each virtual machine: install, `--version`, the pages, update, remove | all pass; OpenBSD, NetBSD and DragonFly may fail without stopping the others | to run |
| E15-80 | e2e | OpenBSD, NetBSD, DragonFly: `openstentor --demo`, then without `--demo` | the demo works; without it the page says "This system cannot reach the console yet." | to run |
