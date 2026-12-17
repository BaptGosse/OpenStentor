import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: gratis opensource-app voor de ${COMPATIBLE}`,
	description: `Gratis opensource-app die de ${COMPATIBLE} vanaf Linux bedient: faders, mixes, pads, opnames en shows. Windows en macOS: in proef.`,
	note: 'Onafhankelijk project, niet gelieerd aan RØDE.',
	pictured: `${COMPATIBLE} van RØDE`,
	plain: `${NAME} is een gratis opensource-app om je ${COMPATIBLE} te bedienen.`,
	console: 'Gesimuleerde console',
	screen: `De pagina van een kanaal in ${NAME}: een grote gainknop op 39 dB, omringd door het niveau van de stem, dan de bron, de microfoon en de stempreset.`,
	film: { skip: 'Film overslaan', again: 'Film opnieuw bekijken' },
	controls: { record: 'Opnemen', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Vrije software voor je mengpaneel', title: 'Klinkt als\neen plan.', text: '' },
		voice: {
			above: 'Microfoons',
			title: 'Zeg het maar.',
			text: `Kies je microfoon en begin te praten: ${NAME} zegt hoeveel gain je nodig hebt. Fantoomvoeding, filters en compressor staan er direct naast, met dezelfde namen als op de console.`
		},
		faders: {
			above: 'Faders',
			title: 'Ze trekken samen op.',
			text: 'Schuif een fader op de console en hij beweegt op het scherm. Schuif hem op het scherm en het geluid volgt. Alle negen kanalen staan erin, ook de drie die je niet met de hand kunt bereiken.'
		},
		mixes: {
			above: 'Mixes',
			title: 'Voor elk oor een mix.',
			text: 'Vier koptelefoons, de speakers, de stream, het gesprek: elke uitgang heeft zijn eigen mix. Haal een beller uit de mix die hij zelf hoort, en zijn echo is ook weg.'
		},
		pads: {
			above: 'Vierenzestig pads',
			title: 'Hit na hit.',
			text: `Geef een pad een bestand, knip het bij, kies de kleur en bepaal wat een druk op de pad doet. De meeste audioformaten zijn goed: ${NAME} zet ze om voor de console.`
		},
		record: {
			above: 'Opname',
			title: 'Staat erop.',
			text: 'Start en pauzeer op de console of op de computer, en haal je opnames daarna naar de computer. De kaart blijft waar hij zit.'
		},
		app: {
			above: 'De app',
			title: 'Het grote plaatje.',
			text: 'Elk kanaal krijgt een hele pagina, met de gain in het midden. De eerste dag blijft het simpel: zet één schakelaar om als je de EQ en al het andere erbij wilt.'
		},
		setup: {
			above: 'Shows',
			title: 'Zoals je het achterliet.',
			text: 'De hele console past in één bestand. Probeer alles, verander alles en zet daarna alles terug. Wachtwoorden blijven erbuiten, tenzij je erom vraagt.'
		},
		apps: {
			above: 'Geluid van de computer',
			title: 'Zet de game zachter, niet je vrienden.',
			text: `Op Linux stuurt ${NAME} elke app naar de fader die je kiest: de muziek naar de ene, de game naar een andere, de chat naar een derde.`
		},
		download: { above: '', title: 'Jouw beurt.', text: '' }
	},
	channels: ['Stem', 'Gast', 'Web', 'Chat', 'Game', 'Muziek']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Downloaden', soon: 'Binnenkort beschikbaar', file: 'Download voor {name}' },
	title: 'Eén bestand, en het is van jou.',
	text: 'Geen account, geen aanmelding. Alles blijft op je computer.',
	soonText: `De eerste pakketten worden voorbereid. Tot die tijd bouw je ${NAME} zelf vanuit de broncode.`,
	soonPrivate: 'De eerste pakketten worden voorbereid. De broncode wordt met de eerste versie gepubliceerd.',
	unknownText: 'GitHub gaf geen antwoord toen deze pagina werd gemaakt, dus de bestanden kunnen hier niet worden getoond.',
	beta: 'Dit is een bètaversie: er is weinig bevestigd op een echte console. Gebruik haar niet voor het eerst tijdens een live-uitzending en bewaar eerst je instellingen.',
	betaShort: 'Bètaversie',
	system: 'Systeem',
	family: 'Distributie',
	bsd: 'Welke BSD',
	processor: 'Processor',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Een andere' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Je distributie',
	distributionHint: 'Typ de naam, bijvoorbeeld Ubuntu of Bazzite',
	needsFrom: 'Vereist een versie gebaseerd op {base} {from} of nieuwer.',
	install: { title: 'Het bestand installeren', text: 'Voer dit uit in de map waar je het bestand hebt opgeslagen. Het installeert het bestand en wat het nodig heeft, en werkt zichzelf niet bij.' },
	nix: { title: 'Met Nix', text: 'Er is geen bestand om te downloaden: Nix bouwt het programma uit de broncode van het project. De handleiding toont de NixOS-module, die ook de toegangsregel en de bescherming tegen vastlopen installeert.' },
	more: 'Andere bestanden voor deze computer:',
	processors: { 'x86-64': 'Intel of AMD, 64-bits', arm64: 'ARM, 64-bits', armv7: 'ARM, 32-bits', riscv64: 'RISC-V', x86: 'Intel of AMD, 32-bits' },
	preparing: 'Het bestand voor {name} is in voorbereiding.',
	repository: { title: 'Met je pakketbeheerder', text: `De aanbevolen manier. Deze opdrachten voegen de ondertekende repository van ${NAME} toe en installeren de kant-en-klare versie. Nieuwe versies komen daarna mee met de updates van je systeem.` },
	setup: 'Eén bestand voor elke processor',
	portable: { exe: 'Draagbaar programma', exeText: 'Eén bestand voor een USB-stick of een computer waarop je niets mag installeren. Het bewaart zijn instellingen naast zichzelf.', zip: 'Archief', zipText: 'Ook hier valt niets te installeren, en het bevat ook het opdrachtregelprogramma (bin\\openstentor.exe).' },
	store: 'Ophalen in de Microsoft Store',
	mac: 'Eén app voor Apple silicon en Intel.',
	bsdNote: 'Uitgeprobeerd in een virtuele machine, zonder console. Alleen FreeBSD kan via hidraw een console bereiken; de andere systemen openen de interface met de gesimuleerde console.',
	arch: 'Op Arch bouw je het pakket met het recept uit de repository.',
	source: 'Bouwen vanuit de broncode',
	sourceText: 'Je hebt Rust 1.92 of nieuwer nodig. Voeg --demo toe om het zonder console uit te proberen.',
	checksum: 'Checksum',
	copy: 'Kopiëren',
	copied: 'Gekopieerd',
	next: 'Daarna nog twee dingen',
	steps: [
		{ title: 'Bescherm de console', text: 'De rpm-, deb- en Arch-pakketten installeren een kleine bewaker die voorkomt dat de console vastloopt zodra een programma er niet meer naar luistert: er valt niets in te stellen. De AppImage kan dat niet, lees dus de installatiegids.' },
		{ title: 'Sluit hem aan', text: `Verbind de USB 1-poort van de console met de computer en open ${NAME}. De app vindt de console vanzelf.` }
	],
	guide: 'Installatiehandleiding',
	every: 'Alle bestanden',
	needsScript: 'Alle bestanden staan op de downloadpagina.',
	compatible: {
		title: 'Waarmee het werkt',
		rows: [
			['Console', `${COMPATIBLE}, onderzocht met firmware 1.7.7. De Duo is niet uitgeprobeerd.`],
			['Linux', 'Intel en AMD, 64-bit, met een console geprobeerd. ARM, 32-bit en RISC-V: nooit geprobeerd.'],
			['Windows en macOS', 'Geopend op testmachines, nooit met een console.'],
			['BSD', 'Uitgeprobeerd in een virtuele machine, zonder console.'],
			['Apps op faders', 'Linux met PipeWire.'],
			['Firmware-updates', 'Nog steeds op de console zelf, of met de officiële app.']
		],
		state: `${NAME} is jong en sommige instellingen zijn tot nu toe alleen op een gesimuleerde console geprobeerd. Welke dat zijn, staat punt voor punt in de lijst met functies.`,
		features: 'Lijst met functies',
		tests: 'Testresultaten'
	}
};
