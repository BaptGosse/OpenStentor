import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Anleitungen',
	guidesIntro: `Kurze Antworten auf die Fragen, die sich stellen, wenn du einen ${COMPATIBLE} an einen Computer anschließt, meistens unter Linux. Sie helfen auch ohne ${NAME}.`,
	home: 'Startseite',
	onThisPage: 'Auf dieser Seite',
	questions: 'Häufige Fragen',
	related: 'Weitere Anleitungen',
	checkedOn: 'Zuletzt geprüft: {date}.',
	independence: `${NAME} ist ein unabhängiges Projekt. Es ist nicht mit RØDE Microphones verbunden und wird von diesem Unternehmen weder gebilligt noch unterstützt. RØDE und RØDECaster sind Marken ihres Inhabers und werden hier nur genannt, um zu sagen, womit die Software funktioniert.`,
	more: 'Alles andere',
	moreText: `${NAME} installieren, automatisieren oder nachsehen, was schon funktioniert:`,
	status: `${NAME} ist in Entwicklung. Seine Funktionen werden nach und nach an einem echten ${COMPATIBLE} geprüft, und jede Seite sagt, was noch auszuprobieren ist.`,
	back: 'Alle Anleitungen'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-unter-linux',
		title: `Den ${COMPATIBLE} unter Linux nutzen`,
		seoTitle: `Den ${COMPATIBLE} unter Linux nutzen`,
		description: `Der RODECaster Pro 2 läuft unter Linux als USB-Soundkarte, ohne Treiber. Die USB-Modi, Multitrack in PipeWire und die Einstellung gegen das Einfrieren.`,
		summary: 'Was ohne Installation funktioniert, die USB-Modi, Multitrack in PipeWire und wie du verhinderst, dass die Konsole einfriert.',
		lead: `Ton und microSD-Karte funktionieren, ohne dass du etwas installierst: Der Computer sieht eine USB-Soundkarte und einen exFAT-Datenträger, beide ganz gewöhnlich. Die RØDECaster App gibt es dagegen nur für Windows und macOS, und RØDE sagt, dass es Linux nicht offiziell unterstützt. Was hier steht, wurde an einer Konsole mit Firmware 1.7.7 unter PipeWire festgehalten.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'at-a-glance',
				title: 'Auf einen Blick',
				blocks: [
					{
						table: {
							head: ['Was du willst', 'Unter Linux'],
							rows: [
								['Ton per USB zur Konsole schicken und von ihr aufnehmen', 'Geht ohne Treiber'],
								['Jeden Fader auf einer eigenen Spur aufnehmen (Multitrack)', 'Geht: [die Kanäle ansehen](#multitrack), dann [in OBS aufnehmen](guide:obs)'],
								['Fader, Mixe, Effekte, Pads und Aufnahme auf die Karte', 'Laufen an der Konsole, mit oder ohne Computer'],
								['Aufnahmen auf den Computer kopieren', 'Geht: [drei Wege](guide:recordings)'],
								['Sounds auf die Pads legen', 'RØDEs App macht das unter Windows und macOS. Unter Linux: [so geht es](guide:pads)'],
								['Jede Anwendung auf einen eigenen Fader schicken', `Geht über PipeWire: [so geht es](guide:faders)`],
								['Einstellungen vom Computer aus ändern', `Es gibt keine RØDE-App für Linux. ${NAME} deckt einen Teil ab: [die Liste](features)`],
								['Verhindern, dass die Konsole einfriert', 'Mit dem Wächter aus den OpenStentor-Paketen oder einer Kernel-Einstellung: [siehe unten](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Was ohne Software funktioniert',
				blocks: [
					{
						ul: [
							'**Ton über USB.** Wiedergabe und Aufnahme laufen über PipeWire, PulseAudio oder ALSA wie bei jedem USB-Interface. Laut dem Help Center von RØDE werden seine USB-Produkte unter Linux sehr wahrscheinlich als gewöhnliche USB-Audiogeräte erkannt, ohne RØDEs eigene Software ([RØDE: Linux-Unterstützung](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alles, was du an der Konsole machst.** Fader, Mutes, Mixe, Effekte, SMART Pads und die Aufnahme auf die Karte brauchen keinen Computer.',
							'**Die Karte.** Nimm die microSD-Karte heraus und lies sie in einem Kartenleser, oder lass sie dir von der Konsole über USB freigeben: siehe [Aufnahmen kopieren](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Was fehlt',
				blocks: [
					{
						ul: [
							'**Die RØDECaster App.** Mit ihr stellst du die Konsole vom Computer aus ein (Einstellungen, Pads, Shows, Firmware). Es gibt sie nur für Windows und macOS. RØDE Central, die App davor, gibt es ebenfalls nur für Windows und macOS.',
							'**Virtuelle Geräte.** Unter Windows und macOS fügt RØDEs Treiber Game, Music, A und B als eigene Ausgänge hinzu. Unter Linux brauchst du dafür keinen Treiber, weil diese Ausgänge ganz normale USB-Kanäle sind: [so nutzt du sie](guide:faders).',
							`**Firmware-Updates.** Sie laufen über RØDEs App. ${NAME} aktualisiert die Firmware nicht.`
						]
					},
					{ p: `${NAME} ist eine kostenlose Open-Source-Anwendung, mit der du einen Teil davon unter Linux erledigen kannst. In der [Liste der Funktionen](features) steht, was funktioniert, was bisher nur mit einer simulierten Konsole ausprobiert wurde und was weiter an der Konsole gemacht wird.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'Die USB-Modi',
				blocks: [
					{ p: 'Die Konsole ändert ihre USB-Identität, wenn du ihre USB-Einstellungen änderst. Die Hersteller-ID ist immer `19f7`. Steck die Konsole in ihren USB-1-Anschluss und lies dann die ID aus:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Einstellung an der Konsole', 'USB-ID', 'Unter Linux'],
							rows: [
								['Multitrack aus, Standard-Eingang USB 1', '`19f7:0037`', 'Stereo-Mix. Noch nicht aufgezeichnet.'],
								['Multitrack ein (Pre- oder Post-Fader), Standard-Eingang USB 1', '`19f7:0092`', 'Multitrack-Aufnahme. Noch nicht aufgezeichnet.'],
								['Multitrack aus, erweiterter Eingang USB 1', '`19f7:0078`', 'Noch nicht aufgezeichnet.'],
								['Multitrack ein, erweiterter Eingang USB 1', '`19f7:0094`', 'An einer echten Konsole aufgezeichnet: [die Kanäle](#multitrack).'],
								['USB-2-Anschluss', '`19f7:0026`', 'Eine zweite Soundkarte. Sie nimmt keine Befehle an.'],
								['Firmware-Update', '`19f7:0030`', 'Die Konsole aktualisiert sich: Lass sie in Ruhe.']
							]
						}
					},
					{ p: 'Multitrack schaltest du laut RØDEs Anleitung in den Einstellungen der Konsole ein, unter Outputs, Multitrack, USB. Wenn du den Modus wechselst, verschwindet die Konsole für ein paar Sekunden vom USB-Bus und kommt mit einer anderen ID zurück.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack mit PipeWire',
				blocks: [
					{ p: 'Bei eingeschaltetem Multitrack und erweitertem Eingang USB 1 (`19f7:0094`) listet PipeWire diese Geräte für die Konsole auf, aufgezeichnet an einem Pro II mit Firmware 1.7.7:' },
					{
						table: {
							head: ['Richtung', 'Namen', 'Anzahl'],
							rows: [
								['Wiedergabe (zur Konsole)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 Stereo-Ausgänge'],
								['Aufnahme (von der Konsole)', 'Main, Fader 1 bis 6, Virtual Fader 1 bis 3', '10 Stereo-Eingänge'],
								['Anrufe', '„Chat“ zum Abspielen, „Microphone“ zum Mithören', 'Ein eigenes Stereopaar']
							]
						}
					},
					{ p: 'Seit der Firmware 1.7.3 folgen die nummerierten Spuren der Reihenfolge der Fader an der Konsole, und der Hauptmix bleibt auf dem ersten Paar. Mit `wpctl status`, `pavucontrol` oder `qpwgraph` siehst du sie. Wähle dann jede als Eingang in OBS, Ardour, Reaper oder Audacity.' },
					{ p: 'Siehst du nur ein Stereogerät „Analog“ oder „Digital“, kennt dein System die Konsole vielleicht noch nicht: Aktualisiere es zuerst. Öffne dann die Profilliste der Karte (Reiter Konfiguration in `pavucontrol`) und probiere das Profil Pro Audio, das jeden Kanal als eigenen Anschluss zeigt. Ein Nutzer berichtet, dass es mit dieser Konsole funktioniert.' }
				]
			},
			{
				id: 'freeze',
				title: 'Verhindern, dass die Konsole einfriert',
				blocks: [
					{ p: `Bei den Tests hat weder das Abspielen von Ton noch das Lesen der Karte die Konsole je einfrieren lassen. Das Problem kommt von den Programmen, die sie vom Computer aus steuern, ${NAME} eingeschlossen. Hat ein solches Programm eine Sitzung geöffnet, meldet die Konsole ihm jede Änderung, zum Beispiel einen bewegten Fader, und wartet darauf, dass der Computer sie ausliest. Wird das Programm beendet oder stürzt es ab, liest niemand mehr, und die Konsole wartet endlos. Fader und Tasten reagieren dann nicht mehr, und du musst sie neu starten.` },
					{ p: 'Um das zu verhindern, muss etwas weiter auslesen. Der Linux-Kernel kann das mit einem Parameter, `HID_QUIRK_ALWAYS_POLL`. Hier ist die Zeile für einen Pro II, mit den vier USB-Modi aus der Tabelle oben:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora und andere mit grubby: `sudo grubby --update-kernel=ALL --args="…"` mit dem Parameter oben.',
							'GRUB sonst: Füge ihn zu `GRUB_CMDLINE_LINUX` in `/etc/default/grub` hinzu und führe dann `update-grub` oder `grub2-mkconfig` aus.',
							'systemd-boot: Füge ihn in `/etc/kernel/cmdline` ein und installiere dann die Kernel-Einträge neu.'
						]
					},
					{ p: 'Starte danach den Computer neu, denn der Kernel liest diesen Parameter nur beim Start. Er nimmt insgesamt vier solcher Einträge an, für alle Geräte zusammen, kopiere also keine längere Liste. Hast du schon ein `usbhid.quirks`, führe beide zusammen, sonst ersetzt das zweite das erste.' },
					{ note: `Die rpm-, deb- und Arch-Pakete von ${NAME} installieren einen kleinen Dienst, den Wächter, der diese Aufgabe ohne Kernel-Parameter und ohne Neustart übernimmt. Er startet, wenn du die Konsole anschließt, liest alles, was sie schickt, und wirft es weg. Er wird noch getestet. Ist weder der Wächter noch der Parameter aktiv, weigert sich ${NAME}, die Konsole zu öffnen, und sein Helfer \`openstentor-protect\` kann den Parameter setzen, nachdem er dir gezeigt hat, was er ändert.` },
					{ p: 'Ist die Konsole schon eingefroren, starte sie neu. Mehr dazu steht auf der [Hilfeseite zum Schutz vor dem Einfrieren](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Was ${NAME} macht`,
				blocks: [
					{ p: `${NAME} zeigt die Konsole live und lässt dich sie vom Computer aus steuern: Stimmbearbeitung, Fader, Mixe, Pads, Aufnahmen und Shows. Es ist kostenlos, steht unter der MPL 2.0 und ist zuerst für Linux gemacht. Die Versionen für Windows und macOS wurden noch nicht mit einer Konsole ausprobiert. Du kannst es [herunterladen](downloads) oder [die Liste seiner Funktionen](features) lesen.` }
				]
			}
		],
		questions: [
			[`Gibt es eine offizielle RØDE-App für den ${COMPATIBLE} unter Linux?`, 'Nein. Die RØDECaster App gibt es für Windows und macOS, und RØDE sagt, dass seine Software unter Linux nicht offiziell unterstützt wird. Die Konsole selbst wird als USB-Audiogerät erkannt.'],
			['Funktioniert der RODECaster Pro 2 mit PipeWire?', 'Für den Ton ja. An einer Konsole mit Firmware 1.7.7 im Multitrack-Modus mit erweitertem Eingang listet PipeWire sechs Stereo-Ausgänge und zehn Stereo-Eingänge auf. Die anderen Modi wurden noch nicht aufgezeichnet.'],
			['Mein RODECaster Pro 2 wird unter Linux nicht erkannt. Was soll ich prüfen?', 'Schließ ein Datenkabel an den USB-1-Anschluss an und führe `lsusb -d 19f7:` aus, um zu sehen, ob das System das Gerät überhaupt sieht. Danach schau dir `wpctl status` an, aktualisiere PipeWire und die Audioprofile und probiere das Profil Pro Audio der Karte. Der USB-2-Anschluss ist eine eigene, zweite Soundkarte. Die Anleitung zur [nicht erkannten oder stummen Konsole](guide:detect) geht jeden Schritt durch.'],
			['Warum frieren die Fader meiner Konsole ein?', 'Ein Programm hat die Konsole gesteuert und dann aufgehört, auszulesen, was sie schickt, und die Konsole wartet noch darauf. Starte sie neu, dann läuft sie wieder. Der Wächter aus den OpenStentor-Paketen oder der Kernel-Parameter auf dieser Seite verhindert, dass es wieder passiert.'],
			['Kann ich unter Linux jeden Fader auf einer eigenen Spur aufnehmen?', 'Ja. Bei eingeschaltetem Multitrack ist jeder Fader ein eigener Eingang in PipeWire, und OBS, Ardour, Reaper oder Audacity sollten sie getrennt aufnehmen können. [Die OBS-Anleitung](guide:obs) listet die Eingänge auf und sagt, was noch nicht ausprobiert wurde.'],
			['Ich habe die Konsole gerade angeschlossen. Wo fange ich an?', 'Schließe sie an den Anschluss USB 1 an und öffne OpenStentor. Beim allerersten Start öffnet sich der Einrichtungsassistent von selbst, sobald eine Konsole antwortet. Er hat sechs Schritte, und du kannst jeden überspringen: Sprache und Design, die Konsole und ihre Firmware, die Mikrofone, die Kopfhörer, die Anordnung der Fader und das Eingestellte. Du kannst ihn aus den Einstellungen und aus „Info“ wieder öffnen. Auf der Konsole wird nichts angelegt, gelöscht oder zurückgesetzt. Das wurde an einer echten Konsole noch nicht ausprobiert.']
		]
	},

	pads: {
		slug: 'rodecaster-pads-sounds-laden',
		title: `Sounds auf die Pads des ${COMPATIBLE} laden`,
		seoTitle: `Sounds auf die Pads des ${COMPATIBLE} laden`,
		description: `WAV- oder MP3-Dateien vom Computer auf die Pads eines RODECaster Pro 2 laden: was die Konsole annimmt und wie es unter Linux geht, ohne RØDEs App.`,
		summary: 'Die Dateien, die die Pads annehmen, und die Wege, sie zu laden, auch unter Linux.',
		lead: `Die Pads des ${COMPATIBLE} spielen WAV- oder MP3-Dateien ab. Unter Windows und macOS lädst du sie, indem du sie in RØDEs App ziehst. Unter Linux kann ${NAME} das übernehmen. Du kannst auch an der Konsole einen Sound auf ein Pad aufnehmen, ganz ohne Computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Was die Konsole annimmt',
				blocks: [
					{
						ul: [
							'WAV- oder MP3-Dateien, so steht es in RØDEs Anleitung. Eine Datei, die die Konsole nicht lesen kann, löscht sie.',
							'Acht Pads pro Bank und acht Bänke: 64 Sounds, abgelegt in 4 GB internem Speicher.',
							'Ein neuer Sound auf einem Pad ersetzt den, der vorher dort war.'
						]
					},
					{ p: `Die Konsole spielt WAV in Stereo mit 48 kHz und 24 Bit. ${NAME} wandelt andere Dateien von selbst um. Willst du es selbst machen, geht das mit ffmpeg so:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Wege, ein Pad zu belegen',
				blocks: [
					{
						ul: [
							'**An der Konsole.** Nimm eine Quelle des Mixers auf ein Pad auf, ohne Computer. Siehe RØDEs [Anleitung zu den SMART Pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Mit RØDEs App,** unter Windows oder macOS: Verbinde die Konsole mit USB 1 und zieh eine Datei auf das Pad.',
							`**Mit ${NAME},** unter Linux: Wähle die Datei auf der Seite Pads.`
						]
					},
					{ p: 'Im Übertragungsmodus stellt die Konsole ihren Pad-Speicher als USB-Laufwerk bereit, ein Dateimanager könnte also Sounds darauf kopieren. Besser lässt du es, denn RØDE veröffentlicht nicht, wie dieser Speicher aufgebaut ist.' }
				]
			},
			{
				id: 'linux',
				title: `Unter Linux mit ${NAME}`,
				blocks: [
					{
						ol: [
							'Verbinde die Konsole mit ihrem USB-1-Anschluss und öffne die Anwendung.',
							'Öffne die Seite Pads und wähle ein Pad oder einen leeren Platz.',
							'Klick auf „Sound hinzufügen“ und wähle deine Datei.'
						]
					},
					{ p: 'Den Rest macht die Anwendung. Sie schaltet die Konsole in den Übertragungsmodus, wartet, bis ihr Speicher als USB-Laufwerk erscheint (sie bindet ihn mit `udisksctl` ein, falls dein Desktop es nicht getan hat), kopiert die Datei in den Ordner des Pads, hängt das Laufwerk aus und nimmt die Konsole wieder aus dem Übertragungsmodus.' },
					{ p: 'Sie braucht `ffmpeg` zum Umwandeln, `udisks2` zum Einbinden und `zenity` oder `kdialog` für den Dateidialog. Die RPM- und deb-Pakete installieren sie. Ohne Dialogwerkzeug zeigt die Seite stattdessen ein Feld für den Pfad.' },
					{ note: 'Während der Übertragung hat die Konsole keinen Ton, und ihre Bedienelemente reagieren nicht, mach das also nicht auf Sendung. Am Ende verlässt sie den Übertragungsmodus, auch nach einem Fehler, bei einem Abbruch oder wenn du die Anwendung schließt. Bleibt sie doch einmal darin hängen, zieh das USB-Kabel ab und steck es wieder an.' },
					{ p: `Einen Sound an ein Pad zu schicken, wurde an einem echten ${COMPATIBLE} ausprobiert und funktioniert. Die anderen Pad-Einstellungen wurden bisher nur mit der simulierten Konsole ausprobiert: siehe die [Liste der Funktionen](features) und die [Testergebnisse](tests).` }
				]
			}
		],
		questions: [
			['Welche Dateien kann ich auf die Pads legen?', 'WAV und MP3. Andere Formate müssen zuerst umgewandelt werden, das macht die Anwendung mit ffmpeg.'],
			['Wie viele Sounds fasst der RODECaster Pro 2?', 'Vierundsechzig, einen pro Pad: acht Pads in jeder der acht Bänke. Der interne Speicher hat 4 GB.'],
			['Kann ich die Pads ohne RØDEs App belegen?', 'Ja. Du kannst an der Konsole auf das Pad aufnehmen oder eine Anwendung nutzen, die den Übertragungsmodus beherrscht, wie OpenStentor unter Linux.'],
			['Warum ist der Ton weg, während ich ein Pad belege?', 'Um dem Computer ihren Speicher zur Verfügung zu stellen, geht die Konsole in den Übertragungsmodus und schaltet dabei Ton und Bedienelemente ab. Am Ende der Übertragung ist alles wieder da.'],
			['Kann ein Pad einen Sound abspielen, der auf dem Computer liegt?', 'Ja, mit OpenStentor. Im Editor eines Trigger-Pads kann „Auf diesem Computer“ einen Sound abspielen, ein Tastenkürzel senden oder einen Befehl ausführen. OpenStentor muss dafür geöffnet sein. Das wurde an einer echten Konsole noch nicht ausprobiert.'],
			['Wie spiele ich einen Sound ab, der nicht auf der Konsole liegt?', 'Auf der Seite Pads von OpenStentor gibt es eine zweite Seite, „Auf diesem Computer“. Sie zeigt Kacheln, und jede Kachel spielt einen Sound aus deiner Bibliothek. Du kannst so viele anlegen, wie du willst. Eine Kachel spielt per Klick, durch ein MIDI-Trigger-Pad der Konsole, per Tastenkürzel oder über die Kommandozeile. Der Sound geht auf den gewohnten Ausgang oder auf einen Kanal der Konsole, damit er im Stream ankommt. Auf die Konsole wird nichts geschrieben. Das wurde an einer echten Konsole noch nicht ausprobiert.']
		]
	},

	recordings: {
		slug: 'rodecaster-aufnahmen-kopieren',
		title: `Aufnahmen vom ${COMPATIBLE} kopieren`,
		seoTitle: `Aufnahmen vom ${COMPATIBLE} kopieren`,
		description: 'Drei Wege, die Aufnahmen eines RODECaster Pro 2 auf einen Linux-Computer zu kopieren: mit einem Kartenleser, über das USB-Kabel oder mit OpenStentor.',
		summary: 'Mit einem Kartenleser, über das USB-Kabel oder mit OpenStentor, das jede kopierte Datei prüft.',
		lead: `Die Aufnahmen des ${COMPATIBLE} liegen auf seiner microSD-Karte (oder auf einem USB-Laufwerk), als WAV-Dateien mit 24 Bit und 48 kHz. Zum Kopieren kannst du die Karte in einen Kartenleser stecken, sie dir von der Konsole über USB freigeben lassen oder ${NAME} nehmen, das außerdem prüft, ob die Kopien vollständig sind.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'Die Karte im Kartenleser',
				blocks: [
					{
						ol: [
							'Beende die Aufnahme und schalte die Konsole aus, oder wirf die Karte über das Menü der Konsole aus.',
							'Nimm die microSD-Karte heraus und steck sie in einen Kartenleser.',
							'Öffne sie in deinem Dateimanager und kopiere die Dateien. Die Karte ist exFAT, und Linux liest das seit Kernel 5.7 ohne Zusatzpakete. Bei einem älteren Kernel installierst du `exfatprogs` oder `exfat-fuse`.',
							'Wirf die Karte im Dateimanager aus, bevor du sie herausziehst.'
						]
					},
					{ p: 'Die Dateien liegen in einem Ordner namens `RODECaster`, mit einem Unterordner pro Aufnahme, benannt mit einer Nummer und dem Datum. So beschreibt es RØDE in seinem Help Center ([Podcast auf einen Computer übertragen](https://help.rode.com/hc/en-us/articles/10983661939471)). Bei eingeschalteter Multitrack-Aufnahme enthält jede Aufnahme außerdem die Spuren ihrer Kanäle.' }
				]
			},
			{
				id: 'transfer',
				title: 'Der Übertragungsmodus, per USB',
				blocks: [
					{ p: 'Verbinde den USB-1-Anschluss der Konsole mit dem Computer. Die Konsole gibt ihre Karte nur frei, wenn eine Anwendung darum bittet. Das ist der „Übertragungsmodus“, den RØDEs App unter Windows und macOS startet. Die Karte erscheint dann am Computer als eigener USB-Datenträger mit dem Namen `RodeCaster`, mit demselben exFAT-Format und denselben Ordnern wie oben.' },
					{ p: 'Währenddessen verhält sich die Konsole, als wäre die Karte nicht eingelegt, und schaltet ihren Ton ab, mach das also nicht während einer Show. Wenn das Kabel auf halbem Weg abgezogen wird, steck es wieder an und fang von vorn an.' }
				]
			},
			{
				id: 'app',
				title: `Mit ${NAME}`,
				blocks: [
					{
						ol: [
							'Öffne die Seite Aufnahmen.',
							'Hak die gewünschten Aufnahmen an.',
							'Klick auf „Auf diesen Computer kopieren“ und wähle den Ordner.'
						]
					},
					{
						ul: [
							'Die Anwendung bittet die Konsole um den Übertragungsmodus, öffnet nur deren Karte und gibt sie am Ende zurück.',
							'Sie schreibt nichts auf die Karte und löscht nichts von ihr.',
							'Nach dem Kopieren vergleicht sie Größe und SHA-256 jeder Datei.',
							'Wird das Kopieren unterbrochen, macht sie dort weiter, wo sie aufgehört hat. Bereits kopierte Aufnahmen sind in der Liste markiert.',
							'Sie kann auch eine kopierte Aufnahme abspielen und Spuren mit ffmpeg als FLAC oder MP3 exportieren.'
						]
					},
					{ note: `Das Kopieren mit ${NAME} wurde bisher nur mit der simulierten Konsole ausprobiert und muss an einem echten ${COMPATIBLE} noch bestätigt werden. Bleibt die Konsole im Übertragungsmodus, zieh das USB-Kabel ab und steck es wieder an.` }
				]
			}
		],
		questions: [
			['Wo speichert der RODECaster Pro 2 seine Aufnahmen?', 'Auf der microSD-Karte oder auf einem USB-C-Laufwerk, als WAV-Dateien mit 24 Bit und 48 kHz. Die Konsole kann auf beides gleichzeitig aufnehmen.'],
			['Brauche ich RØDEs App, um Aufnahmen zu kopieren?', 'Nein, du kannst die Karte einfach herausnehmen und in einen Kartenleser stecken. Über das USB-Kabel brauchst du aber eine Anwendung, die die Konsole um den Übertragungsmodus bittet.'],
			['Kann Linux die Karte der Konsole lesen?', 'Ja. Die Karte ist exFAT, und Linux-Kernel ab 5.7 lesen das ohne zusätzliche Pakete.'],
			['Kann ich die Karte bei eingeschalteter Konsole gefahrlos entfernen?', 'RØDE rät, sie über das Menü der Konsole auszuwerfen oder die Konsole vorher auszuschalten. Nimm sie nie während einer Aufnahme heraus.']
		]
	},

	faders: {
		slug: 'rodecaster-app-pro-fader',
		title: 'Jede App auf einen eigenen RØDECaster-Fader legen',
		seoTitle: 'Jede App auf einen eigenen RØDECaster-Fader legen',
		description: 'Spiel, Musik und Chat unter Linux mit PipeWire auf getrennte Fader des RODECaster Pro 2 legen und die Lautstärke jedes einzelnen für sich einstellen.',
		summary: 'Spiel, Musik und Chat auf getrennten Fadern, mit PipeWire und ohne Treiber.',
		lead: `Damit du das Spiel leiser stellen kannst, ohne deine Freunde leiser zu stellen, muss jede Anwendung auf einem eigenen Kanal ankommen. Unter Windows und macOS übernimmt das RØDEs Treiber. Unter Linux brauchst du keinen: Die Kanäle des ${COMPATIBLE} sind schon als USB-Ausgänge da, und PipeWire kann jede Anwendung auf den schicken, den du willst.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Die Konsole einstellen',
				blocks: [
					{ p: `Schalte Multitrack ein und wähle in den USB-Einstellungen der Konsole den erweiterten Eingang USB 1. Die Konsole kommt dann als \`19f7:0094\` am USB-Bus zurück. Das ist der einzige Modus, der bisher aufgezeichnet wurde, die anderen sind [hier aufgelistet](guide:linux#usb-modes). Zum Prüfen:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Bei der Wiedergabe sollten sechs Ausgänge stehen: RODECaster Pro II System, Chat, Game, Music, Virtual A und Virtual B. An der Konsole ist jeder davon ein Kanal des Mixers, und du musst ihm einen Fader geben.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Eine Anwendung von Hand verschieben',
				blocks: [
					{ p: 'Starte die Anwendung und spiele etwas ab. Dann entweder:' },
					{
						ul: [
							'öffne `pavucontrol`, geh zum Reiter Wiedergabe und wähle in der Auswahlliste jeder Anwendung ihren Ausgang, oder',
							'such in einem Terminal den Stream und den Ausgang und verschiebe dann den einen auf den anderen:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Beides läuft über die PulseAudio-Schicht von PipeWire. Die Änderung hält, bis du die Anwendung schließt.' },
					{
						ul: [
							'**Anrufe.** Nutze das Chat-Paar in beide Richtungen: RODECaster Pro II Chat als Ausgang und RODECaster Pro II Microphone als Eingang der Anruf-Anwendung. Die Konsole lässt den Anrufer aus dem heraus, was er selbst hört. Ein echter Anruf wurde unter Linux noch nicht ausprobiert.',
							'**Eine Anwendung, die ihr eigenes Gerät gewählt hat** (manche Anruf- und Spiele-Anwendungen tun das), lässt sich von außen nicht verschieben. Du musst das Gerät in ihren Einstellungen ändern.',
							'**Schleifen.** Schick das, was die Konsole aufnimmt, nicht in ihre eigenen Ausgänge zurück, sonst hörst du dich selbst.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Mit ${NAME}`,
				blocks: [
					{ p: 'Die Seite Computer hat für jeden Ausgang der Konsole eine Spalte, in der Farbe seines Faders. Jede geöffnete Anwendung hat dort eine Karte mit ihrer Lautstärke und ihrem Mute. Zieh die Karte in eine andere Spalte oder nutze ihr Menü. Mit „Immer hier“ kehrt die Anwendung beim nächsten Mal auf denselben Fader zurück. Besteht eine Anwendung auf ihrem eigenen Gerät, steht das auf ihrer Karte, mit der Einstellung, die du ändern musst.' },
					{ note: `Das Verschieben einer Anwendung wurde noch nicht an einem echten ${COMPATIBLE} geprüft. OpenStentor verschiebt nichts, solange du es nicht verlangst.` }
				]
			}
		],
		questions: [
			['Kann ich Discord, ein Spiel und Spotify unter Linux auf getrennte Fader legen?', 'Ja, mit der Konsole im erweiterten Multitrack-Modus. Chat, Game und Music sind dann PipeWire-Ausgänge wie jeder andere, und du schickst jede Anwendung auf den, den du willst.'],
			['Brauche ich RØDEs Treiber für virtuelle Geräte unter Linux?', 'Nein. Der Treiber ist für Windows und macOS. Unter Linux erscheinen die Kanäle, sobald die Konsole im richtigen Modus angeschlossen ist.'],
			['Warum kehrt eine Anwendung nach einem Neustart auf den Hauptausgang zurück?', 'Weil eine Verschiebung mit pavucontrol oder pactl nicht gespeichert wird. In OpenStentor merkt sich „Immer hier“ sie.'],
			['Welchen Ausgang nutze ich für Anrufe?', 'Das Chat-Paar, als Ausgang und als Eingang der Anruf-Anwendung. Die Konsole nimmt den Anrufer aus dem heraus, was er hört.'],
			['Kann ich einem Kanal einen eigenen Namen geben?', 'An der Konsole trägt ein Kanal den Namen seiner Quelle. In OpenStentor kannst du auf der Seite Kanäle einen anderen Namen eintippen. Er erscheint überall in der Anwendung, bleibt aber auf dem Computer, und die Konsole weiß nichts davon.'],
			['Wie lege ich ein Mikrofon auf einen anderen Fader?', 'Drücke in OpenStentor oben auf der Seite Kanäle auf „Kanäle anordnen“ und ziehe die Quelle auf den Fader, den du willst. Du kannst auch eine Quelle drücken und dann den Ort, an den sie soll. Beim Anordnen wird nichts geschrieben. Bevor etwas angewendet wird, fragt die Seite nach, wenn eine Quelle sofort zu hören wäre, und bei einem Mikrofon, das rückkoppeln könnte, sagt sie das dazu. Das wurde an einer echten Konsole noch nicht ausprobiert.']
		]
	},

	detect: {
		slug: 'rodecaster-nicht-erkannt-linux',
		title: `Linux: RØDECaster nicht erkannt oder stumm`,
		seoTitle: `Linux: RØDECaster nicht erkannt oder stumm`,
		description: 'RODECaster Pro 2 wird unter Linux nicht erkannt oder bleibt stumm: was du mit lsusb und wpctl prüfst, dann welches Profil und welchen Audioausgang du wählst.',
		summary: 'Fünf Prüfungen der Reihe nach, vom USB-Anschluss bis zum Mixer.',
		lead: `Entweder sieht der Computer die Konsole gar nicht, oder er sieht sie, aber es geht kein Ton hinein oder heraus. Fang beim Kabel an und arbeite dich bis zum Mixer vor. Alles hier stammt von einer einzigen Konsole, einem ${COMPATIBLE} mit Firmware 1.7.7, und von einer Aufzeichnung ihres PipeWire-Graphen. Was nicht ausprobiert wurde, ist als solches gekennzeichnet.`,
		credit: `Geschrieben von Baptiste Gosselin, am 16. Dezember 2026 geprüft an einem ${COMPATIBLE} mit Firmware 1.7.7. Der hier genutzte PipeWire-Graph wurde mit PipeWire 1.6.12 aufgezeichnet. Die Distribution und der Kernel dieses Rechners wurden nicht festgehalten.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'Die Prüfungen, der Reihe nach',
				blocks: [
					{
						table: {
							head: ['Prüfung', 'Wie', 'Wenn es nicht klappt'],
							rows: [
								['Der Computer sieht die Konsole am USB-Bus', '`lsusb -d 19f7:`', '[Der USB-Bus](#usb)'],
								['Das Audiosystem sieht die Karte', '`wpctl status`', '[Die Karte](#card)'],
								['Die Karte steht auf einem Profil, das die Kanäle zeigt', 'Audioeinstellungen oder `pavucontrol`', '[Das Profil](#profile)'],
								['Die Anwendung spielt auf die Konsole ab', '`wpctl status`, `pavucontrol`', '[Der Ausgang](#output)'],
								['Die Konsole lässt den Ton durch', 'Der Bildschirm der Konsole', '[Die Konsole](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. Sieht der Computer die Konsole?',
				blocks: [
					{ p: 'Steck die Konsole in ihren USB-1-Anschluss, warte ein paar Sekunden und führe dann aus:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Die Hersteller-ID ist immer `19f7`. Die Produkt-ID hängt von den USB-Einstellungen der Konsole ab. Möglich sind diese IDs:' },
					{
						table: {
							head: ['ID', 'Was es ist'],
							rows: [
								['`19f7:0037`', 'Multitrack aus, Standard-Eingang USB 1'],
								['`19f7:0092`', 'Multitrack ein (Pre- oder Post-Fader), Standard-Eingang USB 1'],
								['`19f7:0078`', 'Multitrack aus, erweiterter Eingang USB 1'],
								['`19f7:0094`', 'Multitrack ein (Pre- oder Post-Fader), erweiterter Eingang USB 1'],
								['`19f7:0026`', 'Der USB-2-Anschluss: eine zweite Soundkarte, die keine Befehle annimmt'],
								['`19f7:0030`', 'Die Konsole aktualisiert ihre Firmware: Lass sie in Ruhe']
							]
						}
					},
					{ p: 'Hast du gerade die USB-Einstellungen geändert, warte einen Moment: Die Konsole verschwindet vom Bus und kommt mit einer anderen ID zurück. Bei jeder der ersten vier IDs sieht der Computer die Konsole, und Kabel und Anschluss sind in Ordnung. `19f7:0026` bedeutet, dass das Kabel im USB-2-Anschluss steckt. Laut RØDE bietet nur USB 1 Multitrack und die Datenübertragung der Karte, und USB 2 ist eine zweite Soundkarte mit zwei Ein- und zwei Ausgängen ([RØDE: USB-Verbindungen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Listet `lsusb` nichts auf, sieht der Computer die Konsole nicht, und das Audiosystem kann nicht helfen. Probiere ein anderes Kabel, einen anderen Anschluss oder einen anderen Computer. Defekte Kabel und USB-Hubs wurden nicht ausprobiert.' }
				]
			},
			{
				id: 'card',
				title: '2. Sieht das Audiosystem die Karte?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'An der hier genutzten Konsole heißt die Karte „RODECaster Pro II“, nutzt den Treiber `snd_usb_audio` und trägt die ID ihres USB-Modus in ihren Komponenten (`USB19f7:0094`).' },
					{ p: 'Listet `lsusb` die Konsole auf, `wpctl status` aber nicht die Karte, ist die Ursache vorerst nicht bekannt. Ausprobiert wurde nur PipeWire 1.6.12, an einem Rechner, nicht PulseAudio allein, ein älteres PipeWire oder eine andere Distribution. Wenn du um Hilfe bittest, gib an, was `lsusb -d 19f7:` und `wpctl status` ausgeben.' }
				]
			},
			{
				id: 'profile',
				title: '3. Steht die Karte auf einem Profil, das die Kanäle zeigt?',
				blocks: [
					{ p: 'Die Karte hat drei Profile:' },
					{
						ul: [
							'`off`: Die Karte ist da, aber nichts wird abgespielt oder aufgenommen.',
							'`HiFi`, genannt „RODECaster Pro II“: PipeWire listet 6 Ausgänge und 11 Eingänge für die Konsole auf, benannt nach ihren Kanälen. Die Namen stammen aus der Use-Case-Datei der Karte in der ALSA-Konfiguration des Systems.',
							'`pro-audio`, genannt „Pro Audio“: 2 Ausgänge und 2 Eingänge. Ihre Ports wurden nicht aufgezeichnet.'
						]
					},
					{ p: 'Wähle das Profil in den Audioeinstellungen deines Desktops oder im Reiter Konfiguration von `pavucontrol`. In einem Terminal macht `pactl set-card-profile` dasselbe: Der Name der Karte sieht aus wie `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, wobei SERIAL die Seriennummer deiner Konsole ist. Dieser Befehl wurde an einer Karte, die auf `off` steht, nicht ausprobiert.' },
					{ p: 'Siehst du nur ein Stereogerät „Analog“ oder „Digital“, kennt dein System das Profil der Konsole vielleicht noch nicht. Aktualisiere es zuerst. Bei den Tests ist das nicht vorgekommen.' }
				]
			},
			{
				id: 'output',
				title: '4. Spielt die Anwendung auf die Konsole ab?',
				blocks: [
					{ p: 'Im Profil `HiFi` und im Multitrack-Modus mit erweitertem Eingang (`19f7:0094`) gibt es diese Ausgänge in PipeWire:' },
					{
						table: {
							head: ['Ausgang', 'Wie RØDE ihn nennt'],
							rows: [
								['`RODECaster Pro II System`', 'Der Kanal USB 1 ([RØDE: virtuelle Geräte](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): „System“)'],
								['`RODECaster Pro II Chat`', 'Der Kanal USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'Die virtuellen Geräte Game, Music, A und B, die ein Kanal als Eingang nehmen kann']
							]
						}
					},
					{ p: 'Ist der Standardausgang deines Systems die Soundkarte des Computers oder ein Headset, kommt nichts an der Konsole an. Wähle „RODECaster Pro II System“ als Ausgang, in den Audioeinstellungen oder im Reiter Ausgabegeräte von `pavucontrol`, oder in einem Terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'ID ist dabei die Nummer, die `wpctl status` vor dem Ausgang anzeigt. Die Namen in der Tabelle stammen aus der Aufzeichnung, aber bisher hat niemand Ton auf jeden der sechs Ausgänge gespielt.' }
				]
			},
			{
				id: 'console',
				title: '5. Lässt die Konsole den Ton durch?',
				blocks: [
					{ p: 'Ton, der den Computer verlässt, kommt auf einem Kanal des Mixers der Konsole an. Laut RØDE liegt beim Pro II standardmäßig USB 1 auf Kanal 7, USB 1 Chat auf Kanal 8 und USB 2 auf Kanal 9. Prüfe am Bildschirm der Konsole, dass der Kanal mit dem USB-Eingang existiert, dass er nicht stummgeschaltet ist und dass der Ausgang, über den du hörst (Kopfhörer, Monitor), ihn bekommt.' },
					{ p: 'Ein Ausgang kann den Main Mix, einen Mix-Minus oder einen Custom-Mix führen. Mix-Minus ist für USB Chat, USB 2 und CallMe standardmäßig an: Die Quelle fehlt in dem, was an sie zurückgeschickt wird, damit die Person, die du anrufst, sich nicht selbst hört. Ein Kanal kann deshalb stumm wirken, obwohl nichts kaputt ist.' },
					{ p: 'Dieser Schritt ist an jedem Computer gleich, und RØDEs Anleitungen erklären ihn ([Kanäle und Ausgänge](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Wenn die Konsole nicht mehr reagiert',
				blocks: [
					{ p: 'Reagieren Fader und Tasten nicht mehr, nachdem ein Programm die Konsole gesteuert hat, ist das ein anderes Problem: Sie ist eingefroren. Siehe [wie du verhinderst, dass die Konsole einfriert](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Quellen',
				blocks: [
					{
						ul: [
							'Die USB-IDs: die Protokollnotizen des Projekts (`docs/protocol/values.md`, „Models and USB ids“).',
							'Die Namen, die Profile und die Kanäle: eine anonymisierte Aufzeichnung des PipeWire-Graphen eines Pro II (`pw-dump`), als Testdatei des Projekts aufbewahrt (`crates/computer/tests/fixtures/dynamic.json`).',
							'Die Voreinstellungen der Konsole: RØDEs Anleitungen, wie das Projekt sie im Dezember 2026 gelesen hat ([Kanäle und Ausgänge](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB-Verbindungen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtuelle Geräte](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDEs Help-Center-Artikel zu Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), der sagt, dass Erkennung und Betrieb nicht garantiert sind.'
						]
					}
				]
			}
		],
		questions: [
			['Mein RODECaster Pro 2 wird unter Linux nicht erkannt. Wo fange ich an?', 'Führe `lsusb -d 19f7:` aus. Listet es die Konsole auf, sieht der Computer sie, und das Problem liegt im Audiosystem oder an der Konsole. Listet es nichts auf, schau zuerst auf Kabel, Anschluss und Computer.'],
			['`lsusb` zeigt 19f7:0026. Warum geht nichts wie erwartet?', 'Das Kabel steckt im USB-2-Anschluss, der nur eine zweite Soundkarte ist. Steck es in den USB-1-Anschluss, dann bekommst du Multitrack und die Daten der Konsole.'],
			['Die Konsole wird aufgelistet, aber ich höre nichts. Was nun?', 'Wähle „RODECaster Pro II System“ als Ausgang deines Systems und prüfe dann an der Konsole, dass der Kanal USB 1 zugewiesen ist, nicht stummgeschaltet ist und an den Ausgang geht, über den du hörst.'],
			['Welche Konfigurationen wurden ausprobiert?', 'Nur eine: PipeWire 1.6.12 mit einer Konsole auf Firmware 1.7.7. PulseAudio allein, ein älteres PipeWire, andere Distributionen und die drei anderen USB-Modi sind noch auszuprobieren.'],
			['Ist das dasselbe wie eine eingefrorene Konsole?', 'Nein. Eine eingefrorene Konsole reagiert nicht mehr auf ihre eigenen Tasten, nachdem ein Programm sie gesteuert hat. Hier funktionieren die Tasten, aber der Computer sieht die Konsole nicht, oder es geht kein Ton durch.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Jeden Fader in OBS auf eine eigene Audiospur aufnehmen',
		seoTitle: 'Jeden Fader in OBS auf eine eigene Audiospur aufnehmen',
		description: 'Jeden Fader eines RODECaster Pro 2 in OBS unter Linux mit PipeWire auf eine eigene Spur aufnehmen: der passende USB-Modus und die zehn Eingänge der Konsole.',
		summary: 'Die zehn Stereo-Eingänge der Konsole in PipeWire und wie du sie in OBS nutzt. Der OBS-Teil wurde noch nicht ausprobiert.',
		lead: `Unter Windows und macOS gibt RØDEs Treiber OBS jeden Fader des ${COMPATIBLE} als eigenen Eingang. Unter Linux macht PipeWire das ohne Treiber: Jeder Fader ist ein Stereo-Eingang. Die Namen und USB-Kanäle hier wurden an einer echten Konsole aufgezeichnet, aber OBS wurde damit noch nicht ausprobiert.`,
		credit: `Geschrieben von Baptiste Gosselin, am 16. Dezember 2026 geprüft an einem ${COMPATIBLE} mit Firmware 1.7.7. Der hier genutzte PipeWire-Graph wurde mit PipeWire 1.6.12 aufgezeichnet. Die Distribution und der Kernel dieses Rechners wurden nicht festgehalten.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Die Konsole in den Multitrack-Modus bringen',
				blocks: [
					{ p: 'Schalte Multitrack ein und wähle in den USB-Einstellungen der Konsole den erweiterten Eingang USB 1 (Outputs, Multitrack, USB, laut RØDEs Anleitung). Die Konsole kommt mit einer anderen ID am USB-Bus zurück. Prüfe es:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du solltest `19f7:0094` sehen: Multitrack ein, Pre- oder Post-Fader, mit erweitertem Eingang. In diesem Modus wurde aufgezeichnet. Pre-Fader und Post-Fader wurden nicht verglichen. In den drei anderen Modi (`0037`, `0092`, `0078`) heißen die Geräte vielleicht anders.' },
					{ p: 'RØDE dokumentiert für seine Treiber unter Windows und macOS einen Multitrack-Stream mit 16 Kanälen: den Mix, die vier XLR- oder TRS-Eingänge, Bluetooth, die Pads, dann USB Main, USB Chat und USB Secondary. Laut RØDEs Versionshinweisen folgt der Multitrack seit der Firmware 1.7.3 dem Aufbau des Mixers. Die Eingänge unten wurden in PipeWire mit Firmware 1.7.7 aufgezeichnet, und ihr Aufbau unterscheidet sich von dem mit 16 Kanälen.' }
				]
			},
			{
				id: 'inputs',
				title: '2. Die zehn Eingänge',
				blocks: [
					{ p: 'Im Profil `HiFi` der Karte listet PipeWire diese Stereo-Eingänge für die Konsole auf. Die USB-Kanäle werden ab 1 gezählt, ALSA nennt sie AUX0 bis AUX19.' },
					{
						table: {
							head: ['Eingang', 'USB-Kanäle', 'Ende des Knotennamens'],
							rows: [
								['`RODECaster Pro II Main`', '1 und 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 und 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 und 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 und 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 und 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 und 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 und 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 und 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 und 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 und 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Ein weiterer Eingang, „RODECaster Pro II Microphone“ (`HiFi__Mic__source`), gehört zum zweiten Audio-Interface von USB 1 und führt die Anrufe, zusammen mit dem Ausgang „RODECaster Pro II Chat“. Der volle Name eines Knotens beginnt mit `alsa_input.usb-R__DE_RODECaster_Pro_II_` und der Seriennummer deiner Konsole, und der Name, den Anwendungen anzeigen, ist der in der ersten Spalte. Zum Auflisten:' },
					{ code: 'wpctl status' },
					{ p: 'Die Namen stammen aus der Konfiguration der Karte. Es muss noch geprüft werden, indem man nacheinander ein Signal auf jeden Fader gibt, ob jedes Paar wirklich den Fader mit dem gleichen Namen führt.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS (noch nicht ausprobiert)',
				blocks: [
					{ note: 'OBS wurde unter Linux noch nicht mit dieser Konsole gestartet, weder in der nativen Version noch als Flatpak. Die Schritte unten sollten funktionieren, aber niemand hat sie getestet.' },
					{
						ol: [
							'Füge in OBS für jeden gewünschten Fader eine Audioeingabe-Quelle hinzu, die ihren Eingang aus PipeWire nimmt, und wähle den Eingang nach seinem Namen: „RODECaster Pro II Fader 1“ und so weiter.',
							'Gib in den Audioeinstellungen von OBS jeder Quelle eine eigene Spur und wähle dann, alle diese Spuren aufzunehmen. Wie das geht, erklärt die Dokumentation von OBS.',
							'Stell OBS auf 48 kHz, die Abtastrate, die RØDEs Datenblatt für die Konsole nennt (24 Bit).',
							'Nimm ein paar Sekunden auf, mit einem Signal immer nur auf einem Fader, und prüfe, dass jede Spur nur diesen Fader enthält.'
						]
					},
					{ p: 'RØDE hat auch eine Seite zu OBS und Multitrack, geschrieben für den Duo und seinen Treiber unter Windows und macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Was nicht ausprobiert wurde',
				blocks: [
					{
						ul: [
							'OBS selbst, nativ oder als Flatpak, und jedes andere Aufnahmeprogramm (Ardour, Audacity, Reaper).',
							'Die drei anderen USB-Modi und der Unterschied zwischen Pre-Fader und Post-Fader.',
							'Ein Signal auf jedem Kanalpaar, ein Fader nach dem anderen.',
							'Ein anderes PipeWire als 1.6.12, PulseAudio allein und jede andere Distribution.'
						]
					},
					{ p: 'Bei den Tests hat das Aufnehmen von Ton die Konsole nie einfrieren lassen. Das können die Programme, die sie steuern: siehe [wie du es vermeidest](guide:linux#freeze). Erscheinen die Eingänge oben nicht, lies [die nicht erkannte oder stumme Konsole](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Quellen',
				blocks: [
					{
						ul: [
							'Die Namen, das Profil und die Kanalpaare: eine anonymisierte Aufzeichnung des PipeWire-Graphen eines Pro II (`pw-dump`), als Testdatei des Projekts aufbewahrt (`crates/computer/tests/fixtures/dynamic.json`). Sie entstand im Modus `19f7:0094` mit PipeWire 1.6.12.',
							'Die USB-IDs und die Multitrack-Modi: die Protokollnotizen des Projekts (`docs/protocol/values.md`).',
							'RØDE: die [Anleitung zu den USB-Verbindungen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), die [Versionshinweise zur Firmware](https://update.rode.com/notes/rcp2/) und das Datenblatt der Konsole.'
						]
					}
				]
			}
		],
		questions: [
			['Kann ich jeden Fader eines RODECaster Pro 2 in OBS unter Linux auf eine eigene Spur aufnehmen?', 'Es sollte funktionieren, denn PipeWire zeigt jeden Fader als eigenen Stereo-Eingang, und OBS kann sie einzeln nehmen. Diese Eingänge wurden an einer echten Konsole aufgezeichnet, aber OBS wurde noch nicht ausprobiert.'],
			['Brauche ich RØDEs Treiber für virtuelle Geräte unter Linux?', 'Nein, der Treiber ist für Windows und macOS. Unter Linux sind die Eingänge gewöhnliche USB-Kanäle, die PipeWire von selbst findet.'],
			['Warum sehe ich keine zehn Eingänge?', 'Prüfe, dass `lsusb -d 19f7:` `19f7:0094` zeigt, also Multitrack ein mit erweitertem Eingang, und dass die Karte auf ihrem Profil `HiFi` steht ([die Prüfungen](guide:detect)). Die anderen Modi wurden nicht aufgezeichnet.'],
			['Welcher Eingang ist der ganze Mix?', '„RODECaster Pro II Main“, der Ausgang Main der Konsole, auf den USB-Kanälen 1 und 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Anleitungen: der RØDECaster Pro II an deinem Computer' };
