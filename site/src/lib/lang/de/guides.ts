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
		modified: '2026-12-19',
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
							'„Auf diesem Computer anhören“ spielt die Kopie einer Aufnahme ab, die auf diesem Computer liegt. Gibt es keine, kopiert „Kopieren und hier anhören“ sie und spielt sie ab, wenn das Kopieren zu Ende ist. Sie kann auch Spuren als FLAC oder MP3 mit ffmpeg exportieren.',
							'Spielt die Konsole selbst eine Aufnahme von ihrer Karte ab, geht der Ton an die eigenen Ausgänge der Konsole, nicht an diesen Computer, und die Seite sagt es: Ein stummer Computer ist kein Fehler.'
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
		modified: '2026-12-19',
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
					{ p: 'Die Seite Computer hat im Reiter Wiedergabe für jeden Kanal der Konsole ein Band, untereinander, in der Farbe seines Faders. Jede Anwendung ist eine Zeile in dem Band, auf dem sie spielt, mit ihrem Namen, „Spielt“ und einer Lampe, solange sie Ton macht, ihrer Lautstärke und ihrer Stummtaste. Spielende Anwendungen stehen zuerst. Ziehe eine Zeile in ein anderes Band (ein leeres Band sagt „Anwendung hierher ziehen“) oder nutze ihr Menü. Mit „Immer hier“ kommt die Anwendung beim nächsten Mal auf denselben Fader zurück, und ihre Zeile sagt „Spielt auf …“. Besteht eine Anwendung auf ihrem eigenen Gerät, sagt das ihre Zeile und nennt dir, welche Einstellung du ändern musst.' },
					{ p: 'Wenn eine Anwendung dem System mitteilt, was sie spielt, zeigt ihre Zeile das Lied oder das Video statt „Spielt“. So erkennst du eine Web-App, die den Namen ihres Browsers trägt. Gibt eine Anwendung mehrere Töne aus, etwa zwei Tabs eines Browsers, wähle „Eine Zeile pro Ton“ in ihrem Menü: Jeder Ton hat dann seinen eigenen Kanal, seine Lautstärke und seine Stummtaste.' },
					{ note: 'OpenStentor verschiebt nichts, solange du es nicht verlangst.' }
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

	virtual: {
		slug: 'mikrofone-fuer-discord-oder-obs-saeubern',
		title: 'Mikrofone für Discord oder OBS säubern',
		seoTitle: 'Mikrofone für Discord oder OBS säubern',
		description: 'Lege mit OpenStentor 0.7.0 einen virtuellen Kanal an: deine Mikrofone am RODECaster Pro 2 ohne Lüfterrauschen, als ein Mikrofon für Discord, OBS oder einen Anruf.',
		summary: 'Ein Mikrofon aus den Kanälen deiner Wahl, mit Low Cut, Rauschunterdrückung und weiteren Effekten, das Discord, OBS oder ein Anruf wählen kann.',
		lead: `Ein virtueller Kanal ist ein Mikrofon, das aus mehreren Kanälen des ${COMPATIBLE} besteht. Du wählst, was hineingeht, was damit geschieht und wo es herauskommt: deine zwei Mikrofone ohne das Rauschen des Lüfters, mit den Pads unverändert dazu, für Discord. In die Konsole wird nichts geschrieben, und die Kanäle selbst ändern sich nicht. Es ist ein Reiter der Seite Computer, zwischen Wiedergabe und Mikrofone, in ${NAME} 0.7.0.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0, nach der Dokumentation und dem Code des Projekts. Die Effekte wurden an gemachten Klängen getestet. Eine echte Stimme in einem echten Anruf, Windows, macOS und die virtuellen Kabel wurden noch nicht ausprobiert.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Einen anlegen',
				blocks: [
					{
						ol: [
							'Öffne Computer, dann den Reiter Virtuelle Kanäle, und drücke „Virtuellen Kanal anlegen“.',
							'Wähle einen Start: „Meine Mikrofone, gesäubert“ (die Kanäle mit einem Mikrofon gehen hinein, Low Cut und Rauschunterdrückung sind an), „Mikrofone und Pads“, „Alles“ (jeder Kanal, ohne Effekt) oder „Leer“.',
							'Ändere bei Bedarf seinen „Name“. Diesen Namen zeigen andere Programme an.'
						]
					},
					{ p: 'Von Kanäle aus öffnet die Taste „Dieses Mikrofon für Anrufe säubern…“ unter Stimme denselben Reiter nur für dieses Mikrofon.' }
				]
			},
			{
				id: 'in',
				title: '2. Was hineingeht',
				blocks: [
					{ p: 'Unter „Was hineingeht“ sind die Tasten die Kanäle der Konsole, mit Farbe und Nummer: Drücke eine Taste, um einen Kanal herauszunehmen oder zurückzuholen. Ein Fader ohne Quelle wird nicht gezeigt. Jeder Kanal, der hineingeht, hat seinen „Pegel von …“, von aus bis +10 dB, und eine Taste:' },
					{
						ul: [
							'„Effekte“: Der Kanal geht durch die Effekte;',
							'„Wie es ist“: Er wird nach ihnen dazugegeben. Das ist der übliche Platz für Pads, Musik und Anrufe, denn die Rauschunterdrückung hält alles, was keine Stimme ist, für Rauschen.'
						]
					},
					{ p: 'Was an den Effekten vorbeigeht, wartet genauso lange wie sie, damit beides im Takt bleibt.' }
				]
			},
			{
				id: 'effects',
				title: '3. Was damit geschieht',
				blocks: [
					{ p: 'Unter „Was damit geschieht“ stehen acht Effekte, jeder einmal, in einer Reihenfolge, die du mit „Früher“ und „Später“ änderst. Der Ton geht durch die leuchtenden Tasten, von oben nach unten, dann durch den Master des Mixes und seinen Limiter. „Einstellungen von …“ öffnet die Einstellungen eines Effekts: einige im einfachen Modus, alle im erweiterten Modus.' },
					{
						table: {
							head: ['Effekt', 'Was er tut'],
							rows: [
								['Low Cut', 'Nimmt das Dröhnen weg.'],
								['Rauschunterdrückung', 'Nimmt weg, was keine Stimme ist: den Lüfter, die Tastatur, den Raum.'],
								['Noise Gate', 'Schließt den Ton, solange niemand spricht.'],
								['De-Esser', 'Mildert das „s“ und das „sch“.'],
								['Equalizer', 'Voller, klarer oder heller.'],
								['Kompressor', 'Rückt leise und laute Wörter näher zusammen.'],
								['Gain', 'Lauter oder leiser.'],
								['Limiter', 'Nie über einem Pegel.']
							]
						}
					},
					{ p: 'Einen Effekt ein- oder auszuschalten, zu verschieben oder eine Einstellung zu ändern, geschieht überblendet, sodass nichts knackt. Die Anzeige neben einer leuchtenden Taste sagt, was der Effekt gerade wegnimmt.' },
					{ p: 'Die Rauschunterdrückung ist [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), unter Linux, Windows und macOS gleich, ohne etwas zu installieren. Sie hält den Ton um 20 ms zurück, und die Seite sagt es: Die anderen Effekte fügen nichts hinzu. Bei 90 %, der üblichen Stärke, kann das Rauschen höchstens um 20 dB sinken; bei 100 % kann eine Stimme hohl klingen.' }
				]
			},
			{
				id: 'out',
				title: '4. Wo es herauskommt',
				blocks: [
					{ p: 'Schalte unter „Mikrofon für andere Programme“ den Schalter ein, und Discord, OBS oder ein Anruf können diesen Kanal als Mikrofon wählen. „Wählen Sie im anderen Programm dieses Mikrofon:“ zeigt seinen Namen, mit „Namen kopieren“.' },
					{
						ul: [
							'In Discord: Benutzereinstellungen, Stimme und Video, Eingabegerät, dann der angezeigte Name.',
							'In OBS: eine Audio-Eingangsaufnahme hinzufügen und denselben Namen wählen.',
							'Nutzt ein Programm schon ein Mikrofon, steht es unter „Wo es herauskommt“, und „Hier nutzen“ gibt ihm diesen Kanal.'
						]
					},
					{ p: 'Für das Radio oder das Netzwerk wähle den virtuellen Kanal in Übertragung als „Mix“ des Radios oder eines Ausgangs: Ein virtueller Kanal ist auch ein Mix des Reiters Mixe. „Hier mithören“ spielt ihn auf diesem Computer (Linux): Die Mikrofone sind darin, trage also Kopfhörer.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows und macOS',
				blocks: [
					{
						ul: [
							'Unter Linux ist das Mikrofon eine Quelle namens „RØDECaster: Name des Kanals“, die entsteht, solange OpenStentor läuft.',
							'Windows und macOS lassen nur einen Treiber ein Mikrofon hinzufügen, und OpenStentor installiert keinen. Installiere ein virtuelles Kabel, [VB-CABLE](https://vb-audio.com/Cable/) unter Windows oder [BlackHole](https://github.com/ExistentialAudio/BlackHole) unter macOS: OpenStentor findet es, ein Schalter erscheint, und die Seite sagt, welches Mikrofon du im anderen Programm wählst. Ein Kabel trägt einen Kanal.',
							'Ohne Kabel senden die Ausgänge von Übertragung den Kanal trotzdem, und OBS kann sie lesen. Die Aufnahme der Konsole ändert sich nicht.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Andere Wege zu einem Mikrofon',
				blocks: [
					{ p: 'Am Fuß des Reiters hält „Andere Wege zu einem Mikrofon“ zwei weitere bereit. „Neue kombinierte Quelle“ macht PipeWire selbst: Sie funktioniert auch, wenn OpenStentor geschlossen ist, und kann DeepFilterNet nutzen, eine stärkere Rauschunterdrückung, hat aber weder Pegel noch andere Effekte und erscheint erst nach einem Neustart von PipeWire. „Jeden Kanal anderen Programmen anbieten“ gibt jedem Kanal sein eigenes Mikrofon, unverändert.' }
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'An gemachten Klängen: Ein Rauschen fällt um mehr als 12 dB, während eine synthetische Stimme ihren Pegel auf 3 dB genau behält, die Verzögerung ist die, die die Seite nennt, die Reihenfolge der Effekte zählt, und das Ein- und Ausschalten, Verschieben und Einstellen eines Effekts hinterlässt keine Stufe im Ton.',
							'Noch nicht ausprobiert: eine echte Stimme in einem echten Anruf, Windows, macOS und die virtuellen Kabel.'
						]
					}
				]
			}
		],
		questions: [
			['Ändert es die Konsole?', 'Nein. In die Konsole wird nichts geschrieben, und die Kanäle selbst ändern sich nicht. Der virtuelle Kanal existiert nur auf dem Computer, solange OpenStentor läuft.'],
			['Funktioniert es in Discord und OBS?', 'Unter Linux erscheint das Mikrofon in beiden. Unter Windows und macOS braucht es ein virtuelles Kabel. Ein echter Anruf damit wurde noch nicht ausprobiert.'],
			['Warum sind Pads und Musik auf „Wie es ist“?', 'Die Rauschunterdrückung hält alles, was keine Stimme ist, für Rauschen: Musik und Klänge würden abgeschnitten. Tasten auf „Wie es ist“ werden nach den Effekten dazugegeben.'],
			['Fügt die Rauschunterdrückung eine Verzögerung hinzu?', 'Ja, 20 ms. Die Seite sagt es, und was an den Effekten vorbeigeht, wartet genauso lange, sodass alles im Takt bleibt.']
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
		title: 'Eine Show mit OBS von der Konsole aus fahren',
		seoTitle: 'Eine Show mit OBS von der Konsole aus fahren',
		description: 'OBS-Szenen mit den Pads einer RODECaster Pro 2 wechseln, die Vorschau auf Sendung schalten, die laufende Szene leuchten lassen und OBS-Pegel per Fader regeln.',
		summary: 'Szenen auf den Pads, Studiomodus mit Take-Pad, ein Tally und ein Fader, der einen OBS-Pegel regelt. Danach unter Linux jeden Fader auf eigener Spur.',
		lead: `Mit ${NAME} 0.7.0 arbeitet die ${COMPATIBLE} wie ein kleiner Videomischer für OBS. Die Pads sind die Szenentasten, ein Pad schaltet die Vorschau auf Sendung, das Pad der Szene auf Sendung leuchtet, und ein Fader kann die Lautstärke eines OBS-Eingangs regeln. ${NAME} spricht mit dem WebSocket-Server, der seit Version 28 in OBS eingebaut ist, du musst also nichts in OBS installieren. Die App von RØDE steuert OBS nicht. Der letzte Teil dieser Seite zeigt für Linux, wie du jeden Fader auf eine eigene Spur aufnimmst.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0. Die Anfragen an OBS wurden am Protokoll von OBS 32.1.1 geprüft. Die Steuerung von OBS wurde noch nicht mit einer echten Konsole ausprobiert. Der Multitrack-Teil wurde am 16. Dezember 2026 an einer ${COMPATIBLE} mit Firmware 1.7.7 und PipeWire 1.6.12 geprüft.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Den WebSocket-Server in OBS einschalten',
				blocks: [
					{ p: 'Du brauchst OBS 28 oder neuer. Der Server gehört schon zu OBS und ist standardmäßig aus. Die Menünamen unten sind die von OBS auf Englisch.' },
					{
						ol: [
							'Öffne in OBS Tools, dann WebSocket Server Settings.',
							'Hake Enable WebSocket server an. Der Port ist 4455, solange du ihn nicht änderst.',
							'Läuft OBS auf dem Computer, auf dem du OpenStentor nutzt, ist ein Passwort optional. Läuft OBS auf einem anderen Computer, setze eins.',
							'Die Schaltfläche Show Connect Info zeigt Adresse und Passwort zum Kopieren.'
						]
					},
					{ p: 'Das Protokoll ist in [der Dokumentation von obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) beschrieben (auf Englisch).' }
				]
			},
			{
				id: 'connect',
				title: '2. OpenStentor sagen, wo OBS ist',
				blocks: [
					{
						ol: [
							'Öffne die Seite OBS. Auf dem Reiter Szenen und Pads hat die erste Zeile, „OBS steuern“, einen Schalter, standardmäßig aus, und eine Taste „Verbindung“.',
							'Drücke „Verbindung“. Tippe bei „OBS-Adresse“ die Adresse als `host:port` ein, zum Beispiel `192.168.1.20:4455`. Leer bedeutet dieser Computer, Port 4455. Drücke „Anwenden“.',
							'Tippe bei „OBS-Passwort“ das Passwort des Servers ein, falls er eines hat, und drücke „Anwenden“. Es liegt in einer Datei, die nur du lesen kannst, und nie in einem Protokoll. „Vergessen“ entfernt es.',
							'Schalte „OBS steuern“ ein.'
						]
					},
					{ p: 'Die Seite sagt in Worten, wo die Verbindung steht. Ist OBS geschlossen, versucht OpenStentor es von selbst erneut, nach 1, 2, 4 und 8 Sekunden und danach alle 15 Sekunden. Es wartet nie auf OBS, die Oberfläche bleibt also nicht stehen.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Die Bank und die Szenen wählen',
				blocks: [
					{ p: 'Sind deine Pads Videopads, geh zu [Schritt 7](#video): Diesen hier brauchst du nicht. Für gewöhnliche Pads schalte „Szenen auf gewöhnlichen Pads“ ein und wähle eine Bank der Konsole und eine Szene für jedes Pad, das du willst. Nichts wird von selbst zugewiesen; „In der Reihenfolge von OBS füllen“ nimmt die ersten Szenen in der Reihenfolge, in der OBS sie auflistet.' },
					{ p: 'Das kann nur ein Trigger-Pad, denn nur ein Trigger-Pad sendet eine Nachricht, die OpenStentor beantworten kann. Die Seite sagt, welche der Pads mit einer Szene leer sind und welche etwas anderes tun.' },
					{
						ul: [
							'„Leere Pads zu Trigger-Pads machen“ legt an jedem leeren Platz, der eine Szene hat, ein Trigger-Pad an. Ein Pad mit Sound oder Effekt ändert es nie.',
							'Ein Pad bekommt seine Szene, sobald du sie wählst, und die MIDI-Zuweisungen der Einstellungen werden eingeschaltet. Ein Pad, das schon etwas anderes tut, bleibt, wie es ist, und wird genannt.',
							'Die Taste „Testen“ neben einem Pad tut, was das Pad tut.'
						]
					},
					{ note: '„Leere Pads zu Trigger-Pads machen“ schreibt in die Konsole, wie die Wahl der Art eines leeren Pads auf der Seite Pads. Sichere vorher dein Setup, wie bei jeder Änderung.' }
				]
			},
			{
				id: 'studio',
				title: '4. Studiomodus, Take-Pad und Übergang',
				blocks: [
					{ p: 'Im Studiomodus zeigt OBS neben der Szene auf Sendung eine Vorschau. Ist der Studiomodus an, legt ein Szenen-Pad seine Szene in die Vorschau, und das Take-Pad bringt die Vorschau auf Sendung. Ist er aus, bringt ein Szenen-Pad seine Szene sofort auf Sendung.' },
					{
						ul: [
							'„Take-Pad“: Wähle das Pad, das die Vorschau auf Sendung bringt. Außerhalb des Studiomodus lehnt OBS es ab, und OpenStentor sagt es in Worten.',
							'„Übergang“: Wie in OBS, Schnitt oder Fade. „Wie in OBS“ lässt den Übergang, den du dort gewählt hast, in Ruhe. Stelle bei einer Überblendung ihre Länge in „Dauer der Überblendung“ in Millisekunden ein.',
							'OpenStentor findet den Übergang an seiner Art, die Namen deiner Übergänge und die Sprache von OBS spielen also keine Rolle.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: die Szene auf Sendung sehen',
				blocks: [
					{ p: 'Auf der Seite hat das Pad der Szene auf Sendung eine rote Lampe, „Auf Sendung“, und das Pad in der Vorschau eine grüne, „Vorschau“.' },
					{ p: '„Pads nach der Szene auf Sendung leuchten lassen“ tut dasselbe auf der Konsole: Das Pad auf Sendung wird rot und das Pad in der Vorschau grün. Die Konsole kann ein Pad nicht dimmen, die anderen behalten also ihre Farbe. Es ist standardmäßig aus. Die Farben, die die Pads hatten, kommen zurück, wenn du es ausschaltest, wenn OBS verschwindet und wenn du OpenStentor beendest, und beim nächsten Start, wenn OpenStentor abgeschossen wurde.' }
				]
			},
			{
				id: 'fader',
				title: '6. Ein Fader, der die Lautstärke eines OBS-Eingangs bewegt',
				blocks: [
					{ p: '„Lautstärken von OBS auf den virtuellen Fadern“ verknüpft jeden virtuellen Fader der Konsole mit einem Eingang von OBS. Bewegst du den Fader, folgt die Lautstärke dieses Eingangs, von -100 bis +26 dB, dem Bereich von OBS.' },
					{ p: 'Ein physischer Fader wird so nie bewegt, und in die Konsole wird nichts geschrieben. In den ersten Momenten nach der Verbindung der Konsole wird nichts gesendet, das Lesen der Fader bewegt OBS also nie.' }
				]
			},
			{
				id: 'video',
				title: '7. Videopads',
				blocks: [
					{ p: 'Die Konsole hat Videopads (Camera, Scene, Media, Overlay, Control), gemacht für einen RØDECaster Video. Ohne ihn gibt „Videopads steuern OBS“ (standardmäßig aus) ihnen in OBS eine Bedeutung: Camera- und Scene-Tasten bringen die Szene auf Sendung, die du gewählt hast, Media-Tasten starten eine Medienquelle neu oder stoppen sie, Overlay-Tasten blenden eine Quelle ein oder aus, und Control-Tasten blenden nach Schwarz, nehmen die Vorschau oder schneiden. Nichts ist zugewiesen, bis du wählst. „Szenen von OBS in ihrer Reihenfolge nehmen“ macht es für dich: Kamera 1 nimmt die erste Szene, Kamera 2 die zweite.' },
					{
						ul: [
							'„Bank 8 zur Videobank machen“ macht die leeren Pads der Bank 8 zu Videopads. Ein Pad anderer Art bleibt unberührt.',
							'„OBS-Namen auf der Konsole anzeigen“ benennt die Videopads nach ihrer Szene oder Quelle um, außer denen, die du selbst benannt hast.',
							'„Videopads nach der Szene auf Sendung beleuchten“ färbt sie wie das Tally. Das ist ungetestet, weil Videopads keine eigene Palettenfarbe haben.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Weitere Pads für OBS',
				blocks: [
					{ p: 'Im Editor eines Pads gibt es unter „OBS steuern“ mehr als die Szene:' },
					{
						table: {
							head: ['Pad-Aktion', 'Was sie tut'],
							rows: [
								['OBS-Szene wechseln', 'Bringt eine Szene auf Sendung.'],
								['Aufnahme in OBS starten oder beenden', 'Dasselbe Pad startet, dann beendet es.'],
								['Stream in OBS starten oder beenden', 'Dasselbe Pad startet, dann beendet es.'],
								['Eine Quelle in OBS ein- oder ausblenden', 'In einer Szene, die du nennst. Einblenden, ausblenden oder umschalten.'],
								['Eine Quelle in OBS stumm- oder wieder laut schalten', 'Ein Audioeingang von OBS. An, aus oder umschalten.'],
								['Replay-Puffer von OBS speichern', 'Der Replay-Puffer muss zuerst in OBS gestartet werden.'],
								['Einen Screenshot in OBS aufnehmen', 'Ein PNG der Szene auf Sendung, in deinem Ordner Bilder. OBS schreibt die Datei, es muss also auf diesem Computer laufen.'],
								['Virtuelle Kamera von OBS starten oder stoppen', 'Dasselbe Pad startet, dann beendet es.']
							]
						}
					},
					{ p: 'Um mehrere davon mit einem Druck auszulösen, mache eine Komposition: Der Reiter Kompositionen der Seite OBS führt eine Liste von Schritten (eine OBS-Szene, ein Mute, einen Mix, die Aufnahme) von einem Pad, einem Kürzel oder seiner eigenen Zeile aus aus.' }
				]
			},
			{
				id: 'dock',
				title: '9. Die Szenen und die Pads in OBS',
				blocks: [
					{ p: 'Seit 0.8.0 gibt die Anwendung OBS ein Dock: ein schmales Feld mit den Szenen, den Pads der Bank in ihren Farben, dem Rekorder des Pults und einer Stummtaste für jeden Kanal. So führst du die Sendung, ohne OBS zu verlassen.' },
					{
						ol: [
							'Schalte auf der Seite OBS der Anwendung „Dock in OBS“ ein und drücke „Kopieren“.',
							'Öffne in OBS Docks, dann Benutzerdefinierte Browser-Docks.',
							'Gib dem Dock einen Namen, füge die Adresse ein und klicke auf Anwenden.'
						]
					},
					{ p: 'Das Dock antwortet nur auf diesem Computer, und seine Adresse enthält einen geheimen Schlüssel: Zeige sie nicht im Stream. „Neue Adresse“ ersetzt sie und trennt die offenen Docks. Unter Linux mit Wayland hat OBS keine Browser-Docks: Füge die Adresse stattdessen in ein Browserfenster ein. Es wurde in OBS 32.2 mit dem simulierten Pult ausprobiert, noch nicht mit einem echten.' }
				]
			},
			{
				id: 'trouble',
				title: 'Wenn etwas nicht antwortet',
				blocks: [
					{
						table: {
							head: ['Was du siehst', 'Was zu prüfen ist'],
							rows: [
								['Die Seite sagt, OBS antwortet nicht', 'OBS ist geschlossen, oder sein Server ist aus (Schritt 1), oder Adresse oder Port stimmen nicht. Ein anderer Computer braucht vielleicht eine Firewall, die den Port durchlässt.'],
								['Ein Passwort wird abgelehnt', 'Tippe es bei „OBS-Passwort“ noch einmal ein. Es leer zu lassen geht nur, wenn der Server von OBS kein Passwort hat.'],
								['Eine Szene existiert nicht', 'Der Name muss der sein, den OBS zeigt. Wähle ihn aus der Liste, die der Editor von OBS lädt, statt ihn zu tippen.'],
								['Das Take-Pad wird abgelehnt', 'Der Studiomodus ist in OBS aus.'],
								['Ein Pad tut nichts', 'Es ist kein Trigger-Pad, die MIDI-Zuweisungen sind aus, „OBS steuern“ ist aus, oder OpenStentor läuft nicht. Es funktioniert nur, solange OpenStentor läuft.'],
								['Die Pads leuchten nicht', '„Pads nach der Szene auf Sendung leuchten lassen“ ist aus, oder du bist im einfachen Modus.']
							]
						}
					},
					{ p: 'Ein Problem wird einmal gemeldet. Es wird nicht erneut gemeldet, bis eine Anfrage geklappt oder sich eine Einstellung geändert hat.' }
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'Die Anfragen und Antworten folgen dem Protokoll von OBS 32.1.1.',
							'Noch keine echte Konsole hat OBS gesteuert. OBS auf einem anderen Computer, OBS als Flatpak und OpenStentor unter Windows und macOS wurden auch noch nicht ausprobiert.',
							'Die Szenen-Pads, der Take, der Fade und das Tally müssen noch in einer echten Show gesehen werden.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multitrack unter Linux: die Konsole in den Multitrack-Modus schalten',
				blocks: [
					{ p: 'Schalte Multitrack ein und wähle in den USB-Einstellungen der Konsole den erweiterten Eingang USB 1 (Outputs, Multitrack, USB, laut RØDEs Anleitung). Die Konsole kommt mit einer anderen ID am USB-Bus zurück. Prüfe es:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du solltest `19f7:0094` sehen: Multitrack ein, Pre- oder Post-Fader, mit erweitertem Eingang. In diesem Modus wurde aufgezeichnet. Pre-Fader und Post-Fader wurden nicht verglichen. In den drei anderen Modi (`0037`, `0092`, `0078`) heißen die Geräte vielleicht anders.' },
					{ p: 'RØDE dokumentiert für seine Treiber unter Windows und macOS einen Multitrack-Stream mit 16 Kanälen: den Mix, die vier XLR- oder TRS-Eingänge, Bluetooth, die Pads, dann USB Main, USB Chat und USB Secondary. Laut RØDEs Versionshinweisen folgt der Multitrack seit der Firmware 1.7.3 dem Aufbau des Mixers. Die Eingänge unten wurden in PipeWire mit Firmware 1.7.7 aufgezeichnet, und ihr Aufbau unterscheidet sich von dem mit 16 Kanälen.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multitrack unter Linux: die zehn Eingänge',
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
				id: 'tracks',
				title: 'Multitrack unter Linux: in OBS aufnehmen (noch nicht ausprobiert)',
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
					{ p: 'Seit 0.7.0 geht es einfacher: Schalte „Jeden Kanal anderen Programmen anbieten“ ein (Seite Computer, Reiter Virtuelle Kanäle, ganz unten). Jeder Kanal erscheint dann in OBS als eigenes Mikrofon, benannt wie in der Anwendung, zum Beispiel `RØDECaster: Alice`, und sonst bewegt sich nichts. Das ist geschrieben, aber noch nicht ausprobiert.' },
					{ p: 'RØDE hat auch eine Seite zu OBS und Multitrack, geschrieben für den Duo und seinen Treiber unter Windows und macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multitrack: was nicht ausprobiert wurde',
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
			},
		],
		questions: [
			['Kann ich jeden Fader eines RODECaster Pro 2 in OBS unter Linux auf eine eigene Spur aufnehmen?', 'Es sollte funktionieren, denn PipeWire zeigt jeden Fader als eigenen Stereo-Eingang, und OBS kann sie einzeln nehmen. Diese Eingänge wurden an einer echten Konsole aufgezeichnet, aber OBS wurde noch nicht ausprobiert.'],
			['Brauche ich RØDEs Treiber für virtuelle Geräte unter Linux?', 'Nein, der Treiber ist für Windows und macOS. Unter Linux sind die Eingänge gewöhnliche USB-Kanäle, die PipeWire von selbst findet.'],
			['Warum sehe ich keine zehn Eingänge?', 'Prüfe, dass `lsusb -d 19f7:` `19f7:0094` zeigt, also Multitrack ein mit erweitertem Eingang, und dass die Karte auf ihrem Profil `HiFi` steht ([die Prüfungen](guide:detect)). Die anderen Modi wurden nicht aufgezeichnet.'],
			['Welcher Eingang ist der ganze Mix?', '„RODECaster Pro II Main“, der Ausgang Main der Konsole, auf den USB-Kanälen 1 und 2.'],
			['Muss ich etwas in OBS installieren?', 'Nein. OBS 28 und neuer hat den WebSocket-Server eingebaut. Du schaltest ihn nur ein, unter Tools, WebSocket Server Settings.'],
			['Kann OBS auf einem anderen Computer laufen?', 'Die Adresse nimmt `host:port`, es sollte also gehen. Niemand hat es bisher ausprobiert. Nimm dann ein Passwort und lass den Port durch die Firewall.'],
			['Warum tut ein Pad nichts?', 'Nur ein Trigger-Pad kann OBS steuern, und OpenStentor muss mit eingeschaltetem „OBS steuern“ laufen. [Die Prüfungen](#trouble) gehen die anderen Ursachen durch.'],
			['Kann die App von RØDE das?', 'Nein. Die App von RØDE steuert OBS nicht, und es gibt sie nicht für Linux.']
		]
	},

	phone: {
		slug: 'konsole-mit-dem-smartphone-steuern',
		title: 'Die Konsole mit dem Smartphone steuern',
		seoTitle: 'Die Konsole mit dem Smartphone steuern',
		description: 'Fader bewegen, Pads drücken und aufnehmen von einem Smartphone oder Tablet im selben Netz, mit OpenStentor 0.7.0: einschalten, koppeln, Sicherheit.',
		summary: 'Eine Seite für ein Smartphone oder Tablet in deinem Netz: Fader, Stummschaltungen, Pads und Recorder, nach der Kopplung mit einem 6-stelligen Code.',
		lead: `Mit ${NAME} 0.7.0 kann ein Smartphone oder Tablet im selben Netz eine Seite öffnen, die die Fader bewegt, die Pads drückt und die Aufnahme der ${COMPATIBLE} startet. Auf dem Smartphone ist nichts zu installieren, weder unter Android noch unter iOS. Es ist aus, bis du es einschaltest. Die App von RØDE hat keine solche Seite.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0, nach der Dokumentation und dem Code des Projekts. Die Seite wurde noch nicht mit einer echten Konsole ausprobiert.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Einschalten',
				blocks: [
					{ p: 'Schalte in den Einstellungen unter „Fernsteuerung“ „Fernsteuerung per Smartphone oder Tablet“ ein. Die Einstellungen zeigen dann die Adresse der Seite, die so aussieht:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'Die Zahl nach dem Doppelpunkt ist der Port, 9173, solange du ihn nicht unter „Port der Fernsteuerung“ änderst. Diese Seite wird an allen Adressen des Computers angeboten, weil das Smartphone ein anderes Gerät ist. Alles andere von OpenStentor bleibt auf dem Computer.' }
				]
			},
			{
				id: 'pair',
				title: '2. Das Smartphone koppeln',
				blocks: [
					{
						ol: [
							'Öffne diese Adresse im Browser des Smartphones.',
							'Die Seite fragt nach einem Code. Gib den 6-stelligen ein, den die Einstellungen unter „Kopplungscode“ zeigen.',
							'Das Smartphone ist gekoppelt. Es behält einen Schlüssel in seinem Browser, du gibst den Code nicht noch einmal ein.'
						]
					},
					{ p: 'Ein Code gilt einmal und 10 Minuten lang. Nach 5 falschen Versuchen geht er nicht mehr, und die Einstellungen zeigen einen neuen. „Neuer Code“ erzeugt jederzeit einen.' }
				]
			},
			{
				id: 'page',
				title: 'Was die Seite bietet',
				blocks: [
					{
						ul: [
							'Den Recorder: starten, stoppen, eine Markierung und die Zeit.',
							'Die neun Fader: Stumm- und Mithörtasten für jeden, einen Regler bei den virtuellen und den Pegel der physischen, der angezeigt wird und sich nicht bewegen lässt.',
							'Die Pads der Bank in ihren Farben, mit vorheriger und nächster Bank. Ein Pad, das nur spielt, solange man es hält, spielt, solange dein Finger darauf liegt.'
						]
					},
					{ p: 'Die Seite folgt dem hellen oder dunklen Aussehen des Smartphones und spricht die Sprache der Anwendung. Es gelten dieselben Regeln wie in der Anwendung: Eine Recorder-Taste wirkt nur im passenden Zustand.' }
				]
			},
			{
				id: 'safety',
				title: 'Sicherheit, in einfachen Worten',
				blocks: [
					{
						ul: [
							'Nur ein Gerät im selben Netz erreicht die Seite. Sie ist nicht fürs Internet gedacht: Öffne den Port nicht auf deinem Router.',
							'Ein Gerät muss mit dem Code gekoppelt sein, bevor es irgendetwas tun kann. Bis zu 16 Geräte können gekoppelt werden.',
							'Der Verkehr läuft über einfaches HTTP. Jeder im selben Netz kann ihn lesen. Nimm ein Netz, dem du traust, kein öffentliches WLAN.',
							'Der Computer behält nur einen Fingerabdruck jedes Schlüssels, in einer Datei, die nur du lesen kannst.',
							'Ein gekoppeltes Smartphone kann nur tun, was die Seite zeigt. Den Rest der Steuerschnittstelle von OpenStentor erreicht es nicht.'
						]
					},
					{ p: 'Um die Smartphones zu vergessen, drücke in den Einstellungen „Gekoppelte Geräte vergessen“. Das löscht sie und schließt die offenen Seiten. Um alles zu beenden, schalte den Schalter aus: Nichts hört mehr zu.' }
				]
			},
			{
				id: 'problems',
				title: 'Wenn die Seite sich nicht öffnet',
				blocks: [
					{
						ul: [
							'OpenStentor muss laufen, mit eingeschaltetem Schalter.',
							'Das Smartphone muss im selben Netz sein. Ein Gäste-WLAN hält seine Geräte oft voneinander getrennt.',
							'Gib die Adresse genau so ein, wie die Einstellungen sie zeigen, mit `http://` und nicht `https://`.',
							'Eine Firewall auf dem Computer kann den Port sperren. Sagen die Einstellungen „An, hört nicht zu“, wähle unter „Port der Fernsteuerung“ einen anderen Port.'
						]
					}
				]
			}
		],
		questions: [
			['Brauche ich eine App auf dem Smartphone?', 'Nein. Die Seite öffnet sich im Browser, unter Android und unter iOS.'],
			['Geht das auch außerhalb von zu Hause?', 'Nein. Es ist für ein Smartphone im selben Netz wie der Computer gemacht und sollte nicht ins Internet geöffnet werden.'],
			['Kann jemand in meinem WLAN die Konsole übernehmen?', 'Nicht ohne den Code, und ein Code gilt nur einmal. Aber der Verkehr ist nicht verschlüsselt: Jemand im selben Netz könnte lesen, was das Smartphone sendet. Nimm ein Netz, dem du traust.'],
			['Kann die App von RØDE das?', 'Nein. Die App von RØDE hat keine Seite für ein Smartphone oder Tablet und gibt es nicht für Linux.']
		]
	},

	radio: {
		slug: 'konsole-an-ein-internetradio-streamen',
		title: 'Die Konsole an ein Internetradio streamen',
		seoTitle: 'Die Konsole an ein Internetradio streamen',
		description: 'Schicke den Mix eines RODECaster Pro 2 mit OpenStentor 0.7.0 vom Computer an Icecast, SHOUTcast oder AzuraCast: eine Adresse, ein Test, dann auf Sendung.',
		summary: 'Der Mix der Konsole geht vom Computer an Icecast, SHOUTcast oder AzuraCast: eine Adresse einfügen, testen, dann auf Sendung.',
		lead: `Mit ${NAME} 0.7.0 schickt der Computer den Mix des ${COMPATIBLE} an einen Radioserver: Icecast, SHOUTcast oder eine AzuraCast-Station. Der Ton wird über das USB-Kabel gelesen, auf dem Computer kodiert und von dort gesendet. Nichts läuft über die Cloud von RØDE, nichts wird in die Konsole geschrieben, und nichts geht raus, bevor du „Auf Sendung gehen“ drückst. Alles liegt auf der Seite Übertragung im Reiter Radio.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0. Am 18. Dezember 2026 wurden die Anfragen der Anwendung an einen echten Icecast-2.4.4-Server geschickt, und das Lesen der AzuraCast-Stationen wurde mit der öffentlichen Demo verglichen. SHOUTcast wurde noch nicht an einem echten Server ausprobiert, und noch keine Sendung lief von einer echten Konsole.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Was du brauchst',
				blocks: [
					{
						ul: [
							'Die Konsole per USB angeschlossen, mit eingeschaltetem USB-Audio. Das Radio sendet den Hauptmix der Konsole oder einen auf dem Computer gemachten Mix, wie du es wählst.',
							'`ffmpeg` mit dem Kodierer des gewählten Formats: `libmp3lame` für MP3, `libopus` für Opus, `aac` für AAC. Unter Fedora hat das Paket `ffmpeg-free` keinen MP3-Kodierer: nimm das `ffmpeg` von RPM Fusion. Fehlt es, sagt es die Seite.',
							'Ein Quellpasswort: das des Icecast- oder SHOUTcast-Servers oder das eines DJ-Kontos in AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Den Server angeben: die Adresse einfügen',
				blocks: [
					{
						ol: [
							'Öffne Übertragung, dann den Reiter Radio. Solange kein Server angegeben ist, steht dort „Geben Sie zuerst unten den Server Ihres Radios an.“',
							'Wähle in den Einstellungen des Servers unter „Wohin streamen Sie?“ AzuraCast, Icecast oder SHOUTcast.',
							'Füge die Adresse, die dir dein Radio gegeben hat, bei „Fügen Sie die erhaltene Adresse ein“ ein und drücke „Ausfüllen“. Die Felder füllen sich von selbst: Art, Adresse, Port, Mountpoint, Benutzer und Passwort. Drücke „Speichern“.'
						]
					},
					{ code: 'icecast://source:passwort@radio.beispiel:8000/live\nshoutcast://radio.beispiel:8000\nhttps://radio.beispiel/public/meine_station' },
					{ p: 'Die dritte Form, die Adresse einer AzuraCast-Station, schaltet die Einstellungen auf AzuraCast. Das Standardformat ist MP3 mit 128 kbit/s in Stereo: Jeder Server nimmt es an und jeder Player spielt es ab. Nach dem Speichern ist der Server eine Zeile der Liste „Server“, mit seinem Zustand und den Tasten „Bearbeiten“ und „Entfernen“.' }
				]
			},
			{
				id: 'air',
				title: '2. Testen, dann auf Sendung gehen',
				blocks: [
					{
						ol: [
							'Drücke in den Einstellungen des Servers „Verbindung testen“. Die Anwendung verbindet sich und trennt sofort wieder, ohne etwas zu senden, und sagt in Worten, was der Server geantwortet hat. Bei SHOUTcast findet sie auch heraus, ob der Server Version 1 oder 2 ist.',
							'Drücke oben im Reiter „Auf Sendung gehen“. Die oberste Zeile der Seite lautet jetzt „Auf Sendung“, mit einer Taste „Stopp“, die es beendet.',
							'Zum Beenden drückst du „Stopp“. Auch das Beenden von OpenStentor stoppt den Stream.'
						]
					},
					{ p: 'Der Zustand steht in Worten: Verbindung wird aufgebaut, live seit 1:23 mit 128 kbit/s, „Abgelehnt: falsches Passwort“, „Abgelehnt: Der Mountpoint wird bereits verwendet“ oder „Der Server ist nicht erreichbar. Neuer Versuch in 8 s“. Bei mehreren Servern bringt „Nur auf … auf Sendung gehen“ nur einen davon auf Sendung.' }
				]
			},
			{
				id: 'mix',
				title: '3. Wählen, was gesendet wird',
				blocks: [
					{ p: 'Unter „Mix“, auch im einfachen Modus, sendet das Radio den Hauptmix der Konsole. Es kann stattdessen einen auf dem Computer gemachten Mix senden, zum Beispiel ohne den Anruf-Kanal und mit etwas leiserer Musik: „Mix dafür erstellen“ legt einen nach dem Radio benannten Mix an und schickt ihn dorthin, und im [Reiter Mixe](guide:network#mixes) stellst du ihn ein. Ein auf Sendung geänderter Pegel wird sofort ohne Unterbrechung übernommen. Alle Server der Liste bekommen denselben Mix.' },
					{ p: 'Auch ein [virtueller Kanal](guide:virtual) kann der Mix des Radios sein: deine Mikrofone, gesäubert, ohne die Pads.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Mit AzuraCast',
				blocks: [
					{
						ol: [
							'Erstelle in AzuraCast unter deinem Konto einen API-Schlüssel. Füge ihn bei „AzuraCast-API-Schlüssel“ ein, zusammen mit der „AzuraCast-Adresse“ des Panels. Er liegt in einer Datei, die nur du lesen kannst.',
							'Drücke „Meine Stationen suchen“, wähle eine „Station“ und dann den Mountpoint, dessen „Format“ du willst. Der Stream übernimmt sein Format und seine Bitrate.',
							'Öffne in der Station Streamers/DJs und füge ein Konto hinzu. Trage seinen Namen und sein Passwort bei „Name des DJ-Kontos“ und „DJ-Passwort“ ein: AzuraCast lässt niemanden ein DJ-Passwort zurücklesen. Die Verbindung geht an den DJ-Port der Station.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. Im erweiterten Modus',
				blocks: [
					{
						ul: [
							'Das „Audioformat“: MP3, Opus oder AAC, und die „Bitrate“. Opus klingt bei niedriger Bitrate besser, aber nur Icecast nimmt es an.',
							'„Weiteren Server hinzufügen“: mehrere Radios gleichzeitig. Für jedes Format und jede Bitrate läuft eine Kodierung, die alle Ziele teilen, die sie nutzen.',
							'„Namen des laufenden Sounds anzeigen“ lässt den Namen des Soundboard-Sounds an die Stelle des „Name der Sendung“ treten, solange er läuft. Der „Name der Sendung“, auch im einfachen Modus sichtbar, wird den Servern, die ihn annehmen, als laufender Titel geschickt. Ein Opus-Stream bekommt keinen Titel.',
							'„Auf Sendung gehen, wenn die Konsole die Aufnahme startet“, standardmäßig aus: Der Stream startet mit dem Recorder der Konsole und endet mit ihm.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Wenn die Verbindung abbricht',
				blocks: [
					{ p: 'Ein Ziel, das seinen Server verliert, versucht es nach 2, 4, 8 und 16 Sekunden erneut, danach alle 30 Sekunden. Ein falsches Passwort oder ein abgelehntes Format wird nicht erneut versucht: Die Seite zeigt es, und du behebst es. Verschwindet die Konsole oder hält `ffmpeg` an, hält alles an, und die Seite sagt warum.' }
				]
			},
			{
				id: 'safety',
				title: 'Passwörter',
				blocks: [
					{
						ul: [
							'Die Passwörter und der AzuraCast-Schlüssel liegen in Dateien, die nur du lesen kannst, nie in einem Protokoll oder einer Fehlermeldung.',
							'Die Verbindung zum Radioserver wird von OpenStentor nicht verschlüsselt. Ein Passwort, das über das Internet an einen Server geht, reist im Klartext, es sei denn, du erreichst ihn über einen Tunnel. Der TLS-Port von Icecast wird nicht unterstützt.',
							'Der AzuraCast-Schlüssel geht an die Adresse, die du angegeben hast: Nimm lieber eine `https://`-Adresse.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows und macOS',
				blocks: [
					{ p: 'Das Radio funktioniert auf den drei Systemen gleich: Die Konsole wird unter Linux über PipeWire gelesen und unter Windows und macOS über die Audiogeräte der Konsole, geschrieben und dort noch nicht ausprobiert. Läuft die Konsole mit 44,1 kHz, folgt der Kodierer ihrer Rate. Unter macOS wartet das erste Lesen auf die Erlaubnis, das Mikrofon zu benutzen.' }
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'Am 18. Dezember 2026, gegen Icecast 2.4.4: eine Quelle, die sich verbindet, ein bereits belegter Mountpoint abgelehnt, ein falsches Passwort abgelehnt, die ältere Methode der Server vor 2.4 und der gesendete Titel.',
							'Die Liste der AzuraCast-Stationen, verglichen mit der der öffentlichen Demo.',
							'Noch nicht ausprobiert: SHOUTcast 1 und 2 an einem echten Server, eine ganze Sendung von einer echten Konsole und das Radio unter Windows und macOS.'
						]
					}
				]
			}
		],
		questions: [
			['Läuft der Ton über die Cloud von RØDE?', 'Nein. Er wird über das USB-Kabel gelesen, auf dem Computer kodiert und direkt an deinen Radioserver geschickt.'],
			['Warum fehlt MP3 unter Fedora?', 'Das Paket `ffmpeg-free` von Fedora hat keinen MP3-Kodierer. Installiere das `ffmpeg` von RPM Fusion oder wähle Opus, wenn dein Server ein Icecast ist.'],
			['Kann ich an zwei Radios gleichzeitig streamen?', 'Ja, mit „Weiteren Server hinzufügen“, im erweiterten Modus. Zwei Server im selben Format und mit derselben Bitrate kosten eine Kodierung.'],
			['Kann ich die Anrufe aus dem Stream heraushalten?', 'Ja. Mache einen [Mix auf dem Computer](guide:network#mixes) ohne den Anruf-Kanal und wähle ihn dann unter „Mix“.']
		]
	},

	network: {
		slug: 'klang-im-lokalen-netzwerk-teilen',
		title: 'Den Klang der Konsole im Netzwerk teilen',
		seoTitle: 'Den Klang der Konsole im Netzwerk teilen',
		description: 'Höre einen RODECaster Pro 2 auf Handy, Fernseher oder in VLC im selben Netzwerk, oder schicke ihn per RTSP oder NDI an eine Regie, mit OpenStentor 0.7.0.',
		summary: 'Ein Hörlink für jedes Gerät im Haus, ein eigens gemachter Mix und Streams mit geringer Latenz für eine Regie: RTP, RTSP, NDI.',
		lead: `Mit ${NAME} 0.7.0 teilt der Computer den Klang des ${COMPATIBLE} mit den anderen Geräten im Netzwerk: einem Handy, einem Fernseher, einem anderen Computer, einer Regie. Alles ist standardmäßig aus, nichts geht ins Internet, und nichts wird in die Konsole geschrieben. Alles liegt auf der Seite Übertragung im Reiter Lokales Netzwerk: eine Zeile für jede Art zu hören, mit Schalter, was das Einschalten bewirkt und für wen, dem Zustand in Worten, der Adresse und „Adresse kopieren“.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0, nach der Dokumentation und dem Code des Projekts. Nichts auf dieser Seite wurde bisher mit einer echten Konsole ausprobiert, und der NDI-Ausgang wurde nirgends ausprobiert.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Auf dem Handy oder in VLC hören',
				blocks: [
					{
						ol: [
							'Öffne Übertragung, dann den Reiter Lokales Netzwerk, und schalte die Zeile „Im Browser oder in VLC hören“ ein.',
							'Drücke auf dieser Zeile „Einstellungen“ und wähle die „Qualität“: Normal (MP3 mit 128 kbit/s), Hoch (MP3 mit 320 kbit/s) oder Verlustfrei (FLAC).',
							'Drücke „Adresse kopieren“ und öffne sie auf dem anderen Gerät.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'Ein Browser, VLC, mpv, Kodi oder ein Fernseher spielt es ab, etwa eine Sekunde verzögert. Ohne `/listen` öffnet die Adresse eine Seite mit Player und den Schritten für VLC und OBS. In OBS: eine Medienquelle hinzufügen, Lokale Datei abwählen und die Adresse einfügen. Die Zeile sagt, wie viele zuhören: „Ein, 3 hören zu“.' },
					{ p: 'MP3, Opus, AAC und FLAC brauchen `ffmpeg`; fehlt es, sagt die Seite, wie man es installiert. Beim ersten Mal fragt Windows, ob die Anwendung durchgelassen werden soll: Erlaube nur private Netzwerke.' }
				]
			},
			{
				id: 'who',
				title: '2. Wählen, wer zuhören darf',
				blocks: [
					{
						ul: [
							'Standardmäßig jeder im Netzwerk: „Jeder in Ihrem Netzwerk“. Eine Internetadresse wird nie beantwortet.',
							'„Privater Link“ hängt der Adresse einen zufälligen Schlüssel an: Ohne ihn hört man nichts. „Neuen privaten Link erstellen“ macht einen anderen, und die alte Adresse funktioniert nicht mehr.',
							'Im erweiterten Modus: „Benutzername und Passwort“ und „Nur diese Adressen“, eine Liste von Adressen oder Bereichen.'
						]
					},
					{ p: 'Eine Ablehnung sagt nie, welche Prüfung gescheitert ist. Die Seite der Handy-Fernbedienung bietet „Mix anhören“ nur an, wenn das Hören weder Schlüssel noch Passwort noch Liste hat.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Einen auf dem Computer gemachten Mix senden',
				blocks: [
					{ p: 'Was rausgeht, muss nicht der Mix der Konsole sein. Der Reiter Mixe der Seite Übertragung macht eigene Mixe aus den Multitrack-Kanälen, um genau das zu senden, was gebraucht wird, und Kanäle wegzulassen. Es ist nicht die Seite Mixe der Konsole: Dort wird nichts geschrieben.' },
					{
						ol: [
							'Drücke im Reiter Mixe „Mix hinzufügen“ und gib ihm einen „Name“, zum Beispiel „Radio“.',
							'Das Pult hat für jeden Kanal der Konsole einen Streifen, benannt wie in der Anwendung. Die Taste eines Streifens leuchtet, solange der Kanal im Mix ist; sie zu drücken nimmt den Kanal heraus oder holt ihn zurück. Der Fader stellt den Pegel ein; ein Meter folgt jedem Kanal und dem Mix.',
							'Wähle in den Einstellungen eines Ausgangs den Mix unter „Mix“. „Mix dafür erstellen“ macht beides auf einmal: Es legt einen nach dem Ausgang benannten Mix an und schickt ihn dorthin.'
						]
					},
					{ p: 'Im erweiterten Modus hat jeder Streifen auch ein Panorama, und der Mix hat die Effekte eines Kanals (Gain, Tiefen, Mitten und Höhen, Hochpassfilter, Kompressor), eine „Verzögerung (ms)“, einen Mono- oder Stereo-„Ausgang“ und einen „Limiter“ bei -1 dBFS, am besten eingeschaltet. „Hier mithören“ spielt den Mix auf diesem Computer ab (Linux): Die Mikrofone sind darin, trage also Kopfhörer. Ein Pegel, der sich bewegt, wird innerhalb von etwa zehn Millisekunden übernommen, ohne den Ausgang zu unterbrechen. Nur der Wechsel zwischen Mono und Stereo oder das Löschen des Mixes startet neu, was ihn sendet.' }
				]
			},
			{
				id: 'channels',
				title: '4. Im erweiterten Modus: mehrere Kanäle senden',
				blocks: [
					{ p: '„Was gesendet wird“ bietet auch „Hauptmix und Fader 1 bis 8“ oder „Eine andere Kanalliste“, mit Kommas geschrieben: `main,fader-1,fader-2`. Wie viele Kanäle durchgehen, hängt vom Ausgang ab:' },
					{
						table: {
							head: ['Ausgang', 'Kanäle'],
							rows: [
								['Hören in MP3 oder AAC', 'höchstens 2'],
								['Hören in Opus oder FLAC', 'höchstens 8'],
								['Hören in WAV', 'so viele wie in der Liste'],
								['Stream mit geringer Latenz', 'höchstens 64, 8 empfohlen für AES67-Empfänger'],
								['RTSP und NDI', 'so viele wie in der Liste']
							]
						}
					},
					{ p: 'Die Namen der Kanäle stehen in der Beschreibung des Streams, aber die meisten Player ignorieren sie.' }
				]
			},
			{
				id: 'rtp',
				title: '5. Ein Stream mit geringer Latenz für VLC und PipeWire',
				blocks: [
					{ p: 'Die Zeile „Geringe Latenz für VLC und Linux“ sendet den Ton unkomprimiert an eine Multicast-Gruppe, etwa 100 ms hinter der Konsole, und kündigt ihn alle 5 Sekunden an. PipeWire findet ihn auf einem anderen Computer, der auf diese Ankündigungen lauscht.' },
					{ p: 'VLC kann diesen Stream nicht über eine `rtp://`-Adresse öffnen. Drei Wege, auf der Zeile angezeigt, solange er läuft:' },
					{
						ul: [
							'In VLC: Wiedergabeliste, Lokales Netzwerk, Netzwerk-Streams (SAP).',
							'„Datei für VLC speichern“ schreibt `OpenStentor.sdp` in deinen Ordner Downloads. In VLC: Medien, Datei öffnen, wähle sie.',
							'Ist auch „Im Browser oder in VLC hören“ eingeschaltet, ist „In VLC öffnen“ eine Adresse, die du bei „Netzwerkstream öffnen“ einfügst. Sie hat denselben Schutz wie die anderen HTTP-Adressen.'
						]
					},
					{ note: 'Ein Multicast-Stream kann nicht geschützt werden: Das ganze Netzwerk kann ihn empfangen. In den Einstellungen der Zeile schickt „Nur ein Computer (privat)“ ihn an eine einzige Adresse und kündigt ihn nicht an.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. Ein RTSP-Stream für eine Regie',
				blocks: [
					{ p: 'Die Zeile „Für VLC und OBS“ gibt eine Adresse, die VLC, ffplay und die Medienquelle von OBS (Lokale Datei abgewählt) öffnen können. Der Ton ist unkomprimiert, kommt etwa 100 ms nach der Konsole an, und 8 Player können gleichzeitig hören, höchstens 64. Im erweiterten Modus lassen sich Port und Pfad ändern.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Blockiert das Netzwerk UDP, bitte den Player um TCP, zum Beispiel `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. „Nur diese Adressen“ und „Benutzername und Passwort“ schützen auch RTSP, aber das Passwort reist dort im Klartext, und einen privaten Link gibt es dafür nicht.' }
				]
			},
			{
				id: 'ndi',
				title: '7. NDI®-Ton für eine Regie (noch nicht ausprobiert)',
				blocks: [
					{ p: 'Die Zeile „Für Videoprogramme“ lässt die Konsole in der NDI-Software des Netzwerks erscheinen: OBS mit seinem NDI-Plugin, vMix, NDI Studio Monitor. Die Quelle trägt den Namen des Computers, gefolgt vom „Name der NDI-Quelle“, den du im erweiterten Modus wählst, zum Beispiel „STUDIO (OpenStentor)“.' },
					{
						ul: [
							'Es braucht GStreamer, sein NDI-Plugin (`gst-plugin-ndi` in manchen Distributionen) und die NDI-Laufzeit, installiert von ndi.video. OpenStentor liefert die Bibliothek von NDI nie mit.',
							'Fehlt ein Teil, sagt die Seite welcher, und der Schalter bleibt aus.',
							'NDI kann nicht durch ein Passwort geschützt werden.'
						]
					},
					{ note: 'Dieser Ausgang wurde nach der Dokumentation des GStreamer-Plugins geschrieben, ohne ein NDI-Plugin zum Ausprobieren. NDI® ist eine eingetragene Marke von Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows und macOS',
				blocks: [
					{ p: 'Unter Linux und unter BSD mit PipeWire funktioniert alles. Unter Windows und macOS wird die Konsole über ihre Audiogeräte gelesen, ein Stream, den alle Ausgänge teilen: geschrieben und dort noch nicht ausprobiert. Die Netzwerkausgänge, die auf dem Computer gemachten Mixe und die Sprechanlage brauchen die Konsole mit 48 kHz und sagen es, wenn sie mit 44,1 kHz läuft. Unter macOS wartet das erste Lesen auf die Erlaubnis, das Mikrofon zu benutzen. „Hier mithören“ gibt es vorerst nur unter Linux.' }
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'Nichts auf dieser Seite lief bisher mit einer echten Konsole.',
							'Noch mit echten Playern zu sehen: die RTSP-Felder in VLC, ffplay und OBS, die von VLC gelesene Ankündigung und die Datei für VLC, die `ffmpeg`-Einstellungen jedes Formats und der NDI-Ausgang mit einem echten Plugin.'
						]
					}
				]
			}
		],
		questions: [
			['Brauche ich eine App auf dem Handy?', 'Nein. Die Adresse öffnet sich im Browser, unter Android wie unter iOS.'],
			['Geht der Ton ins Internet?', 'Nein. Alles bleibt im lokalen Netzwerk. Öffne diese Ports nicht auf deinem Router.'],
			['Mit welcher Verzögerung muss ich rechnen?', 'Etwa eine Sekunde beim Hören im Browser, etwa 100 ms beim Stream mit geringer Latenz, bei RTSP und bei NDI, und rund zwanzig Millisekunden bei [der Sprechanlage](guide:intercom).'],
			['Kann ich einen Kanal aus dem Gesendeten weglassen?', 'Ja. Mache einen [Mix auf dem Computer](#mixes) ohne diesen Kanal und wähle ihn dann unter „Mix“.']
		]
	},

	intercom: {
		slug: 'sprechanlage-mit-einer-regie',
		title: 'Per Sprechanlage mit der Regie sprechen',
		seoTitle: 'Per Sprechanlage mit der Regie sprechen',
		description: 'Sprich mit einer Regie oder einem anderen Computer von einem RODECaster Pro 2 aus, in beide Richtungen, über VBAN mit OpenStentor 0.7.0: Voicemeeter oder eine Handy-App.',
		summary: 'Der Klang der Konsole zu einer Regie und die Stimme der Regie auf einem Kanal der Konsole, rund zwanzig Millisekunden verzögert, über VBAN.',
		lead: `Mit ${NAME} 0.7.0 sprechen der ${COMPATIBLE} und eine Regie in beide Richtungen im lokalen Netzwerk miteinander, rund zwanzig Millisekunden verzögert. Die Sprechanlage nutzt VBAN, das Protokoll von Voicemeeter und seinen Handy-Apps, und funktioniert auch zwischen zwei Computern mit ${NAME}. Sie liegt auf der Seite Übertragung im Reiter Lokales Netzwerk, mit zwei Zeilen: „Mit jemandem in einem anderen Raum sprechen“ und „Jemanden in einem anderen Raum hören“.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0. Der VBAN-Header wurde am 18. Dezember 2026 mit der Spezifikation von VB-Audio, Revision 13, verglichen. Das Sprechen mit Voicemeeter und den VBAN-Apps wurde noch nicht ausprobiert, ebenso wenig die Sprechanlage mit einer echten Konsole.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Den Ton an die Regie senden',
				blocks: [
					{
						ol: [
							'Öffne Übertragung, dann den Reiter Lokales Netzwerk, und such die Zeile „Mit jemandem in einem anderen Raum sprechen“.',
							'Drücke auf dieser Zeile „Einstellungen“ und tippe die „Adresse des anderen Computers“ ein. Ohne Adresse wird nichts gesendet, und eine Adresse im Internet wird abgelehnt.',
							'Schalte die Zeile ein. Ihr Zustand sagt, wohin sie sendet: „Ein, sendet an …“.'
						]
					},
					{ p: 'Gib im erweiterten Modus einen „Streamname“ mit 1 bis 16 Zeichen an: Die Gegenseite muss denselben Namen erwarten. „Was gesendet wird“ ist standardmäßig der Stereomix. Es kann eine Liste von Kanälen sein oder ein [auf dem Computer gemachter Mix](guide:network#mixes), zum Beispiel ein Return für die Regie ohne die Musik.' }
				]
			},
			{
				id: 'receive',
				title: '2. Die Regie in der Konsole hören',
				blocks: [
					{
						ol: [
							'Drücke auf der Zeile „Jemanden in einem anderen Raum hören“ „Einstellungen“ und wähle den „Kanal des Pults“: standardmäßig Chat. Die Stimme der Regie hat dann ihren eigenen Fader auf der Konsole.',
							'„Von diesen Adressen annehmen“: leer, wird nur die auf der anderen Zeile eingetippte Adresse angenommen.',
							'Schalte die Zeile ein. Sie zeigt den Pegel dessen, was ankommt: „Ein, Pegel … dB“ oder „Ein, wartet auf Ton“.'
						]
					},
					{ p: 'Im erweiterten Modus ist „Name des abzuspielenden Streams“ der, den die Regie sendet, und knistert der Ton, kannst du den „Puffer (ms)“ erhöhen: standardmäßig 20, von 5 bis 500. Nur 48 kHz werden abgespielt, und die Wiedergabe schließt sich von selbst nach einer Sekunde ohne Ankunft. Unter Linux ändert sie nie den Standardausgang oder einen anderen Stream.' }
				]
			},
			{
				id: 'other',
				title: '3. Auf der anderen Seite',
				blocks: [
					{
						ul: [
							'Mit Voicemeeter unter Windows: in seinem VBAN-Fenster ein eingehender Stream mit der Adresse dieses Computers und dem Namen, den du sendest, und ein ausgehender Stream zu diesem Computer unter dem Namen, den du abspielst, mit 48 kHz.',
							'Mit einer VBAN-Handy-App: dieselben zwei Namen und dieselben zwei Adressen.',
							'Mit einem anderen Computer, der OpenStentor hat: dieselben Einstellungen, mit vertauschten Namen.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Was die Sprechanlage schützt',
				blocks: [
					{ p: 'VBAN hat kein Passwort und ist nicht verschlüsselt. Die Liste der angenommenen Adressen und der Streamname sind der einzige Schutz, und die Adresse eines Senders lässt sich in einem lokalen Netzwerk fälschen: Halte die Sprechanlage in einem Netzwerk, dem du vertraust.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows und macOS',
				blocks: [
					{ p: 'Unter Linux wird die Stimme von `pw-cat` in die Konsole gespielt. Unter Windows und macOS wird sie in den Audioausgang der Konsole gespielt, dessen Name den Namen des Kanals trägt (Chat, System, Game, Music, Virtual A, Virtual B); passt keiner, listet die Seite die Ausgänge auf, die sie sieht. Beides ist geschrieben, dort nicht ausprobiert, und braucht die Konsole mit 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'Der Header der Pakete, verglichen mit Revision 13 der VBAN-Spezifikation: 28 Bytes, die Abtastraten in der Reihenfolge der Spezifikation, höchstens 256 Samples und 1436 Bytes pro Paket, Port 6980.',
							'Noch nicht ausprobiert: Voicemeeter, die Handy-Apps und die Sprechanlage mit einer echten Konsole.'
						]
					}
				]
			}
		],
		questions: [
			['Mit welcher Verzögerung muss ich rechnen?', 'Rund zwanzig Millisekunden in einem lokalen Netzwerk, plus den Puffer, den du wählst.'],
			['Brauche ich Voicemeeter?', 'Nein. Jede VBAN-Software geht, eine Handy-App oder ein anderer Computer mit OpenStentor.'],
			['Kann ich sie über das Internet nutzen?', 'Nein. Eine Adresse im Internet wird abgelehnt, und VBAN hat weder Passwort noch Verschlüsselung.'],
			['Warum knistert die Stimme der Regie?', 'Das Netzwerk kommt nicht mit. Erhöhe im erweiterten Modus den „Puffer (ms)“, zum Beispiel auf 40.']
		]
	},

	guest: {
		slug: 'einen-gast-aus-der-ferne-dazuholen',
		title: 'Einen Gast aus der Ferne dazuholen',
		seoTitle: 'Einen Gast aus der Ferne dazuholen',
		description: 'Hol einen Gast aus der Ferne mit einem VDO.Ninja-Link oder mit Discord oder Zoom auf einen RODECaster Pro 2, ohne Konto, mit OpenStentor 0.7.0. Schritt für Schritt.',
		summary: 'Ein Link für den Gast, seine Stimme auf dem Kanal Chat und ein Return, in dem er alle außer sich selbst hört. Mit VDO.Ninja oder deiner eigenen Anruf-App.',
		lead: `Mit ${NAME} 0.7.0 kommt ein Gast mit einem einfachen Link aus seinem Browser dazu, ohne Konto und ohne etwas zu installieren, und seine Stimme kommt auf dem Kanal Chat der Konsole an. Der Reiter Gäste der Seite Übertragung macht den Link mit VDO.Ninja, einem freien Dienst mit offenem Quellcode, oder lässt dich die Anruf-App deiner Wahl benutzen. CallMe und die Cloud von RØDE werden nicht benutzt.`,
		credit: `Geschrieben von Baptiste Gosselin für ${NAME} 0.7.0, nach der Dokumentation und dem Code des Projekts. Die Links folgen der Dokumentation von VDO.Ninja. Der Reiter wurde noch nicht mit einer echten Konsole ausprobiert.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Ihm einen Link schicken',
				blocks: [
					{
						ol: [
							'Öffne Übertragung, dann den Reiter Gäste, und drücke „Gast einladen“. Ein Raum mit einem zufälligen Namen aus 20 Zeichen wird angelegt.',
							'Kopiere den „Link für Ihren Gast“ mit „Kopieren“ und schicke ihn in einer Nachricht. „Link kopiert“ bestätigt es.',
							'Dein eigener Link öffnet sich in deinem Browser. Erlaube sein Mikrofon.'
						]
					},
					{ p: 'Der Gast braucht nur den Link: kein Konto, nichts zu installieren. Einen QR-Code gibt es nicht.' }
				]
			},
			{
				id: 'console',
				title: '2. Den Anruf zur Konsole schicken',
				blocks: [
					{
						ol: [
							'Sobald dein Browser Ton spielt, erscheint er unter „Anruf zur Konsole schicken“. Spielen mehrere Browser Ton, wähle den, der deinen Link hat.',
							'Drücke „Für den Anruf nutzen“.',
							'Drücke am Ende „Stopp“: Was ersetzt wurde, kommt zurück.'
						]
					},
					{ p: 'Der Browser spielt dann auf dem Kanal Chat, und der Gast ist auf der Konsole wie jede andere Stimme zu hören. Er hört USB 1 Chat, das alles außer dem Gast enthält: Er hört alle außer sich selbst. Keine andere Anwendung wird verschoben.' },
					{ note: 'Die Konsole muss im dynamischen Multitrack-Modus sein, wie für den Rest der Tonführung. Der Reiter Prüfungen der Seite Computer sagt, wie.' }
				]
			},
			{
				id: 'own',
				title: 'Mit deiner eigenen Anruf-App',
				blocks: [
					{ p: '„Mit Ihrer eigenen App anrufen“ listet die Anwendungen auf, die Ton haben: Discord, Zoom, Jitsi oder ein per Bluetooth verbundenes Handy. Wähle deine und drücke „Für den Anruf nutzen“. OpenStentor übernimmt nur die Tonführung oben; der Anruf bleibt in der Anwendung.' }
				]
			},
			{
				id: 'terminal',
				title: 'Aus einem Terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'Der erste Befehl gibt den Link des Gasts aus, dann deinen, und öffnet deinen. Der zweite gibt sie nur aus.' }
				]
			},
			{
				id: 'privacy',
				title: 'Was privat bleibt',
				blocks: [
					{
						ul: [
							'Die Stimmen gehen von Browser zu Browser. Die Server von VDO.Ninja helfen den beiden Browsern, sich zu finden, und leiten den Ton weiter, wenn es keinen direkten Weg gibt.',
							'Der Name des Raums ist das einzige Geheimnis: Wer den Link hat, kann hineinkommen. Gib ihn nur deinem Gast, und drücke „Neuer Raum“, um ihn zu ändern.',
							'Weder CallMe noch die Cloud von RØDE noch irgendeine Anmeldung wird benutzt.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Was geprüft wurde',
				blocks: [
					{
						ul: [
							'Die Parameter der Links (`room`, `director`, `showdirector`, `audioonly`, `novideo`) sind die, die VDO.Ninja dokumentiert.',
							'Noch nicht ausprobiert: der Reiter mit einer echten Konsole, die Tonführung auf Chat und USB 1 Chat und ein ganzer Anruf.'
						]
					}
				]
			}
		],
		questions: [
			['Muss der Gast etwas installieren?', 'Nein. Ein aktueller Browser und der Link genügen.'],
			['Brauche ich ein VDO.Ninja-Konto?', 'Nein. VDO.Ninja verlangt kein Konto, weder von dir noch vom Gast.'],
			['Warum hört der Gast ein Echo?', 'Sein Browser hört nicht USB 1 Chat. „Für den Anruf nutzen“ stellt das für die gewählte Anwendung ein; prüfe, ob es der Browser ist, der deinen Link hat.'],
			['Kann ich stattdessen Discord benutzen?', 'Ja. Wähle Discord unter „Mit Ihrer eigenen App anrufen“: Die Stimme kommt genauso auf Chat an.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Anleitungen: der RØDECaster Pro II an deinem Computer' };
