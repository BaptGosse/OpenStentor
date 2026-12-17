import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Short answers to the questions people have when they connect a ${COMPATIBLE} to a computer, mostly on Linux. They help even without ${NAME}.`,
	home: 'Home',
	onThisPage: 'On this page',
	questions: 'Questions',
	related: 'Other guides',
	checkedOn: 'Last checked: {date}.',
	independence: `${NAME} is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner, named here only to say what the software works with.`,
	more: 'Everything else',
	moreText: 'To install OpenStentor, automate it or see what already works:',
	status: `${NAME} is in development. Its features are being checked one after the other on a real ${COMPATIBLE}, and each page says what is still to be tried.`,
	back: 'All guides'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Use the ${COMPATIBLE} on Linux`,
		seoTitle: `Use the ${COMPATIBLE} on Linux`,
		description: `The RODECaster Pro 2 works on Linux as a USB sound card, with no driver. The USB modes, multitrack in PipeWire and the setting that prevents freezes.`,
		summary: 'What works with nothing to install, the USB modes, multitrack in PipeWire, and how to keep the console from freezing.',
		lead: `Sound and the microSD card work with nothing to install: the computer sees a USB sound card and an exFAT disk, both ordinary. The RØDECaster App, however, only exists for Windows and macOS, and RØDE says it does not officially support Linux. What follows was recorded on a console with firmware 1.7.7, using PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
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
								['Faders, mixes, effects, pads and recording to the card', 'Work on the console, with or without a computer'],
								['Copy recordings to the computer', 'Works: [three ways](guide:recordings)'],
								['Put sounds on the pads', 'RØDE’s app does it on Windows and macOS. On Linux: [how](guide:pads)'],
								['Send each application to its own fader', `Works through PipeWire: [how](guide:faders)`],
								['Change settings from the computer', `No RØDE app for Linux. ${NAME} covers part of it: [the list](features)`],
								['Keep the console from freezing', 'With the guard in the OpenStentor packages or a kernel setting: [see below](#freeze)']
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
							'**Everything you do on the console.** The faders, mutes, mixes, effects, SMART pads and recording to the card do not need a computer.',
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
							'**Virtual devices.** On Windows and macOS, RØDE’s driver adds Game, Music, A and B as separate outputs. On Linux there is no need for a driver, because these outputs are plain USB channels: [see how to use them](guide:faders).',
							`**Firmware updates.** They go through RØDE’s app. ${NAME} does not update the firmware.`
						]
					},
					{ p: `${NAME} is a free, open-source application that lets you do part of this on Linux. The [list of features](features) shows what works, what has only been tried with a simulated console and what is still done on the console.` }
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
								['Multitrack off, standard USB 1 input', '`19f7:0037`', 'Stereo mix. Not recorded yet.'],
								['Multitrack on (pre- or post-fader), standard USB 1 input', '`19f7:0092`', 'Multitrack capture. Not recorded yet.'],
								['Multitrack off, expanded USB 1 input', '`19f7:0078`', 'Not recorded yet.'],
								['Multitrack on, expanded USB 1 input', '`19f7:0094`', 'Recorded on a real console: [the channels](#multitrack).'],
								['USB 2 port', '`19f7:0026`', 'A second sound card. It takes no commands.'],
								['Firmware update', '`19f7:0030`', 'The console is updating: leave it alone.']
							]
						}
					},
					{ p: 'Multitrack is switched on in the console’s settings, under Outputs, Multitrack, USB, according to RØDE’s guide. When you change the mode, the console leaves the USB bus for a few seconds, then comes back with another id.' }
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
				title: 'Keep the console from freezing',
				blocks: [
					{ p: `During the tests, playing sound and reading the card never froze the console. The problem comes from the programs that control it from the computer, ${NAME} included. Once such a program has opened a session, the console reports every change to it, a moved fader for example, and waits for the computer to read it. If the program closes or crashes, nothing reads any more and the console waits forever. The faders and buttons stop answering, and you have to restart it.` },
					{ p: 'To prevent this, something has to keep reading. The Linux kernel can do it with a parameter, `HID_QUIRK_ALWAYS_POLL`. This is the line for a Pro II, with the four USB modes of the table above:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora and others with grubby: `sudo grubby --update-kernel=ALL --args="…"` with the parameter above.',
							'GRUB elsewhere: add it to `GRUB_CMDLINE_LINUX` in `/etc/default/grub`, then run `update-grub` or `grub2-mkconfig`.',
							'systemd-boot: add it to `/etc/kernel/cmdline`, then reinstall the kernel entries.'
						]
					},
					{ p: 'Then restart the computer, because the kernel only reads this parameter when it starts. It accepts four entries in all, for every device together, so do not copy a longer list. If you already have a `usbhid.quirks`, merge the two, or the second one will replace the first.' },
					{ note: `The rpm, deb and Arch packages of ${NAME} install a small service, the guard, which does this job without a kernel parameter or a restart. It starts when you plug the console in, reads what it sends and throws it away. It is still under test. If neither the guard nor the parameter is active, ${NAME} refuses to open the console, and its helper \`openstentor-protect\` can set the parameter after showing you what it will change.` },
					{ p: 'If the console is already frozen, restart it. The [help page on freeze protection](docs:install#freeze-protection) has more details.' }
				]
			},
			{
				id: 'where',
				title: `What ${NAME} does`,
				blocks: [
					{ p: `${NAME} shows the console live and lets you control it from the computer: voice processing, faders, mixes, pads, recordings and shows. It is free, under the MPL 2.0 licence, and made for Linux first. The Windows and macOS versions have not been tried with a console yet. You can [download it](downloads) or read [the list of its features](features).` }
				]
			}
		],
		questions: [
			[`Is there an official RØDE app for the ${COMPATIBLE} on Linux?`, 'No. The RØDECaster App is available for Windows and macOS, and RØDE says its software is not officially supported on Linux. The console itself is seen as a USB audio device.'],
			['Does the RODECaster Pro 2 work with PipeWire?', 'Yes for sound. On a console on firmware 1.7.7 in the multitrack and expanded mode, PipeWire lists six stereo outputs and ten stereo inputs. The other modes have not been recorded yet.'],
			['My RODECaster Pro 2 does not show up on Linux. What should I check?', 'Connect a data cable to the USB 1 port, then run `lsusb -d 19f7:` to find out whether the system sees it. After that, look at `wpctl status`, update PipeWire and the audio profiles, and try the Pro Audio profile of the card. The USB 2 port is a second, separate sound card. The guide about [the missing or silent console](guide:detect) goes through each step.'],
			['Why do the faders of my console freeze?', 'A program was controlling the console, then stopped reading what it sends, and the console is still waiting to be read. Restart it to get it going again. The guard in the OpenStentor packages or the kernel parameter on this page keeps it from happening again.'],
			['Can I record every fader on its own track on Linux?', 'Yes. With multitrack on, each fader is its own input in PipeWire, and OBS, Ardour, Reaper or Audacity should be able to record them separately. [The OBS guide](guide:obs) lists the inputs and says what has not been tried yet.'],
			['I have just plugged in the console. Where do I start?', 'Connect it to the USB 1 port and open OpenStentor. The first time, once a console answers, the setup guide opens by itself. It has six steps and you can skip any of them: language and theme, the console and its firmware, the microphones, the headphones, the arrangement of the faders, and what was set. You can open it again from Settings and About. Nothing is created, erased or reset on the console. This has not been tried on a real console yet.']
		]
	},

	pads: {
		slug: 'rodecaster-pad-sounds-from-computer',
		title: `Load sounds onto the ${COMPATIBLE} pads`,
		seoTitle: `Load sounds onto the ${COMPATIBLE} pads`,
		description: `Load WAV or MP3 files onto the pads of a RODECaster Pro 2 from a computer: what the console accepts, and how to do it on Linux, without RØDE’s app.`,
		summary: 'The files the pads accept and the ways to load them, including from Linux.',
		lead: `The pads of the ${COMPATIBLE} play WAV or MP3 files. On Windows and macOS, you load them by dragging them into RØDE’s app. On Linux, ${NAME} can do it. You can also record a sound into a pad on the console, without a computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'What the console accepts',
				blocks: [
					{
						ul: [
							'WAV or MP3 files, according to RØDE’s guide. The console deletes the files it cannot read.',
							'Eight pads a bank and eight banks: 64 sounds, kept in 4 GB of internal storage.',
							'Loading a sound on a pad replaces the sound that was there.'
						]
					},
					{ p: `The console plays 48 kHz, 24-bit stereo WAV. ${NAME} converts other files by itself. To do it yourself with ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'The ways to load a pad',
				blocks: [
					{
						ul: [
							'**On the console.** Record a source of the mixer into a pad, without a computer. See RØDE’s [guide to the SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**With RØDE’s app,** on Windows or macOS: connect the console to USB 1 and drag a file onto the pad.',
							`**With ${NAME},** on Linux: choose the file on the Pads page.`
						]
					},
					{ p: 'In transfer mode the console lends its pad storage as a USB disk, so a file manager could copy sounds to it. It is better to avoid this, because RØDE does not publish how that storage is organised.' }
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
					{ p: 'The application does the rest. It puts the console in transfer mode, waits for its storage to appear as a USB drive (it mounts it with `udisksctl` if your desktop did not), copies the file into the pad’s folder, unmounts the drive and takes the console out of transfer mode.' },
					{ p: 'It needs `ffmpeg` for the conversion, `udisks2` for the mounting and `zenity` or `kdialog` for the file dialog. The RPM and deb packages install them. Without a dialog tool, the page shows a field for the path instead.' },
					{ note: 'During the transfer the console has no sound and its controls do not answer, so do not do it on air. It leaves transfer mode at the end, even after an error, if you cancel or if you close the application. If it ever stays there, unplug the USB cable and plug it in again.' },
					{ p: `Sending a sound to a pad has been tried on a real ${COMPATIBLE}, and it works. Other pad settings have only been tried with the simulated console so far: see the [list of features](features) and the [test results](tests).` }
				]
			}
		],
		questions: [
			['Which files can I put on the pads?', 'WAV and MP3. Other formats have to be converted first, which the application does with ffmpeg.'],
			['How many sounds can the RODECaster Pro 2 hold?', 'Sixty-four, one per pad: eight pads in each of eight banks. The internal storage is 4 GB.'],
			['Can I load pads without RØDE’s app?', 'Yes. You can record into the pad on the console, or use an application that handles its transfer mode, like OpenStentor on Linux.'],
			['Why does the audio stop while I load a pad?', 'To lend its storage to the computer, the console goes into transfer mode, and it then cuts its audio and controls. Everything comes back at the end of the transfer.'],
			['Can a pad play a sound that is on the computer?', 'Yes, with OpenStentor. In the editor of a trigger pad, “On this computer” can play a sound, send a keyboard shortcut or run a command. OpenStentor has to be open. This has not been tried on a real console yet.'],
			['How do I play a sound that is not on the console?', 'On the Pads page of OpenStentor, the second side is called “On this computer”. It holds tiles, and each tile plays one sound from your library. You can have as many as you want. A tile plays from a click, a MIDI trigger pad of the console, a keyboard shortcut or the command line. The sound goes to the usual output, or to a channel of the console so that it reaches the stream. Nothing is written to the console. This has not been tried on a real console yet.']
		]
	},

	recordings: {
		slug: 'rodecaster-recordings-to-computer',
		title: `Copy recordings from the ${COMPATIBLE}`,
		seoTitle: `Copy recordings from the ${COMPATIBLE}`,
		description: 'Three ways to copy the recordings of a RODECaster Pro 2 to a Linux computer: with a card reader, over the USB cable, or with OpenStentor.',
		summary: 'With a card reader, over the USB cable, or with OpenStentor, which checks every copied file.',
		lead: `The recordings of the ${COMPATIBLE} are on its microSD card (or on a USB drive), as WAV files at 24 bits and 48 kHz. To copy them, you can put the card in a reader, ask the console to lend it over USB, or use ${NAME}, which also checks that the copies are complete.`,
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
							'Open it in your file manager and copy the files. The card is exFAT, which Linux reads with nothing to add since kernel 5.7. With an older kernel, install `exfatprogs` or `exfat-fuse`.',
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
					{ p: 'Connect the console’s USB 1 port to the computer. The console only lends its card when an application asks for it. This is “transfer mode”, which RØDE’s app starts on Windows and macOS. The card then appears on the computer as a separate USB disk labelled `RodeCaster`, with the same exFAT format and the same folders as above.' },
					{ p: 'During that time the console behaves as if the card were out and cuts its audio, so do not do it during a show. If the cable comes out halfway, plug it in and start again.' }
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
							'The application asks the console for transfer mode, opens only its card and gives it back at the end.',
							'It writes nothing to the card and deletes nothing from it.',
							'After the copy, it compares the size and the SHA-256 of each file.',
							'If the copy is interrupted, it continues where it stopped. Recordings that are already copied are marked in the list.',
							'It can also play a copied recording and export tracks as FLAC or MP3 with ffmpeg.'
						]
					},
					{ note: `Copying with ${NAME} has only been tried with the simulated console so far, and has yet to be confirmed on a real ${COMPATIBLE}. If the console stays in transfer mode, unplug the USB cable and plug it in again.` }
				]
			}
		],
		questions: [
			['Where does the RODECaster Pro 2 store its recordings?', 'On the microSD card, or on a USB-C drive, as 24-bit 48 kHz WAV files. The console can record to both at once.'],
			['Do I need RØDE’s app to copy recordings?', 'No, you can just take the card out and put it in a reader. Over the USB cable, though, you need an application that asks the console for transfer mode.'],
			['Can Linux read the card of the console?', 'Yes. The card is exFAT, which Linux kernels from 5.7 read without extra packages.'],
			['Is it safe to remove the card while the console is on?', 'RØDE advises ejecting it from the console’s menu, or switching the console off first. Never remove it during a recording.']
		]
	},

	faders: {
		slug: 'rodecaster-one-fader-per-app',
		title: 'Put each app on its own RØDECaster fader',
		seoTitle: 'Put each app on its own RØDECaster fader',
		description: 'On Linux with PipeWire, send the game, the music and the chat to separate faders of the RODECaster Pro 2, and set the volume of each one on its own.',
		summary: 'Put the game, the music and the chat on separate faders, with PipeWire and without a driver.',
		lead: `To turn the game down without turning your friends down, each application has to arrive on its own channel. On Windows and macOS, RØDE’s driver takes care of it. On Linux you do not need one: the channels of the ${COMPATIBLE} are already there as USB outputs, and PipeWire can send an application to whichever you want.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Set the console',
				blocks: [
					{ p: `Switch multitrack on and choose the expanded USB 1 input in the console’s USB settings. The console then comes back on the USB bus as \`19f7:0094\`. This is the only mode recorded so far, the others are [listed here](guide:linux#usb-modes). To check:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'The playback side should list six outputs: RODECaster Pro II System, Chat, Game, Music, Virtual A and Virtual B. On the console, each one is a channel of the mixer, and you have to give it a fader.' }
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
					{ p: 'Both go through the PulseAudio layer of PipeWire. The change lasts until you close the application.' },
					{
						ul: [
							'**Calls.** Use the Chat pair in both directions: RODECaster Pro II Chat as the output and RODECaster Pro II Microphone as the input of the call application. The console leaves the caller out of what they hear. No real call has been tried on Linux yet.',
							'**An application that has chosen its own device** (some call and game applications do) cannot be moved from outside. You have to change the device in its settings.',
							'**Loops.** Do not send what the console records back into its own outputs, or you will hear yourself.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `With ${NAME}`,
				blocks: [
					{ p: 'The Computer page has one column for each output of the console, in the colour of its fader. Each open application has a card there, with its volume and its mute. Drag the card to another column, or use its menu. With “Always here”, the application will come back to the same fader next time. If an application insists on its own device, its card says so and tells you which setting to change.' },
					{ note: `Moving an application has not been checked with a real ${COMPATIBLE} yet. OpenStentor moves nothing until you ask it to.` }
				]
			}
		],
		questions: [
			['Can I put Discord, a game and Spotify on separate faders on Linux?', 'Yes, with the console in its expanded multitrack mode. Chat, Game and Music are then PipeWire outputs like any other, and you send each application to the one you want.'],
			['Do I need RØDE’s virtual devices driver on Linux?', 'No. That driver is for Windows and macOS. On Linux the channels show up as soon as the console is connected in the right mode.'],
			['Why does an application go back to the main output after a restart?', 'Because a move made with pavucontrol or pactl is not kept. In OpenStentor, “Always here” remembers it.'],
			['Which output do I use for calls?', 'The Chat pair, as the output and the input of the call application. The console takes the caller out of what they hear.'],
			['Can I give a channel a name of my own?', 'On the console, a channel carries the name of its source. In OpenStentor you can type another name on the Channels page. It shows everywhere in the application, but it stays on the computer and the console does not know about it.'],
			['How do I put a microphone on another fader?', 'In OpenStentor, press “Arrange the channels” at the top of the Channels page, then drag the source onto the fader you want. You can also press a source, then press where it goes. Nothing is written while you arrange. Before it applies anything, the page asks if a source would be heard at once, and it says so when a microphone could feed back. This has not been tried on a real console yet.']
		]
	},

	detect: {
		slug: 'rodecaster-not-detected-linux',
		title: `Fix a missing or silent RØDECaster on Linux`,
		seoTitle: `Fix a missing or silent RØDECaster on Linux`,
		description: 'RODECaster Pro 2 not detected or without sound on Linux: what to check with lsusb and wpctl, then which profile and which audio output to choose.',
		summary: 'Five checks to do in order, from the USB port to the mixer.',
		lead: `Either the computer does not see the console, or it sees it but no sound goes in or out. Start with the cable and work your way to the mixer. Everything below comes from a single console, a ${COMPATIBLE} on firmware 1.7.7, and from a recording of its PipeWire graph. Anything that has not been tried is marked as such.`,
		credit: `Written by Baptiste Gosselin, checked on 16 December 2026 on a ${COMPATIBLE} with firmware 1.7.7. The PipeWire graph used here was recorded with PipeWire 1.6.12. The distribution and the kernel of that machine were not noted.`,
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
					{ p: 'The vendor id is always `19f7`. The product id depends on the USB settings of the console. The possible ids are:' },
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
					{ p: 'If you have just changed the USB settings, wait a moment: the console leaves the bus and comes back with another id. With any of the first four ids, the computer sees the console, and the cable and the port are fine. `19f7:0026` means that the cable is in the USB 2 port. According to RØDE, only USB 1 offers multitrack and the data transfer of the card, and USB 2 is a second two-in, two-out sound card ([RØDE: USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'If `lsusb` lists nothing, the computer does not see the console and the sound system cannot help. Try another cable, another port or another computer. Faulty cables and USB hubs have not been tried.' }
				]
			},
			{
				id: 'card',
				title: '2. Does the sound system see the card?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'On the console used here, the card is called “RODECaster Pro II”, uses the driver `snd_usb_audio` and carries the id of its USB mode in its components (`USB19f7:0094`).' },
					{ p: 'If `lsusb` lists the console but `wpctl status` does not list the card, the cause is not known for now. Only PipeWire 1.6.12 has been tried, on one machine, and not PulseAudio alone, an older PipeWire or another distribution. If you ask for help, give what `lsusb -d 19f7:` and `wpctl status` print.' }
				]
			},
			{
				id: 'profile',
				title: '3. Is the card on a profile that shows the channels?',
				blocks: [
					{ p: 'The card has three profiles:' },
					{
						ul: [
							'`off`: the card exists and nothing plays or records.',
							'`HiFi`, named “RODECaster Pro II”: PipeWire lists 6 outputs and 11 inputs for the console, named after its channels. The names come from the use-case file of the card in the system’s ALSA configuration.',
							'`pro-audio`, named “Pro Audio”: 2 outputs and 2 inputs. Their ports were not recorded.'
						]
					},
					{ p: 'Pick the profile in the Sound settings of your desktop, or in the Configuration tab of `pavucontrol`. From a terminal, `pactl set-card-profile` does the same: the name of the card looks like `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, where SERIAL is the serial number of your console. This command has not been tried on a card left on `off`.' },
					{ p: 'If you only see a stereo “Analog” or “Digital” device, your system may not know the console’s profile yet. Update it first. This did not happen during the tests.' }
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
					{ p: 'where ID is the number that `wpctl status` shows in front of the output. The names in the table come from the recording, but nobody has played sound into each of the six outputs yet.' }
				]
			},
			{
				id: 'console',
				title: '5. Does the console let the sound through?',
				blocks: [
					{ p: 'Sound that leaves the computer arrives on a channel of the mixer of the console. According to RØDE, a Pro II assigns channel 7 to USB 1, channel 8 to USB 1 Chat and channel 9 to USB 2 by default. Check on the screen of the console that the channel exists with the USB input, that it is not muted, and that the output you listen to (headphones, monitor) receives it.' },
					{ p: 'An output can carry the Main Mix, a Mix-Minus or a Custom mix. Mix-minus is on by default for USB Chat, USB 2 and CallMe: the source is left out of what is sent back to it, so that the person you call does not hear themselves. A channel can therefore seem silent when nothing is wrong.' },
					{ p: 'This step is the same on any computer, and RØDE’s guides explain it ([channels and outputs](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'If the console stopped answering',
				blocks: [
					{ p: 'If the faders and buttons stopped answering after a program had controlled the console, that is another problem: it has frozen. See [how to keep the console from freezing](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Sources',
				blocks: [
					{
						ul: [
							'The USB ids: the protocol notes of the project (`docs/protocol/values.md`, “Models and USB ids”).',
							'The names, the profiles and the channels: an anonymised recording of the PipeWire graph of a Pro II (`pw-dump`), kept with the test files of the project (`crates/computer/tests/fixtures/dynamic.json`).',
							'The defaults of the console: RØDE’s user guides, as read by the project in December 2026 ([channels and outputs](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtual devices](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDE’s help article on Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), which says that recognition and operation are not guaranteed.'
						]
					}
				]
			}
		],
		questions: [
			['My RODECaster Pro 2 does not show up on Linux. Where do I start?', 'Run `lsusb -d 19f7:`. If it lists the console, the computer sees it and the problem is in the sound system or on the console. If it lists nothing, look at the cable, the port and the computer first.'],
			['`lsusb` shows 19f7:0026. Why does nothing work as expected?', 'The cable is in the USB 2 port, which is only a second sound card. Move it to the USB 1 port to get multitrack and the data of the console.'],
			['The console is listed but I hear nothing. What now?', 'Choose “RODECaster Pro II System” as the output of your system, then check on the console that the USB 1 channel is assigned, not muted and sent to the output you listen to.'],
			['Which setups have been tried?', 'Only one: PipeWire 1.6.12 with a console on firmware 1.7.7. PulseAudio alone, an older PipeWire, other distributions and the three other USB modes are still to be tried.'],
			['Is this the same as a frozen console?', 'No. A frozen console no longer answers its own buttons, after a program has controlled it. Here the buttons work, but the computer does not see the console or no sound goes through.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Record each fader on its own track in OBS',
		seoTitle: 'Record each fader on its own track in OBS',
		description: 'Record each fader of a RODECaster Pro 2 on its own track in OBS on Linux with PipeWire: the USB mode to choose and the ten inputs of the console.',
		summary: 'The ten stereo inputs of the console in PipeWire, and how to take them into OBS. The OBS part has not been tried yet.',
		lead: `On Windows and macOS, RØDE’s driver gives OBS each fader of the ${COMPATIBLE} as its own input. On Linux, PipeWire does it without a driver: each fader is a stereo input. The names and the USB channels given here were recorded on a real console, but OBS has not been tried with them yet.`,
		credit: `Written by Baptiste Gosselin, checked on 16 December 2026 on a ${COMPATIBLE} with firmware 1.7.7. The PipeWire graph used here was recorded with PipeWire 1.6.12. The distribution and the kernel of that machine were not noted.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Put the console in multitrack mode',
				blocks: [
					{ p: 'Switch multitrack on and choose the expanded USB 1 input in the USB settings of the console (Outputs, Multitrack, USB, according to RØDE’s guide). The console comes back on the USB bus with another id. Check it:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'You should see `19f7:0094`, which is multitrack on, pre- or post-fader, with the expanded input. The recording was made in this mode. Pre-fader and post-fader have not been compared. In the three other modes (`0037`, `0092`, `0078`), the devices may have other names.' },
					{ p: 'RØDE documents a 16-channel multitrack stream for its drivers on Windows and macOS: the mix, the four XLR or TRS inputs, Bluetooth, the pads, then USB Main, USB Chat and USB Secondary. Since firmware 1.7.3, RØDE’s release notes say that the multitrack follows the layout of the mixer. The inputs below were recorded in PipeWire on firmware 1.7.7, and their layout is different from the 16-channel one.' }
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
					{ p: 'The names come from the configuration of the card. It still has to be checked, by sending a signal to one fader after the other, that each pair really carries the fader of the same name.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS (not tried yet)',
				blocks: [
					{ note: 'OBS has not been run with this console on Linux yet, neither the native version nor the Flatpak. The steps below should work, but nobody has tested them.' },
					{
						ol: [
							'In OBS, add one audio capture source for each fader you want, taking its input from PipeWire, and choose the input by its name: “RODECaster Pro II Fader 1”, and so on.',
							'In the audio settings of OBS, give a track to each source, then choose to record all of those tracks. The documentation of OBS explains how.',
							'Set OBS to 48 kHz, the rate that RØDE’s data sheet gives for the console (24 bits).',
							'Record a few seconds with a signal on one fader at a time, and check that each track carries only that fader.'
						]
					},
					{ p: 'RØDE also has a page about OBS and multitrack, written for the Duo and its driver on Windows and macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'What has not been tried',
				blocks: [
					{
						ul: [
							'OBS itself, native or in Flatpak, and any other recorder (Ardour, Audacity, Reaper).',
							'The three other USB modes, and the difference between pre-fader and post-fader.',
							'A signal on each pair of channels, one fader after the other.',
							'Another PipeWire than 1.6.12, PulseAudio alone, and any other distribution.'
						]
					},
					{ p: 'During the tests, recording sound never froze the console. The programs that control it are the ones that can: see [how to avoid it](guide:linux#freeze). If the inputs above do not show up, read [the missing or silent console](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Sources',
				blocks: [
					{
						ul: [
							'The names, the profile and the pairs of channels: an anonymised recording of the PipeWire graph of a Pro II (`pw-dump`), kept with the test files of the project (`crates/computer/tests/fixtures/dynamic.json`). It was recorded in the mode `19f7:0094` with PipeWire 1.6.12.',
							'The USB ids and the multitrack modes: the protocol notes of the project (`docs/protocol/values.md`).',
							'RØDE: the [user guide for USB connections](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), the [firmware release notes](https://update.rode.com/notes/rcp2/) and the data sheet of the console.'
						]
					}
				]
			}
		],
		questions: [
			['Can I record every fader of a RODECaster Pro 2 on its own track in OBS on Linux?', 'It should work, because PipeWire shows each fader as its own stereo input and OBS can take them one by one. These inputs were recorded on a real console, but OBS has not been tried yet.'],
			['Do I need RØDE’s virtual devices driver on Linux?', 'No, that driver is for Windows and macOS. On Linux the inputs are ordinary USB channels, which PipeWire finds by itself.'],
			['Why do I not see ten inputs?', 'Check that `lsusb -d 19f7:` shows `19f7:0094`, which is multitrack on with the expanded input, and that the card is on its `HiFi` profile ([the checks](guide:detect)). The other modes have not been recorded.'],
			['Which input is the whole mix?', '“RODECaster Pro II Main”, the Main output of the console, on USB channels 1 and 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides for the RØDECaster Pro II on Linux' };
