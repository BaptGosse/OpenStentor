import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: gratis open source-program til ${COMPATIBLE}`,
	description: `Gratis open source-program til at styre ${COMPATIBLE} fra Linux: mikrofoner, fadere, mix, pads, optagelser. Windows og macOS: stadig under afprøvning.`,
	note: 'Uafhængigt projekt, ikke tilknyttet RØDE.',
	pictured: `${COMPATIBLE} fra RØDE`,
	plain: `${NAME} er et gratis open source-program til at styre din ${COMPATIBLE}.`,
	console: 'Simuleret konsol',
	screen: `Siden for en kanal i ${NAME}: en stor gain-knap sat til 39 dB, omkranset af stemmens niveau, og derefter kilden, mikrofonen og stemmens preset.`,
	film: { skip: 'Spring filmen over', again: 'Se filmen igen' },
	controls: { record: 'Optag', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Det lyder\nsom en plan.', text: `Et gratis open source-program til ${COMPATIBLE}` },
		voice: {
			title: 'Indstil din mikrofon',
			text: `Vælg din mikrofonmodel og begynd at tale: ${NAME} foreslår et gain. 48 V-kontakten, filtrene og kompressoren ligger på samme side, under de samme navne som på konsollen.`
		},
		faders: {
			title: 'Flyt faderne fra begge sider',
			text: 'Flytter du en fader på konsollen, flytter den sig også på skærmen. Flytter du den på skærmen, følger lyden med. De tre virtuelle fadere er tegnet ved siden af de seks rigtige.'
		},
		mixes: {
			title: 'Bestem, hvad hver især hører',
			text: 'Hovedtelefoner, højttalere, stream, opkald: Hver udgang har sit eget mix. Hører en gæst et ekko af sin egen stemme, så tag den ud af det mix, vedkommende får tilbage.'
		},
		pads: {
			title: '64 pads at fylde',
			text: `Vælg en fil på din computer, klip den til, og giv padden en farve. Om det er MP3, FLAC eller noget andet, konverterer ${NAME} den til konsollen.`
		},
		obs: {
			title: 'Styr OBS fra konsollen',
			text: 'En pad sender en scene i luften og bliver ved med at lyse, så længe den ses. En anden starter streamen eller optagelsen, og en fader styrer lydstyrken for en kilde i OBS.'
		},
		everywhere: {
			title: 'Send konsollens lyd ud overalt',
			text: 'Til en netradio eller til alle apparater i huset, med konsollens mix eller dit eget.'
		},
		guests: {
			title: 'Få en gæst med via et link',
			text: 'Gæsten åbner det i sin browser, uden konto og uden at installere noget, og stemmen kommer ind på en fader. Kontrolrummet svarer over samtaleanlægget.'
		},
		record: {
			title: 'Kopier optagelser, kortet bliver siddende',
			text: 'Start optagelsen fra computeren eller fra konsollen, og kopier så filerne over USB-kablet.'
		},
		app: {
			title: 'Én side for hver kanal',
			text: 'Tilstanden Enkel viser gain, mikrofon og et preset. Avanceret tilføjer EQ, kompressor og alt det andet.'
		},
		setup: {
			title: 'Hele konsollen i én fil',
			text: 'Når du er glad for, hvordan kanaler, mix og pads er indstillet, kan du gemme det hele. Senere kan du sammenligne det eller hente det tilbage. Adgangskoder er ikke med, medmindre du beder om det.'
		},
		apps: {
			title: 'Skru ned for spillet, ikke for vennerne.',
			text: 'På Linux kan hvert program få sin egen fader, musikken på én og Discord på en anden.'
		},
		download: { title: `Download ${NAME}`, text: '' }
	},
	obs: { scenes: ['Kamera', 'Spil', 'Skærm', 'Pause'], live: 'I luften' },
	everywhere: {
		places: [
			['Netradio', 'Icecast, SHOUTcast, AzuraCast'],
			['Lokalt netværk', 'VLC, VBAN, RTSP, NDI®'],
			['Telefon', 'et link, der åbnes i browseren'],
			['OBS', 'hver kanal på sit eget spor, med sit navn']
		],
		notice: 'NDI® er et registreret varemærke tilhørende Vizrt NDI AB.',
		guides: 'Vejledninger trin for trin'
	},
	channels: ['Stemme', 'Gæst', 'Web', 'Chat', 'Spil', 'Musik']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Kommer snart', file: 'Download til {name}' },
	title: 'Filen til dit system',
	text: 'Du behøver ikke oprette en konto, og dine indstillinger bliver på din computer.',
	soonPrivate: 'De første pakker er under forberedelse. Kildekoden udgives sammen med den første version.',
	soonText: `De første pakker er under forberedelse. Indtil da kan du bygge ${NAME} fra kildekoden.`,
	unknownText: 'GitHub svarede ikke, da siden blev lavet, så listen over filer mangler.',
	beta: 'Det her er en beta, og kun lidt af den er prøvet på en rigtig konsol endnu. Start den ikke for første gang under en live-udsendelse, og gem først dine indstillinger.',
	betaShort: 'Betaversion',
	system: 'System',
	family: 'Distribution',
	bsd: 'Hvilken BSD',
	processor: 'Processor',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'En anden' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Din distribution',
	distributionHint: 'Skriv dens navn, for eksempel Ubuntu eller Bazzite',
	needsFrom: 'Mindst {base} {from}.',
	install: { title: 'Installér filen', text: 'Kør dette i den mappe, hvor du gemte filen. Det installerer filen og det, den har brug for, og opdaterer sig ikke selv.' },
	nix: { title: 'Med Nix', text: 'Der er ingen fil at hente: Nix bygger programmet ud fra projektets kildekode. Vejledningen viser NixOS-modulet, som også installerer adgangsreglen og beskyttelsen mod fastfrysning.' },
	more: 'Andre filer til denne computer:',
	processors: { 'x86-64': 'Intel eller AMD, 64 bit', arm64: 'ARM, 64 bit', armv7: 'ARM, 32 bit', riscv64: 'RISC-V', x86: 'Intel eller AMD, 32 bit' },
	preparing: 'Filen til {name} er under forberedelse.',
	repository: { title: 'Med din pakkehåndtering', text: `Det er den anbefalede måde. Disse kommandoer tilføjer det signerede arkiv på packages.baptgosse.eu, som også har andre programmer, og installerer en færdig version. Opdateringer kommer derefter sammen med dem til dit system.` },
	setup: 'Én fil til alle processorer',
	portable: { exe: 'Bærbart program', exeText: 'Én fil til en USB-nøgle eller en computer, hvor du ikke må installere noget. Det gemmer sine indstillinger ved siden af sig selv.', zip: 'Arkiv', zipText: 'Der er heller intet at installere, og det indeholder også kommandolinjeprogrammet (bin\\openstentor.exe).' },
	store: 'Hent det i Microsoft Store',
	mac: 'Ét program til både Apple silicon og Intel.',
	bsdNote: 'Prøvet i en virtuel maskine, uden konsol. Kun FreeBSD kan nå en konsol, via hidraw; de andre systemer åbner brugerfladen med den simulerede konsol.',
	arch: 'På Arch bygger du pakken ud fra opskriften i projektets repository.',
	source: 'Byg det fra kildekoden',
	sourceText: 'Du skal bruge Rust 1.92 eller nyere. Tilføj --demo for at prøve det uden en konsol.',
	checksum: 'Kontrolsum',
	copy: 'Kopier',
	copied: 'Kopieret',
	next: 'Efter installationen',
	steps: [
		{ title: 'Beskyt konsollen', text: 'Konsollen kan fryse, når et program holder op med at lytte til den. Pakkerne til rpm, deb og Arch installerer en lille vagt, der forhindrer det, så du skal ikke indstille noget. AppImage kan ikke installere den: Følg i så fald installationsguiden.' },
		{ title: 'Slut konsollen til', text: `Forbind dens USB 1-port med computeren, og åbn ${NAME}, som selv finder konsollen.` }
	],
	guide: 'Installationsguide',
	every: 'Alle filer',
	needsScript: 'Alle filerne ligger på siden med downloads.',
	compatible: {
		title: 'Kompatibilitet',
		rows: [
			['Konsol', `${COMPATIBLE}, undersøgt på firmware 1.7.7. Duo er ikke prøvet.`],
			['Linux', 'Intel og AMD, 64 bit, prøvet med en konsol. ARM, 32 bit og RISC-V: aldrig prøvet.'],
			['Windows og macOS', 'Åbnet på testmaskiner, aldrig med en konsol.'],
			['BSD', 'Prøvet i en virtuel maskine, uden konsol.'],
			['Programmer på fadere', 'Linux med PipeWire.'],
			['Firmwareopdateringer', 'Sker stadig på konsollen eller med det officielle program.']
		],
		state: `${NAME} er stadig ung, og nogle af indstillingerne er kun prøvet på en simuleret konsol. Listen over funktioner viser, hvilke.`,
		features: 'Liste over funktioner',
		tests: 'Testresultater'
	}
};
