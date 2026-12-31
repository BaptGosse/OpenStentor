import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: free, open-source app for the ${COMPATIBLE}`,
	description: `Free, open-source app to control the ${COMPATIBLE} from Linux: microphones, faders, mixes, pads, recordings. Windows and macOS: still being tested.`,
	note: 'Independent project, not affiliated with RØDE.',
	pictured: `${COMPATIBLE}, by RØDE`,
	plain: `${NAME} is a free and open-source application to control your ${COMPATIBLE}.`,
	console: 'Simulated console',
	screen: `The page of a channel in ${NAME}: a large gain knob set to 39 dB, ringed by the level of the voice, then the source, the microphone and the voice preset.`,
	film: { skip: 'Skip the film', again: 'Watch the film again' },
	controls: { record: 'Record', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Sounds like\na plan.', text: `A free, open-source app for the ${COMPATIBLE}` },
		voice: {
			title: 'Set up your microphone',
			text: `Pick your microphone model and talk: ${NAME} suggests a gain. The 48 V switch, the filters and the compressor are on the same page, under the names the console uses.`
		},
		faders: {
			title: 'Move the faders from either side',
			text: 'Move a fader on the console and it moves on screen. Move it on screen and the sound follows. The three virtual faders are drawn next to the six real ones.'
		},
		mixes: {
			title: 'Choose what each person hears',
			text: 'Headphones, speakers, stream, calls: each output has its own mix. If a guest hears an echo of their own voice, take it out of what they get back.'
		},
		pads: {
			title: '64 pads to fill',
			text: `Choose a file on your computer, trim it and give the pad a colour. MP3, FLAC or something else, ${NAME} converts it for the console.`
		},
		obs: {
			title: 'Run OBS from the console',
			text: 'A pad puts a scene on air and stays lit while it is seen. Another one starts the stream or the recording, and a fader sets the volume of an OBS source.'
		},
		everywhere: {
			title: 'Send the console’s sound everywhere',
			text: 'To an online radio or to every device in the house, with the console’s mix or your own.'
		},
		guests: {
			title: 'Bring in a guest with a link',
			text: 'They open it in their browser, with no account and nothing to install, and their voice arrives on a fader. The control room talks back over the intercom.'
		},
		record: {
			title: 'Copy your recordings without taking the card out',
			text: 'Start recording from the computer or from the console, then copy the files over the USB cable.'
		},
		app: {
			title: 'One page per channel',
			text: 'Simple mode shows the gain, the microphone and a preset. Advanced mode adds the EQ, the compressor and everything else.'
		},
		setup: {
			title: 'Keep the whole console in a file',
			text: 'When you like how the channels, mixes and pads are set, save it all. You can compare it or bring it back later. Passwords are left out unless you ask for them.'
		},
		apps: {
			title: 'Turn down the game, not your friends.',
			text: 'On Linux, each application can have its own fader, with the music on one and Discord on another.'
		},
		download: { title: `Download ${NAME}`, text: '' }
	},
	obs: { scenes: ['Camera', 'Game', 'Screen', 'Break'], live: 'On air' },
	everywhere: {
		places: [
			['Online radio', 'Icecast, SHOUTcast, AzuraCast'],
			['Local network', 'VLC, VBAN, RTSP, NDI®'],
			['Phone', 'a link to open in the browser'],
			['OBS', 'each channel on its own track, with its name']
		],
		notice: 'NDI® is a registered trademark of Vizrt NDI AB.',
		guides: 'Step-by-step guides'
	},
	channels: ['Voice', 'Guest', 'Web', 'Chat', 'Game', 'Music']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Coming soon', file: 'Download for {name}' },
	title: 'The file for your system',
	text: 'There is no account to create, and your settings stay on your computer.',
	soonText: `The first packages are being prepared. In the meantime you can build ${NAME} from its source code.`,
	soonPrivate: 'The first packages are being prepared. The source code will be published with the first version.',
	unknownText: 'GitHub did not answer when this page was made, so the list of files is missing.',
	beta: 'This is a beta, and little of it has been tried on a real console yet. Do not run it for the first time during a live show, and save your setup first.',
	betaShort: 'Beta version',
	system: 'System',
	family: 'Distribution',
	bsd: 'Which BSD',
	processor: 'Processor',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Another one' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Your distribution',
	distributionHint: 'Type its name, for example Ubuntu or Bazzite',
	needsFrom: 'Oldest version: {base} {from}.',
	install: { title: 'Install the file', text: 'Run this in the folder where you saved the file. It installs the file and what it needs, and does not update by itself.' },
	nix: { title: 'With Nix', text: 'There is no file to download: Nix builds the program from the source of the project. The guide shows the NixOS module, which also installs the access rule and the freeze guard.' },
	more: 'Other files for this machine:',
	processors: { 'x86-64': 'Intel or AMD, 64-bit', arm64: 'ARM, 64-bit', armv7: 'ARM, 32-bit', riscv64: 'RISC-V', x86: 'Intel or AMD, 32-bit' },
	preparing: 'The file for {name} is in preparation.',
	repository: { title: 'With your package manager', text: `This is the recommended way. These commands add the signed repository at packages.baptgosse.eu, which also serves other programs, and install a version that is already built. Updates then arrive with those of your system.` },
	setup: 'One file for every processor',
	portable: { exe: 'Portable program', exeText: 'One file for a USB stick or a computer where you may not install. It keeps its settings beside itself.', zip: 'Archive', zipText: 'Nothing to install either, and it also holds the command line program (bin\\openstentor.exe).' },
	store: 'Get it from the Microsoft Store',
	mac: 'One application for Apple silicon and Intel.',
	bsdNote: 'Tried in a virtual machine, without a console. Only FreeBSD can reach a console, through hidraw; the other systems open the interface with the simulated console.',
	arch: 'On Arch, build the package from the recipe in the repository.',
	source: 'Build it from source',
	sourceText: 'You need Rust 1.92 or later. Add --demo to try it without a console.',
	checksum: 'Checksum',
	copy: 'Copy',
	copied: 'Copied',
	next: 'Once it is installed',
	steps: [
		{ title: 'Protect the console', text: 'The console can freeze when a program stops listening to it. The rpm, deb and Arch packages install a small guard that prevents this, and you have nothing to set up. The AppImage cannot install it: in that case, follow the installation guide.' },
		{ title: 'Plug the console in', text: `Connect its USB 1 port to the computer and open ${NAME}, which finds it by itself.` }
	],
	guide: 'Installation guide',
	every: 'Every file',
	needsScript: 'All the files are on the downloads page.',
	compatible: {
		title: 'Compatibility',
		rows: [
			['Console', `${COMPATIBLE}, studied on firmware 1.7.7. The Duo has not been tried.`],
			['Linux', 'Intel and AMD, 64-bit, tried with a console. ARM, 32-bit and RISC-V: never tried.'],
			['Windows and macOS', 'Opened on test machines, never with a console.'],
			['BSD', 'Tried in a virtual machine, without a console.'],
			['Applications on faders', 'Linux with PipeWire.'],
			['Firmware updates', 'Still done on the console, or with the official application.']
		],
		state: `${NAME} is still young, and some of the settings have only been tried on a simulated console. The list of features says which ones.`,
		features: 'List of features',
		tests: 'Test results'
	}
};
