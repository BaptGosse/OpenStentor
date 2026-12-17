import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: kostenlose Open-Source-App für den ${COMPATIBLE}`,
	description: `Kostenlose Open-Source-App, die den ${COMPATIBLE} unter Linux steuert: Mikrofone, Fader, Mixe, Pads, Aufnahmen. Windows und macOS: noch in Erprobung.`,
	note: 'Unabhängiges Projekt, nicht mit RØDE verbunden.',
	pictured: `${COMPATIBLE} von RØDE`,
	plain: `${NAME} ist eine kostenlose Open-Source-App zur Steuerung deines ${COMPATIBLE}.`,
	console: 'Simulierte Konsole',
	screen: `Die Seite eines Kanals in ${NAME}: ein großer Gain-Regler auf 39 dB, umgeben vom Pegel der Stimme, dann die Quelle, das Mikrofon und das Stimm-Preset.`,
	film: { skip: 'Film überspringen', again: 'Film noch einmal ansehen' },
	controls: { record: 'Aufnehmen', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Klingt nach\neinem Plan.', text: `Kostenlose Open-Source-App für den ${COMPATIBLE}` },
		voice: {
			title: 'Mikrofon einstellen',
			text: `Wähl dein Mikrofonmodell aus und sprich los: ${NAME} schlägt dir einen Gain vor. Der 48-V-Schalter, die Filter und der Kompressor sind auf derselben Seite, unter denselben Namen wie an der Konsole.`
		},
		faders: {
			title: 'Fader von beiden Seiten bewegen',
			text: 'Bewegst du einen Fader an der Konsole, bewegt er sich auch auf dem Bildschirm. Bewegst du ihn auf dem Bildschirm, folgt der Ton. Die drei virtuellen Fader sind neben den sechs echten gezeichnet.'
		},
		mixes: {
			title: 'Lege fest, was jeder hört',
			text: 'Kopfhörer, Lautsprecher, Stream, Anrufe: Jeder Ausgang hat seinen eigenen Mix. Hört ein Gast sich selbst als Echo, nimm seine Stimme aus dem Mix, den er zurückbekommt.'
		},
		pads: {
			title: '64 Pads zum Belegen',
			text: `Such eine Datei auf deinem Computer aus, schneide sie zu und gib dem Pad eine Farbe. Ob MP3, FLAC oder etwas anderes: ${NAME} wandelt sie für die Konsole um.`
		},
		record: {
			title: 'Aufnahmen kopieren, Karte bleibt drin',
			text: 'Starte die Aufnahme am Computer oder an der Konsole und kopiere die Dateien dann über das USB-Kabel.'
		},
		app: {
			title: 'Eine Seite pro Kanal',
			text: 'Der Modus Einfach zeigt Gain, Mikrofon und ein Preset. Mit Erweitert kommen der EQ, der Kompressor und alles andere dazu.'
		},
		setup: {
			title: 'Die ganze Konsole in einer Datei',
			text: 'Wenn dir gefällt, wie Kanäle, Mixe und Pads eingestellt sind, speichere alles. Später kannst du es vergleichen oder zurückholen. Passwörter sind nur dabei, wenn du es verlangst.'
		},
		apps: {
			title: 'Das Spiel leiser, nicht die Freunde.',
			text: 'Unter Linux kann jede Anwendung ihren eigenen Fader bekommen, die Musik auf einem und Discord auf einem anderen.'
		},
		download: { title: `${NAME} herunterladen`, text: '' }
	},
	channels: ['Stimme', 'Gast', 'Web', 'Chat', 'Spiel', 'Musik']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Bald verfügbar', file: 'Download für {name}' },
	title: 'Die Datei für dein System',
	text: 'Du musst kein Konto anlegen. Die Anwendung sendet nichts, deine Einstellungen bleiben also auf deinem Computer.',
	soonText: `Die ersten Pakete sind in Vorbereitung. Bis dahin kannst du ${NAME} aus dem Quellcode bauen.`,
	soonPrivate: 'Die ersten Pakete sind in Vorbereitung. Der Quellcode wird mit der ersten Version veröffentlicht.',
	unknownText: 'GitHub hat nicht geantwortet, als diese Seite erstellt wurde, deshalb fehlt die Liste der Dateien.',
	beta: 'Das ist eine Beta, und bisher wurde nur wenig davon an einer echten Konsole ausprobiert. Starte sie nicht zum ersten Mal während einer Live-Sendung und sichere vorher deine Einstellungen.',
	betaShort: 'Betaversion',
	system: 'Betriebssystem',
	family: 'Distribution',
	processor: 'Prozessor',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS' },
	families: { fedora: 'Fedora', debian: 'Debian, Ubuntu', arch: 'Arch', other: 'Eine andere' },
	processors: { 'x86-64': 'Intel oder AMD, 64 Bit', arm64: 'ARM, 64 Bit', armv7: 'ARM, 32 Bit', riscv64: 'RISC-V', x86: 'Intel oder AMD, 32 Bit' },
	preparing: 'Die Datei für {name} ist in Vorbereitung.',
	repository: { title: 'Mit deinem Paketmanager', text: `Das ist der empfohlene Weg. Diese Befehle fügen das signierte Repository von ${NAME} hinzu und installieren eine fertig gebaute Version. Updates kommen dann mit denen deines Systems.` },
	setup: 'Eine Datei für jeden Prozessor',
	store: 'Im Microsoft Store holen',
	mac: 'Eine App für Apple Silicon und Intel.',
	arch: 'Unter Arch baust du das Paket mit dem Rezept aus dem Repository.',
	source: 'Aus dem Quellcode bauen',
	sourceText: 'Du brauchst Rust 1.92 oder neuer. Mit --demo probierst du es ohne Konsole aus.',
	checksum: 'Prüfsumme',
	copy: 'Kopieren',
	copied: 'Kopiert',
	next: 'Nach der Installation',
	steps: [
		{ title: 'Konsole schützen', text: 'Die Konsole kann einfrieren, wenn ein Programm nicht mehr auf sie hört. Die Pakete für rpm, deb und Arch installieren einen kleinen Wächter, der das verhindert, du musst nichts einstellen. Das AppImage kann ihn nicht installieren: Folge dann der Installationsanleitung.' },
		{ title: 'Konsole anschließen', text: `Verbinde ihren USB-1-Anschluss mit dem Computer und öffne ${NAME}, das sie von selbst findet.` }
	],
	guide: 'Installationsanleitung',
	every: 'Alle Dateien',
	needsScript: 'Alle Dateien findest du auf der Download-Seite.',
	compatible: {
		title: 'Kompatibilität',
		rows: [
			['Konsole', `${COMPATIBLE}, untersucht mit der Firmware 1.7.7. Der Duo wurde nicht ausprobiert.`],
			['Linux', 'Intel und AMD, 64 Bit, mit einer Konsole erprobt. ARM, 32 Bit und RISC-V: noch nie erprobt.'],
			['Windows und macOS', 'Auf Testrechnern geöffnet, noch nie mit einer Konsole.'],
			['Anwendungen auf Fadern', 'Linux mit PipeWire.'],
			['Firmware-Updates', 'Weiterhin an der Konsole oder mit der offiziellen App.']
		],
		state: `${NAME} ist noch jung, und manche Einstellungen wurden bisher nur an einer simulierten Konsole ausprobiert. Welche, steht in der Liste der Funktionen.`,
		features: 'Liste der Funktionen',
		tests: 'Testergebnisse'
	}
};
