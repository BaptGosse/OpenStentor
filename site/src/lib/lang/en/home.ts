import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: free, open-source app for the ${COMPATIBLE}`,
	description: `Free, open-source app that controls the ${COMPATIBLE} from Linux: faders, mixes, pads, recordings and shows. Windows and macOS: not tried with a console.`,
	note: 'Independent project, not affiliated with RØDE.',
	pictured: `${COMPATIBLE}, by RØDE`,
	plain: `${NAME} is a free and open-source application to control your ${COMPATIBLE}.`,
	console: 'Simulated console',
	screen: `The page of a channel in ${NAME}: a large gain knob set to 39 dB, ringed by the level of the voice, then the source, the microphone and the voice preset.`,
	film: { skip: 'Skip the film', again: 'Watch the film again' },
	controls: { record: 'Record', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Free software for your console', title: 'Sounds like\na plan.', text: '' },
		voice: {
			above: 'Microphones',
			title: 'Say it like you mean it.',
			text: `Pick your microphone, start talking, and ${NAME} tells you how much gain it needs. Phantom power, filters and compressor are right there, under the names the console gives them.`
		},
		faders: {
			above: 'Faders',
			title: 'They keep in touch.',
			text: 'Push a fader on the console and it moves on screen. Push it on screen and the sound follows. All nine channels are there, including the three you cannot reach by hand.'
		},
		mixes: {
			above: 'Mixes',
			title: 'To each their own.',
			text: 'Four pairs of headphones, the speakers, the stream, the call: every output has its own mix. Take a caller out of what they hear, and the echo goes too.'
		},
		pads: {
			above: 'Sixty-four pads',
			title: 'Hit after hit.',
			text: `Give a pad a file, trim it, pick its colour and decide what a press does. Most audio formats will do: ${NAME} converts them for the console.`
		},
		record: {
			above: 'Recording',
			title: 'For the record.',
			text: 'Start and pause from either side, then bring your recordings to the computer. The card stays where it is.'
		},
		app: {
			above: 'The application',
			title: 'The bigger picture.',
			text: 'Each channel gets a whole page, with its gain in the middle. Simple on the first day: flip one switch when you want the EQ and everything else.'
		},
		setup: {
			above: 'Shows',
			title: 'Right where you left it.',
			text: 'The whole console fits in one file. Try everything, change everything, then bring it all back. Passwords are left out unless you ask.'
		},
		apps: {
			above: 'Computer sound',
			title: 'Turn down the game, not your friends.',
			text: `On Linux, ${NAME} sends each application to the fader you choose: the music on one, the game on another, the chat on a third.`
		},
		download: { above: '', title: 'Over to you.', text: '' }
	},
	channels: ['Voice', 'Guest', 'Web', 'Chat', 'Game', 'Music']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Coming soon', file: 'Download for {name}' },
	title: 'One file, and it is yours.',
	text: 'No account, nothing to sign up for. Everything stays on your computer.',
	soonText: `The first packages are being prepared. Until then, ${NAME} builds from its source.`,
	soonPrivate: 'The first packages are being prepared. The source code will be published with the first version.',
	unknownText: 'GitHub did not answer when this page was made, so the files cannot be listed here.',
	beta: 'This is a beta: little of it has been confirmed on a real console. Do not use it for the first time during a live show, and save your setup first.',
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
	needsFrom: 'Needs a version based on {base} {from} or later.',
	install: { title: 'Install the file', text: 'Run this in the folder where you saved the file. It installs the file and what it needs, and does not update by itself.' },
	nix: { title: 'With Nix', text: 'There is no file to download: Nix builds the program from the source of the project. The guide shows the NixOS module, which also installs the access rule and the freeze guard.' },
	more: 'Other files for this machine:',
	processors: { 'x86-64': 'Intel or AMD, 64-bit', arm64: 'ARM, 64-bit', armv7: 'ARM, 32-bit', riscv64: 'RISC-V', x86: 'Intel or AMD, 32-bit' },
	preparing: 'The file for {name} is in preparation.',
	repository: { title: 'With your package manager', text: `The recommended way. These commands add the signed repository of ${NAME} and install the version that is already built. New versions then arrive with the updates of your system.` },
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
	next: 'Then, two things',
	steps: [
		{ title: 'Protect the console', text: 'The rpm, deb and Arch packages install a small guard that keeps the console from freezing when a program stops listening to it: nothing to set up. The AppImage cannot, so read the installation guide.' },
		{ title: 'Plug it in', text: `Connect the USB 1 port of the console to the computer and open ${NAME}. It finds the console by itself.` }
	],
	guide: 'Installation guide',
	every: 'Every file',
	needsScript: 'All the files are on the downloads page.',
	compatible: {
		title: 'What it works with',
		rows: [
			['Console', `${COMPATIBLE}, studied on firmware 1.7.7. The Duo has not been tried.`],
			['Linux', 'Intel and AMD, 64-bit, tried with a console. ARM, 32-bit and RISC-V: never tried.'],
			['Windows and macOS', 'Opened on test machines, never with a console.'],
			['BSD', 'Tried in a virtual machine, without a console.'],
			['Applications on faders', 'Linux with PipeWire.'],
			['Firmware updates', 'Still done on the console, or with the official application.']
		],
		state: `${NAME} is young, and some settings have only been tried on a simulated console. The list of features says which, one by one.`,
		features: 'List of features',
		tests: 'Test results'
	}
};
