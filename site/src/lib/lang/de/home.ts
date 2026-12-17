import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: kostenlose Open-Source-App für den ${COMPATIBLE}`,
	description: `Kostenlose Open-Source-App, die den ${COMPATIBLE} unter Linux steuert: Fader, Mixe, Pads, Aufnahmen und Shows. Windows und macOS: in Erprobung.`,
	note: 'Unabhängiges Projekt, nicht mit RØDE verbunden.',
	pictured: `${COMPATIBLE} von RØDE`,
	plain: `${NAME} ist eine kostenlose Open-Source-App zur Steuerung deines ${COMPATIBLE}.`,
	console: 'Simulierte Konsole',
	screen: `Die Seite eines Kanals in ${NAME}: ein großer Gain-Regler auf 39 dB, umgeben vom Pegel der Stimme, dann die Quelle, das Mikrofon und das Stimm-Preset.`,
	film: { skip: 'Film überspringen', again: 'Film noch einmal ansehen' },
	controls: { record: 'Aufnehmen', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Freie Software für dein Mischpult', title: 'Klingt nach\neinem Plan.', text: '' },
		voice: {
			above: 'Mikrofone',
			title: 'Sprich dich aus.',
			text: `Wähl dein Mikrofon, sprich los, und ${NAME} sagt dir, wie viel Gain es braucht. Phantomspeisung, Filter und Kompressor liegen gleich daneben, unter denselben Namen wie an der Konsole.`
		},
		faders: {
			above: 'Fader',
			title: 'Hand in Hand.',
			text: 'Schieb einen Fader an der Konsole, und er bewegt sich auf dem Bildschirm. Schieb ihn auf dem Bildschirm, und der Ton folgt. Alle neun Kanäle sind da, auch die drei, die du nicht mit der Hand erreichst.'
		},
		mixes: {
			above: 'Mixe',
			title: 'Für jedes Ohr ein Mix.',
			text: 'Vier Kopfhörer, die Lautsprecher, der Stream, der Anruf: Jeder Ausgang hat seinen eigenen Mix. Nimm die Person am Telefon aus dem Mix, den sie selbst hört, und ihr Echo ist auch weg.'
		},
		pads: {
			above: 'Vierundsechzig Pads',
			title: 'Schlag auf Schlag.',
			text: `Gib einem Pad eine Datei, schneide sie zu, wähle die Farbe und lege fest, was ein Druck auslöst. Die meisten Audioformate funktionieren: ${NAME} wandelt sie für die Konsole um.`
		},
		record: {
			above: 'Aufnahme',
			title: 'Im Kasten.',
			text: 'Starte und pausiere von beiden Seiten aus und hol deine Aufnahmen dann auf den Computer. Die Karte bleibt, wo sie ist.'
		},
		app: {
			above: 'Die App',
			title: 'Mehr Überblick.',
			text: 'Jeder Kanal bekommt eine ganze Seite, mit dem Gain in der Mitte. Am ersten Tag ganz einfach: Mit einem Schalter holst du den Equalizer und alles andere dazu, wenn du es brauchst.'
		},
		setup: {
			above: 'Shows',
			title: 'Als wäre nichts gewesen.',
			text: 'Die ganze Konsole passt in eine Datei. Probier alles aus, stell alles um und hol dann alles zurück. Passwörter sind nur dabei, wenn du es verlangst.'
		},
		apps: {
			above: 'Ton vom Computer',
			title: 'Das Spiel leiser, die Freunde nicht.',
			text: `Unter Linux schickt ${NAME} jede Anwendung auf den Fader deiner Wahl: die Musik auf den einen, das Spiel auf den nächsten, den Chat auf den dritten.`
		},
		download: { above: '', title: 'Du bist dran.', text: '' }
	},
	channels: ['Stimme', 'Gast', 'Web', 'Chat', 'Spiel', 'Musik']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Bald verfügbar', file: 'Download für {name}' },
	title: 'Eine Datei, und sie gehört dir.',
	text: 'Kein Konto, keine Anmeldung. Alles bleibt auf deinem Computer.',
	soonText: `Die ersten Pakete sind in Vorbereitung. Bis dahin lässt sich ${NAME} aus dem Quellcode bauen.`,
	soonPrivate: 'Die ersten Pakete sind in Vorbereitung. Der Quellcode wird mit der ersten Version veröffentlicht.',
	unknownText: 'GitHub hat nicht geantwortet, als diese Seite erstellt wurde, deshalb lassen sich die Dateien hier nicht auflisten.',
	beta: 'Dies ist eine Beta-Version: Nur wenig davon wurde an einer echten Konsole bestätigt. Benutze sie nicht zum ersten Mal während einer Live-Sendung, und sichere zuerst deine Einstellungen.',
	betaShort: 'Betaversion',
	system: 'Betriebssystem',
	family: 'Distribution',
	bsd: 'Welches BSD',
	processor: 'Prozessor',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Eine andere' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Deine Distribution',
	distributionHint: 'Gib den Namen ein, zum Beispiel Ubuntu oder Bazzite',
	needsFrom: 'Benötigt eine Version auf Basis von {base} {from} oder neuer.',
	install: { title: 'Die Datei installieren', text: 'Führe dies in dem Ordner aus, in dem du die Datei gespeichert haben. Es installiert die Datei und das, was sie braucht, und aktualisiert sich nicht von selbst.' },
	nix: { title: 'Mit Nix', text: 'Es gibt keine Datei zum Herunterladen: Nix baut das Programm aus dem Quellcode des Projekts. Die Anleitung zeigt das NixOS-Modul, das auch die Zugriffsregel und den Schutz vor dem Einfrieren installiert.' },
	more: 'Weitere Dateien für diesen Rechner:',
	processors: { 'x86-64': 'Intel oder AMD, 64 Bit', arm64: 'ARM, 64 Bit', armv7: 'ARM, 32 Bit', riscv64: 'RISC-V', x86: 'Intel oder AMD, 32 Bit' },
	preparing: 'Die Datei für {name} ist in Vorbereitung.',
	repository: { title: 'Mit deinem Paketmanager', text: `Der empfohlene Weg. Diese Befehle fügen das signierte Repository von ${NAME} hinzu und installieren die fertig gebaute Version. Neue Versionen kommen dann mit den Updates deines Systems.` },
	setup: 'Eine Datei für jeden Prozessor',
	portable: { exe: 'Portables Programm', exeText: 'Eine einzelne Datei für einen USB-Stick oder einen Computer, auf dem du nichts installieren darfst. Es speichert seine Einstellungen neben sich.', zip: 'Archiv', zipText: 'Ebenfalls ohne Installation, und es enthält auch das Kommandozeilenprogramm (bin\\openstentor.exe).' },
	store: 'Im Microsoft Store holen',
	mac: 'Eine App für Apple Silicon und Intel.',
	bsdNote: 'In einer virtuellen Maschine ausprobiert, ohne Konsole. Nur FreeBSD kann über hidraw eine Konsole erreichen; die anderen Systeme öffnen die Oberfläche mit der simulierten Konsole.',
	arch: 'Unter Arch baust du das Paket mit dem Rezept aus dem Repository.',
	source: 'Aus dem Quellcode bauen',
	sourceText: 'Du brauchst Rust 1.92 oder neuer. Mit --demo probierst du es ohne Konsole aus.',
	checksum: 'Prüfsumme',
	copy: 'Kopieren',
	copied: 'Kopiert',
	next: 'Danach zwei Dinge',
	steps: [
		{ title: 'Konsole schützen', text: 'Die Pakete für rpm, deb und Arch installieren einen kleinen Wächter, der die Konsole vor dem Einfrieren bewahrt, wenn ihr kein Programm mehr zuhört: Du musst nichts einstellen. Das AppImage kann das nicht, lies die Installationsanleitung.' },
		{ title: 'Anschließen', text: `Verbinde den USB-1-Anschluss der Konsole mit dem Computer und öffne ${NAME}. Die Konsole wird von selbst gefunden.` }
	],
	guide: 'Installationsanleitung',
	every: 'Alle Dateien',
	needsScript: 'Alle Dateien findest du auf der Download-Seite.',
	compatible: {
		title: 'Womit es funktioniert',
		rows: [
			['Konsole', `${COMPATIBLE}, untersucht mit der Firmware 1.7.7. Der Duo wurde nicht ausprobiert.`],
			['Linux', 'Intel und AMD, 64 Bit, mit einer Konsole erprobt. ARM, 32 Bit und RISC-V: noch nie erprobt.'],
			['Windows und macOS', 'Auf Testrechnern geöffnet, noch nie mit einer Konsole.'],
			['BSD', 'In einer virtuellen Maschine ausprobiert, ohne Konsole.'],
			['Anwendungen auf Fadern', 'Linux mit PipeWire.'],
			['Firmware-Updates', 'Weiterhin an der Konsole oder mit der offiziellen App.']
		],
		state: `${NAME} ist noch jung, und manche Einstellungen wurden bisher nur an einer simulierten Konsole ausprobiert. Welche das sind, sagt die Liste der Funktionen, Punkt für Punkt.`,
		features: 'Liste der Funktionen',
		tests: 'Testergebnisse'
	}
};
