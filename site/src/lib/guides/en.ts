import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { Library, Words } from './types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS_EN: Words = {
	guides: 'Guides',
	guidesIntro: `Short pages that answer one question each about the ${COMPATIBLE} on a computer. They are useful whether or not you install ${NAME}.`,
	home: 'Home',
	onThisPage: 'On this page',
	questions: 'Questions',
	related: 'Keep reading',
	checked: 'Last checked',
	independence: `${NAME} is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner, named here only to say what the software works with.`,
	more: 'Everything else',
	moreText: 'Installing and automating are in the help pages. Each feature and its state are in the list of features.',
	status: `${NAME} is in development. Its functions are being checked on a real ${COMPATIBLE}: each page says where it stands.`,
	back: 'All guides'
};

export const GUIDES_EN: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Use the ${COMPATIBLE} on Linux`,
		seoTitle: `Use the ${COMPATIBLE} on Linux`,
		description: `Does the RODECaster Pro 2 work on Linux? What runs with no driver, which USB mode gives which PipeWire channels, and how to stop the freezes.`,
		summary: 'What works without any software, the USB modes, multitrack in PipeWire, and the freeze with its cure.',
		lead: `Short answer: sound and the card work, RØDE’s own app does not exist for Linux. The console shows up as an ordinary USB sound card, and its microSD card is an ordinary exFAT disk. The RØDECaster App is made for Windows and macOS, and RØDE says it does not officially support Linux. This page says what you can do today and what to watch for. It was written from a console on firmware 1.7.7 with PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'At a glance',
				blocks: [
					{
						table: {
							head: ['What you want', 'On Linux'],
							rows: [
								['Play sound to the console and record from it over USB', 'Works with no driver'],
								['Record each fader on its own track (multitrack)', 'Works: [see the channels](#multitrack)'],
								['Faders, mixes, effects, pads and recording to the card', 'Work on the console itself, with or without a computer'],
								['Copy recordings to the computer', 'Works: [three ways](guide:recordings)'],
								['Put sounds on the pads', 'RØDE’s app does it on Windows and macOS. On Linux: [how](guide:pads)'],
								['Send each application to its own fader', `Works through PipeWire: [how](guide:faders)`],
								['Change settings from the computer', `No RØDE app for Linux. ${NAME} covers part of it: [the list](features)`],
								['Keep the console from freezing', 'Needs a kernel setting: [see below](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'What works without any software',
				blocks: [
					{
						ul: [
							'**Sound over USB.** Play and record through PipeWire, PulseAudio or ALSA like with any USB interface. RØDE’s help centre says that its USB products are most likely recognised as generic USB audio devices on Linux, without RØDE’s own software ([RØDE: Linux support](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Everything that lives on the console.** Faders, mutes, mixes, effects, SMART pads and recording to the card do not depend on a computer.',
							'**The card.** Take the microSD card out and read it in a reader, or ask the console to lend it over USB: see [copy recordings](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'What is missing',
				blocks: [
					{
						ul: [
							'**The RØDECaster App.** It sets the console from a computer (settings, pads, shows, firmware) and exists for Windows and macOS only. RØDE Central, the app that came before it, is for Windows and macOS too.',
							'**Virtual devices.** On Windows and macOS, RØDE’s driver adds Game, Music, A and B as separate outputs. On Linux no driver is needed, the extra outputs are plain USB channels: [see how to use them](guide:faders).',
							`**Firmware updates.** They go through RØDE’s app. ${NAME} does not update the firmware.`
						]
					},
					{ p: `${NAME} is a free, open-source application that fills part of that gap, Linux first. The [list of features](features) says, line by line, what it does, what it does in tests only and what it leaves to the console.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'The USB modes',
				blocks: [
					{ p: 'The console changes its USB identity when you change its USB settings. The vendor id is always `19f7`. Plug the console into its USB 1 port, then read the id:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Console setting', 'USB id', 'On Linux'],
							rows: [
								['Multitrack off, standard USB 1 input', '`19f7:0037`', 'Stereo mix. Not recorded on our side yet.'],
								['Multitrack on (pre- or post-fader), standard USB 1 input', '`19f7:0092`', 'Multitrack capture. Not recorded on our side yet.'],
								['Multitrack off, expanded USB 1 input', '`19f7:0078`', 'Not recorded on our side yet.'],
								['Multitrack on, expanded USB 1 input', '`19f7:0094`', 'Recorded on a real console: [the channels](#multitrack).'],
								['USB 2 port', '`19f7:0026`', 'A second sound card. It takes no commands.'],
								['Firmware update', '`19f7:0030`', 'The console is updating: leave it alone.']
							]
						}
					},
					{ p: 'Multitrack is switched on in the console’s settings, under Outputs, Multitrack, USB, according to RØDE’s guide. Changing the mode makes the console leave the USB bus and come back with another id: wait a few seconds.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack in PipeWire',
				blocks: [
					{ p: 'With multitrack on and the expanded USB 1 input (`19f7:0094`), PipeWire lists these devices for the console, as recorded on a Pro II on firmware 1.7.7:' },
					{
						table: {
							head: ['Direction', 'Names', 'Count'],
							rows: [
								['Playback (to the console)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 stereo outputs'],
								['Capture (from the console)', 'Main, Fader 1 to 6, Virtual Fader 1 to 3', '10 stereo inputs'],
								['Calls', '“Chat” to play into, “Microphone” to listen to', 'A separate stereo pair']
							]
						}
					},
					{ p: 'Since firmware 1.7.3 the numbered tracks follow the order of the faders on the console, and the main mix stays on the first pair. Open `wpctl status`, `pavucontrol` or `qpwgraph` to see them, then pick each one as an input in OBS, Ardour, Reaper or Audacity.' },
					{ p: 'If you only see a stereo “Analog” or “Digital” device, your system may not know the console yet: update it first. Then open the card’s profile list (the Configuration tab of `pavucontrol`) and try the Pro Audio profile, which shows every channel as its own port. One user reports that it works with this console.' }
				]
			},
			{
				id: 'freeze',
				title: 'The freeze, and how to avoid it',
				blocks: [
					{ p: `In our tests, playing sound and reading the card never cause it. The freeze comes from programs that talk to the console’s control interface, which is what ${NAME} and any tool that sets the console from the computer do. Once such a program has opened a session, the console reports every change (a fader moved, a mute pressed) and waits for the computer to read it. If nothing reads any more, because the program was closed or crashed, the console waits for ever: faders and buttons stop answering until you restart it.` },
					{ p: 'The cure is to keep something reading that interface. Linux can do it by itself with a kernel parameter, `HID_QUIRK_ALWAYS_POLL`. For a Pro II, with the four USB modes of the table above:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora and others with grubby: `sudo grubby --update-kernel=ALL --args="…"` with the parameter above.',
							'GRUB elsewhere: add it to `GRUB_CMDLINE_LINUX` in `/etc/default/grub`, then run `update-grub` or `grub2-mkconfig`.',
							'systemd-boot: add it to `/etc/kernel/cmdline`, then reinstall the kernel entries.'
						]
					},
					{ p: 'Restart the computer: the kernel reads the parameter only while it starts. The kernel keeps four such entries in all, for every device together, and a second `usbhid.quirks` replaces the first: merge it with yours if you have one. Do not copy a longer list.' },
					{ note: `A second cure is under test: a small background service that udev starts when the console is plugged in, which reads what the console sends and throws it away. It will need no restart and no kernel parameter. Until it is released, use the parameter. ${NAME} also refuses to open the console when neither protection is active, and its helper \`openstentor-protect\` shows its plan before it changes anything.` },
					{ p: 'If the console has frozen, restart it. The details are in the [help page on freeze protection](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Where ${NAME} fits`,
				blocks: [
					{ p: `${NAME} reads the console live and sets it from the computer: voices, faders, mixes, pads, recordings and shows. It runs on Linux first, with Windows and macOS in preparation. It is MPL-2.0 software and costs nothing. [Download it](downloads) or read [what it does](features).` }
				]
			}
		],
		questions: [
			[`Is there an official RØDE app for the ${COMPATIBLE} on Linux?`, 'No. The RØDECaster App is available for Windows and macOS, and RØDE says its software is not officially supported on Linux. The console itself is seen as a USB audio device.'],
			['Does the RODECaster Pro 2 work with PipeWire?', 'Yes for sound. On a console on firmware 1.7.7 in the multitrack and expanded mode, PipeWire lists six stereo outputs and ten stereo inputs. Other modes have not been recorded by us yet.'],
			['My RODECaster Pro 2 does not show up on Linux. What should I check?', 'Use a data cable on the USB 1 port, run `lsusb -d 19f7:` to see whether the system sees it at all, then look at `wpctl status`. Update PipeWire and the system’s audio profiles, and try the Pro Audio profile of the card. The USB 2 port is a separate, second sound card.'],
			['Why do the faders of my console freeze?', 'A program that talked to the console’s control interface stopped reading it, and the console waits for ever. Keep something reading it: the kernel parameter on this page does so. Restart the console to get out of it.'],
			['Can I record every fader on its own track on Linux?', 'Yes. With multitrack on, each fader is its own input device in PipeWire, so OBS, Ardour, Reaper or Audacity can record them separately.']
		]
	},

	pads: {
		slug: 'rodecaster-pad-sounds-from-computer',
		title: `Load sounds onto the ${COMPATIBLE} pads`,
		seoTitle: `Load sounds onto the ${COMPATIBLE} pads`,
		description: `Load WAV or MP3 files onto the pads of a RODECaster Pro 2 from a computer: what the console accepts, and how to do it on Linux, where RØDE’s app does not run.`,
		summary: 'What the pads accept, the ways to load them, and how to do it from Linux.',
		lead: `The pads of the ${COMPATIBLE} play WAV or MP3 files. RØDE’s app loads them by drag and drop on Windows and macOS. On Linux you need another way, and there is one. The console also records straight into a pad, with no computer at all.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'accepts',
				title: 'What the console accepts',
				blocks: [
					{
						ul: [
							'WAV or MP3 files only. RØDE’s guide says so, and the console removes a file it cannot read.',
							'Eight pads a bank and eight banks: 64 sounds, kept in 4 GB of internal storage.',
							'Loading a sound on a pad replaces the sound that was there.'
						]
					},
					{ p: `The console plays 48 kHz, 24-bit stereo WAV. ${NAME} converts anything else to that for you. To do it by hand with ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'The ways to load a pad',
				blocks: [
					{
						ul: [
							'**On the console.** Record any source into a pad from the mixer. No computer is needed. See RØDE’s [guide to the SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**With RØDE’s app,** on Windows or macOS: connect the console to USB 1 and drag a file onto the pad.',
							`**With ${NAME},** on Linux: the same thing, from the Pads page.`
						]
					},
					{ p: 'In theory any file manager can copy to the console, since it lends its pad storage as a USB disk in transfer mode. In practice RØDE does not publish how that storage is laid out, so we do not advise copying by hand.' }
				]
			},
			{
				id: 'linux',
				title: `On Linux with ${NAME}`,
				blocks: [
					{
						ol: [
							'Connect the console to its USB 1 port and open the application.',
							'Open the Pads page and choose a pad, or an empty slot.',
							'Press “Assign sound file…” and pick your file.'
						]
					},
					{ p: 'The application then does the following by itself. It puts the console in transfer mode, waits for its storage to appear as a USB drive (it mounts it with `udisksctl` if your desktop did not), copies the file into the pad’s folder, unmounts the drive and takes the console out of transfer mode.' },
					{ p: 'It needs `ffmpeg` for the conversion, `udisks2` for the mounting and `zenity` or `kdialog` for the file dialog. The RPM and deb packages install them. Without a dialog tool, the page shows a field for the path instead.' },
					{ note: 'While the console is in transfer mode, its own audio and controls are paused: do it off the air. The console is always taken out of transfer mode afterwards, also after an error, a cancel or when the application closes. If it ever stays there, unplug the USB cable and plug it in again.' },
					{ p: `State of the work: this is written, and the check on a real ${COMPATIBLE} is under way. See the [list of features](features) and the [test results](tests).` }
				]
			}
		],
		questions: [
			['Which files can I put on the pads?', 'WAV and MP3. Other formats have to be converted first; the application does it with ffmpeg.'],
			['How many sounds can the RODECaster Pro 2 hold?', 'Sixty-four, one per pad: eight pads in each of eight banks. The internal storage is 4 GB.'],
			['Can I load pads without RØDE’s app?', 'Yes. Record into the pad on the console, or use an application that handles the console’s transfer mode, as OpenStentor does on Linux.'],
			['Why does the audio stop while I load a pad?', 'The console pauses its audio and controls in transfer mode, which is how it lends its storage to the computer. It comes back as soon as the transfer ends.']
		]
	},

	recordings: {
		slug: 'rodecaster-recordings-to-computer',
		title: `Copy recordings from the ${COMPATIBLE}`,
		seoTitle: `Copy recordings from the ${COMPATIBLE}`,
		description: 'Copy recordings from a RODECaster Pro 2 to a Linux computer: the card in a reader, the console’s USB transfer mode, or OpenStentor with a checked copy.',
		summary: 'The card in a reader, transfer mode over USB, and a copy that is checked file by file.',
		lead: `The recordings of the ${COMPATIBLE} are on its microSD card (or on a USB drive), as WAV files at 24 bits and 48 kHz. You can read the card in a reader, ask the console to lend it over USB, or use ${NAME}, which also checks that every copy is whole.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'The card in a reader',
				blocks: [
					{
						ol: [
							'Stop the recording and switch the console off, or eject the card from the console’s menu.',
							'Take the microSD card out and put it in a card reader.',
							'Open it in your file manager and copy the files. Linux kernels from 5.7 read the card’s exFAT format natively; older ones need the `exfatprogs` or `exfat-fuse` package.',
							'Eject the card from the file manager before you pull it out.'
						]
					},
					{ p: 'The files are in a folder named `RODECaster`, with one sub-folder per recording, named with a number and the date. This is what RØDE describes in its help centre ([transferring a podcast to a computer](https://help.rode.com/hc/en-us/articles/10983661939471)). With multitrack recording on, each recording also holds the tracks of its channels.' }
				]
			},
			{
				id: 'transfer',
				title: 'Transfer mode, over USB',
				blocks: [
					{ p: 'Connect the console’s USB 1 port to the computer. The console has to be asked to lend its card: that is “transfer mode”, which RØDE’s app does on Windows and macOS. The card then appears on the computer as a separate USB disk labelled `RodeCaster`, with the same exFAT format and the same folders as above.' },
					{ p: 'While it is lent, the console behaves as if the card were out and pauses its audio, so do not do it during a show. If you unplug the cable halfway, plug it in and start again.' }
				]
			},
			{
				id: 'app',
				title: `With ${NAME}`,
				blocks: [
					{
						ol: [
							'Open the Recordings page.',
							'Tick the recordings you want.',
							'Press “Copy to this computer” and choose the folder.'
						]
					},
					{
						ul: [
							'It asks the console for transfer mode, finds the console’s card and no other disk, and gives the card back when it is done.',
							'It never writes to the card and never deletes from it.',
							'Each file is checked by size and by SHA-256 after it is copied.',
							'A copy that was interrupted continues where it stopped, and a recording already copied is shown as such.',
							'It can also play a copied recording and export tracks as FLAC or MP3 with ffmpeg.'
						]
					},
					{ note: `State of the work: this is written, and the check on a real ${COMPATIBLE} is under way. If the console stays in transfer mode, unplug the USB cable and plug it in again.` }
				]
			}
		],
		questions: [
			['Where does the RODECaster Pro 2 store its recordings?', 'On the microSD card, or on a USB-C drive, as 24-bit 48 kHz WAV files. The console can record to both at once.'],
			['Do I need RØDE’s app to copy recordings?', 'No. Taking the card out and reading it in a reader needs nothing. For a copy over the USB cable, an application has to ask the console for transfer mode.'],
			['Can Linux read the card of the console?', 'Yes. The card is exFAT, which Linux kernels from 5.7 read without extra packages.'],
			['Is it safe to remove the card while the console is on?', 'Eject it from the console’s menu or switch the console off first, as RØDE advises, and never during a recording.']
		]
	},

	faders: {
		slug: 'rodecaster-one-fader-per-app',
		title: 'Put each app on its own RØDECaster fader',
		seoTitle: 'Put each app on its own RØDECaster fader',
		description: 'Send the game, music and chat of a Linux computer to separate faders of a RODECaster Pro 2 with PipeWire, and turn one down without touching the others.',
		summary: 'Game, music and chat on separate faders, with PipeWire and without any driver.',
		lead: `Turning the game down without turning your friends down needs each application on its own channel. On Windows and macOS RØDE’s driver provides that. On Linux the ${COMPATIBLE} already offers the channels as plain USB outputs, and PipeWire can send each application to one of them.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'setup',
				title: 'Set the console',
				blocks: [
					{ p: `Switch multitrack on and choose the expanded USB 1 input in the console’s USB settings. The console then comes back on the USB bus as \`19f7:0094\`. This is the only mode we have recorded; the others are [listed here](guide:linux#usb-modes). Check it:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'The playback side should list six outputs: RODECaster Pro II System, Chat, Game, Music, Virtual A and Virtual B. On the console each one arrives as its own channel in the mixer, so give each a fader there.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Move an application by hand',
				blocks: [
					{ p: 'Start the application and play something. Then either:' },
					{
						ul: [
							'open `pavucontrol`, go to the Playback tab and choose the output of each application in its drop-down list, or',
							'in a terminal, find the stream and the output, then move one to the other:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'This works on PipeWire through its PulseAudio layer. The move lasts until the application restarts.' },
					{
						ul: [
							'**Calls.** Use the Chat pair in both directions: RODECaster Pro II Chat as the output and RODECaster Pro II Microphone as the input of the call application. The console leaves the caller out of what they hear. We have not tried a real call on Linux yet.',
							'**An application that has chosen its own device** (some call and game applications do) cannot be moved from outside: change the device in its own settings.',
							'**Loops.** Do not send what the console records back into the console’s own outputs: you would hear yourself.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `With ${NAME}`,
				blocks: [
					{ p: 'The Computer page shows one column for each output of the console, in the colours of its faders, and each running application as a card with its name, its volume and its mute. Drag a card to another column, or use its menu. “Always here” remembers the choice, so the application comes back to the same fader after a restart. An application that pins its own device is explained on its card, with the setting to change.' },
					{ note: `State of the work: the page is written. Moving a real stream on a real ${COMPATIBLE} is still to be checked, and nothing moves until you ask.` }
				]
			}
		],
		questions: [
			['Can I put Discord, a game and Spotify on separate faders on Linux?', 'Yes, with the console in its expanded multitrack mode: its outputs Chat, Game and Music are ordinary PipeWire outputs, and each application can be sent to one of them.'],
			['Do I need RØDE’s virtual devices driver on Linux?', 'No. The driver is for Windows and macOS. On Linux the channels show up by themselves.'],
			['Why does an application go back to the main output after a restart?', 'A move made in pavucontrol or with pactl is not kept. OpenStentor’s “Always here” remembers it.'],
			['Which output do I use for calls?', 'The Chat pair, as the output and the input of the call application. The console takes the caller out of their own return.']
		]
	}
};
