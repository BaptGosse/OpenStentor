import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: gratis opensource-app voor de ${COMPATIBLE}`,
	description: `Gratis opensource-app om de ${COMPATIBLE} vanaf Linux te bedienen: microfoons, faders, mixes, pads, opnames. Windows en macOS: nog in test.`,
	note: 'Onafhankelijk project, niet gelieerd aan RØDE.',
	pictured: `${COMPATIBLE} van RØDE`,
	plain: `${NAME} is een gratis opensource-app om je ${COMPATIBLE} te bedienen.`,
	console: 'Gesimuleerde console',
	screen: `De pagina van een kanaal in ${NAME}: een grote gainknop op 39 dB, omringd door het niveau van de stem, dan de bron, de microfoon en de stempreset.`,
	film: { skip: 'Film overslaan', again: 'Film opnieuw bekijken' },
	controls: { record: 'Opnemen', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Klinkt als\neen plan.', text: `Een gratis opensource-app voor de ${COMPATIBLE}` },
		voice: {
			title: 'Stel je microfoon in',
			text: `Kies je type microfoon en begin te praten: ${NAME} stelt een gain voor. De 48 V-schakelaar, de filters en de compressor staan op dezelfde pagina, met dezelfde namen als op de console.`
		},
		faders: {
			title: 'Beweeg de faders van beide kanten',
			text: 'Beweeg je een fader op de console, dan beweegt hij ook op het scherm. Beweeg je hem op het scherm, dan volgt het geluid. De drie virtuele faders staan naast de zes echte.'
		},
		mixes: {
			title: 'Bepaal wat ieder hoort',
			text: 'Koptelefoons, speakers, stream, gesprekken: elke uitgang heeft zijn eigen mix. Hoort een gast zijn eigen stem als echo, haal die dan uit de mix die hij terugkrijgt.'
		},
		pads: {
			title: '64 pads om te vullen',
			text: `Kies een bestand op je computer, knip het bij en geef de pad een kleur. MP3, FLAC of iets anders: ${NAME} zet het om voor de console.`
		},
		obs: {
			title: 'Bedien OBS vanaf de console',
			text: 'Een pad zet een scène in de uitzending en blijft branden zolang die te zien is. Een andere start de stream of de opname, en een fader regelt het volume van een bron in OBS.'
		},
		everywhere: {
			title: 'Stuur het geluid van de console overal heen',
			text: 'Naar een internetradio of naar elk apparaat in huis, met de mix van de console of je eigen mix.'
		},
		guests: {
			title: 'Haal een gast erbij met een link',
			text: 'Je gast opent de link in de browser, zonder account en zonder installatie, en de stem komt binnen op een fader. De regie praat terug via de intercom.'
		},
		record: {
			title: 'Opnames kopiëren, kaart blijft zitten',
			text: 'Start de opname vanaf de computer of vanaf de console en kopieer de bestanden daarna via de USB-kabel.'
		},
		app: {
			title: 'Eén pagina per kanaal',
			text: 'In de modus Basis zie je de gain, de microfoon en een preset. Expert voegt de EQ, de compressor en al het andere toe.'
		},
		setup: {
			title: 'De hele console in één bestand',
			text: 'Staan de kanalen, mixes en pads zoals je ze wilt, bewaar dan alles. Later kun je het vergelijken of terugzetten. Wachtwoorden blijven erbuiten, tenzij je erom vraagt.'
		},
		apps: {
			title: 'Zet de game zachter, niet je vrienden.',
			text: 'Op Linux kan elke app een eigen fader krijgen, de muziek op de ene en Discord op een andere.'
		},
		download: { title: `${NAME} downloaden`, text: '' }
	},
	obs: { scenes: ['Camera', 'Game', 'Scherm', 'Pauze'], live: 'Live' },
	everywhere: {
		places: [
			['Internetradio', 'Icecast, SHOUTcast, AzuraCast'],
			['Lokaal netwerk', 'VLC, VBAN, RTSP, NDI®'],
			['Telefoon', 'een link om in de browser te openen'],
			['OBS', 'elk kanaal op zijn eigen spoor, met zijn naam']
		],
		notice: 'NDI® is een gedeponeerd handelsmerk van Vizrt NDI AB.',
		guides: 'Handleidingen stap voor stap'
	},
	channels: ['Stem', 'Gast', 'Web', 'Chat', 'Game', 'Muziek']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Downloaden', soon: 'Binnenkort beschikbaar', file: 'Download voor {name}' },
	title: 'Het bestand voor jouw systeem',
	text: 'Je hoeft geen account aan te maken en je instellingen blijven op je computer.',
	soonText: `De eerste pakketten worden voorbereid. Tot die tijd kun je ${NAME} zelf bouwen vanuit de broncode.`,
	soonPrivate: 'De eerste pakketten worden voorbereid. De broncode wordt met de eerste versie gepubliceerd.',
	unknownText: 'GitHub gaf geen antwoord toen deze pagina werd gemaakt, dus de lijst met bestanden ontbreekt.',
	beta: 'Dit is een bèta, en er is nog weinig van op een echte console geprobeerd. Start de app niet voor het eerst tijdens een live-uitzending en bewaar eerst je instellingen.',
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
	needsFrom: 'Minimaal {base} {from}.',
	install: { title: 'Het bestand installeren', text: 'Voer dit uit in de map waar je het bestand hebt opgeslagen. Het installeert het bestand en wat het nodig heeft, en werkt zichzelf niet bij.' },
	nix: { title: 'Met Nix', text: 'Er is geen bestand om te downloaden: Nix bouwt het programma uit de broncode van het project. De handleiding toont de NixOS-module, die ook de toegangsregel en de bescherming tegen vastlopen installeert.' },
	more: 'Andere bestanden voor deze computer:',
	processors: { 'x86-64': 'Intel of AMD, 64-bits', arm64: 'ARM, 64-bits', armv7: 'ARM, 32-bits', riscv64: 'RISC-V', x86: 'Intel of AMD, 32-bits' },
	preparing: 'Het bestand voor {name} is in voorbereiding.',
	repository: { title: 'Met je pakketbeheerder', text: `Dit is de aanbevolen manier. Deze opdrachten voegen de ondertekende repository van packages.baptgosse.eu toe, waar ook andere programma’s in staan, en installeren een kant-en-klare versie. Updates komen daarna mee met die van je systeem.` },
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
	next: 'Na de installatie',
	steps: [
		{ title: 'Bescherm de console', text: 'De console kan vastlopen als een programma er niet meer naar luistert. De rpm-, deb- en Arch-pakketten installeren een kleine bewaker die dat voorkomt, je hoeft niets in te stellen. De AppImage kan die niet installeren: volg dan de installatiehandleiding.' },
		{ title: 'Sluit de console aan', text: `Verbind de USB 1-poort met de computer en open ${NAME}, dat de console vanzelf vindt.` }
	],
	guide: 'Installatiehandleiding',
	every: 'Alle bestanden',
	needsScript: 'Alle bestanden staan op de downloadpagina.',
	compatible: {
		title: 'Compatibiliteit',
		rows: [
			['Console', `${COMPATIBLE}, onderzocht met firmware 1.7.7. De Duo is niet uitgeprobeerd.`],
			['Linux', 'Intel en AMD, 64-bit, met een console geprobeerd. ARM, 32-bit en RISC-V: nooit geprobeerd.'],
			['Windows en macOS', 'Geopend op testmachines, nooit met een console.'],
			['BSD', 'Uitgeprobeerd in een virtuele machine, zonder console.'],
			['Apps op faders', 'Linux met PipeWire.'],
			['Firmware-updates', 'Nog steeds op de console zelf, of met de officiële app.']
		],
		state: `${NAME} is nog jong, en een deel van de instellingen is alleen op een gesimuleerde console geprobeerd. In de lijst met functies staat welke.`,
		features: 'Lijst met functies',
		tests: 'Testresultaten'
	}
};
