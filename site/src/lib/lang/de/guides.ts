import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Anleitungen',
	guidesIntro: `Kurze Seiten, die je eine Frage zum ${COMPATIBLE} am Computer beantworten. Sie helfen dir auch dann, wenn du ${NAME} nicht installierst.`,
	home: 'Startseite',
	onThisPage: 'Auf dieser Seite',
	questions: 'Häufige Fragen',
	related: 'Weiterlesen',
	checkedOn: 'Zuletzt geprüft: {date}.',
	independence: `${NAME} ist ein unabhängiges Projekt. Es ist nicht mit RØDE Microphones verbunden und wird von diesem Unternehmen weder gebilligt noch unterstützt. RØDE und RØDECaster sind Marken ihres Inhabers und werden hier nur genannt, um zu sagen, womit die Software funktioniert.`,
	more: 'Alles andere',
	moreText: 'Installation und Automatisierung findest du auf den Hilfeseiten. Jede Funktion und ihr Stand stehen in der Liste der Funktionen.',
	status: `${NAME} ist in Entwicklung. Seine Funktionen werden an einem echten ${COMPATIBLE} geprüft: Jede Seite nennt den Stand.`,
	back: 'Alle Anleitungen'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-unter-linux',
		title: `Den ${COMPATIBLE} unter Linux nutzen`,
		seoTitle: `Den ${COMPATIBLE} unter Linux nutzen`,
		description: `Läuft der RODECaster Pro 2 unter Linux? Was ohne Treiber geht, welcher USB-Modus welche PipeWire-Kanäle ergibt und wie du das Einfrieren verhinderst.`,
		summary: 'Was ohne jede Software geht, die USB-Modi, Multitrack in PipeWire und das Einfrieren samt Gegenmittel.',
		lead: `Kurz gesagt: Ton und Speicherkarte funktionieren, die App von RØDE gibt es für Linux nicht. Die Konsole meldet sich als gewöhnliche USB-Soundkarte, und ihre microSD-Karte ist ein gewöhnlicher exFAT-Datenträger. Die RØDECaster App gibt es für Windows und macOS, und RØDE sagt, dass es Linux nicht offiziell unterstützt. Diese Seite sagt, was heute geht und worauf du achten musst. Sie entstand an einer Konsole mit Firmware 1.7.7 und PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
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
								['Fader, Mixe, Effekte, Pads und Aufnahme auf die Karte', 'Laufen an der Konsole selbst, mit oder ohne Computer'],
								['Aufnahmen auf den Computer kopieren', 'Geht: [drei Wege](guide:recordings)'],
								['Sounds auf die Pads legen', 'RØDEs App macht das unter Windows und macOS. Unter Linux: [so geht es](guide:pads)'],
								['Jede Anwendung auf einen eigenen Fader schicken', `Geht über PipeWire: [so geht es](guide:faders)`],
								['Einstellungen vom Computer aus ändern', `Es gibt keine RØDE-App für Linux. ${NAME} deckt einen Teil ab: [die Liste](features)`],
								['Verhindern, dass die Konsole einfriert', 'Braucht eine Kernel-Einstellung: [siehe unten](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Was ohne jede Software funktioniert',
				blocks: [
					{
						ul: [
							'**Ton über USB.** Wiedergabe und Aufnahme über PipeWire, PulseAudio oder ALSA wie bei jedem USB-Interface. Das Help Center von RØDE sagt, dass seine USB-Produkte unter Linux sehr wahrscheinlich als generische USB-Audiogeräte erkannt werden, ohne RØDEs eigene Software ([RØDE: Linux-Unterstützung](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alles, was auf der Konsole selbst läuft.** Fader, Mutes, Mixe, Effekte, SMART Pads und die Aufnahme auf die Karte hängen nicht von einem Computer ab.',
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
							'**Die RØDECaster App.** Mit ihr stellst du die Konsole vom Computer aus ein (Einstellungen, Pads, Shows, Firmware). Es gibt sie nur für Windows und macOS. RØDE Central, die App davor, ist ebenfalls für Windows und macOS.',
							'**Virtuelle Geräte.** Unter Windows und macOS ergänzt RØDEs Treiber Game, Music, A und B als eigene Ausgänge. Unter Linux braucht es keinen Treiber, die zusätzlichen Ausgänge sind einfache USB-Kanäle: [so nutzt du sie](guide:faders).',
							`**Firmware-Updates.** Sie laufen über RØDEs App. ${NAME} aktualisiert die Firmware nicht.`
						]
					},
					{ p: `${NAME} ist eine kostenlose Open-Source-Anwendung, die einen Teil dieser Lücke füllt, zuerst für Linux. Die [Liste der Funktionen](features) sagt Zeile für Zeile, was sie kann, was sie nur in Tests kann und was sie der Konsole überlässt.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'Die USB-Modi',
				blocks: [
					{ p: 'Die Konsole ändert ihre USB-Identität, wenn du ihre USB-Einstellungen änderst. Die Hersteller-ID ist immer `19f7`. Schließ die Konsole über ihren USB-1-Anschluss an und lies dann die ID aus:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Einstellung an der Konsole', 'USB-ID', 'Unter Linux'],
							rows: [
								['Multitrack aus, Standard-Eingang USB 1', '`19f7:0037`', 'Stereo-Mix. Von uns noch nicht erfasst.'],
								['Multitrack ein (Pre- oder Post-Fader), Standard-Eingang USB 1', '`19f7:0092`', 'Multitrack-Aufnahme. Von uns noch nicht erfasst.'],
								['Multitrack aus, erweiterter Eingang USB 1', '`19f7:0078`', 'Von uns noch nicht erfasst.'],
								['Multitrack ein, erweiterter Eingang USB 1', '`19f7:0094`', 'An einer echten Konsole erfasst: [die Kanäle](#multitrack).'],
								['USB-2-Anschluss', '`19f7:0026`', 'Eine zweite Soundkarte. Sie nimmt keine Befehle an.'],
								['Firmware-Update', '`19f7:0030`', 'Die Konsole aktualisiert sich: Lass sie in Ruhe.']
							]
						}
					},
					{ p: 'Multitrack schaltest du laut der Anleitung von RØDE in den Einstellungen der Konsole ein, unter Outputs, Multitrack, USB. Beim Wechsel des Modus verlässt die Konsole den USB-Bus und kommt mit einer anderen ID zurück: Warte ein paar Sekunden.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack mit PipeWire',
				blocks: [
					{ p: 'Bei eingeschaltetem Multitrack und erweitertem Eingang USB 1 (`19f7:0094`) listet PipeWire diese Geräte für die Konsole auf, so erfasst an einem Pro II mit Firmware 1.7.7:' },
					{
						table: {
							head: ['Richtung', 'Namen', 'Anzahl'],
							rows: [
								['Wiedergabe (zur Konsole)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 Stereo-Ausgänge'],
								['Aufnahme (von der Konsole)', 'Main, Fader 1 bis 6, Virtual Fader 1 bis 3', '10 Stereo-Eingänge'],
								['Anrufe', '„Chat“ als Ausgang, „Microphone“ als Eingang', 'Ein eigenes Stereopaar']
							]
						}
					},
					{ p: 'Seit der Firmware 1.7.3 folgen die nummerierten Spuren der Reihenfolge der Fader an der Konsole, und der Hauptmix bleibt auf dem ersten Paar. Öffne `wpctl status`, `pavucontrol` oder `qpwgraph`, um sie zu sehen, und wähle jede als Eingang in OBS, Ardour, Reaper oder Audacity.' },
					{ p: 'Wenn du nur ein Gerät „Analoges Stereo“ oder „Digitales Stereo“ siehst, kennt dein System die Konsole vielleicht noch nicht: Aktualisiere es zuerst. Öffne dann die Profilliste der Karte (Reiter Konfiguration in `pavucontrol`) und probiere das Profil Pro Audio, das jeden Kanal als eigenen Anschluss zeigt. Ein Nutzer berichtet, dass es mit dieser Konsole funktioniert.' }
				]
			},
			{
				id: 'freeze',
				title: 'Das Einfrieren und wie du es vermeidest',
				blocks: [
					{ p: `In unseren Tests wird es weder durch die Wiedergabe von Ton noch durch das Lesen der Karte ausgelöst. Das Einfrieren kommt von Programmen, die mit der Steuerschnittstelle der Konsole sprechen. Das tun ${NAME} und jedes andere Werkzeug, das die Konsole vom Computer aus einstellt. Hat ein solches Programm eine Sitzung geöffnet, meldet die Konsole jede Änderung (ein bewegter Fader, eine gedrückte Mute-Taste) und wartet darauf, dass der Computer sie ausliest. Liest niemand sie mehr aus, weil das Programm beendet wurde oder abgestürzt ist, wartet die Konsole endlos: Fader und Tasten reagieren nicht mehr, bis du die Konsole neu startest.` },
					{ p: 'Das Gegenmittel: Etwas muss diese Schnittstelle weiter auslesen. Linux kann das selbst, mit einem Kernel-Parameter, `HID_QUIRK_ALWAYS_POLL`. Für einen Pro II, mit den vier USB-Modi der Tabelle oben:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora und andere mit grubby: `sudo grubby --update-kernel=ALL --args="…"` mit dem Parameter oben.',
							'GRUB sonst: Füge ihn zu `GRUB_CMDLINE_LINUX` in `/etc/default/grub` hinzu und führe dann `update-grub` oder `grub2-mkconfig` aus.',
							'systemd-boot: Füge ihn in `/etc/kernel/cmdline` hinzu und installiere dann die Kernel-Einträge neu.'
						]
					},
					{ p: 'Starte den Computer neu: Der Kernel liest den Parameter nur beim Start. Der Kernel hat insgesamt vier solcher Einträge, für alle Geräte zusammen, und ein zweites `usbhid.quirks` ersetzt das erste: Führ es mit deinem zusammen, falls du eines hast. Kopiere keine längere Liste.' },
					{ note: `Ein zweites Gegenmittel wird getestet: ein kleiner Hintergrunddienst, den udev startet, wenn die Konsole angeschlossen wird, und der alles liest und verwirft, was die Konsole schickt. Er wird weder einen Neustart noch einen Kernel-Parameter brauchen. Bis er erscheint, nimm den Parameter. ${NAME} weigert sich außerdem, die Konsole zu öffnen, solange keiner der beiden Schutzmechanismen aktiv ist, und sein Helfer \`openstentor-protect\` zeigt seinen Plan, bevor er etwas ändert.` },
					{ p: 'Wenn die Konsole eingefroren ist, starte sie neu. Die Einzelheiten stehen auf der [Hilfeseite zum Schutz vor dem Einfrieren](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Wo ${NAME} ins Spiel kommt`,
				blocks: [
					{ p: `${NAME} liest die Konsole live aus und stellt sie vom Computer aus ein: Stimmen, Fader, Mixe, Pads, Aufnahmen und Shows. Linux kommt zuerst, die Versionen für Windows und macOS hat noch niemand mit einer Konsole ausprobiert. Die Software steht unter der MPL-2.0 und kostet nichts. [Lade es herunter](downloads) oder lies, [was es kann](features).` }
				]
			}
		],
		questions: [
			[`Gibt es eine offizielle RØDE-App für den ${COMPATIBLE} unter Linux?`, 'Nein. Die RØDECaster App gibt es für Windows und macOS, und RØDE sagt, dass seine Software unter Linux nicht offiziell unterstützt wird. Die Konsole selbst wird als USB-Audiogerät erkannt.'],
			['Funktioniert der RODECaster Pro 2 mit PipeWire?', 'Für den Ton ja. An einer Konsole mit Firmware 1.7.7 im Multitrack-Modus mit erweitertem Eingang listet PipeWire sechs Stereo-Ausgänge und zehn Stereo-Eingänge auf. Die anderen Modi haben wir noch nicht erfasst.'],
			['Mein RODECaster Pro 2 wird unter Linux nicht erkannt. Was soll ich prüfen?', 'Nimm ein Datenkabel am USB-1-Anschluss, führe `lsusb -d 19f7:` aus, um zu sehen, ob das System das Gerät überhaupt sieht, und sieh dir dann `wpctl status` an. Aktualisiere PipeWire und die Audioprofile des Systems und probiere das Profil Pro Audio der Karte. Der USB-2-Anschluss ist eine eigene, zweite Soundkarte. Die Prüfungen, eine nach der anderen, stehen in [Konsole nicht erkannt oder stumm](guide:detect).'],
			['Warum frieren die Fader meiner Konsole ein?', 'Ein Programm, das mit der Steuerschnittstelle der Konsole gesprochen hat, hat aufgehört, sie auszulesen, und die Konsole wartet endlos. Sorge dafür, dass etwas sie weiter ausliest: Der Kernel-Parameter auf dieser Seite tut das. Ist sie eingefroren, hilft nur ein Neustart der Konsole.'],
			['Kann ich unter Linux jeden Fader auf einer eigenen Spur aufnehmen?', 'Ja. Bei eingeschaltetem Multitrack ist jeder Fader ein eigenes Eingangsgerät in PipeWire, sodass OBS, Ardour, Reaper oder Audacity sie getrennt aufnehmen können. Die Eingänge stehen in [der OBS-Anleitung](guide:obs), die auch sagt, was wir nicht ausprobiert haben.'],
			['Ich habe die Konsole gerade angeschlossen. Wo fange ich an?', 'Schließe sie an den Anschluss USB 1 an und öffne OpenStentor. Gleich beim allerersten Start, sobald eine Konsole antwortet, öffnet sich der Einrichtungsassistent von selbst, in sechs Schritten, die du jeweils überspringen kannst: Sprache und Design, die Konsole und ihre Firmware, die Mikrofone, die Kopfhörer, die Anordnung der Fader und das Eingestellte. Er öffnet sich wieder aus den Einstellungen und aus „Info“. Auf der Konsole wird nichts angelegt, gelöscht oder zurückgesetzt. Das ist geschrieben und noch an keiner echten Konsole ausprobiert.']
		]
	},

	pads: {
		slug: 'rodecaster-pads-sounds-laden',
		title: `Sounds auf die Pads des ${COMPATIBLE} laden`,
		seoTitle: `Sounds auf die Pads des ${COMPATIBLE} laden`,
		description: `WAV- oder MP3-Dateien vom Computer auf die Pads eines RODECaster Pro 2 laden: was die Konsole annimmt und wie es unter Linux geht, wo RØDEs App nicht läuft.`,
		summary: 'Was die Pads annehmen, wie du sie belegst und wie das unter Linux geht.',
		lead: `Die Pads des ${COMPATIBLE} spielen WAV- oder MP3-Dateien ab. RØDEs App lädt sie unter Windows und macOS per Drag and Drop. Unter Linux brauchst du einen anderen Weg, und es gibt einen. Die Konsole nimmt auch direkt auf ein Pad auf, ganz ohne Computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Was die Konsole annimmt',
				blocks: [
					{
						ul: [
							'Nur WAV- oder MP3-Dateien. So steht es in der Anleitung von RØDE, und die Konsole entfernt eine Datei, die sie nicht lesen kann.',
							'Acht Pads pro Bank und acht Bänke: 64 Sounds, abgelegt in 4 GB internem Speicher.',
							'Ein Sound auf einem Pad ersetzt den Sound, der vorher dort war.'
						]
					},
					{ p: `Die Konsole spielt WAV in Stereo mit 48 kHz und 24 Bit. ${NAME} wandelt alles andere für dich dorthin um. Von Hand mit ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Wege, ein Pad zu belegen',
				blocks: [
					{
						ul: [
							'**An der Konsole.** Nimm eine beliebige Quelle aus dem Mixer auf ein Pad auf. Ein Computer ist nicht nötig. Siehe RØDEs [Anleitung zu den SMART Pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Mit RØDEs App,** unter Windows oder macOS: Schließ die Konsole über USB 1 an und zieh eine Datei auf das Pad.',
							`**Mit ${NAME},** unter Linux: genauso, auf der Seite Pads.`
						]
					},
					{ p: 'Theoretisch kann jeder Dateimanager auf die Konsole kopieren, denn sie stellt ihren Pad-Speicher im Übertragungsmodus als USB-Laufwerk bereit. In der Praxis veröffentlicht RØDE nicht, wie dieser Speicher aufgebaut ist, deshalb raten wir vom Kopieren von Hand ab.' }
				]
			},
			{
				id: 'linux',
				title: `Unter Linux mit ${NAME}`,
				blocks: [
					{
						ol: [
							'Schließ die Konsole über ihren USB-1-Anschluss an und öffne die Anwendung.',
							'Öffne die Seite Pads und wähle ein Pad oder einen leeren Platz.',
							'Klick auf „Sound hinzufügen“ und wähle deine Datei.'
						]
					},
					{ p: 'Die Anwendung erledigt dann Folgendes von selbst. Sie schaltet die Konsole in den Übertragungsmodus, wartet, bis ihr Speicher als USB-Laufwerk erscheint (sie bindet ihn mit `udisksctl` ein, falls dein Desktop es nicht getan hat), kopiert die Datei in den Ordner des Pads, hängt das Laufwerk aus und nimmt die Konsole aus dem Übertragungsmodus.' },
					{ p: 'Sie braucht `ffmpeg` für die Umwandlung, `udisks2` zum Einbinden und `zenity` oder `kdialog` für den Dateidialog. Die RPM- und deb-Pakete installieren sie. Ohne Dialogwerkzeug zeigt die Seite stattdessen ein Feld für den Pfad.' },
					{ note: 'Solange die Konsole im Übertragungsmodus ist, pausieren ihr eigener Ton und ihre Bedienelemente: Mach das nie, während du auf Sendung bist. Die Konsole wird danach immer aus dem Übertragungsmodus genommen, auch nach einem Fehler, einem Abbruch oder wenn die Anwendung schließt. Falls sie doch einmal darin bleibt, zieh das USB-Kabel ab und steck es wieder an.' },
					{ p: `Stand der Dinge: Die Funktion ist geschrieben, und die Prüfung an einem echten ${COMPATIBLE} läuft. Siehe die [Liste der Funktionen](features) und die [Testergebnisse](tests).` }
				]
			}
		],
		questions: [
			['Welche Dateien kann ich auf die Pads legen?', 'WAV und MP3. Andere Formate müssen vorher umgewandelt werden; die Anwendung macht das mit ffmpeg.'],
			['Wie viele Sounds fasst der RODECaster Pro 2?', 'Vierundsechzig, einen pro Pad: acht Pads in jeder der acht Bänke. Der interne Speicher hat 4 GB.'],
			['Kann ich die Pads ohne RØDEs App belegen?', 'Ja. Nimm an der Konsole auf das Pad auf, oder nutze eine Anwendung, die den Übertragungsmodus der Konsole beherrscht, wie OpenStentor unter Linux.'],
			['Warum ist der Ton weg, während ich ein Pad belege?', 'Im Übertragungsmodus pausiert die Konsole ihren Ton und ihre Bedienelemente: So stellt sie dem Computer ihren Speicher bereit. Alles kommt zurück, sobald die Übertragung endet.'],
			['Kann ein Pad einen Sound abspielen, der auf dem Computer liegt?', 'Ja, mit OpenStentor: Der Editor eines Trigger-Pads hat „Auf diesem Computer“, das beim Drücken des Pads einen Sound abspielt, ein Tastenkürzel drückt oder einen Befehl ausführt. OpenStentor muss dafür laufen. Das ist geschrieben und noch an keiner echten Konsole ausprobiert.'],
			['Wie spiele ich einen Sound ab, der nicht auf der Konsole liegt?', 'In OpenStentor hat die Seite Pads eine zweite Seite, „Auf diesem Computer“: Kacheln, die je einen Sound deiner Bibliothek abspielen, so viele du willst. Eine Kachel spielt per Klick, durch ein MIDI-Trigger-Pad der Konsole, per Tastenkürzel oder über die Kommandozeile, auf dem gewohnten Ausgang oder auf einem Kanal der Konsole, damit der Sound im Stream ankommt. Auf die Konsole wird nichts geschrieben. Das ist geschrieben und noch an keiner echten Konsole ausprobiert.']
		]
	},

	recordings: {
		slug: 'rodecaster-aufnahmen-kopieren',
		title: `Aufnahmen vom ${COMPATIBLE} kopieren`,
		seoTitle: `Aufnahmen vom ${COMPATIBLE} kopieren`,
		description: 'Aufnahmen vom RODECaster Pro 2 auf einen Linux-Computer kopieren: die Karte im Kartenleser, der USB-Übertragungsmodus oder OpenStentor mit geprüfter Kopie.',
		summary: 'Die Karte im Kartenleser, der Übertragungsmodus per USB und eine Kopie, die Datei für Datei geprüft wird.',
		lead: `Die Aufnahmen des ${COMPATIBLE} liegen auf seiner microSD-Karte (oder auf einem USB-Laufwerk), als WAV-Dateien mit 24 Bit und 48 kHz. Du kannst die Karte in einem Kartenleser lesen, sie dir von der Konsole über USB freigeben lassen oder ${NAME} nutzen, das auch prüft, dass jede Kopie vollständig ist.`,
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
							'Öffne sie in deinem Dateimanager und kopiere die Dateien. Linux-Kernel ab 5.7 lesen das exFAT-Format der Karte von Haus aus; ältere brauchen das Paket `exfatprogs` oder `exfat-fuse`.',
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
					{ p: 'Verbinde den USB-1-Anschluss der Konsole mit dem Computer. Die Konsole gibt ihre Karte nur auf Anfrage frei: Das ist der „Übertragungsmodus“, den RØDEs App unter Windows und macOS einschaltet. Die Karte erscheint dann am Computer als eigener USB-Datenträger mit dem Namen `RodeCaster`, mit demselben exFAT-Format und denselben Ordnern wie oben.' },
					{ p: 'Solange die Karte freigegeben ist, verhält sich die Konsole, als wäre sie nicht eingelegt, und pausiert ihren Ton. Mach das also nicht während einer Show. Wenn du das Kabel mittendrin abziehst, steck es wieder an und fang von vorn an.' }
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
							'Es schaltet die Konsole in den Übertragungsmodus, sucht sich die Karte der Konsole und keinen anderen Datenträger und gibt die Karte zurück, wenn es fertig ist.',
							'Es schreibt nie auf die Karte und löscht nie etwas von ihr.',
							'Jede Datei wird nach dem Kopieren nach Größe und nach SHA-256 geprüft.',
							'Eine unterbrochene Kopie läuft dort weiter, wo sie stehen blieb, und eine bereits kopierte Aufnahme wird als solche angezeigt.',
							'Es kann auch eine kopierte Aufnahme abspielen und Spuren mit ffmpeg als FLAC oder MP3 exportieren.'
						]
					},
					{ note: `Stand der Dinge: Die Funktion ist geschrieben, und die Prüfung an einem echten ${COMPATIBLE} läuft. Bleibt die Konsole im Übertragungsmodus, zieh das USB-Kabel ab und steck es wieder an.` }
				]
			}
		],
		questions: [
			['Wo speichert der RODECaster Pro 2 seine Aufnahmen?', 'Auf der microSD-Karte oder auf einem USB-C-Laufwerk, als WAV-Dateien mit 24 Bit und 48 kHz. Die Konsole kann auf beides gleichzeitig aufnehmen.'],
			['Brauche ich RØDEs App, um Aufnahmen zu kopieren?', 'Nein. Um die Karte herauszunehmen und in einem Kartenleser zu lesen, brauchst du keine App. Für eine Kopie über das USB-Kabel muss eine Anwendung die Konsole in den Übertragungsmodus schalten.'],
			['Kann Linux die Karte der Konsole lesen?', 'Ja. Die Karte ist exFAT, das Linux-Kernel ab 5.7 ohne zusätzliche Pakete lesen.'],
			['Kann ich die Karte bei eingeschalteter Konsole gefahrlos entfernen?', 'Wirf sie zuerst über das Menü der Konsole aus oder schalte die Konsole aus, wie RØDE rät. Nimm sie nie während einer Aufnahme heraus.']
		]
	},

	faders: {
		slug: 'rodecaster-app-pro-fader',
		title: 'Jede App auf einen eigenen RØDECaster-Fader legen',
		seoTitle: 'Jede App auf einen eigenen RØDECaster-Fader legen',
		description: 'Spiel, Musik und Chat eines Linux-Computers mit PipeWire auf getrennte Fader eines RODECaster Pro 2 legen und einen herunterziehen, ohne die anderen anzufassen.',
		summary: 'Spiel, Musik und Chat auf getrennten Fadern, mit PipeWire und ohne Treiber.',
		lead: `Damit du das Spiel leiser stellen kannst und deine Freunde nicht, muss jede Anwendung auf einem eigenen Kanal liegen. Unter Windows und macOS sorgt RØDEs Treiber dafür. Unter Linux bietet der ${COMPATIBLE} die Kanäle schon als einfache USB-Ausgänge an, und PipeWire kann jede Anwendung auf einen davon schicken.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Die Konsole einstellen',
				blocks: [
					{ p: `Schalte Multitrack ein und wähle in den USB-Einstellungen der Konsole den erweiterten Eingang USB 1. Die Konsole kommt dann als \`19f7:0094\` am USB-Bus zurück. Das ist der einzige Modus, den wir erfasst haben; die anderen stehen [hier](guide:linux#usb-modes). Prüfe es:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Bei der Wiedergabe sollten sechs Ausgänge stehen: RODECaster Pro II System, Chat, Game, Music, Virtual A und Virtual B. An der Konsole kommt jeder als eigener Kanal im Mixer an, gib also jedem dort einen Fader.' }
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
							'suche in einem Terminal den Stream und den Ausgang und verschiebe dann den einen auf den anderen:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Das funktioniert unter PipeWire über seine PulseAudio-Schicht. Die Verschiebung hält, bis die Anwendung neu startet.' },
					{
						ul: [
							'**Anrufe.** Nutze das Chat-Paar in beide Richtungen: RODECaster Pro II Chat als Ausgang und RODECaster Pro II Microphone als Eingang der Anruf-App. Die Konsole nimmt den Anrufer aus dem heraus, was er selbst hört. Einen echten Anruf unter Linux haben wir noch nicht ausprobiert.',
							'**Eine Anwendung, die ihr eigenes Gerät gewählt hat** (manche Anruf-Apps und Spiele tun das), lässt sich von außen nicht verschieben: Ändere das Gerät in ihren eigenen Einstellungen.',
							'**Schleifen.** Schick das, was die Konsole aufnimmt, nicht in ihre eigenen Ausgänge zurück: Du würdest dich selbst hören.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Mit ${NAME}`,
				blocks: [
					{ p: 'Die Seite Computer zeigt für jeden Ausgang der Konsole eine Spalte in den Farben ihrer Fader und jede laufende Anwendung als Karte mit Name, Lautstärke und Mute. Zieh eine Karte in eine andere Spalte oder nutze ihr Menü. „Immer hier“ merkt sich die Wahl, sodass die Anwendung nach einem Neustart auf denselben Fader zurückkehrt. Legt eine Anwendung ihr Gerät selbst fest, steht das auf ihrer Karte, samt der Einstellung, die du ändern musst.' },
					{ note: `Stand der Dinge: Die Seite ist geschrieben. Das Verschieben eines echten Streams an einem echten ${COMPATIBLE} muss noch geprüft werden, und nichts bewegt sich, bevor du es verlangst.` }
				]
			}
		],
		questions: [
			['Kann ich Discord, ein Spiel und Spotify unter Linux auf getrennte Fader legen?', 'Ja, mit der Konsole im erweiterten Multitrack-Modus: Ihre Ausgänge Chat, Game und Music sind gewöhnliche PipeWire-Ausgänge, und jede Anwendung lässt sich auf einen davon schicken.'],
			['Brauche ich RØDEs Treiber für virtuelle Geräte unter Linux?', 'Nein. Der Treiber ist für Windows und macOS. Unter Linux erscheinen die Kanäle von selbst.'],
			['Warum kehrt eine Anwendung nach einem Neustart auf den Hauptausgang zurück?', 'Eine Verschiebung in pavucontrol oder mit pactl wird nicht gespeichert. „Immer hier“ in OpenStentor merkt sie sich.'],
			['Welchen Ausgang nutze ich für Anrufe?', 'Das Chat-Paar, als Ausgang und als Eingang der Anruf-App. Die Konsole nimmt den Anrufer aus seinem eigenen Rücksignal heraus.'],
			['Kann ich einem Kanal einen eigenen Namen geben?', 'Die Konsole benennt einen Kanal nach seiner Quelle. In OpenStentor tippst du auf der Seite Kanäle einen Namen ein: Er erscheint überall, wo der Kanal genannt wird, bleibt auf dem Computer und wird nie in die Konsole geschrieben.'],
			['Wie lege ich ein Mikrofon auf einen anderen Fader?', 'Drücke in OpenStentor oben auf der Seite Kanäle auf „Kanäle anordnen“ und ziehe die Quelle auf den gewünschten Fader, oder drücke eine und dann den Ort, an den sie soll. Beim Anordnen wird nichts geschrieben. Bevor etwas angewendet wird, fragt die Seite nach, wenn eine Quelle sofort zu hören wäre, und sagt es bei einem Mikrofon, das rückkoppeln könnte. Das ist geschrieben und noch an keiner echten Konsole ausprobiert.']
		]
	},

	detect: {
		slug: 'rodecaster-nicht-erkannt-linux',
		title: `Linux: RØDECaster nicht erkannt oder stumm`,
		seoTitle: `Linux: RØDECaster nicht erkannt oder stumm`,
		description: 'RODECaster Pro 2 wird unter Linux nicht erkannt oder bleibt stumm: was du mit lsusb und wpctl prüfst, welches Profil und welchen Ausgang du wählst und was wir nicht ausprobiert haben.',
		summary: 'Fünf Prüfungen, vom USB-Anschluss bis zu den Kanälen des Mixers, und was wir noch nicht ausprobiert haben.',
		lead: `Auf dieser Seite geht es um zwei Probleme: Der Computer sieht die Konsole gar nicht, oder er sieht sie, aber es geht kein Ton hinein oder heraus. Die Prüfungen laufen vom Kabel bis zum Mixer. Sie stützen sich auf eine einzige Konsole, einen ${COMPATIBLE} mit Firmware 1.7.7, und auf eine Aufzeichnung ihres PipeWire-Graphen. Jede Prüfung sagt, was wir gesehen haben und was nicht ausprobiert ist.`,
		credit: `Geschrieben von Baptiste Gosselin, am 16. Dezember 2026 geprüft an einem ${COMPATIBLE} mit Firmware 1.7.7. Der hier genutzte PipeWire-Graph wurde mit PipeWire 1.6.12 aufgezeichnet. Die Distribution und der Kernel dieses Rechners wurden nicht festgehalten, deshalb nennt diese Seite keine.`,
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
								['Der Ton der Anwendung geht an die Konsole', '`wpctl status`, `pavucontrol`', '[Der Ausgang](#output)'],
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
					{ p: 'Schließ die Konsole über ihren USB-1-Anschluss an, warte ein paar Sekunden und führe dann aus:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Die Hersteller-ID ist immer `19f7`. Die Produkt-ID hängt von den USB-Einstellungen der Konsole ab. Diese IDs kannst du finden:' },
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
					{ p: 'Wenn du die USB-Einstellungen änderst, verlässt die Konsole den Bus und kommt mit einer anderen ID zurück, warte also, bevor du sie ausliest. Jede der ersten vier IDs heißt, dass der Computer die Konsole sieht: Kabel und Anschluss sind nicht das Problem. `19f7:0026` heißt, dass das Kabel im USB-2-Anschluss steckt. Laut RØDE bietet nur USB 1 Multitrack und die Datenübertragung der Karte, und USB 2 ist eine zweite Soundkarte mit zwei Ein- und zwei Ausgängen ([RØDE: USB-Verbindungen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Wenn `lsusb` nichts auflistet, sieht der Computer die Konsole nicht, was auch immer das Audiosystem tut: Sieh dir Kabel, Anschluss und Computer an. Defekte Kabel oder Hubs haben wir nicht ausprobiert, deshalb sagen wir dazu nicht mehr.' }
				]
			},
			{
				id: 'card',
				title: '2. Sieht das Audiosystem die Karte?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'An der Konsole, die wir erfasst haben, heißt die Karte „RODECaster Pro II“, nutzt den Treiber `snd_usb_audio` und führt die ID ihres USB-Modus in ihren Komponenten (`USB19f7:0094`).' },
					{ p: 'Wenn `lsusb` die Konsole auflistet, `wpctl status` die Karte aber nicht, haben wir keine Aufzeichnung, die das erklärt, und wir wollen nicht raten. Wir haben nur eine Konfiguration ausprobiert: PipeWire 1.6.12. Nicht ausprobiert haben wir PulseAudio allein, ein älteres PipeWire oder eine andere Distribution. Wenn du um Hilfe bittest, gib die Ausgabe von `lsusb -d 19f7:` und von `wpctl status` an.' }
				]
			},
			{
				id: 'profile',
				title: '3. Steht die Karte auf einem Profil, das die Kanäle zeigt?',
				blocks: [
					{ p: 'Die Karte, die wir erfasst haben, bietet drei Profile:' },
					{
						ul: [
							'`off`: Die Karte ist da, aber nichts wird abgespielt oder aufgenommen.',
							'`HiFi`, genannt „RODECaster Pro II“: PipeWire listet 6 Ausgänge und 11 Eingänge für die Konsole auf, benannt nach ihren Kanälen. Die Namen stammen aus der Use-Case-Datei der Karte in der ALSA-Konfiguration des Systems.',
							'`pro-audio`, genannt „Pro Audio“: 2 Ausgänge und 2 Eingänge. Ihre Ports haben wir nicht erfasst.'
						]
					},
					{ p: 'Wähle das Profil in den Audioeinstellungen deines Desktops oder im Reiter Konfiguration von `pavucontrol`. In einem Terminal macht `pactl set-card-profile` dasselbe: Der Name der Karte sieht aus wie `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, wobei SERIAL die Seriennummer deiner Konsole ist. Bei einer Karte, die auf `off` steht, haben wir es nicht ausprobiert.' },
					{ p: 'Wenn du nur ein Gerät „Analoges Stereo“ oder „Digitales Stereo“ siehst, kennt dein System das Profil der Konsole vielleicht noch nicht: Aktualisiere zuerst das System. Diesen Fall haben wir selbst nicht gesehen.' }
				]
			},
			{
				id: 'output',
				title: '4. Geht der Ton der Anwendung an die Konsole?',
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
					{ p: 'Wenn der Standardausgang deines Systems die Soundkarte des Computers oder ein Headset ist, kommt nichts an der Konsole an. Wähle „RODECaster Pro II System“ als Ausgang, in den Audioeinstellungen oder im Reiter Ausgabegeräte von `pavucontrol`, oder in einem Terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'wobei ID die Nummer ist, die `wpctl status` vor dem Ausgang zeigt. Wir haben nicht auf jeden der sechs Ausgänge Ton gespielt: Erfasst sind die Namen oben, nicht ihre Wirkung.' }
				]
			},
			{
				id: 'console',
				title: '5. Lässt die Konsole den Ton durch?',
				blocks: [
					{ p: 'Ton, der den Computer verlässt, kommt auf einem Kanal des Mixers der Konsole an. Laut RØDE liegt beim Pro II standardmäßig USB 1 auf Kanal 7, USB 1 Chat auf Kanal 8 und USB 2 auf Kanal 9. Prüfe auf dem Bildschirm der Konsole, dass der Kanal mit dem USB-Eingang existiert, dass er nicht stummgeschaltet ist und dass er an dem Ausgang ankommt, über den du hörst (Kopfhörer, Monitor).' },
					{ p: 'Ein Ausgang kann den Main Mix, einen Mix-Minus oder einen Custom-Mix führen. Mix-Minus ist für USB Chat, USB 2 und CallMe standardmäßig an: Die betroffene Quelle fehlt in dem, was an sie zurückgeschickt wird. Bei einem Anruf ist genau das gewollt, und es ist ein Grund, warum ein Kanal stumm wirken kann.' },
					{ p: 'Dieser Teil hängt mehr von der Konsole ab als von Linux. Er ist an jedem Computer gleich, und RØDEs Anleitungen erklären ihn ([Kanäle und Ausgänge](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Ein anderes Problem: Die Konsole reagiert nicht mehr',
				blocks: [
					{ p: 'Wenn die Konsole funktioniert hat und ihre Fader und Tasten dann nicht mehr reagieren, nachdem ein Programm mit ihr gesprochen hat, dann ist sie eingefroren. Das hat eine eigene Ursache und ein eigenes Gegenmittel: [das Einfrieren und wie du es vermeidest](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Woher diese Angaben stammen',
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
			['Mein RODECaster Pro 2 wird unter Linux nicht erkannt. Wo fange ich an?', 'Führe `lsusb -d 19f7:` aus. Wenn es die Konsole auflistet, sieht der Computer sie, und das Problem liegt im Audiosystem oder an der Konsole. Wenn es nichts auflistet, sieh dir zuerst Kabel, Anschluss und Computer an.'],
			['`lsusb` zeigt 19f7:0026. Warum geht nichts wie erwartet?', 'Das ist der USB-2-Anschluss, eine zweite einfache Soundkarte. Nutze den USB-1-Anschluss für Multitrack und für die Daten der Konsole.'],
			['Die Konsole wird aufgelistet, aber ich höre nichts. Was nun?', 'Wähle „RODECaster Pro II System“ als Ausgang deines Systems und prüfe dann an der Konsole, dass der Kanal USB 1 zugewiesen ist, nicht stummgeschaltet ist und an den Ausgang geht, über den du hörst.'],
			['Welche Konfigurationen habt ihr ausprobiert?', 'Nur eine: PipeWire 1.6.12 mit einer Konsole auf Firmware 1.7.7. Nicht ausprobiert haben wir PulseAudio allein, ein älteres PipeWire, eine andere Distribution und die drei anderen USB-Modi.'],
			['Ist das dasselbe Problem wie das Einfrieren?', 'Nein. Beim Einfrieren reagiert die Konsole nicht mehr, nachdem ein Programm mit ihr gesprochen hat. Hier sieht der Computer die Konsole nicht, oder es geht kein Ton durch.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Jeden Fader in OBS auf eine eigene Audiospur aufnehmen',
		seoTitle: 'Jeden Fader in OBS auf eine eigene Audiospur aufnehmen',
		description: 'Jeden Fader eines RODECaster Pro 2 in OBS unter Linux mit PipeWire auf eine eigene Audiospur aufnehmen: die zehn Eingänge der Konsole und was wir nicht ausprobiert haben.',
		summary: 'Die zehn Stereo-Eingänge der Konsole in PipeWire, welches Kanalpaar welches ist, und die OBS-Seite, die wir noch nicht ausprobiert haben.',
		lead: `Unter Windows und macOS gibt RØDEs Treiber OBS jeden Fader des ${COMPATIBLE} als eigenen Eingang. Unter Linux braucht es keinen Treiber: PipeWire listet jeden Fader schon als Stereo-Eingang auf. Diese Seite sagt, welche das sind, wie sie heißen und welches Paar USB-Kanäle jeder nutzt, erfasst an einer Konsole. OBS haben wir damit noch nicht ausprobiert, und der OBS-Teil sagt das auch.`,
		credit: `Geschrieben von Baptiste Gosselin, am 16. Dezember 2026 geprüft an einem ${COMPATIBLE} mit Firmware 1.7.7. Der hier genutzte PipeWire-Graph wurde mit PipeWire 1.6.12 aufgezeichnet. Die Distribution und der Kernel dieses Rechners wurden nicht festgehalten, deshalb nennt diese Seite keine.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Die Konsole in den Multitrack-Modus bringen',
				blocks: [
					{ p: 'Schalte Multitrack ein und wähle in den USB-Einstellungen der Konsole den erweiterten Eingang USB 1 (Outputs, Multitrack, USB, laut RØDEs Anleitung). Die Konsole kommt mit einer anderen ID am USB-Bus zurück. Prüfe es:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du brauchst `19f7:0094`: Multitrack ein, Pre- oder Post-Fader, mit erweitertem Eingang. Das ist der Modus unserer Aufzeichnung. Wir haben nicht verglichen, was Pre-Fader und Post-Fader aufnehmen. Die drei anderen Modi (`0037`, `0092`, `0078`) haben wir nicht erfasst: Ihre Geräte heißen vielleicht anders.' },
					{ p: 'RØDE dokumentiert für seine Treiber unter Windows und macOS einen Multitrack-Stream mit 16 Kanälen: den Mix, die vier XLR- oder TRS-Eingänge, Bluetooth, die Pads, dann USB Main, USB Chat und USB Secondary. Laut RØDEs Versionshinweisen folgt der Multitrack seit der Firmware 1.7.3 dem Aufbau des Mixers. Was PipeWire unten zeigt, haben wir mit Firmware 1.7.7 erfasst. Es ist nicht der Aufbau mit 16 Kanälen.' }
				]
			},
			{
				id: 'inputs',
				title: '2. Die zehn Eingänge',
				blocks: [
					{ p: 'Im Profil `HiFi` der Karte listet PipeWire diese Stereo-Eingänge für die Konsole auf. Die USB-Kanäle werden ab 1 gezählt; ALSA nennt sie AUX0 bis AUX19.' },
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
					{ p: 'Ein weiterer Eingang, „RODECaster Pro II Microphone“ (`HiFi__Mic__source`), gehört zum zweiten Audio-Interface von USB 1 und führt die Anrufe, zusammen mit dem Ausgang „RODECaster Pro II Chat“. Der volle Name eines Knotens beginnt mit `alsa_input.usb-R__DE_RODECaster_Pro_II_` und der Seriennummer deiner Konsole, und der Name, den Anwendungen zeigen, ist der in der ersten Spalte. Zum Auflisten:' },
					{ code: 'wpctl status' },
					{ p: 'Die Namen und die Paare sind erfasst. Wir haben nicht mit einem Signal auf einem Fader nach dem anderen geprüft, ob jedes Paar den Kanal des gleichnamigen Faders führt. Die Namen kommen aus der Konfiguration der Karte.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS: ein Plan, noch nicht ausprobiert',
				blocks: [
					{ note: 'Wir haben OBS unter Linux nicht mit dieser Konsole ausprobiert, weder nativ noch als Flatpak. Alles oben ist erfasst, der Plan unten ist nicht getestet.' },
					{
						ol: [
							'Füge in OBS für jeden gewünschten Fader eine Audioeingabeaufnahme hinzu, die ihren Eingang aus PipeWire nimmt, und wähle den Eingang nach seinem Namen: „RODECaster Pro II Fader 1“ und so weiter.',
							'Gib in den Audioeinstellungen von OBS jeder Quelle eine eigene Spur und nimm alle diese Spuren auf. Wie das geht, erklärt die Dokumentation von OBS.',
							'Stell OBS auf 48 kHz, die Abtastrate, die RØDEs Datenblatt für die Konsole nennt (24 Bit).',
							'Nimm ein paar Sekunden auf, mit einem Signal immer nur auf einem Fader, und prüfe, dass jede Spur nur diesen Fader enthält.'
						]
					},
					{ p: 'RØDEs eigene Seite zu OBS und Multitrack ist für den Duo mit seinem Treiber unter Windows und macOS geschrieben: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Was wir nicht ausprobiert haben',
				blocks: [
					{
						ul: [
							'OBS selbst, nativ oder als Flatpak, und jedes andere Aufnahmeprogramm (Ardour, Audacity, Reaper).',
							'Die drei anderen USB-Modi und den Unterschied zwischen Pre-Fader und Post-Fader.',
							'Ein Signal auf jedem Kanalpaar, ein Fader nach dem anderen.',
							'Ein anderes PipeWire als 1.6.12, PulseAudio allein und jede andere Distribution.'
						]
					},
					{ p: 'Das Aufnehmen von Ton löst in unseren Tests das Einfrieren der Konsole nicht aus. Programme, die mit ihrer Steuerschnittstelle sprechen, schon: [so vermeidest du es](guide:linux#freeze). Wenn die Eingänge oben nicht erscheinen, beginne mit [Konsole nicht erkannt oder stumm](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Woher diese Angaben stammen',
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
			['Kann ich jeden Fader eines RODECaster Pro 2 in OBS unter Linux auf eine eigene Audiospur aufnehmen?', 'PipeWire listet jeden Fader als eigenen Stereo-Eingang auf, also hat OBS alles, was es braucht, um sie einzeln aufzunehmen. Wir haben diese Eingänge an einer Konsole erfasst. OBS haben wir damit noch nicht ausprobiert.'],
			['Brauche ich RØDEs Treiber für virtuelle Geräte unter Linux?', 'Nein. Der Treiber ist für Windows und macOS. Unter Linux sind die Eingänge gewöhnliche USB-Kanäle, die PipeWire von selbst auflistet.'],
			['Warum sehe ich keine zehn Eingänge?', 'Prüfe, dass `lsusb -d 19f7:` `19f7:0094` zeigt, also Multitrack ein mit erweitertem Eingang, und dass die Karte auf ihrem Profil `HiFi` steht: [die Prüfungen](guide:detect). Die anderen Modi haben wir nicht erfasst.'],
			['Welcher Eingang ist der ganze Mix?', '„RODECaster Pro II Main“, der Ausgang Main der Konsole, auf den USB-Kanälen 1 und 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Anleitungen: der RØDECaster Pro II an deinem Computer' };
