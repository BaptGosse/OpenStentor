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
		obs: {
			title: 'Steuere OBS von der Konsole aus',
			text: 'Ein Pad bringt eine Szene auf Sendung und leuchtet, solange sie zu sehen ist. Ein anderes startet den Stream oder die Aufnahme, und ein Fader regelt die Lautstärke einer Quelle in OBS.'
		},
		everywhere: {
			title: 'Schick den Klang der Konsole überallhin',
			text: 'An ein Internetradio oder an jedes Gerät im Haus, mit dem Mix der Konsole oder deinem eigenen.'
		},
		guests: {
			title: 'Hol einen Gast mit einem Link dazu',
			text: 'Er öffnet ihn im Browser, ohne Konto und ohne Installation, und seine Stimme kommt auf einem Fader an. Die Regie antwortet dir über die Sprechanlage.'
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
	obs: { scenes: ['Kamera', 'Spiel', 'Bildschirm', 'Pause'], live: 'Auf Sendung' },
	everywhere: {
		places: [
			['Internetradio', 'Icecast, SHOUTcast, AzuraCast'],
			['Lokales Netzwerk', 'VLC, VBAN, RTSP, NDI®'],
			['Handy', 'ein Link, der sich im Browser öffnet'],
			['OBS', 'jeder Kanal auf seiner Spur, mit seinem Namen']
		],
		notice: 'NDI® ist eine eingetragene Marke der Vizrt NDI AB.',
		guides: 'Anleitungen Schritt für Schritt'
	},
	channels: ['Stimme', 'Gast', 'Web', 'Chat', 'Spiel', 'Musik']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Download', soon: 'Bald verfügbar', file: 'Download für {name}' },
	title: 'Die Datei für dein System',
	text: 'Du musst kein Konto anlegen, und deine Einstellungen bleiben auf deinem Computer.',
	soonText: `Die ersten Pakete sind in Vorbereitung. Bis dahin kannst du ${NAME} aus dem Quellcode bauen.`,
	soonPrivate: 'Die ersten Pakete sind in Vorbereitung. Der Quellcode wird mit der ersten Version veröffentlicht.',
	unknownText: 'GitHub hat nicht geantwortet, als diese Seite erstellt wurde, deshalb fehlt die Liste der Dateien.',
	beta: 'Das ist eine Beta, und bisher wurde nur wenig davon an einer echten Konsole ausprobiert. Starte sie nicht zum ersten Mal während einer Live-Sendung und sichere vorher deine Einstellungen.',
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
	needsFrom: 'Mindestens {base} {from}.',
	install: { title: 'Die Datei installieren', text: 'Führe dies in dem Ordner aus, in dem du die Datei gespeichert hast. Es installiert die Datei und das, was sie braucht, und aktualisiert sich nicht von selbst.' },
	nix: { title: 'Mit Nix', text: 'Es gibt keine Datei zum Herunterladen: Nix baut das Programm aus dem Quellcode des Projekts. Die Anleitung zeigt das NixOS-Modul, das auch die Zugriffsregel und den Schutz vor dem Einfrieren installiert.' },
	more: 'Weitere Dateien für diesen Rechner:',
	processors: { 'x86-64': 'Intel oder AMD, 64 Bit', arm64: 'ARM, 64 Bit', armv7: 'ARM, 32 Bit', riscv64: 'RISC-V', x86: 'Intel oder AMD, 32 Bit' },
	preparing: 'Die Datei für {name} ist in Vorbereitung.',
	repository: { title: 'Mit deinem Paketmanager', text: `Das ist der empfohlene Weg. Diese Befehle fügen das signierte Repository von packages.baptgosse.eu hinzu, das auch andere Programme ausliefert, und installieren eine fertig gebaute Version. Updates kommen dann mit denen deines Systems.` },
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
			['BSD', 'In einer virtuellen Maschine ausprobiert, ohne Konsole.'],
			['Anwendungen auf Fadern', 'Linux mit PipeWire.'],
			['Firmware-Updates', 'Weiterhin an der Konsole oder mit der offiziellen App.']
		],
		state: `${NAME} ist noch jung, und manche Einstellungen wurden bisher nur an einer simulierten Konsole ausprobiert. Welche, steht in der Liste der Funktionen.`,
		features: 'Liste der Funktionen',
		tests: 'Testergebnisse'
	}
};
