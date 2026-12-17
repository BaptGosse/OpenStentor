import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Short pages that answer one question each about the ${COMPATIBLE} on a computer. They are useful whether or not you install ${NAME}.`,
	home: 'Home',
	onThisPage: 'On this page',
	questions: 'Questions',
	related: 'Keep reading',
	checkedOn: 'Last checked: {date}.',
	independence: `${NAME} is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner, named here only to say what the software works with.`,
	more: 'Everything else',
	moreText: 'Installing and automating are in the help pages. Each feature and its state are in the list of features.',
	status: `${NAME} is in development. Its functions are being checked on a real ${COMPATIBLE}: each page says where it stands.`,
	back: 'All guides'
};

export const LIBRARY: Library = {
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
								['Record each fader on its own track (multitrack)', 'Works: [see the channels](#multitrack), then [record them in OBS](guide:obs)'],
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
					{ p: `${NAME} reads the console live and sets it from the computer: voices, faders, mixes, pads, recordings and shows. It runs on Linux first, with Windows and macOS builds that nobody has tried with a console yet. It is MPL-2.0 software and costs nothing. [Download it](downloads) or read [what it does](features).` }
				]
			}
		],
		questions: [
			[`Is there an official RØDE app for the ${COMPATIBLE} on Linux?`, 'No. The RØDECaster App is available for Windows and macOS, and RØDE says its software is not officially supported on Linux. The console itself is seen as a USB audio device.'],
			['Does the RODECaster Pro 2 work with PipeWire?', 'Yes for sound. On a console on firmware 1.7.7 in the multitrack and expanded mode, PipeWire lists six stereo outputs and ten stereo inputs. Other modes have not been recorded by us yet.'],
			['My RODECaster Pro 2 does not show up on Linux. What should I check?', 'Use a data cable on the USB 1 port, run `lsusb -d 19f7:` to see whether the system sees it at all, then look at `wpctl status`. Update PipeWire and the system’s audio profiles, and try the Pro Audio profile of the card. The USB 2 port is a separate, second sound card. The checks, one by one, are in [the missing or silent console](guide:detect).'],
			['Why do the faders of my console freeze?', 'A program that talked to the console’s control interface stopped reading it, and the console waits for ever. Keep something reading it: the kernel parameter on this page does so. Restart the console to get out of it.'],
			['Can I record every fader on its own track on Linux?', 'Yes. With multitrack on, each fader is its own input device in PipeWire, so OBS, Ardour, Reaper or Audacity can record them separately. The inputs are listed in [the OBS guide](guide:obs), which says what we have not tried.'],
			['I have just plugged in the console. Where do I start?', 'Connect it to the USB 1 port and open OpenStentor. At the very first start, once a console answers, the setup guide opens by itself, in six steps that you can each skip: language and theme, the console and its firmware, the microphones, the headphones, the arrangement of the faders, and what was set. It opens again from Settings and About. Nothing is created, erased or reset on the console. This is written and has not been tried on a real console yet.']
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
		modified: '2026-12-17',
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
							'Press “Add a sound” and pick your file.'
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
			['Why does the audio stop while I load a pad?', 'The console pauses its audio and controls in transfer mode, which is how it lends its storage to the computer. It comes back as soon as the transfer ends.'],
			['Can a pad play a sound that is on the computer?', 'Yes, with OpenStentor: the editor of a trigger pad has “On this computer”, which plays a sound, presses a shortcut or runs a command when the pad is pressed. OpenStentor has to be running. This is written and has not been tried on a real console yet.'],
			['How do I play a sound that is not on the console?', 'In OpenStentor, the Pads page has a second side, “On this computer”: tiles that each play a sound of your library, as many as you want. A tile plays from a click, a MIDI trigger pad of the console, a keyboard shortcut or the command line, on the usual output or on a channel of the console so that it reaches the stream. Nothing is written to the console. This is written and has not been tried on a real console yet.']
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
		modified: '2026-12-17',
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
			['Which output do I use for calls?', 'The Chat pair, as the output and the input of the call application. The console takes the caller out of their own return.'],
			['Can I give a channel a name of my own?', 'On the console, a channel carries the name of its source. OpenStentor lets you type a name on the Channels page: it shows wherever the channel is named, stays on the computer and is never written to the console.'],
			['How do I put a microphone on another fader?', 'In OpenStentor, press “Arrange the channels” at the top of the Channels page, then drag the source onto the fader you want, or press one and then press where it goes. Nothing is written while you arrange. Before anything is applied, the page asks when a source would be heard at once, and says so for a microphone that could feed back. This is written and has not been tried on a real console yet.']
		]
	},

	detect: {
		slug: 'rodecaster-not-detected-linux',
		title: `Fix a missing or silent RØDECaster on Linux`,
		seoTitle: `Fix a missing or silent RØDECaster on Linux`,
		description: 'RODECaster Pro 2 not detected, or silent, on Linux: what to check with lsusb and wpctl, the profile and output to pick, and what we have not tried.',
		summary: 'Five checks, from the USB port to the channels of the mixer, and what we have not tried yet.',
		lead: `Two problems share this page: the computer does not see the console at all, or it sees it and no sound goes in or out. The checks run from the cable to the mixer. They rest on one console, a ${COMPATIBLE} on firmware 1.7.7, and on a recording of its PipeWire graph. Each check says what we have seen and what we have not tried.`,
		credit: `Written by Baptiste Gosselin, checked on 16 December 2026 on a ${COMPATIBLE} with firmware 1.7.7. The PipeWire graph used here was recorded with PipeWire 1.6.12. The distribution and the kernel of that machine were not recorded, so this page names none.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'The checks, in order',
				blocks: [
					{
						table: {
							head: ['Check', 'How', 'If it fails'],
							rows: [
								['The computer sees the console on the USB bus', '`lsusb -d 19f7:`', '[The USB bus](#usb)'],
								['The sound system sees the card', '`wpctl status`', '[The card](#card)'],
								['The card is on a profile that shows the channels', 'Sound settings, or `pavucontrol`', '[The profile](#profile)'],
								['The application plays to the console', '`wpctl status`, `pavucontrol`', '[The output](#output)'],
								['The console lets the sound through', 'The screen of the console', '[The console](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. Does the computer see the console?',
				blocks: [
					{ p: 'Plug the console into its USB 1 port, wait a few seconds, then run:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'The vendor id is always `19f7`. The product id depends on the USB settings of the console. These are the ids you can find:' },
					{
						table: {
							head: ['Id', 'What it is'],
							rows: [
								['`19f7:0037`', 'Multitrack off, standard USB 1 input'],
								['`19f7:0092`', 'Multitrack on (pre- or post-fader), standard USB 1 input'],
								['`19f7:0078`', 'Multitrack off, expanded USB 1 input'],
								['`19f7:0094`', 'Multitrack on (pre- or post-fader), expanded USB 1 input'],
								['`19f7:0026`', 'The USB 2 port: a second sound card that takes no commands'],
								['`19f7:0030`', 'The console is updating its firmware: leave it alone']
							]
						}
					},
					{ p: 'Changing the USB settings makes the console leave the bus and come back with another id, so wait before you read it. Any of the first four ids means that the computer sees the console: the cable and the port are not the problem. `19f7:0026` means that the cable is in the USB 2 port. According to RØDE, only USB 1 offers multitrack and the data transfer of the card, and USB 2 is a second two-in, two-out sound card ([RØDE: USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'If `lsusb` lists nothing, the computer does not see the console, whatever the sound system does: look at the cable, the port and the computer. We have not tried faulty cables or hubs, so we say no more.' }
				]
			},
			{
				id: 'card',
				title: '2. Does the sound system see the card?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'On the console we recorded, the card is called “RODECaster Pro II”, uses the driver `snd_usb_audio` and carries the id of its USB mode in its components (`USB19f7:0094`).' },
					{ p: 'If `lsusb` lists the console and `wpctl status` does not list the card, we have no recording that explains it and we will not guess. We have tried one setup only: PipeWire 1.6.12. We have not tried PulseAudio alone, an older PipeWire or another distribution. When you ask for help, give the output of `lsusb -d 19f7:` and of `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. Is the card on a profile that shows the channels?',
				blocks: [
					{ p: 'The card we recorded offers three profiles:' },
					{
						ul: [
							'`off`: the card exists and nothing plays or records.',
							'`HiFi`, named “RODECaster Pro II”: PipeWire lists 6 outputs and 11 inputs for the console, named after its channels. The names come from the use-case file of the card in the system’s ALSA configuration.',
							'`pro-audio`, named “Pro Audio”: 2 outputs and 2 inputs. We did not record their ports.'
						]
					},
					{ p: 'Pick the profile in the Sound settings of your desktop, or in the Configuration tab of `pavucontrol`. From a terminal, `pactl set-card-profile` does the same: the name of the card looks like `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, where SERIAL is the serial number of your console. We have not tried it on a card left on `off`.' },
					{ p: 'If you only see a stereo “Analog” or “Digital” device, your system may not know the console’s profile yet: update the system first. We have not seen that case ourselves.' }
				]
			},
			{
				id: 'output',
				title: '4. Does the application play to the console?',
				blocks: [
					{ p: 'In the `HiFi` profile and the multitrack mode with the expanded input (`19f7:0094`), these outputs exist in PipeWire:' },
					{
						table: {
							head: ['Output', 'What RØDE calls it'],
							rows: [
								['`RODECaster Pro II System`', 'The USB 1 channel ([RØDE: virtual devices](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): “System”)'],
								['`RODECaster Pro II Chat`', 'The USB 1 Chat channel'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'The virtual devices Game, Music, A and B, which a channel can take as its input']
							]
						}
					},
					{ p: 'If the default output of your system is the sound card of the computer or a headset, nothing reaches the console. Choose “RODECaster Pro II System” as the output, in the Sound settings or in the Output Devices tab of `pavucontrol`, or from a terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'where ID is the number that `wpctl status` shows in front of the output. We have not played sound into each of the six outputs: the names above are recorded, not their effect.' }
				]
			},
			{
				id: 'console',
				title: '5. Does the console let the sound through?',
				blocks: [
					{ p: 'Sound that leaves the computer arrives on a channel of the mixer of the console. According to RØDE, a Pro II assigns channel 7 to USB 1, channel 8 to USB 1 Chat and channel 9 to USB 2 by default. Check on the screen of the console that the channel exists with the USB input, that it is not muted, and that the output you listen to (headphones, monitor) receives it.' },
					{ p: 'An output can carry the Main Mix, a Mix-Minus or a Custom mix. Mix-minus is on by default for USB Chat, USB 2 and CallMe: the source it concerns is left out of what is sent back to it. That is the point of a call, and a reason why a channel can seem silent.' },
					{ p: 'This part depends on the console more than on Linux. It is the same on any computer, and it is what RØDE’s guides explain ([channels and outputs](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Another problem: the console stopped answering',
				blocks: [
					{ p: 'If the console worked, then its faders and buttons stopped answering after a program had talked to it, that is the freeze. It has its own cause and cure: [the freeze, and how to avoid it](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Where this comes from',
				blocks: [
					{
						ul: [
							'The USB ids: the protocol notes of the project (`docs/protocol/values.md`, “Models and USB ids”).',
							'The names, the profiles and the channels: an anonymised recording of the PipeWire graph of a Pro II (`pw-dump`), kept as a test file of the project (`crates/computer/tests/fixtures/dynamic.json`).',
							'The defaults of the console: RØDE’s user guides, as read by the project in December 2026 ([channels and outputs](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtual devices](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDE’s help article on Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), which says that recognition and operation are not guaranteed.'
						]
					}
				]
			}
		],
		questions: [
			['My RODECaster Pro 2 does not show up on Linux. Where do I start?', 'Run `lsusb -d 19f7:`. If it lists the console, the computer sees it and the problem is in the sound system or on the console. If it lists nothing, look at the cable, the port and the computer first.'],
			['`lsusb` shows 19f7:0026. Why does nothing work as expected?', 'That is the USB 2 port, a second plain sound card. Use the USB 1 port for multitrack and for the data of the console.'],
			['The console is listed but I hear nothing. What now?', 'Choose “RODECaster Pro II System” as the output of your system, then check on the console that the USB 1 channel is assigned, not muted and sent to the output you listen to.'],
			['Which setups have you tried?', 'One only: PipeWire 1.6.12 with a console on firmware 1.7.7. We have not tried PulseAudio alone, an older PipeWire, another distribution, nor the three other USB modes.'],
			['Is this the same problem as the freeze?', 'No. The freeze is a console that stops answering after a program talked to it. Here the computer does not see the console or no sound goes through.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Record each fader on its own track in OBS',
		seoTitle: 'Record each fader on its own track in OBS',
		description: 'Record each fader of a RODECaster Pro 2 on its own track in OBS on Linux with PipeWire: the ten inputs the console shows, and what we have not tried.',
		summary: 'The ten stereo inputs of the console in PipeWire, which pair of channels is which, and the OBS side that we have not tried yet.',
		lead: `On Windows and macOS, RØDE’s driver gives OBS each fader of the ${COMPATIBLE} as its own input. On Linux no driver is needed: PipeWire already lists each fader as a stereo input. This page says which ones, how they are named and which pair of USB channels each one uses, as recorded on one console. We have not run OBS against them yet, and the OBS part says so.`,
		credit: `Written by Baptiste Gosselin, checked on 16 December 2026 on a ${COMPATIBLE} with firmware 1.7.7. The PipeWire graph used here was recorded with PipeWire 1.6.12. The distribution and the kernel of that machine were not recorded, so this page names none.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Put the console in multitrack mode',
				blocks: [
					{ p: 'Switch multitrack on and choose the expanded USB 1 input in the USB settings of the console (Outputs, Multitrack, USB, according to RØDE’s guide). The console comes back on the USB bus with another id. Check it:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'You want `19f7:0094`: multitrack on, pre- or post-fader, with the expanded input. This is the mode of our recording. We have not compared what pre-fader and post-fader record. The three other modes (`0037`, `0092`, `0078`) are not recorded on our side: their devices may be named differently.' },
					{ p: 'RØDE documents a 16-channel multitrack stream for its drivers on Windows and macOS: the mix, the four XLR or TRS inputs, Bluetooth, the pads, then USB Main, USB Chat and USB Secondary. Since firmware 1.7.3, RØDE’s release notes say that the multitrack follows the layout of the mixer. What PipeWire shows below is what we recorded on firmware 1.7.7. It is not the 16-channel layout.' }
				]
			},
			{
				id: 'inputs',
				title: '2. The ten inputs',
				blocks: [
					{ p: 'In the `HiFi` profile of the card, PipeWire lists these stereo inputs for the console. The USB channels are counted from 1; ALSA calls them AUX0 to AUX19.' },
					{
						table: {
							head: ['Input', 'USB channels', 'End of the name of the node'],
							rows: [
								['`RODECaster Pro II Main`', '1 and 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 and 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 and 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 and 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 and 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 and 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 and 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 and 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 and 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 and 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Another input, “RODECaster Pro II Microphone” (`HiFi__Mic__source`), belongs to the second audio interface of USB 1 and carries the calls, with the output “RODECaster Pro II Chat”. The full name of a node begins with `alsa_input.usb-R__DE_RODECaster_Pro_II_` and the serial number of your console, and the name that applications show is the one in the first column. To list them:' },
					{ code: 'wpctl status' },
					{ p: 'The names and the pairs are recorded. We have not checked, with a signal on each fader in turn, that each pair carries the channel of the fader of the same name. The names come from the configuration of the card.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS: a plan, not yet tried',
				blocks: [
					{ note: 'We have not run OBS against this console on Linux, with its native build or with Flatpak. Everything above is recorded, the plan below is not tested.' },
					{
						ol: [
							'In OBS, add one audio capture source for each fader you want, taking its input from PipeWire, and choose the input by its name: “RODECaster Pro II Fader 1”, and so on.',
							'In the audio settings of OBS, give each source its own track, and record all of those tracks. OBS’s own documentation explains how.',
							'Set OBS to 48 kHz, the rate that RØDE’s data sheet gives for the console (24 bits).',
							'Record a few seconds with a signal on one fader at a time, and check that each track carries only that fader.'
						]
					},
					{ p: 'RØDE’s own page about OBS and multitrack is written for the Duo with its driver on Windows and macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'What we have not tried',
				blocks: [
					{
						ul: [
							'OBS itself, native or in Flatpak, and any other recorder (Ardour, Audacity, Reaper).',
							'The three other USB modes, and the difference between pre-fader and post-fader.',
							'A signal on each pair of channels, one fader after the other.',
							'Another PipeWire than 1.6.12, PulseAudio alone, and any other distribution.'
						]
					},
					{ p: 'Recording sound does not cause the freeze of the console, in our tests. Programs that talk to its control interface do: [see how to avoid it](guide:linux#freeze). If the inputs above do not show up, start with [the missing or silent console](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Where this comes from',
				blocks: [
					{
						ul: [
							'The names, the profile and the pairs of channels: an anonymised recording of the PipeWire graph of a Pro II (`pw-dump`), kept as a test file of the project (`crates/computer/tests/fixtures/dynamic.json`). It was recorded in the mode `19f7:0094` with PipeWire 1.6.12.',
							'The USB ids and the multitrack modes: the protocol notes of the project (`docs/protocol/values.md`).',
							'RØDE: the [user guide for USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), the [firmware release notes](https://update.rode.com/notes/rcp2/) and the data sheet of the console.'
						]
					}
				]
			}
		],
		questions: [
			['Can I record every fader of a RODECaster Pro 2 on its own track in OBS on Linux?', 'PipeWire lists each fader as its own stereo input, so OBS has what it needs to take them one by one. We have recorded those inputs on a console. We have not run OBS against them yet.'],
			['Do I need RØDE’s virtual devices driver on Linux?', 'No. The driver is for Windows and macOS. On Linux the inputs are ordinary USB channels that PipeWire lists by themselves.'],
			['Why do I not see ten inputs?', 'Check that `lsusb -d 19f7:` shows `19f7:0094`, which is multitrack on with the expanded input, and that the card is on its `HiFi` profile: [the checks](guide:detect). The other modes are not recorded on our side.'],
			['Which input is the whole mix?', '“RODECaster Pro II Main”, the Main output of the console, on USB channels 1 and 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides: the RØDECaster Pro II on your computer' };
