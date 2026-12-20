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
		modified: '2026-12-19',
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
							'“Listen on this computer” plays the copy of a recording that is on this computer. When there is none, “Copy and listen here” copies it, then plays it when the copy ends. It can also export tracks as FLAC or MP3 with ffmpeg.',
							'While the console itself plays a recording from its card, the sound goes to the console’s own outputs, not to this computer, and the page says so: a silent computer is not a bug.'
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
		modified: '2026-12-19',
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
					{ p: 'The Computer page, Playback tab, has one band for each channel of the console, one under the other, in the colour of its fader. Each application is one line in the band it plays on, with its name, “Playing” and a lamp while it makes sound, its volume and its mute key. Playing applications come first. Drag a line to another band (an empty band says “Drag an application here”), or use its menu. With “Always here”, the application will come back to the same fader next time, and its line says “Plays on …”. If an application insists on its own device, its line says so and tells you which setting to change.' },
					{ p: 'When an application tells the system what it plays, its line shows the song or the video instead of “Playing”. This is how you recognise a web application, which carries the name of its browser. When an application makes several sounds, such as two tabs of a browser, choose “One line for each sound” in its menu: each sound then has its own channel, volume and mute key.' },
					{ note: 'OpenStentor moves nothing until you ask it to.' }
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

	virtual: {
		slug: 'clean-your-microphones-for-discord-or-obs',
		title: 'Clean your microphones for Discord or OBS',
		seoTitle: 'Clean your microphones for Discord or OBS',
		description: 'Make a virtual channel with OpenStentor 0.7.0: your RODECaster Pro 2 microphones without the fan noise, as one microphone for Discord, OBS or a call.',
		summary: 'One microphone made of the channels you choose, with a low cut, noise reduction and the other effects, that Discord, OBS or a call can pick.',
		lead: `A virtual channel is one microphone made of several channels of the ${COMPATIBLE}. You choose what goes in, what happens to it and where it comes out: your two microphones without the noise of the fan, with the pads added as they are, for Discord. Nothing is written to the console, and the channels themselves do not change. It is a tab of the Computer page, between Playback and Microphones, in ${NAME} 0.7.0.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0, from the documentation and the code of the project. The effects were tested on made sounds. A real voice in a real call, Windows, macOS and the virtual cables have not been tried yet.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Make one',
				blocks: [
					{
						ol: [
							'Open Computer, then the Virtual channels tab, and press “Make a virtual channel”.',
							'Choose a start: “My microphones, cleaned” (the channels that carry a microphone go in, the low cut and the noise reduction are on), “Microphones and pads”, “Everything” (every channel, without any effect) or “Empty”.',
							'Change its “Name” if you like. The name is what other programs will list.'
						]
					},
					{ p: 'From Channels, the key “Clean this microphone for calls…” under Voice opens the same tab for that microphone alone.' }
				]
			},
			{
				id: 'in',
				title: '2. What goes in',
				blocks: [
					{ p: 'Under “What goes in”, the keys are the channels of the console, with their colour and number: press a key to take a channel out or put it back. A fader with no source on it is not shown. Each channel that goes in has its “Level of …”, from off to +10 dB, and a key:' },
					{
						ul: [
							'“Effects”: the channel goes through the effects;',
							'“As it is”: it is added after them. This is the usual place of the pads, the music and the calls, because the noise reduction takes whatever is not a voice for noise.'
						]
					},
					{ p: 'What goes around the effects waits as long as they do, so the two stay in step.' }
				]
			},
			{
				id: 'effects',
				title: '3. What happens to it',
				blocks: [
					{ p: 'Under “What happens to it”, eight effects, each once, in an order you change with “Earlier” and “Later”. The sound goes through the lit keys, from top to bottom, then through the master of the mix and its limiter. “Settings of …” opens the settings of an effect: a few in simple mode, all of them in advanced mode.' },
					{
						table: {
							head: ['Effect', 'What it does'],
							rows: [
								['Low cut', 'Takes away the rumble.'],
								['Noise reduction', 'Takes away what is not a voice: the fan, the keyboard, the room.'],
								['Noise gate', 'Closes the sound while nobody speaks.'],
								['De-esser', 'Softens the “s” and the “sh”.'],
								['Equaliser', 'Fuller, clearer or brighter.'],
								['Compressor', 'Brings quiet and loud words closer.'],
								['Gain', 'Louder or quieter.'],
								['Limiter', 'Never over a level.']
							]
						}
					},
					{ p: 'Switching an effect on or off, moving it or changing a setting is faded, so nothing clicks. The reading beside a lit key says what the effect takes away now.' },
					{ p: 'The noise reduction is [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), the same on Linux, Windows and macOS, with nothing to install. It holds the sound back by 20 ms, and the page says so: the other effects add nothing. At 90 %, the usual strength, the noise can fall by 20 dB at most; at 100 % a voice may sound hollow.' }
				]
			},
			{
				id: 'out',
				title: '4. Where it comes out',
				blocks: [
					{ p: 'Under “Microphone for other programs”, turn the switch on, and Discord, OBS or a call can choose this channel as their microphone. “In the other program, choose this microphone:” shows its name, with “Copy the name”.' },
					{
						ul: [
							'In Discord: User Settings, Voice and Video, Input Device, then the name shown.',
							'In OBS: add an audio input capture and choose the same name.',
							'When a program already uses a microphone, it is listed under “Where it comes out”, and “Use here” gives it this channel.'
						]
					},
					{ p: 'For the radio or the network, choose the virtual channel as the “Mix” of the radio or of an output in Broadcast: a virtual channel is also a mix of the Mixes tab. “Listen here” plays it on this computer (Linux): the microphones are in it, so wear headphones.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows and macOS',
				blocks: [
					{
						ul: [
							'On Linux, the microphone is a source called “RØDECaster: name of the channel”, made while OpenStentor runs.',
							'Windows and macOS let only a driver add a microphone, and OpenStentor installs none. Install a virtual cable, [VB-CABLE](https://vb-audio.com/Cable/) on Windows or [BlackHole](https://github.com/ExistentialAudio/BlackHole) on macOS: OpenStentor finds it, a switch appears, and the page says which microphone to choose in the other program. A cable carries one channel.',
							'Without a cable, the outputs of Broadcast still send the channel, and OBS can read them. Recording the console does not change.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Other ways to make a microphone',
				blocks: [
					{ p: 'At the foot of the tab, “Other ways to make a microphone” keeps two others. “New combined source” is made by PipeWire itself: it works while OpenStentor is closed, and can use DeepFilterNet, a stronger noise reduction, but it has no levels and no other effect, and appears after PipeWire restarts. “Offer each channel to other software” gives each channel its own microphone, as it is.' }
				]
			},
			{
				id: 'checked',
				title: 'What was checked',
				blocks: [
					{
						ul: [
							'On made sounds: a hiss falls by more than 12 dB while a synthetic voice keeps its level within 3 dB, the delay is the one the page tells, the order of the effects counts, and switching, moving and setting an effect leaves no step in the sound.',
							'Not tried yet: a real voice in a real call, Windows, macOS and the virtual cables.'
						]
					}
				]
			}
		],
		questions: [
			['Does it change the console?', 'No. Nothing is written to the console, and the channels themselves do not change. The virtual channel exists only on the computer, while OpenStentor runs.'],
			['Will it work in Discord and OBS?', 'On Linux, the microphone appears in both. On Windows and macOS it needs a virtual cable. A real call with it has not been tried yet.'],
			['Why are the pads and the music “As it is”?', 'The noise reduction takes whatever is not a voice for noise, so music and sounds would be cut. Keys set to “As it is” are added after the effects.'],
			['Does the noise reduction add a delay?', 'Yes, 20 ms. The page says so, and what goes around the effects waits as long, so everything stays in step.']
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
		title: 'Run a show with OBS from the console',
		seoTitle: 'Run a show with OBS from the console',
		description: 'Switch OBS scenes from the pads of a RODECaster Pro 2, take the preview on air, light the scene on air and move an OBS volume with a fader.',
		summary: 'Scenes on the pads, studio mode with a take pad, a tally and a fader that moves an OBS volume. Then, on Linux, each fader on its own track.',
		lead: `With ${NAME} 0.7.0, the ${COMPATIBLE} works as a small video switcher for OBS. The pads are the scene buttons, one pad takes the preview on air, the pad of the scene on air lights up, and a fader can move the volume of an OBS input. ${NAME} talks to the WebSocket server built into OBS since version 28, so nothing has to be installed in OBS. RØDE’s own app does not control OBS. The last part of this page, for Linux, shows how to record each fader on its own track.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0. The requests sent to OBS were checked against the protocol of OBS 32.1.1. The control of OBS has not been run with a real console yet. The multitrack part was checked on 16 December 2026 on a ${COMPATIBLE} with firmware 1.7.7 and PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Turn on the WebSocket server in OBS',
				blocks: [
					{ p: 'You need OBS 28 or later. The server is already part of OBS, and off by default. The names of the menus below are those of OBS in English.' },
					{
						ol: [
							'In OBS, open Tools, then WebSocket Server Settings.',
							'Tick Enable WebSocket server. The port is 4455 unless you change it.',
							'If OBS runs on the computer where you use OpenStentor, a password is optional. If OBS runs on another computer, use one.',
							'The Show Connect Info button shows the address and the password, to copy.'
						]
					},
					{ p: 'The protocol is described in [the documentation of obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md).' }
				]
			},
			{
				id: 'connect',
				title: '2. Tell OpenStentor where OBS is',
				blocks: [
					{
						ol: [
							'Open the OBS page. On the Scenes and pads tab, the first line, “Control OBS”, has a switch, off by default, and a key “Connection”.',
							'Press “Connection”. In “OBS address”, type the address as `host:port`, for example `192.168.1.20:4455`. Left empty, it means this computer, port 4455. Press “Apply”.',
							'In “OBS password”, type the password of the server if it has one, and press “Apply”. It is kept in a file that only you can read, and never in a log. “Forget it” removes it.',
							'Turn on “Control OBS”.'
						]
					},
					{ p: 'The page says in words where the connection stands. If OBS is closed, OpenStentor tries again by itself, after 1, 2, 4 and 8 seconds and then every 15 seconds. It never waits for OBS, so the interface does not stop.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Choose the bank and the scenes',
				blocks: [
					{ p: 'If your pads are video pads, go to [step 7](#video): you do not need this one. For ordinary pads, turn on “Scenes on ordinary pads”, then choose a bank of the console and a scene for each pad you want. Nothing is assigned by itself; “Fill in the order of OBS” takes the first scenes, in the order OBS lists them.' },
					{ p: 'Only a trigger pad can do this, because only a trigger pad sends a message that OpenStentor can answer. The page says which of the pads you gave a scene are empty, and which do something else.' },
					{
						ul: [
							'“Make the empty pads trigger pads” creates a trigger pad in each empty place that has a scene. It never changes a pad that has a sound or an effect.',
							'A pad gets its scene as soon as you choose it, and the MIDI bindings of the Settings are turned on. A pad that already does something else is left as it is, and named.',
							'The “Test” key beside a pad does what the pad does.'
						]
					},
					{ note: '“Make the empty pads trigger pads” writes to the console, like choosing the type of an empty pad on the Pads page. Save your setup before, as for any change.' }
				]
			},
			{
				id: 'studio',
				title: '4. Studio mode, the take pad and the transition',
				blocks: [
					{ p: 'In studio mode, OBS shows a preview next to the scene on air. When studio mode is on, a scene pad puts its scene in preview and the take pad puts the preview on air. When it is off, a scene pad puts its scene on air at once.' },
					{
						ul: [
							'“Take pad”: choose the pad that puts the preview on air. Outside studio mode OBS refuses it, and OpenStentor says so in words.',
							'“Transition”: As in OBS, Cut or Fade. “As in OBS” leaves the transition you chose there alone. For a fade, set its length in “Duration of the fade”, in milliseconds.',
							'OpenStentor finds the transition by its kind, so the names of your transitions and the language of OBS do not matter.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: see the scene on air',
				blocks: [
					{ p: 'On the page, the pad of the scene on air has a red lamp, “On air”, and the pad in preview a green one, “Preview”.' },
					{ p: '“Light the pads as the scene on air” does the same on the console: the pad on air turns red and the pad in preview green. The console cannot dim a pad, so the others keep their colour. It is off by default. The colours the pads had come back when you turn it off, when OBS goes away and when you quit OpenStentor, and at the next start if OpenStentor was killed.' }
				]
			},
			{
				id: 'fader',
				title: '6. A fader that moves the volume of an OBS input',
				blocks: [
					{ p: '“Volumes of OBS on the virtual faders” links each virtual fader of the console to an input of OBS. When you move the fader, the volume of that input follows, from -100 to +26 dB, the range of OBS.' },
					{ p: 'A physical fader is never moved this way, and nothing is written to the console. Nothing is sent in the first moments after the console connects, so reading the faders never moves OBS.' }
				]
			},
			{
				id: 'video',
				title: '7. Video pads',
				blocks: [
					{ p: 'The console has video pads (Camera, Scene, Media, Overlay, Control), made for a RØDECaster Video. Without one, “Video pads drive OBS” (off by default) gives them a meaning in OBS: Camera and Scene keys put the scene you chose on air, Media keys restart or stop a media source, Overlay keys show or hide a source, and Control keys fade to black, take the preview or cut. Nothing is assigned until you choose. “Take the scenes of OBS in their order” does it for you: Camera 1 takes the first scene, Camera 2 the second.' },
					{
						ul: [
							'“Make bank 8 the video bank” turns the empty pads of bank 8 into video pads. A pad of another kind is left alone.',
							'“Show the OBS names on the console” renames the video pads after their scene or source, except the ones you named yourself.',
							'“Light the video pads as the scene on air” colours them like the tally. It is untested, because video pads have no palette colour of their own.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Other pads for OBS',
				blocks: [
					{ p: 'In the editor of a pad, under “Control OBS”, there is more than the scene:' },
					{
						table: {
							head: ['Pad action', 'What it does'],
							rows: [
								['Switch the OBS scene', 'Puts one scene on air.'],
								['Start or stop recording in OBS', 'The same pad starts, then stops.'],
								['Start or stop streaming in OBS', 'The same pad starts, then stops.'],
								['Show or hide a source in OBS', 'In a scene you name. Show, hide, or flip.'],
								['Mute or unmute a source in OBS', 'An audio input of OBS. On, off, or flip.'],
								['Save the replay buffer of OBS', 'The replay buffer has to be started in OBS first.'],
								['Take a screenshot in OBS', 'A PNG of the scene on air, in your Pictures folder. OBS writes the file, so it has to run on this computer.'],
								['Start or stop the virtual camera of OBS', 'The same pad starts, then stops.']
							]
						}
					},
					{ p: 'To run several of these with one press, make a composition: the Compositions tab of the OBS page runs a list of steps (an OBS scene, a mute, a mix, the recording) from a pad, a shortcut or its own line.' }
				]
			},
			{
				id: 'dock',
				title: '9. The scenes and the pads inside OBS',
				blocks: [
					{ p: 'Since 0.8.0, the application gives OBS a dock: a narrow panel that shows the scenes, the pads of the bank with their colours, the recorder of the console and a mute key for each channel. You can run the show without leaving OBS.' },
					{
						ol: [
							'On the OBS page of the application, turn on “Dock in OBS” and press “Copy”.',
							'In OBS, open Docks, then Custom Browser Docks.',
							'Give the dock a name, paste the address and click Apply.'
						]
					},
					{ p: 'The dock answers only on this computer, and its address holds a secret key: do not show it on stream. “New address” replaces it and cuts the docks that were open. On Linux under Wayland, OBS has no browser docks: paste the address in a browser window instead. It has been tried in OBS 32.2 with the simulated console, not yet with a real one.' }
				]
			},
			{
				id: 'trouble',
				title: 'When something does not answer',
				blocks: [
					{
						table: {
							head: ['What you see', 'What to check'],
							rows: [
								['The page says OBS does not answer', 'OBS is closed, or its server is off (step 1), or the address or the port is wrong. Another computer may need its firewall to let the port through.'],
								['A password is refused', 'Type it again in “OBS password”. Leaving it empty only works if the server of OBS has no password.'],
								['A scene does not exist', 'The name has to be the one OBS shows. Choose it from the list the editor loads from OBS instead of typing it.'],
								['The take pad is refused', 'Studio mode is off in OBS.'],
								['A pad does nothing', 'It is not a trigger pad, the MIDI bindings are off, “Control OBS” is off, or OpenStentor is not running. It only works while OpenStentor runs.'],
								['The pads do not light', '“Light the pads as the scene on air” is off, or you are in simple mode.']
							]
						}
					},
					{ p: 'A problem is told once. It is not told again until a request has worked or a setting has changed.' }
				]
			},
			{
				id: 'checked',
				title: 'What has been checked',
				blocks: [
					{
						ul: [
							'The requests and the answers follow the protocol of OBS 32.1.1.',
							'No real console has driven OBS yet. OBS on another computer, OBS in Flatpak, and OpenStentor on Windows and macOS have not been tried either.',
							'The scene pads, the take, the fade and the tally still have to be seen in a real show.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multitrack on Linux: put the console in multitrack mode',
				blocks: [
					{ p: 'Switch multitrack on and choose the expanded USB 1 input in the USB settings of the console (Outputs, Multitrack, USB, according to RØDE’s guide). The console comes back on the USB bus with another id. Check it:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'You should see `19f7:0094`, which is multitrack on, pre- or post-fader, with the expanded input. The recording was made in this mode. Pre-fader and post-fader have not been compared. In the three other modes (`0037`, `0092`, `0078`), the devices may have other names.' },
					{ p: 'RØDE documents a 16-channel multitrack stream for its drivers on Windows and macOS: the mix, the four XLR or TRS inputs, Bluetooth, the pads, then USB Main, USB Chat and USB Secondary. Since firmware 1.7.3, RØDE’s release notes say that the multitrack follows the layout of the mixer. The inputs below were recorded in PipeWire on firmware 1.7.7, and their layout is different from the 16-channel one.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multitrack on Linux: the ten inputs',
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
				id: 'tracks',
				title: 'Multitrack on Linux: record them in OBS (not tried yet)',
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
					{ p: 'Since 0.7.0 there is a simpler way: turn on “Offer each channel to other software” (Computer page, Virtual channels tab, at the foot). Each channel then appears in OBS as a microphone of its own, named as in the application, for example `RØDECaster: Alice`, and nothing else moves. It is written, not tried yet.' },
					{ p: 'RØDE also has a page about OBS and multitrack, written for the Duo and its driver on Windows and macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multitrack: what has not been tried',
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
			},
		],
		questions: [
			['Can I record every fader of a RODECaster Pro 2 on its own track in OBS on Linux?', 'It should work, because PipeWire shows each fader as its own stereo input and OBS can take them one by one. These inputs were recorded on a real console, but OBS has not been tried yet.'],
			['Do I need RØDE’s virtual devices driver on Linux?', 'No, that driver is for Windows and macOS. On Linux the inputs are ordinary USB channels, which PipeWire finds by itself.'],
			['Why do I not see ten inputs?', 'Check that `lsusb -d 19f7:` shows `19f7:0094`, which is multitrack on with the expanded input, and that the card is on its `HiFi` profile ([the checks](guide:detect)). The other modes have not been recorded.'],
			['Which input is the whole mix?', '“RODECaster Pro II Main”, the Main output of the console, on USB channels 1 and 2.'],
			['Do I have to install something in OBS?', 'No. OBS 28 and later has the WebSocket server built in. You only turn it on, in Tools, WebSocket Server Settings.'],
			['Can OBS run on another computer?', 'The address takes `host:port`, so it should. Nobody has tried it yet. Use a password then, and let the port through its firewall.'],
			['Why does a pad do nothing?', 'Only a trigger pad can control OBS, and OpenStentor has to run with Control OBS on. [The checks](#trouble) go through the other causes.'],
			['Does RØDE’s own app do this?', 'No. RØDE’s app does not control OBS, and there is no version of it for Linux.']
		]
	},

	phone: {
		slug: 'control-the-console-from-a-phone',
		title: 'Control the console from a phone or tablet',
		seoTitle: 'Control the console from a phone or tablet',
		description: 'Move the faders, press the pads and record from a phone or tablet on the same network, with OpenStentor 0.7.0. How to turn it on, pair it and stay safe.',
		summary: 'A page for a phone or tablet on your network: faders, mutes, pads and recorder, after pairing with a 6-digit code.',
		lead: `With ${NAME} 0.7.0, a phone or tablet on the same network can open a page that moves the faders, presses the pads and starts the recording of the ${COMPATIBLE}. There is nothing to install on the phone, on Android or iOS. It is off until you turn it on. RØDE’s own app has no such page.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0, from the documentation and the code of the project. The page has not been run with a real console yet.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Turn it on',
				blocks: [
					{ p: 'In Settings, under Remote control, turn on Remote control from a phone or tablet. The Settings then show the address of the page, which looks like this:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'The number after the colon is the port, 9173 unless you change it in Remote control port. This page is served on every address of the computer, because the phone is another device. Everything else of OpenStentor stays on the computer.' }
				]
			},
			{
				id: 'pair',
				title: '2. Pair the phone',
				blocks: [
					{
						ol: [
							'On the phone, open that address in the browser.',
							'The page asks for a code. Type the 6-digit one that the Settings show under Pairing code.',
							'The phone is paired. It keeps a key in its browser, so you do not type the code again.'
						]
					},
					{ p: 'A code works once, for 10 minutes. After 5 wrong tries it stops working and the Settings show a new one. New code makes one at any time.' }
				]
			},
			{
				id: 'page',
				title: 'What the page offers',
				blocks: [
					{
						ul: [
							'The recorder: start, stop, a marker, and the time.',
							'The nine faders: mute and listen keys for each, a slider on the virtual ones, and the level of the physical ones, which is shown and cannot be moved.',
							'The pads of the bank, in their colours, with the previous and the next bank. A pad that plays only while held plays while your finger is on it.'
						]
					},
					{ p: 'The page follows the light or dark look of the phone and speaks the language of the application. The same rules apply as in the application: a recorder key only works in the right state.' }
				]
			},
			{
				id: 'safety',
				title: 'Security, in plain words',
				blocks: [
					{
						ul: [
							'Only a device on the same network can reach the page. It is not meant for the internet: do not open the port on your router.',
							'A device has to be paired with the code before it can do anything. Up to 16 devices can be paired.',
							'The traffic is plain HTTP. Anyone on the same network can read it. Use a network you trust, not a public Wi-Fi.',
							'The computer keeps only a fingerprint of each key, in a file that only you can read.',
							'A paired phone can only do what the page shows. It cannot reach the rest of the control interface of OpenStentor.'
						]
					},
					{ p: 'To forget the phones, press Forget the paired devices in the Settings. It erases them and closes the pages that are open. To stop everything, turn the switch off: nothing listens any more.' }
				]
			},
			{
				id: 'problems',
				title: 'If the page does not open',
				blocks: [
					{
						ul: [
							'OpenStentor has to be running, with the switch on.',
							'The phone has to be on the same network. A guest Wi-Fi often keeps its devices apart.',
							'Type the address exactly as the Settings show it, with `http://` and not `https://`.',
							'A firewall on the computer may block the port. If the Settings say On, not listening, choose another port in Remote control port.'
						]
					}
				]
			}
		],
		questions: [
			['Do I need an app on the phone?', 'No. The page opens in the browser, on Android and on iOS.'],
			['Does it work away from home?', 'No. It is made for a phone on the same network as the computer, and it should not be opened to the internet.'],
			['Can someone on my Wi-Fi take control of the console?', 'Not without the code, and a code works once. But the traffic is not encrypted, so someone on the same network could read what the phone sends. Use a network you trust.'],
			['Does RØDE’s own app do this?', 'No. RØDE’s app has no page for a phone or a tablet, and no version for Linux.']
		]
	},

	radio: {
		slug: 'stream-the-console-to-a-radio',
		title: 'Stream the console to an online radio',
		seoTitle: 'Stream the console to an online radio',
		description: 'Send the mix of a RODECaster Pro 2 to Icecast, SHOUTcast or AzuraCast from your computer with OpenStentor 0.7.0: one address, one test, then on air.',
		summary: 'The mix of the console sent to Icecast, SHOUTcast or AzuraCast from the computer: an address to paste, a test, then on air.',
		lead: `With ${NAME} 0.7.0 the computer sends the mix of the ${COMPATIBLE} to a radio server: Icecast, SHOUTcast or an AzuraCast station. The sound is read over the USB cable, encoded on the computer and sent from there. Nothing goes through RØDE’s cloud, nothing is written to the console, and nothing leaves until you press “Go on air”. It is on the Broadcast page, in the Radio tab.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0. On 18 December 2026 the requests of the application were sent to a real Icecast 2.4.4 server, and the reading of AzuraCast stations was compared with the public demo. SHOUTcast has not been tried against a real server yet, and no show has been streamed from a real console yet.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'What you need',
				blocks: [
					{
						ul: [
							'The console connected by USB, with its USB audio on. The radio sends the main mix of the console, or a mix made on the computer, as you choose.',
							'`ffmpeg` with the encoder of the format you choose: `libmp3lame` for MP3, `libopus` for Opus, `aac` for AAC. On Fedora the `ffmpeg-free` package has no MP3 encoder: use the `ffmpeg` of RPM Fusion. If it is missing, the page says so.',
							'A source password: the one of the Icecast or SHOUTcast server, or the one of a DJ account in AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Give the server: paste the address',
				blocks: [
					{
						ol: [
							'Open Broadcast, then the Radio tab. Until a server is given, the page says “First give the server of your radio below.”',
							'In the settings of the server, under “Where do you stream?”, choose AzuraCast, Icecast or SHOUTcast.',
							'Paste the address your radio gave you into “Paste the address you were given”, then press “Fill in”. The fields fill in by themselves: the type, the address, the port, the mount point, the user and the password. Press “Save”.'
						]
					},
					{ code: 'icecast://source:password@radio.example:8000/live\nshoutcast://radio.example:8000\nhttps://radio.example/public/my_station' },
					{ p: 'The third form, the address of an AzuraCast station, switches the settings to AzuraCast. The default format is MP3 at 128 kbit/s in stereo: every server takes it and every player reads it. Once saved, the server is a line of the list “Servers”, with its state and the keys “Edit” and “Remove”.' }
				]
			},
			{
				id: 'air',
				title: '2. Test, then go on air',
				blocks: [
					{
						ol: [
							'In the settings of the server, press “Test the connection”. The application connects and disconnects at once, without broadcasting anything, then says in words what the server answered. For SHOUTcast it also finds out whether the server is version 1 or 2.',
							'At the top of the tab, press “Go on air”. The top line of the page now reads “On air”, with a key “Stop” that ends it.',
							'To end, press “Stop”. Quitting OpenStentor stops the stream too.'
						]
					},
					{ p: 'The state is shown in words: connecting, live for 1:23 at 128 kbit/s, “Refused: wrong password”, “Refused: the mount point is already in use”, or “The server is unreachable. Trying again in 8 s”. With several servers, “Go on air to … only” puts one of them on air.' }
				]
			},
			{
				id: 'mix',
				title: '3. Choose what is sent',
				blocks: [
					{ p: 'Under “Mix”, in simple mode too, the radio sends the main mix of the console. It can send a mix made on the computer instead, for example without the calls channel and with the music a little lower: “Make a mix for this” makes one named after the radio and sends it there, and the [Mixes tab](guide:network#mixes) is where you shape it. A level changed on air is followed at once, without a break. Every server of the list gets the same mix.' },
					{ p: 'A [virtual channel](guide:virtual) can be the mix of the radio too: your microphones, cleaned, without the pads.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. With AzuraCast',
				blocks: [
					{
						ol: [
							'In AzuraCast, under your account, make an API key. Paste it into “AzuraCast API key”, with the “AzuraCast address” of the panel. It is kept in a file only you can read.',
							'Press “Find my stations”, choose a “Station”, then the mount point whose “Format” you want. The stream takes its format and bit rate.',
							'In the station, open Streamers/DJs and add an account. Type its name and password into “Name of the DJ account” and “DJ password”: AzuraCast lets nobody read a DJ password back. The connection goes to the DJ port of the station.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. In advanced mode',
				blocks: [
					{
						ul: [
							'The “Audio format”: MP3, Opus or AAC, and the “Bit rate”. Opus sounds better at a low bit rate but only Icecast takes it.',
							'“Add another server”: several radios at once. One encode runs for each format and bit rate, shared by every destination that uses it.',
							'“Show the name of the sound that plays” lets the name of the soundboard sound take the place of the “Show name” while it plays. The “Show name”, visible in simple mode too, is sent as what is playing to the servers that take it. An Opus stream gets no title.',
							'“Go on air when the console starts recording”, off by default: the stream starts with the recorder of the console and stops with it.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'When the connection breaks',
				blocks: [
					{ p: 'A destination that loses its server tries again after 2, 4, 8 and 16 seconds, then every 30 seconds. A wrong password or a refused format is not tried again: the page shows it, and you fix it. If the console goes away or `ffmpeg` stops, everything stops and the page says why.' }
				]
			},
			{
				id: 'safety',
				title: 'Passwords',
				blocks: [
					{
						ul: [
							'The passwords and the AzuraCast key are kept in files only you can read, never in a log or an error message.',
							'The connection to the radio server is not encrypted by OpenStentor. A password sent to a server across the internet travels in clear text, unless you reach it through a tunnel. The TLS port of Icecast is not supported.',
							'The AzuraCast key goes to the address you gave: prefer an `https://` address.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows and macOS',
				blocks: [
					{ p: 'The radio works the same on the three systems: the console is read through PipeWire on Linux, and through the sound devices of the console on Windows and macOS, written and not yet tried there. If the console runs at 44.1 kHz, the encoder follows its rate. On macOS, the first read waits for the permission to use the microphone.' }
				]
			},
			{
				id: 'checked',
				title: 'What was checked',
				blocks: [
					{
						ul: [
							'On 18 December 2026, against Icecast 2.4.4: a source connecting, a mount point already in use refused, a wrong password refused, the older method of servers before 2.4, and the title being sent.',
							'The list of AzuraCast stations, compared with the one of the public demo.',
							'Not tried yet: SHOUTcast 1 and 2 against a real server, a whole show from a real console, and the radio on Windows and macOS.'
						]
					}
				]
			}
		],
		questions: [
			['Does the sound go through RØDE’s cloud?', 'No. It is read over the USB cable, encoded on the computer and sent straight to your radio server.'],
			['Why is MP3 missing on Fedora?', 'Fedora’s `ffmpeg-free` package has no MP3 encoder. Install the `ffmpeg` of RPM Fusion, or choose Opus if your server is an Icecast one.'],
			['Can I stream to two radios at once?', 'Yes, with “Add another server”, in advanced mode. Two servers in the same format and bit rate cost one encode.'],
			['Can I keep the calls out of the stream?', 'Yes. Make a [mix on the computer](guide:network#mixes) without the calls channel, then choose it under “Mix”.']
		]
	},

	network: {
		slug: 'share-the-sound-on-your-network',
		title: 'Share the console’s sound on your network',
		seoTitle: 'Share the console’s sound on your network',
		description: 'Listen to a RODECaster Pro 2 on a phone, a TV or VLC on the same network, or send it to a control room over RTSP or NDI, with OpenStentor 0.7.0.',
		summary: 'A listening link for every device in the house, a mix made for the occasion, and low-latency streams for a control room: RTP, RTSP, NDI.',
		lead: `With ${NAME} 0.7.0 the computer shares the sound of the ${COMPATIBLE} with the other devices of the network: a phone, a television, another computer, a control room. Everything is off by default, nothing goes out to the internet, and nothing is written to the console. It is on the Broadcast page, in the Local network tab: one line for each way of listening, with its switch, what turning it on does and for whom, its state in words, its address and “Copy the address”.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0, from the documentation and the code of the project. Nothing on this page has been tried with a real console yet, and the NDI output has not been tried anywhere.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Listen on a phone or in VLC',
				blocks: [
					{
						ol: [
							'Open Broadcast, then the Local network tab, and turn on the line “Listen in a browser or VLC”.',
							'Press “Settings” on that line and choose the “Quality”: Normal (MP3 at 128 kbit/s), High (MP3 at 320 kbit/s) or Lossless (FLAC).',
							'Press “Copy the address” and open it on the other device.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'A browser, VLC, mpv, Kodi or a television plays it, about one second behind. Without `/listen`, the address opens a page with a player and the steps for VLC and OBS. In OBS: add a Media Source, untick Local File and paste the address. The line says how many are listening: “On, 3 listening”.' },
					{ p: 'MP3, Opus, AAC and FLAC need `ffmpeg`; if it is missing, the page says how to install it. The first time, Windows asks whether to let the application through: allow private networks only.' }
				]
			},
			{
				id: 'who',
				title: '2. Choose who can listen',
				blocks: [
					{
						ul: [
							'By default, anyone on your network: “Anyone on your network”. An address of the internet is never answered.',
							'“Private link” adds a random key to the address: without it, nothing is heard. “Make a new private link” makes another one, and the old address stops working.',
							'In advanced mode: “User name and password”, and “Only these addresses”, a list of addresses or ranges.'
						]
					},
					{ p: 'A refusal never says which check failed. The phone remote page offers “Listen to the mix” only when listening has no key, no password and no list.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Send a mix made on the computer',
				blocks: [
					{ p: 'What goes out need not be the mix of the console. The Mixes tab of the Broadcast page makes separate mixes from the multitrack channels, to send exactly what is needed and leave channels out. It is not the Mixes page of the console: nothing is written there.' },
					{
						ol: [
							'In the Mixes tab, press “Add a mix” and give it a “Name”, for example “Radio”.',
							'The desk has one strip for each channel of the console, named as in the application. The key of a strip is lit while the channel is in the mix, and pressing it takes the channel out or puts it back. Move its fader for the level; a meter follows each channel and the mix.',
							'In the settings of an output, choose the mix under “Mix”. “Make a mix for this” does both at once: it makes a mix named after the output and sends it there.'
						]
					},
					{ p: 'In advanced mode each strip also has a pan, and the mix has its effects for one channel (gain, low, middle and high, high-pass filter, compressor), a “Delay (ms)”, a mono or stereo “Output” and a “Limiter” at -1 dBFS, best left on. “Listen here” plays the mix on this computer (Linux): the microphones are in it, so wear headphones. A level that moves is followed within about ten milliseconds, without cutting the output. Only switching between mono and stereo, or deleting the mix, restarts what sends it.' }
				]
			},
			{
				id: 'channels',
				title: '4. In advanced mode: send several channels',
				blocks: [
					{ p: '“What is sent” also offers “Main mix and faders 1 to 8”, or “Another list of channels”, written with commas: `main,fader-1,fader-2`. How many channels pass depends on the output:' },
					{
						table: {
							head: ['Output', 'Channels'],
							rows: [
								['Listening in MP3 or AAC', '2 at most'],
								['Listening in Opus or FLAC', '8 at most'],
								['Listening in WAV', 'As many as the list'],
								['Low-latency stream', '64 at most, 8 advised for AES67 receivers'],
								['RTSP and NDI', 'As many as the list']
							]
						}
					},
					{ p: 'The names of the channels are written in the description of the stream, but most players ignore them.' }
				]
			},
			{
				id: 'rtp',
				title: '5. A low-latency stream for VLC and PipeWire',
				blocks: [
					{ p: 'The line “Low latency for VLC and Linux” sends the sound uncompressed to a multicast group, about 100 ms behind the console, and announces it every 5 seconds. PipeWire finds it on another computer that listens for these announcements.' },
					{ p: 'VLC cannot open this stream from an `rtp://` address. Three ways, shown on the line while it runs:' },
					{
						ul: [
							'In VLC, Playlist, Local network, Network streams (SAP).',
							'“Save a file for VLC” writes `OpenStentor.sdp` into your Downloads folder. In VLC: Media, Open File, choose it.',
							'When “Listen in a browser or VLC” is on too, “Open in VLC” is an address to paste into Open Network Stream. It follows the same protection as the other HTTP addresses.'
						]
					},
					{ note: 'A multicast stream cannot be protected: the whole network can receive it. In the settings of the line, “One computer only (private)” sends it to a single address and does not announce it.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. An RTSP stream for a control room',
				blocks: [
					{ p: 'The line “For VLC and OBS” gives an address that VLC, ffplay and the Media Source of OBS (Local File unticked) can open. The sound is uncompressed, arrives about 100 ms after the console, and 8 players can listen at once, 64 at most. In advanced mode the port and the path can be changed.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'When the network blocks UDP, ask the player for TCP, for example `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. “Only these addresses” and “User name and password” protect RTSP too, but the password travels in clear text there, and there is no private link for it.' }
				]
			},
			{
				id: 'ndi',
				title: '7. NDI® sound for a control room (not tried yet)',
				blocks: [
					{ p: 'The line “For video software” makes the console appear in the NDI software of the network: OBS with its NDI plugin, vMix, NDI Studio Monitor. The source carries the name of the computer followed by the “Name of the NDI source” you choose in advanced mode, for example “STUDIO (OpenStentor)”.' },
					{
						ul: [
							'It needs GStreamer, its NDI plugin (`gst-plugin-ndi` in some distributions) and the NDI runtime, installed from ndi.video. OpenStentor never ships the library of NDI.',
							'When a piece is missing, the page says which one and the switch stays off.',
							'NDI cannot be protected by a password.'
						]
					},
					{ note: 'This output was written from the documentation of the GStreamer plugin, without an NDI plugin to try it with. NDI® is a registered trademark of Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows and macOS',
				blocks: [
					{ p: 'On Linux, and on BSD with PipeWire, everything works. On Windows and macOS the console is read through its sound devices, one stream shared by every output: written, and not yet tried there. The network outputs, the mixes made on the computer and the intercom need the console at 48 kHz, and say so when it runs at 44.1 kHz. On macOS, the first read waits for the permission to use the microphone. “Listen here” is for Linux only for now.' }
				]
			},
			{
				id: 'checked',
				title: 'What was checked',
				blocks: [
					{
						ul: [
							'Nothing on this page has run with a real console yet.',
							'Still to see with real players: the RTSP fields in VLC, ffplay and OBS, the announcement read by VLC and the file for VLC, the `ffmpeg` settings of each format, and the NDI output with a real plugin.'
						]
					}
				]
			}
		],
		questions: [
			['Do I need an app on the phone?', 'No. The address opens in the browser, on Android and on iOS.'],
			['Does the sound go out to the internet?', 'No. Everything stays on the local network. Do not open these ports on your router.'],
			['How much delay should I expect?', 'About one second for listening in a browser, about 100 ms for the low-latency stream, RTSP and NDI, and some twenty milliseconds for [the intercom](guide:intercom).'],
			['Can I leave a channel out of what is sent?', 'Yes. Make a [mix on the computer](#mixes) without that channel, then choose it under “Mix”.']
		]
	},

	intercom: {
		slug: 'intercom-with-a-control-room',
		title: 'Talk to the control room over an intercom',
		seoTitle: 'Talk to the control room over an intercom',
		description: 'Talk with a control room or another computer from a RODECaster Pro 2, both ways, over VBAN with OpenStentor 0.7.0: Voicemeeter or a phone app.',
		summary: 'The sound of the console to a control room, and the voice of the control room on a channel of the console, some twenty milliseconds apart, over VBAN.',
		lead: `With ${NAME} 0.7.0 the ${COMPATIBLE} and a control room talk both ways on the local network, some twenty milliseconds apart. The intercom uses VBAN, the protocol of Voicemeeter and of its phone apps, and also works between two computers that have ${NAME}. It is on the Broadcast page, in the Local network tab, with two lines: “Talk to someone in another room” and “Hear someone in another room”.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0. The VBAN header was compared on 18 December 2026 with VB-Audio’s specification, revision 13. Talking with Voicemeeter and the VBAN apps has not been tried yet, nor has the intercom with a real console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Send the sound to the control room',
				blocks: [
					{
						ol: [
							'Open Broadcast, then the Local network tab, and find the line “Talk to someone in another room”.',
							'Press “Settings” on that line and type the “Address of the other computer”. Nothing is sent until there is an address, and an address on the internet is refused.',
							'Turn the line on. Its state says where it sends: “On, sending to …”.'
						]
					},
					{ p: 'In advanced mode, give a “Stream name” of 1 to 16 characters: the other side must expect the same name. The “What is sent” is the stereo mix by default. It can be a list of channels or a [mix made on the computer](guide:network#mixes), for example a return for the control room without the music.' }
				]
			},
			{
				id: 'receive',
				title: '2. Hear the control room in the console',
				blocks: [
					{
						ol: [
							'On the line “Hear someone in another room”, press “Settings” and choose the “Console channel”: Chat by default. The voice of the control room then has its own fader on the console.',
							'“Accept from these addresses”: empty, only the address typed on the other line is accepted.',
							'Turn the line on. It shows the level of what arrives: “On, level … dB”, or “On, waiting for sound”.'
						]
					},
					{ p: 'In advanced mode, “Name of the stream to play” is the one the control room sends, and if the sound crackles you can raise the “Buffer (ms)”: 20 by default, from 5 to 500. Only 48 kHz is played, and the playback closes by itself after a second without anything arriving. On Linux it never changes the default output or another stream.' }
				]
			},
			{
				id: 'other',
				title: '3. On the other side',
				blocks: [
					{
						ul: [
							'With Voicemeeter, on Windows: in its VBAN window, an incoming stream with the address of this computer and the name you send, and an outgoing stream to this computer, under the name you play, at 48 kHz.',
							'With a VBAN phone app: the same two names and the same two addresses.',
							'With another computer that has OpenStentor: the same settings, with the names crossed.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'What protects the intercom',
				blocks: [
					{ p: 'VBAN has no password and is not encrypted. The list of accepted addresses and the stream name are the only protection, and the address of a sender can be faked on a local network: keep the intercom on a network you trust.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows and macOS',
				blocks: [
					{ p: 'On Linux the voice is played into the console by `pw-cat`. On Windows and macOS it is played into the sound output of the console whose name carries the name of the channel (Chat, System, Game, Music, Virtual A, Virtual B); when none does, the page lists the outputs it sees. Both are written, not tried there, and need the console at 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'What was checked',
				blocks: [
					{
						ul: [
							'The header of the packets, compared with revision 13 of the VBAN specification: 28 bytes, the sample rates in the order of the specification, 256 samples and 1436 bytes a packet at most, port 6980.',
							'Not tried yet: Voicemeeter, the phone apps, and the intercom with a real console.'
						]
					}
				]
			}
		],
		questions: [
			['How much delay should I expect?', 'Some twenty milliseconds on a local network, plus the buffer you choose.'],
			['Do I need Voicemeeter?', 'No. Any VBAN software will do, a phone app or another computer that has OpenStentor.'],
			['Can I use it across the internet?', 'No. An address on the internet is refused, and VBAN has neither a password nor encryption.'],
			['Why does the control room’s voice crackle?', 'The network cannot keep up. In advanced mode, raise the “Buffer (ms)”, for example to 40.']
		]
	},

	guest: {
		slug: 'invite-a-remote-guest',
		title: 'Bring in a remote guest',
		seoTitle: 'Bring in a remote guest',
		description: 'Put a remote guest on a RODECaster Pro 2 with a VDO.Ninja link, or with Discord or Zoom, without any account, using OpenStentor 0.7.0. Step by step.',
		summary: 'A link for the guest, their voice on the Chat channel, and a return where they hear everyone but themselves. With VDO.Ninja or your own call app.',
		lead: `With ${NAME} 0.7.0 a guest joins you from their browser with a simple link, without an account and without installing anything, and their voice arrives on the Chat channel of the console. The Guests tab of the Broadcast page makes the link with VDO.Ninja, a free and open source service, or lets you use the call app of your choice. CallMe and RØDE’s cloud are not used.`,
		credit: `Written by Baptiste Gosselin for ${NAME} 0.7.0, from the documentation and the code of the project. The links follow the documentation of VDO.Ninja. The tab has not been tried with a real console yet.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Send them a link',
				blocks: [
					{
						ol: [
							'Open Broadcast, then the Guests tab, and press “Invite a guest”. A room is made with a random name of 20 characters.',
							'Copy the “Link for your guest” with “Copy” and send it in a message. “Link copied” confirms it.',
							'Your own link opens in your browser. Allow its microphone.'
						]
					},
					{ p: 'The guest needs only the link: no account, nothing to install. There is no QR code.' }
				]
			},
			{
				id: 'console',
				title: '2. Send the call to the console',
				blocks: [
					{
						ol: [
							'As soon as your browser plays sound, it appears under “Send the call to the console”. If several browsers do, choose the one that has your link.',
							'Press “Use for the call”.',
							'At the end, press “Stop”: what was replaced comes back.'
						]
					},
					{ p: 'The browser then plays on the Chat channel, and the guest is heard on the console like any other voice. It listens to USB 1 chat, which holds everything except the guest: they hear everyone but themselves. No other application is moved.' },
					{ note: 'The console must be in dynamic multitrack mode, as for the rest of the sound routing. The Checks tab of the Computer page says how.' }
				]
			},
			{
				id: 'own',
				title: 'With your own call app',
				blocks: [
					{ p: '“Call them with your own application” lists the applications that have sound: Discord, Zoom, Jitsi, or a phone connected through Bluetooth. Choose yours and press “Use for the call”. OpenStentor only does the routing above; the call stays in the application.' }
				]
			},
			{
				id: 'terminal',
				title: 'From a terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'The first command prints the guest link, then yours, and opens yours. The second only prints them.' }
				]
			},
			{
				id: 'privacy',
				title: 'What stays private',
				blocks: [
					{
						ul: [
							'The voices go from browser to browser. VDO.Ninja’s servers help the two browsers find each other, and relay the sound when there is no direct path.',
							'The name of the room is the only secret: anyone who has the link can come in. Give it only to your guest, and press “New room” to change it.',
							'Neither CallMe, nor RØDE’s cloud, nor any registration is used.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'What was checked',
				blocks: [
					{
						ul: [
							'The parameters of the links (`room`, `director`, `showdirector`, `audioonly`, `novideo`) are those VDO.Ninja documents.',
							'Not tried yet: the tab with a real console, the routing to Chat and USB 1 chat, and a whole call.'
						]
					}
				]
			}
		],
		questions: [
			['Does the guest need to install anything?', 'No. A recent browser and the link are enough.'],
			['Do I need a VDO.Ninja account?', 'No. VDO.Ninja asks for no account, neither from you nor from the guest.'],
			['Why does the guest hear an echo?', 'Their browser is not listening to USB 1 chat. “Use for the call” sets that for the chosen application; check that it is the browser that has your link.'],
			['Can I use Discord instead?', 'Yes. Choose Discord under “Call them with your own application”: the voice arrives on Chat in the same way.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides for the RØDECaster Pro II on Linux' };
