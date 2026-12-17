import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: gratis open source-program til ${COMPATIBLE}`,
	description: `Gratis open source-program, der styrer ${COMPATIBLE} fra Linux: fadere, mix, pads, optagelser og shows. Windows og macOS: under afprøvning.`,
	note: 'Uafhængigt projekt, ikke tilknyttet RØDE.',
	pictured: `${COMPATIBLE} fra RØDE`,
	plain: `${NAME} er et gratis open source-program til at styre din ${COMPATIBLE}.`,
	console: 'Simuleret konsol',
	screen: `Siden for en kanal i ${NAME}: en stor gain-knap sat til 39 dB, omkranset af stemmens niveau, og derefter kilden, mikrofonen og stemmens preset.`,
	film: { skip: 'Spring filmen over', again: 'Se filmen igen' },
	controls: { record: 'Optag', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Fri software til din mixer', title: 'Det lyder\nsom en plan.', text: '' },
		voice: {
			above: 'Mikrofoner',
			title: 'Sig det højt.',
			text: `Vælg din mikrofon og begynd at tale, så fortæller ${NAME}, hvor meget gain den skal have. Fantomstrøm, filtre og kompressor er lige ved siden af, under samme navne som på konsollen.`
		},
		faders: {
			above: 'Fadere',
			title: 'Hånd i hånd.',
			text: 'Skub til en fader på konsollen, og den flytter sig på skærmen. Skub til den på skærmen, og lyden følger med. Alle ni kanaler er der, også de tre, du ikke kan nå med hånden.'
		},
		mixes: {
			above: 'Mix',
			title: 'Hver sin lyd.',
			text: 'Fire par hovedtelefoner, højttalerne, streamen, opkaldet: hver udgang har sit eget mix. Fjern den, der ringer ind, fra det mix, vedkommende selv hører, så forsvinder ekkoet også.'
		},
		pads: {
			above: 'Fireogtres pads',
			title: 'Slag i slag.',
			text: `Giv en pad en fil, klip den til, vælg farven og bestem, hvad et tryk gør. De fleste lydformater virker: ${NAME} konverterer dem til konsollen.`
		},
		record: {
			above: 'Optagelse',
			title: 'Så er den i kassen.',
			text: 'Start og sæt på pause fra konsollen eller computeren, og hent så dine optagelser over på computeren. Kortet bliver, hvor det er.'
		},
		app: {
			above: 'Programmet',
			title: 'Det store billede.',
			text: 'Hver kanal får en hel side, med gainet i midten. Enkelt den første dag: slå én kontakt til, når du vil have EQ og alt det andet.'
		},
		setup: {
			above: 'Shows',
			title: 'Lige hvor du slap.',
			text: 'Hele konsollen er i én fil. Prøv alt, ændr alt, og få så det hele tilbage igen. Adgangskoder er ikke med, medmindre du beder om det.'
		},
		apps: {
			above: 'Computerlyd',
			title: 'Skru ned for spillet, ikke for vennerne.',
			text: `På Linux sender ${NAME} hvert program til den fader, du vælger: musikken på én, spillet på en anden, chatten på en tredje.`
		},
		download: { above: '', title: 'Over til dig.', text: '' }
	},
	channels: ['Stemme', 'Gæst', 'Web', 'Chat', 'Spil', 'Musik']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Kommer snart', file: 'Download til {name}' },
	title: 'Én fil, og den er din.',
	text: 'Ingen konto, ingen tilmelding. Alt bliver på din computer.',
	soonPrivate: 'De første pakker er under forberedelse. Kildekoden udgives sammen med den første version.',
	soonText: `De første pakker er under forberedelse. Indtil da kan ${NAME} bygges fra kildekoden.`,
	unknownText: 'GitHub svarede ikke, da siden blev lavet, så filerne kan ikke vises her.',
	beta: 'Dette er en betaversion: kun lidt er bekræftet på en rigtig konsol. Brug den ikke for første gang under en live-udsendelse, og gem først dine indstillinger.',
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
	needsFrom: 'Kræver en version baseret på {base} {from} eller nyere.',
	install: { title: 'Installér filen', text: 'Kør dette i den mappe, hvor du gemte filen. Det installerer filen og det, den har brug for, og opdaterer sig ikke selv.' },
	nix: { title: 'Med Nix', text: 'Der er ingen fil at hente: Nix bygger programmet ud fra projektets kildekode. Vejledningen viser NixOS-modulet, som også installerer adgangsreglen og beskyttelsen mod fastfrysning.' },
	more: 'Andre filer til denne computer:',
	processors: { 'x86-64': 'Intel eller AMD, 64 bit', arm64: 'ARM, 64 bit', armv7: 'ARM, 32 bit', riscv64: 'RISC-V', x86: 'Intel eller AMD, 32 bit' },
	preparing: 'Filen til {name} er under forberedelse.',
	repository: { title: 'Med din pakkehåndtering', text: `Den anbefalede måde. Disse kommandoer tilføjer det signerede arkiv for ${NAME} og installerer den færdige version. Nye versioner kommer derefter sammen med systemets opdateringer.` },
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
	next: 'Derefter to ting',
	steps: [
		{ title: 'Beskyt konsollen', text: 'Pakkerne til rpm, deb og Arch installerer en lille vagt, der forhindrer konsollen i at fryse, når et program holder op med at lytte til den: Der er intet at indstille. AppImage kan ikke det, så læs installationsvejledningen.' },
		{ title: 'Slut den til', text: `Forbind konsollens USB 1-port med computeren, og åbn ${NAME}. Programmet finder selv konsollen.` }
	],
	guide: 'Installationsguide',
	every: 'Alle filer',
	needsScript: 'Alle filerne ligger på siden med downloads.',
	compatible: {
		title: 'Hvad det virker sammen med',
		rows: [
			['Konsol', `${COMPATIBLE}, undersøgt på firmware 1.7.7. Duo er ikke prøvet.`],
			['Linux', 'Intel og AMD, 64 bit, prøvet med en konsol. ARM, 32 bit og RISC-V: aldrig prøvet.'],
			['Windows og macOS', 'Åbnet på testmaskiner, aldrig med en konsol.'],
			['BSD', 'Prøvet i en virtuel maskine, uden konsol.'],
			['Programmer på fadere', 'Linux med PipeWire.'],
			['Firmwareopdateringer', 'Sker stadig på konsollen eller med det officielle program.']
		],
		state: `${NAME} er ungt, og nogle indstillinger er kun prøvet på en simuleret konsol. Listen over funktioner viser hvilke, punkt for punkt.`,
		features: 'Liste over funktioner',
		tests: 'Testresultater'
	}
};
