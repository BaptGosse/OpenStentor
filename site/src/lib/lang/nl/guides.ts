import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Handleidingen',
	guidesIntro: `Korte antwoorden op de vragen die je krijgt als je een ${COMPATIBLE} op een computer aansluit, meestal op Linux. Ze helpen ook zonder ${NAME}.`,
	home: 'Startpagina',
	onThisPage: 'Op deze pagina',
	questions: 'Veelgestelde vragen',
	related: 'Andere handleidingen',
	checkedOn: 'Laatst gecontroleerd: {date}.',
	independence: `${NAME} is een onafhankelijk project. Het is niet gelieerd aan RØDE Microphones en wordt door dat bedrijf niet goedgekeurd of ondersteund. RØDE en RØDECaster zijn handelsmerken van hun eigenaar en worden hier alleen genoemd om te zeggen waarmee de software werkt.`,
	more: 'De rest',
	moreText: `${NAME} installeren, automatiseren of zien wat al werkt:`,
	status: `${NAME} is in ontwikkeling. De functies worden een voor een op een echte ${COMPATIBLE} gecontroleerd, en elke pagina zegt wat nog moet worden geprobeerd.`,
	back: 'Alle handleidingen'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-op-linux',
		title: `De ${COMPATIBLE} gebruiken op Linux`,
		seoTitle: `De ${COMPATIBLE} gebruiken op Linux`,
		description: `De RODECaster Pro 2 werkt op Linux als USB-geluidskaart, zonder driver. De USB-modi, multitrack in PipeWire en de instelling tegen het vastlopen.`,
		summary: 'Wat werkt zonder iets te installeren, de USB-modi, multitrack in PipeWire en hoe je voorkomt dat de console vastloopt.',
		lead: `Geluid en de microSD-kaart werken zonder dat je iets installeert: de computer ziet een USB-geluidskaart en een exFAT-schijf, allebei gewoon. De RØDECaster App bestaat echter alleen voor Windows en macOS, en RØDE zegt dat Linux niet officieel wordt ondersteund. Wat hier staat is vastgelegd op een console met firmware 1.7.7, met PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'at-a-glance',
				title: 'In één oogopslag',
				blocks: [
					{
						table: {
							head: ['Wat je wilt', 'Op Linux'],
							rows: [
								['Geluid via USB naar de console sturen en ervan opnemen', 'Werkt zonder driver'],
								['Elke fader op een eigen spoor opnemen (multitrack)', 'Werkt: [bekijk de kanalen](#multitrack) en [neem ze op in OBS](guide:obs)'],
								['Faders, mixes, effecten, pads en opnemen op de kaart', 'Werken op de console, met of zonder computer'],
								['Opnames naar de computer kopiëren', 'Werkt: [drie manieren](guide:recordings)'],
								['Geluiden op de pads zetten', 'RØDE’s app doet dat op Windows en macOS. Op Linux: [zo doe je dat](guide:pads)'],
								['Elke app naar een eigen fader sturen', `Werkt via PipeWire: [zo doe je dat](guide:faders)`],
								['Instellingen vanaf de computer wijzigen', `Er is geen RØDE-app voor Linux. ${NAME} dekt een deel: [de lijst](features)`],
								['Voorkomen dat de console vastloopt', 'Met de bewaker uit de OpenStentor-pakketten of een kernelinstelling: [zie hieronder](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Wat zonder software werkt',
				blocks: [
					{
						ul: [
							'**Geluid via USB.** Afspelen en opnemen gaat via PipeWire, PulseAudio of ALSA, zoals bij elke USB-interface. Volgens het helpcentrum van RØDE worden zijn USB-producten op Linux hoogstwaarschijnlijk herkend als gewone USB-audioapparaten, zonder RØDE’s eigen software ([RØDE: Linux-ondersteuning](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alles wat je op de console doet.** De faders, mutes, mixes, effecten, SMART pads en het opnemen op de kaart hebben geen computer nodig.',
							'**De kaart.** Haal de microSD-kaart eruit en lees hem met een kaartlezer, of laat de console hem via USB uitlenen: zie [opnames kopiëren](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Wat ontbreekt',
				blocks: [
					{
						ul: [
							'**De RØDECaster App.** Daarmee stel je de console in vanaf een computer (instellingen, pads, shows, firmware). Hij bestaat alleen voor Windows en macOS. RØDE Central, de app die eraan voorafging, ook alleen voor Windows en macOS.',
							'**Virtuele apparaten.** Op Windows en macOS voegt RØDE’s driver Game, Music, A en B toe als aparte uitgangen. Op Linux heb je daarvoor geen driver nodig, want die uitgangen zijn gewone USB-kanalen: [zo gebruik je ze](guide:faders).',
							`**Firmware-updates.** Die lopen via RØDE’s app. ${NAME} werkt de firmware niet bij.`
						]
					},
					{ p: `${NAME} is een gratis opensource-app waarmee je een deel hiervan op Linux kunt doen. In de [lijst met functies](features) staat wat werkt, wat alleen met een gesimuleerde console is geprobeerd en wat nog op de console gebeurt.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'De USB-modi',
				blocks: [
					{ p: 'De console verandert van USB-identiteit als je haar USB-instellingen wijzigt. De vendor-id is altijd `19f7`. Steek de console in zijn USB 1-poort en lees dan de id uit:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Instelling op de console', 'USB-id', 'Op Linux'],
							rows: [
								['Multitrack uit, standaardingang USB 1', '`19f7:0037`', 'Stereomix. Nog niet opgenomen.'],
								['Multitrack aan (pre- of post-fader), standaardingang USB 1', '`19f7:0092`', 'Multitrack-opname. Nog niet opgenomen.'],
								['Multitrack uit, uitgebreide ingang USB 1', '`19f7:0078`', 'Nog niet opgenomen.'],
								['Multitrack aan, uitgebreide ingang USB 1', '`19f7:0094`', 'Op een echte console opgenomen: [de kanalen](#multitrack).'],
								['USB 2-poort', '`19f7:0026`', 'Een tweede geluidskaart. Hij neemt geen opdrachten aan.'],
								['Firmware-update', '`19f7:0030`', 'De console wordt bijgewerkt: laat hem met rust.']
							]
						}
					},
					{ p: 'Volgens de handleiding van RØDE zet je multitrack aan in de instellingen van de console, onder Outputs, Multitrack, USB. Als je de modus wijzigt, verdwijnt de console een paar seconden van de USB-bus en komt hij terug met een andere id.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack in PipeWire',
				blocks: [
					{ p: 'Met multitrack aan en de uitgebreide USB 1-ingang (`19f7:0094`) toont PipeWire deze apparaten voor de console, zoals opgenomen op een Pro II met firmware 1.7.7:' },
					{
						table: {
							head: ['Richting', 'Namen', 'Aantal'],
							rows: [
								['Afspelen (naar de console)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 stereo-uitgangen'],
								['Opnemen (van de console)', 'Main, Fader 1 tot 6, Virtual Fader 1 tot 3', '10 stereo-ingangen'],
								['Gesprekken', '‘Chat’ om naar af te spelen, ‘Microphone’ om naar te luisteren', 'Een apart stereopaar']
							]
						}
					},
					{ p: 'Sinds firmware 1.7.3 volgen de genummerde sporen de volgorde van de faders op de console, en blijft de hoofdmix op het eerste paar. Met `wpctl status`, `pavucontrol` of `qpwgraph` zie je ze. Kies ze daarna elk als ingang in OBS, Ardour, Reaper of Audacity.' },
					{ p: 'Zie je alleen een stereoapparaat ‘Analog’ of ‘Digital’, dan kent je systeem de console misschien nog niet: werk het eerst bij. Open daarna de profielenlijst van de kaart (het tabblad Configuratie van `pavucontrol`) en probeer het profiel Pro Audio, dat elk kanaal als eigen poort toont. Een gebruiker meldt dat het met deze console werkt.' }
				]
			},
			{
				id: 'freeze',
				title: 'Voorkomen dat de console vastloopt',
				blocks: [
					{ p: `Bij de tests liep de console nooit vast door geluid afspelen of de kaart lezen. Het probleem komt van de programma’s die de console vanaf de computer besturen, ${NAME} inbegrepen. Zodra zo’n programma een sessie heeft geopend, meldt de console elke wijziging aan dat programma, bijvoorbeeld een bewogen fader, en wacht hij tot de computer die uitleest. Sluit het programma af of crasht het, dan leest niemand meer, en wacht de console eindeloos. De faders en knoppen reageren niet meer en je moet hem opnieuw starten.` },
					{ p: 'Om dat te voorkomen moet er iets blijven uitlezen. De Linux-kernel kan dat met een parameter, `HID_QUIRK_ALWAYS_POLL`. Dit is de regel voor een Pro II, met de vier USB-modi uit de tabel hierboven:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora en andere met grubby: `sudo grubby --update-kernel=ALL --args="…"` met de parameter hierboven.',
							'GRUB elders: voeg hem toe aan `GRUB_CMDLINE_LINUX` in `/etc/default/grub` en voer dan `update-grub` of `grub2-mkconfig` uit.',
							'systemd-boot: voeg hem toe aan `/etc/kernel/cmdline` en installeer daarna de kernelitems opnieuw.'
						]
					},
					{ p: 'Start daarna de computer opnieuw op, want de kernel leest deze parameter alleen bij het opstarten. Hij accepteert in totaal vier van zulke items, voor alle apparaten samen, dus kopieer geen langere lijst. Heb je al een `usbhid.quirks`, voeg ze dan samen, anders vervangt de tweede de eerste.' },
					{ note: `De rpm-, deb- en Arch-pakketten van ${NAME} installeren een kleine service, de bewaker, die dit werk doet zonder kernelparameter en zonder herstart. Hij start zodra je de console aansluit, leest alles wat de console stuurt en gooit het weg. Hij wordt nog getest. Is noch de bewaker noch de parameter actief, dan weigert ${NAME} de console te openen, en zijn hulpprogramma \`openstentor-protect\` kan de parameter instellen nadat het je heeft laten zien wat het wijzigt.` },
					{ p: 'Is de console al vastgelopen, start hem dan opnieuw op. Meer details staan op de [helppagina over de bescherming tegen vastlopen](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Wat ${NAME} doet`,
				blocks: [
					{ p: `${NAME} toont de console live en laat je hem vanaf de computer bedienen: stembewerking, faders, mixes, pads, opnames en shows. Het is gratis, valt onder de MPL 2.0-licentie en is in de eerste plaats voor Linux gemaakt. De versies voor Windows en macOS zijn nog niet met een console geprobeerd. Je kunt het [downloaden](downloads) of [de lijst met functies](features) lezen.` }
				]
			}
		],
		questions: [
			[`Is er een officiële RØDE-app voor de ${COMPATIBLE} op Linux?`, 'Nee. De RØDECaster App is er voor Windows en macOS, en RØDE zegt dat zijn software op Linux niet officieel wordt ondersteund. De console zelf wordt herkend als USB-audioapparaat.'],
			['Werkt de RODECaster Pro 2 met PipeWire?', 'Voor geluid wel. Op een console met firmware 1.7.7 in de multitrackmodus met uitgebreide ingang toont PipeWire zes stereo-uitgangen en tien stereo-ingangen. De andere modi zijn nog niet opgenomen.'],
			['Mijn RODECaster Pro 2 verschijnt niet op Linux. Wat moet ik controleren?', 'Sluit een datakabel aan op de USB 1-poort en voer `lsusb -d 19f7:` uit om te zien of het systeem hem ziet. Kijk daarna naar `wpctl status`, werk PipeWire en de audioprofielen bij en probeer het profiel Pro Audio van de kaart. De USB 2-poort is een aparte, tweede geluidskaart. De handleiding over [de ontbrekende of stille console](guide:detect) loopt elke stap langs.'],
			['Waarom lopen de faders van mijn console vast?', 'Een programma bestuurde de console en stopte toen met het uitlezen van wat hij stuurt, en de console wacht nog steeds. Start hem opnieuw op, dan werkt hij weer. De bewaker uit de OpenStentor-pakketten of de kernelparameter op deze pagina voorkomt dat het opnieuw gebeurt.'],
			['Kan ik op Linux elke fader op een eigen spoor opnemen?', 'Ja. Met multitrack aan is elke fader een eigen ingang in PipeWire, en OBS, Ardour, Reaper of Audacity zouden ze apart moeten kunnen opnemen. [De OBS-handleiding](guide:obs) somt de ingangen op en zegt wat nog niet is geprobeerd.'],
			['Ik heb de console net aangesloten. Waar begin ik?', 'Sluit hem aan op de USB 1-poort en open OpenStentor. Bij de eerste start, zodra een console antwoordt, gaat de installatiegids vanzelf open. Hij heeft zes stappen en je kunt elke stap overslaan: taal en thema, de console en haar firmware, de microfoons, de hoofdtelefoons, de indeling van de faders en wat is ingesteld. Je kunt hem opnieuw openen vanuit Instellingen en Info. Er wordt niets aangemaakt, gewist of hersteld op de console. Dit is nog niet op een echte console geprobeerd.']
		]
	},

	pads: {
		slug: 'rodecaster-geluiden-op-pads-zetten',
		title: `Geluiden op de pads van de ${COMPATIBLE} zetten`,
		seoTitle: `Geluiden op de pads van de ${COMPATIBLE} zetten`,
		description: `WAV- of MP3-bestanden vanaf een computer op de pads van een RODECaster Pro 2 zetten: wat de console accepteert en hoe het op Linux werkt, zonder RØDE’s app.`,
		summary: 'De bestanden die de pads accepteren en de manieren om ze te laden, ook op Linux.',
		lead: `De pads van de ${COMPATIBLE} spelen WAV- of MP3-bestanden af. Op Windows en macOS laad je ze door ze in RØDE’s app te slepen. Op Linux kan ${NAME} dat doen. Je kunt ook op de console zelf een geluid op een pad opnemen, zonder computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Wat de console accepteert',
				blocks: [
					{
						ul: [
							'WAV- of MP3-bestanden, volgens de handleiding van RØDE. Een bestand dat de console niet kan lezen, verwijdert hij.',
							'Acht pads per bank en acht banken: 64 geluiden, bewaard in 4 GB intern geheugen.',
							'Een geluid op een pad laden vervangt het geluid dat er stond.'
						]
					},
					{ p: `De console speelt stereo-WAV af met 48 kHz en 24 bit. ${NAME} zet andere bestanden zelf om. Wil je het zelf doen, dan kan dat met ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Manieren om een pad te laden',
				blocks: [
					{
						ul: [
							'**Op de console.** Neem een bron van de mixer op naar een pad, zonder computer. Zie RØDE’s [handleiding voor de SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Met RØDE’s app,** op Windows of macOS: verbind de console met USB 1 en sleep een bestand naar het pad.',
							`**Met ${NAME},** op Linux: kies het bestand op de pagina Pads.`
						]
					},
					{ p: 'In de overdrachtsmodus leent de console zijn padgeheugen uit als USB-schijf, dus een bestandsbeheerder zou er geluiden naartoe kunnen kopiëren. Doe dat liever niet, want RØDE publiceert niet hoe dat geheugen is ingedeeld.' }
				]
			},
			{
				id: 'linux',
				title: `Op Linux met ${NAME}`,
				blocks: [
					{
						ol: [
							'Verbind de console met zijn USB 1-poort en open de app.',
							'Open de pagina Pads en kies een pad of een lege plek.',
							'Druk op ‘Een geluid toevoegen’ en kies je bestand.'
						]
					},
					{ p: 'De rest doet de app. Ze zet de console in de overdrachtsmodus, wacht tot zijn geheugen als USB-schijf verschijnt (ze koppelt het met `udisksctl` als je bureaublad dat niet deed), kopieert het bestand naar de map van het pad, ontkoppelt de schijf en haalt de console uit de overdrachtsmodus.' },
					{ p: 'Ze heeft `ffmpeg` nodig voor het omzetten, `udisks2` voor het koppelen en `zenity` of `kdialog` voor het bestandsvenster. De RPM- en deb-pakketten installeren ze. Zonder dialoogprogramma toont de pagina in plaats daarvan een veld voor het pad.' },
					{ note: 'Tijdens de overdracht heeft de console geen geluid en reageren zijn bedieningselementen niet, dus doe dit niet tijdens een uitzending. Aan het eind verlaat hij de overdrachtsmodus, ook na een fout, als je annuleert of als je de app sluit. Blijft hij er toch in hangen, trek dan de USB-kabel los en steek hem er weer in.' },
					{ p: `Een geluid naar een pad sturen is op een echte ${COMPATIBLE} geprobeerd en werkt. De andere padinstellingen zijn tot nu toe alleen met de gesimuleerde console geprobeerd: zie de [lijst met functies](features) en de [testresultaten](tests).` }
				]
			}
		],
		questions: [
			['Welke bestanden kan ik op de pads zetten?', 'WAV en MP3. Andere formaten moeten eerst worden omgezet, wat de app met ffmpeg doet.'],
			['Hoeveel geluiden kan de RODECaster Pro 2 bevatten?', 'Vierenzestig, een per pad: acht pads in elk van de acht banken. Het interne geheugen is 4 GB.'],
			['Kan ik pads laden zonder RØDE’s app?', 'Ja. Je kunt op de console op het pad opnemen, of een app gebruiken die de overdrachtsmodus aankan, zoals OpenStentor op Linux.'],
			['Waarom valt het geluid weg terwijl ik een pad laad?', 'Om zijn geheugen aan de computer uit te lenen gaat de console in de overdrachtsmodus, en dan schakelt hij zijn geluid en bediening uit. Aan het eind van de overdracht is alles weer terug.'],
			['Kan een pad een geluid afspelen dat op de computer staat?', 'Ja, met OpenStentor. In de editor van een triggerpad kan ‘Op deze computer’ een geluid afspelen, een sneltoets sturen of een opdracht uitvoeren. OpenStentor moet daarvoor openstaan. Dit is nog niet op een echte console geprobeerd.'],
			['Hoe speel ik een geluid af dat niet op de console staat?', 'Op de pagina Pads van OpenStentor staat een tweede kant, ‘Op deze computer’. Die heeft tegels, en elke tegel speelt een geluid uit je bibliotheek af. Je kunt er zoveel maken als je wilt. Een tegel speelt na een klik, via een MIDI-triggerpad van de console, met een sneltoets of met de opdrachtregel. Het geluid gaat naar de gebruikelijke uitgang of naar een kanaal van de console, zodat het in de stream komt. Er wordt niets naar de console geschreven. Dit is nog niet op een echte console geprobeerd.']
		]
	},

	recordings: {
		slug: 'rodecaster-opnames-naar-computer',
		title: `Opnames van de ${COMPATIBLE} kopiëren`,
		seoTitle: `Opnames van de ${COMPATIBLE} kopiëren`,
		description: 'Drie manieren om de opnames van een RODECaster Pro 2 naar een Linux-computer te kopiëren: met een kaartlezer, via de USB-kabel of met OpenStentor.',
		summary: 'Met een kaartlezer, via de USB-kabel of met OpenStentor, dat elk gekopieerd bestand controleert.',
		lead: `De opnames van de ${COMPATIBLE} staan op zijn microSD-kaart (of op een USB-stick), als WAV-bestanden van 24 bit en 48 kHz. Om ze te kopiëren kun je de kaart in een kaartlezer steken, de console hem via USB laten uitlenen of ${NAME} gebruiken, dat ook controleert of de kopieën compleet zijn.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'reader',
				title: 'De kaart in een kaartlezer',
				blocks: [
					{
						ol: [
							'Stop de opname en zet de console uit, of werp de kaart uit via het menu van de console.',
							'Haal de microSD-kaart eruit en steek hem in een kaartlezer.',
							'Open hem in je bestandsbeheerder en kopieer de bestanden. De kaart is exFAT, en Linux leest dat sinds kernel 5.7 zonder extra pakketten. Met een oudere kernel installeer je `exfatprogs` of `exfat-fuse`.',
							'Werp de kaart uit in de bestandsbeheerder voordat je hem eruit trekt.'
						]
					},
					{ p: 'De bestanden staan in een map met de naam `RODECaster`, met een submap per opname, genoemd met een nummer en de datum. Dat beschrijft RØDE in zijn helpcentrum ([een podcast naar een computer overbrengen](https://help.rode.com/hc/en-us/articles/10983661939471)). Met multitrack-opname aan bevat elke opname ook de sporen van haar kanalen.' }
				]
			},
			{
				id: 'transfer',
				title: 'De overdrachtsmodus, via USB',
				blocks: [
					{ p: 'Verbind de USB 1-poort van de console met de computer. De console leent zijn kaart alleen uit als een app erom vraagt. Dat is de ‘overdrachtsmodus’, die RØDE’s app op Windows en macOS start. De kaart verschijnt dan op de computer als aparte USB-schijf met de naam `RodeCaster`, met hetzelfde exFAT-formaat en dezelfde mappen als hierboven.' },
					{ p: 'Zolang dat duurt gedraagt de console zich alsof de kaart eruit is en schakelt hij zijn geluid uit, dus doe dit niet tijdens een show. Als de kabel halverwege losraakt, steek hem er weer in en begin opnieuw.' }
				]
			},
			{
				id: 'app',
				title: `Met ${NAME}`,
				blocks: [
					{
						ol: [
							'Open de pagina Opnames.',
							'Vink de opnames aan die je wilt.',
							'Druk op ‘Naar deze computer kopiëren’ en kies de map.'
						]
					},
					{
						ul: [
							'De app vraagt de console om de overdrachtsmodus, opent alleen zijn kaart en geeft haar aan het eind terug.',
							'Ze schrijft niets naar de kaart en verwijdert er niets van.',
							'Na het kopiëren vergelijkt ze de grootte en de SHA-256 van elk bestand.',
							'Wordt het kopiëren onderbroken, dan gaat ze verder waar ze bleef. Opnames die al gekopieerd zijn, staan in de lijst gemarkeerd.',
							'‘Op deze computer beluisteren’ speelt de kopie af van een opname die op deze computer staat. Is er geen, dan kopieert ‘Kopiëren en hier beluisteren’ hem en speelt hem af als het kopiëren klaar is. Ze kan ook sporen exporteren als FLAC of MP3 met ffmpeg.',
							'Speelt de console zelf een opname van haar kaart af, dan gaat het geluid naar de eigen uitgangen van de console, niet naar deze computer, en de pagina zegt het: een stille computer is geen fout.'
						]
					},
					{ note: `Kopiëren met ${NAME} is tot nu toe alleen met de gesimuleerde console geprobeerd en moet nog op een echte ${COMPATIBLE} worden bevestigd. Blijft de console in de overdrachtsmodus hangen, trek dan de USB-kabel los en steek hem er weer in.` }
				]
			}
		],
		questions: [
			['Waar slaat de RODECaster Pro 2 zijn opnames op?', 'Op de microSD-kaart of op een USB-C-stick, als WAV-bestanden van 24 bit en 48 kHz. De console kan op beide tegelijk opnemen.'],
			['Heb ik RØDE’s app nodig om opnames te kopiëren?', 'Nee, je kunt de kaart gewoon eruit halen en in een kaartlezer steken. Via de USB-kabel heb je wel een app nodig die de console om de overdrachtsmodus vraagt.'],
			['Kan Linux de kaart van de console lezen?', 'Ja. De kaart is exFAT, dat Linux-kernels vanaf 5.7 zonder extra pakketten lezen.'],
			['Kan ik de kaart veilig verwijderen terwijl de console aanstaat?', 'RØDE raadt aan hem uit te werpen via het menu van de console, of de console eerst uit te zetten. Haal hem nooit eruit tijdens een opname.']
		]
	},

	faders: {
		slug: 'rodecaster-een-fader-per-app',
		title: 'Elke app op een eigen fader van de RØDECaster zetten',
		seoTitle: 'Elke app op een eigen fader van de RØDECaster zetten',
		description: 'Stuur op Linux met PipeWire de game, de muziek en de chat naar aparte faders van de RODECaster Pro 2 en stel het volume van elk afzonderlijk in.',
		summary: 'De game, de muziek en de chat op aparte faders, met PipeWire en zonder driver.',
		lead: `Om de game zachter te zetten zonder je vrienden zachter te zetten, moet elke app op een eigen kanaal aankomen. Op Windows en macOS regelt RØDE’s driver dat. Op Linux heb je er geen nodig: de kanalen van de ${COMPATIBLE} zijn er al als USB-uitgangen, en PipeWire kan elke app naar de uitgang sturen die je wilt.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'setup',
				title: 'De console instellen',
				blocks: [
					{ p: `Zet multitrack aan en kies in de USB-instellingen van de console de uitgebreide USB 1-ingang. De console komt dan terug op de USB-bus als \`19f7:0094\`. Dit is de enige modus die tot nu toe is opgenomen, de andere staan [hier](guide:linux#usb-modes). Controleren kan zo:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Aan de afspeelkant zouden zes uitgangen moeten staan: RODECaster Pro II System, Chat, Game, Music, Virtual A en Virtual B. Op de console is elk daarvan een kanaal van de mixer, en je moet er een fader aan geven.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Een app met de hand verplaatsen',
				blocks: [
					{ p: 'Start de app en speel iets af. Doe dan een van deze twee:' },
					{
						ul: [
							'open `pavucontrol`, ga naar het tabblad Afspelen en kies in de keuzelijst van elke app zijn uitgang, of',
							'zoek in een terminal de stream en de uitgang op en verplaats dan de ene naar de andere:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Beide lopen via de PulseAudio-laag van PipeWire. De wijziging blijft tot je de app sluit.' },
					{
						ul: [
							'**Gesprekken.** Gebruik het Chat-paar in beide richtingen: RODECaster Pro II Chat als uitgang en RODECaster Pro II Microphone als ingang van de belapp. De console laat de beller weg uit wat hij zelf hoort. Een echt gesprek is op Linux nog niet geprobeerd.',
							'**Een app die zelf een apparaat heeft gekozen** (sommige bel- en game-apps doen dat) kun je niet van buitenaf verplaatsen. Je moet het apparaat in haar eigen instellingen wijzigen.',
							'**Lussen.** Stuur wat de console opneemt niet terug naar zijn eigen uitgangen, anders hoor je jezelf.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Met ${NAME}`,
				blocks: [
					{ p: 'De pagina Computer heeft in het tabblad Afspelen voor elk kanaal van de console een band, onder elkaar, in de kleur van zijn fader. Elke applicatie is een regel in de band waarop ze speelt, met haar naam, ‘Speelt af’ en een lampje zolang ze geluid maakt, haar volume en haar dempknop. Applicaties die spelen staan bovenaan. Sleep een regel naar een andere band (een lege band zegt ‘Sleep hier een app naartoe’) of gebruik het menu. Met ‘Altijd hier’ komt de applicatie de volgende keer op dezelfde fader terug en zegt haar regel ‘Speelt op …’. Staat een applicatie op haar eigen apparaat, dan zegt haar regel dat en welke instelling je moet wijzigen.' },
					{ p: 'Als een app aan het systeem doorgeeft wat ze afspeelt, toont haar regel het nummer of de video in plaats van ‘Speelt af’. Zo herken je een webapp, die de naam van haar browser draagt. Maakt een app meerdere geluiden, zoals twee tabbladen van een browser, kies dan ‘Eén regel per geluid’ in haar menu: elk geluid heeft dan een eigen kanaal, volume en dempknop.' },
					{ note: 'OpenStentor verplaatst niets totdat je erom vraagt.' }
				]
			}
		],
		questions: [
			['Kan ik Discord, een game en Spotify op Linux op aparte faders zetten?', 'Ja, met de console in de uitgebreide multitrackmodus. Chat, Game en Music zijn dan PipeWire-uitgangen zoals elke andere, en je stuurt elke app naar de uitgang die je wilt.'],
			['Heb ik RØDE’s driver voor virtuele apparaten nodig op Linux?', 'Nee. Die driver is voor Windows en macOS. Op Linux verschijnen de kanalen zodra de console in de juiste modus is aangesloten.'],
			['Waarom gaat een app na een herstart terug naar de hoofduitgang?', 'Omdat een verplaatsing met pavucontrol of pactl niet wordt bewaard. In OpenStentor onthoudt ‘Altijd hier’ haar.'],
			['Welke uitgang gebruik ik voor gesprekken?', 'Het Chat-paar, als uitgang en als ingang van de belapp. De console haalt de beller uit wat hij hoort.'],
			['Kan ik een kanaal een eigen naam geven?', 'Op de console draagt een kanaal de naam van zijn bron. In OpenStentor kun je op de pagina Kanalen een andere naam intypen. Die verschijnt overal in de app, maar blijft op de computer, en de console weet er niets van.'],
			['Hoe zet ik een microfoon op een andere fader?', 'Druk in OpenStentor bovenaan de pagina Kanalen op ‘Kanalen indelen’ en sleep de bron naar de fader die je wilt. Je kunt ook op een bron drukken en dan op de plek waar hij heen moet. Tijdens het indelen wordt niets geschreven. Voordat iets wordt toegepast, vraagt de pagina het als een bron meteen te horen zou zijn, en bij een microfoon die kan terugkoppelen zegt ze dat erbij. Dit is nog niet op een echte console geprobeerd.']
		]
	},

	virtual: {
		slug: 'microfoons-opschonen-voor-discord-of-obs',
		title: 'Microfoons opschonen voor Discord of OBS',
		seoTitle: 'Microfoons opschonen voor Discord of OBS',
		description: 'Maak met OpenStentor 0.7.0 een virtueel kanaal: je microfoons van de RODECaster Pro 2 zonder ventilatorgeluid, als één microfoon voor Discord, OBS of een gesprek.',
		summary: 'Eén microfoon van de kanalen die je kiest, met low cut, ruisonderdrukking en andere effecten, die Discord, OBS of een gesprek kan kiezen.',
		lead: `Een virtueel kanaal is één microfoon, gemaakt van meerdere kanalen van de ${COMPATIBLE}. Je kiest wat erin gaat, wat ermee gebeurt en waar het uitkomt: je twee microfoons zonder het geluid van de ventilator, met de pads er ongewijzigd bij, voor Discord. Er wordt niets naar de console geschreven en de kanalen zelf veranderen niet. Het is een tabblad van de pagina Computer, tussen Afspelen en Microfoons, in ${NAME} 0.7.0.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0, op basis van de documentatie en de code van het project. De effecten zijn getest op gemaakte geluiden. Een echte stem in een echt gesprek, Windows, macOS en de virtuele kabels zijn nog niet geprobeerd.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Er een maken',
				blocks: [
					{
						ol: [
							'Open Computer, dan het tabblad Virtuele kanalen, en druk op ‘Virtueel kanaal maken’.',
							'Kies een start: ‘Mijn microfoons, opgeschoond’ (de kanalen met een microfoon gaan erin, low cut en ruisonderdrukking staan aan), ‘Microfoons en pads’, ‘Alles’ (elk kanaal, zonder effect) of ‘Leeg’.',
							'Verander zijn ‘Naam’ als je wilt. Die naam tonen andere programma’s.'
						]
					},
					{ p: 'Vanuit Kanalen opent de toets ‘Deze microfoon opschonen voor gesprekken…’ onder Stem hetzelfde tabblad voor alleen die microfoon.' }
				]
			},
			{
				id: 'in',
				title: '2. Wat erin gaat',
				blocks: [
					{ p: 'Onder ‘Wat erin gaat’ zijn de toetsen de kanalen van de console, met kleur en nummer: druk op een toets om een kanaal eruit te halen of terug te zetten. Een fader zonder bron wordt niet getoond. Elk kanaal dat erin gaat, heeft zijn ‘Niveau van …’, van uit tot +10 dB, en een toets:' },
					{
						ul: [
							'‘Effecten’: het kanaal gaat door de effecten;',
							'‘Zoals het is’: het wordt erna toegevoegd. Dat is de gebruikelijke plek van pads, muziek en gesprekken, want de ruisonderdrukking houdt alles wat geen stem is voor ruis.'
						]
					},
					{ p: 'Wat langs de effecten gaat, wacht even lang als zij, zodat beide gelijk blijven lopen.' }
				]
			},
			{
				id: 'effects',
				title: '3. Wat ermee gebeurt',
				blocks: [
					{ p: 'Onder ‘Wat ermee gebeurt’ staan acht effecten, elk één keer, in een volgorde die je verandert met ‘Eerder’ en ‘Later’. Het geluid gaat door de brandende toetsen, van boven naar beneden, dan door de master van de mix en zijn limiter. ‘Instellingen van …’ opent de instellingen van een effect: enkele in de basismodus, alle in de geavanceerde modus.' },
					{
						table: {
							head: ['Effect', 'Wat het doet'],
							rows: [
								['Low cut', 'Haalt het gerommel weg.'],
								['Ruisonderdrukking', 'Haalt weg wat geen stem is: de ventilator, het toetsenbord, de ruimte.'],
								['Noise gate', 'Sluit het geluid zolang niemand spreekt.'],
								['De-esser', 'Maakt de ‘s’ en de ‘sj’ zachter.'],
								['Equalizer', 'Voller, helderder of heller.'],
								['Compressor', 'Brengt zachte en harde woorden dichter bij elkaar.'],
								['Gain', 'Harder of zachter.'],
								['Limiter', 'Nooit boven een niveau.']
							]
						}
					},
					{ p: 'Een effect aan- of uitzetten, verplaatsen of een instelling veranderen gaat met een overgang, zodat er niets klikt. De meting naast een brandende toets zegt wat het effect nu wegneemt.' },
					{ p: 'De ruisonderdrukking is [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), hetzelfde op Linux, Windows en macOS, zonder iets te installeren. Ze houdt het geluid 20 ms vast en de pagina zegt het: de andere effecten voegen niets toe. Bij 90 %, de gebruikelijke sterkte, kan het ruis hoogstens 20 dB dalen; bij 100 % kan een stem hol klinken.' }
				]
			},
			{
				id: 'out',
				title: '4. Waar het uitkomt',
				blocks: [
					{ p: 'Zet onder ‘Microfoon voor andere programma’s’ de schakelaar aan, en Discord, OBS of een gesprek kan dit kanaal als microfoon kiezen. ‘Kies in het andere programma deze microfoon:’ toont zijn naam, met ‘Naam kopiëren’.' },
					{
						ul: [
							'In Discord: Gebruikersinstellingen, Spraak en video, Invoerapparaat, dan de getoonde naam.',
							'In OBS: voeg een audio-invoeropname toe en kies dezelfde naam.',
							'Gebruikt een programma al een microfoon, dan staat het onder ‘Waar het uitkomt’, en ‘Hier gebruiken’ geeft het dit kanaal.'
						]
					},
					{ p: 'Kies voor de radio of het netwerk het virtuele kanaal als ‘Mix’ van de radio of van een uitgang in Uitzenden: een virtueel kanaal is ook een mix van het tabblad Mixes. ‘Hier meeluisteren’ speelt het af op deze computer (Linux): de microfoons zitten erin, draag dus een koptelefoon.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows en macOS',
				blocks: [
					{
						ul: [
							'Op Linux is de microfoon een bron met de naam ‘RØDECaster: naam van het kanaal’, gemaakt zolang OpenStentor draait.',
							'Windows en macOS laten alleen een stuurprogramma een microfoon toevoegen, en OpenStentor installeert er geen. Installeer een virtuele kabel, [VB-CABLE](https://vb-audio.com/Cable/) op Windows of [BlackHole](https://github.com/ExistentialAudio/BlackHole) op macOS: OpenStentor vindt hem, er verschijnt een schakelaar en de pagina zegt welke microfoon je in het andere programma kiest. Een kabel draagt één kanaal.',
							'Zonder kabel sturen de uitgangen van Uitzenden het kanaal toch, en OBS kan ze lezen. Het opnemen van de console verandert niet.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Andere manieren om een microfoon te maken',
				blocks: [
					{ p: 'Onderaan het tabblad staan bij ‘Andere manieren om een microfoon te maken’ er nog twee. ‘Nieuwe gecombineerde bron’ wordt door PipeWire zelf gemaakt: ze werkt ook als OpenStentor gesloten is en kan DeepFilterNet gebruiken, een sterkere ruisonderdrukking, maar heeft geen niveaus en geen ander effect en verschijnt pas na een herstart van PipeWire. ‘Elk kanaal aanbieden aan andere programma’s’ geeft elk kanaal zijn eigen microfoon, zoals het is.' }
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'Op gemaakte geluiden: een gesis daalt met meer dan 12 dB terwijl een synthetische stem zijn niveau tot op 3 dB houdt, de vertraging is die welke de pagina noemt, de volgorde van de effecten telt en een effect aan- of uitzetten, verplaatsen of instellen laat geen trede in het geluid achter.',
							'Nog niet geprobeerd: een echte stem in een echt gesprek, Windows, macOS en de virtuele kabels.'
						]
					}
				]
			}
		],
		questions: [
			['Verandert het iets aan de console?', 'Nee. Er wordt niets naar de console geschreven en de kanalen zelf veranderen niet. Het virtuele kanaal bestaat alleen op de computer, zolang OpenStentor draait.'],
			['Werkt het in Discord en OBS?', 'Op Linux verschijnt de microfoon in beide. Op Windows en macOS is een virtuele kabel nodig. Een echt gesprek ermee is nog niet geprobeerd.'],
			['Waarom staan de pads en de muziek op ‘Zoals het is’?', 'De ruisonderdrukking houdt alles wat geen stem is voor ruis: muziek en geluiden zouden worden weggesneden. Toetsen op ‘Zoals het is’ worden na de effecten toegevoegd.'],
			['Voegt de ruisonderdrukking vertraging toe?', 'Ja, 20 ms. De pagina zegt het en wat langs de effecten gaat, wacht even lang, dus alles blijft gelijk lopen.']
		]
	},

	detect: {
		slug: 'rodecaster-niet-herkend-linux',
		title: `Linux: RØDECaster niet herkend of geen geluid`,
		seoTitle: `Linux: RØDECaster niet herkend of geen geluid`,
		description: 'RODECaster Pro 2 niet herkend of zonder geluid op Linux: wat je controleert met lsusb en wpctl, en daarna welk profiel en welke audio-uitgang je kiest.',
		summary: 'Vijf controles op volgorde, van de USB-poort tot de mixer.',
		lead: `Of de computer ziet de console helemaal niet, of hij ziet hem wel maar er gaat geen geluid in of uit. Begin bij de kabel en werk door tot de mixer. Alles hieronder komt van één enkele console, een ${COMPATIBLE} met firmware 1.7.7, en van een opname van zijn PipeWire-graaf. Wat niet is geprobeerd, staat er als zodanig bij.`,
		credit: `Geschreven door Baptiste Gosselin, gecontroleerd op 16 december 2026 op een ${COMPATIBLE} met firmware 1.7.7. De hier gebruikte PipeWire-graaf is opgenomen met PipeWire 1.6.12. De distributie en de kernel van die machine zijn niet genoteerd.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'De controles, op volgorde',
				blocks: [
					{
						table: {
							head: ['Controle', 'Hoe', 'Als het mislukt'],
							rows: [
								['De computer ziet de console op de USB-bus', '`lsusb -d 19f7:`', '[De USB-bus](#usb)'],
								['Het geluidssysteem ziet de kaart', '`wpctl status`', '[De kaart](#card)'],
								['De kaart staat op een profiel dat de kanalen toont', 'Geluidsinstellingen, of `pavucontrol`', '[Het profiel](#profile)'],
								['De app speelt af naar de console', '`wpctl status`, `pavucontrol`', '[De uitgang](#output)'],
								['De console laat het geluid door', 'Het scherm van de console', '[De console](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. Ziet de computer de console?',
				blocks: [
					{ p: 'Steek de console in zijn USB 1-poort, wacht een paar seconden en voer dan uit:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'De vendor-id is altijd `19f7`. De product-id hangt af van de USB-instellingen van de console. De mogelijke id’s zijn:' },
					{
						table: {
							head: ['USB-id', 'Wat het is'],
							rows: [
								['`19f7:0037`', 'Multitrack uit, standaardingang USB 1'],
								['`19f7:0092`', 'Multitrack aan (pre- of post-fader), standaardingang USB 1'],
								['`19f7:0078`', 'Multitrack uit, uitgebreide ingang USB 1'],
								['`19f7:0094`', 'Multitrack aan (pre- of post-fader), uitgebreide ingang USB 1'],
								['`19f7:0026`', 'De USB 2-poort: een tweede geluidskaart die geen opdrachten aanneemt'],
								['`19f7:0030`', 'De console werkt zijn firmware bij: laat hem met rust']
							]
						}
					},
					{ p: 'Heb je net de USB-instellingen gewijzigd, wacht dan even: de console verdwijnt van de bus en komt terug met een andere id. Bij elk van de eerste vier id’s ziet de computer de console, en zijn kabel en poort in orde. `19f7:0026` betekent dat de kabel in de USB 2-poort zit. Volgens RØDE biedt alleen USB 1 multitrack en de gegevensoverdracht van de kaart, en is USB 2 een tweede geluidskaart met twee ingangen en twee uitgangen ([RØDE: USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Toont `lsusb` niets, dan ziet de computer de console niet en kan het geluidssysteem niet helpen. Probeer een andere kabel, een andere poort of een andere computer. Defecte kabels en USB-hubs zijn niet geprobeerd.' }
				]
			},
			{
				id: 'card',
				title: '2. Ziet het geluidssysteem de kaart?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Op de hier gebruikte console heet de kaart ‘RODECaster Pro II’, gebruikt hij de driver `snd_usb_audio` en draagt hij de id van zijn USB-modus in zijn componenten (`USB19f7:0094`).' },
					{ p: 'Toont `lsusb` de console maar `wpctl status` de kaart niet, dan is de oorzaak voorlopig niet bekend. Alleen PipeWire 1.6.12 is geprobeerd, op één machine, en niet PulseAudio alleen, een oudere PipeWire of een andere distributie. Vraag je om hulp, geef dan op wat `lsusb -d 19f7:` en `wpctl status` tonen.' }
				]
			},
			{
				id: 'profile',
				title: '3. Staat de kaart op een profiel dat de kanalen toont?',
				blocks: [
					{ p: 'De kaart heeft drie profielen:' },
					{
						ul: [
							'`off`: de kaart bestaat en er wordt niets afgespeeld of opgenomen.',
							'`HiFi`, genaamd ‘RODECaster Pro II’: PipeWire toont 6 uitgangen en 11 ingangen voor de console, genoemd naar zijn kanalen. De namen komen uit het use-case-bestand van de kaart in de ALSA-configuratie van het systeem.',
							'`pro-audio`, genaamd ‘Pro Audio’: 2 uitgangen en 2 ingangen. Hun poorten zijn niet opgenomen.'
						]
					},
					{ p: 'Kies het profiel in de Geluidsinstellingen van je bureaublad of op het tabblad Configuratie van `pavucontrol`. In een terminal doet `pactl set-card-profile` hetzelfde: de naam van de kaart ziet eruit als `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, waarbij SERIAL het serienummer van je console is. Deze opdracht is niet geprobeerd op een kaart die op `off` staat.' },
					{ p: 'Zie je alleen een stereoapparaat ‘Analog’ of ‘Digital’, dan kent je systeem het profiel van de console misschien nog niet. Werk het eerst bij. Bij de tests kwam dit niet voor.' }
				]
			},
			{
				id: 'output',
				title: '4. Speelt de app af naar de console?',
				blocks: [
					{ p: 'In het profiel `HiFi` en de multitrackmodus met uitgebreide ingang (`19f7:0094`) bestaan deze uitgangen in PipeWire:' },
					{
						table: {
							head: ['Uitgang', 'Hoe RØDE hem noemt'],
							rows: [
								['`RODECaster Pro II System`', 'Het kanaal USB 1 ([RØDE: virtuele apparaten](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): ‘System’)'],
								['`RODECaster Pro II Chat`', 'Het kanaal USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'De virtuele apparaten Game, Music, A en B, die een kanaal als ingang kan nemen']
							]
						}
					},
					{ p: 'Is de standaarduitgang van je systeem de geluidskaart van de computer of een headset, dan komt er niets bij de console aan. Kies ‘RODECaster Pro II System’ als uitgang, in de Geluidsinstellingen of op het tabblad Uitvoerapparaten van `pavucontrol`, of in een terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'waarbij ID het nummer is dat `wpctl status` voor de uitgang toont. De namen in de tabel komen uit de opname, maar niemand heeft nog geluid naar elk van de zes uitgangen gespeeld.' }
				]
			},
			{
				id: 'console',
				title: '5. Laat de console het geluid door?',
				blocks: [
					{ p: 'Geluid dat de computer verlaat, komt aan op een kanaal van de mixer van de console. Volgens RØDE wijst een Pro II standaard kanaal 7 toe aan USB 1, kanaal 8 aan USB 1 Chat en kanaal 9 aan USB 2. Controleer op het scherm van de console dat het kanaal met de USB-ingang bestaat, dat het niet gemute is en dat de uitgang waarnaar je luistert (koptelefoon, monitor) het ontvangt.' },
					{ p: 'Een uitgang kan de Main Mix, een mix-minus of een Custom-mix voeren. Mix-minus staat standaard aan voor USB Chat, USB 2 en CallMe: de bron wordt weggelaten uit wat naar haar terug wordt gestuurd, zodat degene die je belt zichzelf niet hoort. Een kanaal kan dus stil lijken terwijl er niets mis is.' },
					{ p: 'Deze stap is op elke computer hetzelfde, en RØDE’s handleidingen leggen hem uit ([kanalen en uitgangen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Als de console niet meer reageert',
				blocks: [
					{ p: 'Reageren de faders en knoppen niet meer nadat een programma de console heeft bestuurd, dan is dat een ander probleem: hij is vastgelopen. Zie [hoe je voorkomt dat de console vastloopt](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Bronnen',
				blocks: [
					{
						ul: [
							'De USB-id’s: de protocolnotities van het project (`docs/protocol/values.md`, ‘Models and USB ids’).',
							'De namen, de profielen en de kanalen: een geanonimiseerde opname van de PipeWire-graaf van een Pro II (`pw-dump`), bewaard bij de testbestanden van het project (`crates/computer/tests/fixtures/dynamic.json`).',
							'De standaardwaarden van de console: RØDE’s handleidingen, zoals het project ze in december 2026 las ([kanalen en uitgangen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtuele apparaten](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDE’s helpartikel over Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), dat zegt dat herkenning en werking niet gegarandeerd zijn.'
						]
					}
				]
			}
		],
		questions: [
			['Mijn RODECaster Pro 2 verschijnt niet op Linux. Waar begin ik?', 'Voer `lsusb -d 19f7:` uit. Toont het de console, dan ziet de computer hem en zit het probleem in het geluidssysteem of op de console. Toont het niets, kijk dan eerst naar de kabel, de poort en de computer.'],
			['`lsusb` toont 19f7:0026. Waarom werkt niets zoals verwacht?', 'De kabel zit in de USB 2-poort, die alleen een tweede geluidskaart is. Steek hem in de USB 1-poort om multitrack en de gegevens van de console te krijgen.'],
			['De console wordt getoond maar ik hoor niets. Wat nu?', 'Kies ‘RODECaster Pro II System’ als uitgang van je systeem en controleer dan op de console dat het kanaal USB 1 is toegewezen, niet gemute is en naar de uitgang gaat waarnaar je luistert.'],
			['Welke opstellingen zijn geprobeerd?', 'Slechts één: PipeWire 1.6.12 met een console op firmware 1.7.7. PulseAudio alleen, een oudere PipeWire, andere distributies en de drie andere USB-modi moeten nog worden geprobeerd.'],
			['Is dit hetzelfde als een vastgelopen console?', 'Nee. Een vastgelopen console reageert niet meer op zijn eigen knoppen nadat een programma hem heeft bestuurd. Hier werken de knoppen, maar de computer ziet de console niet of er gaat geen geluid door.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Een show met OBS bedienen vanaf de console',
		seoTitle: 'Een show met OBS bedienen vanaf de console',
		description: 'Wissel OBS-scènes met de pads van een RODECaster Pro 2, zet het voorbeeld in de lucht, laat de actieve scène oplichten en regel een OBS-volume met een fader.',
		summary: 'Scènes op de pads, studiomodus met een take-pad, een tally en een fader die een OBS-volume regelt. Daarna, op Linux, elke fader op een eigen spoor.',
		lead: `Met ${NAME} 0.7.0 werkt de ${COMPATIBLE} als een kleine videomixer voor OBS. De pads zijn de scèneknoppen, één pad zet het voorbeeld in de lucht, het pad van de scène in de lucht licht op en een fader kan het volume van een OBS-ingang regelen. ${NAME} praat met de WebSocket-server die sinds versie 28 in OBS zit, dus je hoeft niets in OBS te installeren. De app van RØDE bedient OBS niet. Het laatste deel van deze pagina laat voor Linux zien hoe je elke fader op een eigen spoor opneemt.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0. De verzoeken aan OBS zijn gecontroleerd aan het protocol van OBS 32.1.1. De bediening van OBS is nog niet met een echte console geprobeerd. Het multitrack-deel is op 16 december 2026 gecontroleerd op een ${COMPATIBLE} met firmware 1.7.7 en PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. De WebSocket-server in OBS aanzetten',
				blocks: [
					{ p: 'Je hebt OBS 28 of nieuwer nodig. De server zit al in OBS en staat standaard uit. De menunamen hieronder zijn die van OBS in het Engels.' },
					{
						ol: [
							'Open in OBS Tools, dan WebSocket Server Settings.',
							'Vink Enable WebSocket server aan. De poort is 4455, tenzij je die verandert.',
							'Draait OBS op de computer waar je OpenStentor gebruikt, dan is een wachtwoord optioneel. Draait OBS op een andere computer, gebruik er dan een.',
							'De knop Show Connect Info toont het adres en het wachtwoord, om te kopiëren.'
						]
					},
					{ p: 'Het protocol is beschreven in [de documentatie van obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) (in het Engels).' }
				]
			},
			{
				id: 'connect',
				title: '2. OpenStentor vertellen waar OBS is',
				blocks: [
					{
						ol: [
							'Open de pagina OBS. Op het tabblad Scènes en pads heeft de eerste regel, ‘OBS bedienen’, een schakelaar, standaard uit, en een toets ‘Verbinding’.',
							'Druk op ‘Verbinding’. Typ bij ‘OBS-adres’ het adres als `host:port`, bijvoorbeeld `192.168.1.20:4455`. Leeg betekent deze computer, poort 4455. Druk op ‘Toepassen’.',
							'Typ bij ‘OBS-wachtwoord’ het wachtwoord van de server als hij er een heeft en druk op ‘Toepassen’. Het wordt bewaard in een bestand dat alleen jij kunt lezen en nooit in een logboek. ‘Vergeten’ verwijdert het.',
							'Zet ‘OBS bedienen’ aan.'
						]
					},
					{ p: 'De pagina zegt in woorden hoe het met de verbinding staat. Is OBS gesloten, dan probeert OpenStentor het zelf opnieuw, na 1, 2, 4 en 8 seconden en daarna elke 15 seconden. Het wacht nooit op OBS, dus de interface blijft niet hangen.' }
				]
			},
			{
				id: 'scenes',
				title: '3. De bank en de scènes kiezen',
				blocks: [
					{ p: 'Zijn je pads videopads, ga dan naar [stap 7](#video): deze heb je niet nodig. Zet voor gewone pads ‘Scènes op gewone pads’ aan en kies een bank van de console en een scène voor elke pad die je wilt. Er wordt niets vanzelf toegewezen; ‘Vullen in de volgorde van OBS’ neemt de eerste scènes in de volgorde waarin OBS ze toont.' },
					{ p: 'Alleen een triggerpad kan dit, want alleen een triggerpad stuurt een bericht dat OpenStentor kan beantwoorden. De pagina zegt welke pads met een scène leeg zijn en welke iets anders doen.' },
					{
						ul: [
							'‘Lege pads omzetten naar triggerpads’ maakt op elke lege plek met een scène een triggerpad. Een pad met een geluid of effect verandert het nooit.',
							'Een pad krijgt zijn scène zodra je die kiest, en de MIDI-koppelingen van de Instellingen gaan aan. Een pad dat al iets anders doet, blijft zoals het is en wordt genoemd.',
							'De toets ‘Testen’ naast een pad doet wat de pad doet.'
						]
					},
					{ note: '‘Lege pads omzetten naar triggerpads’ schrijft naar de console, zoals het kiezen van het type van een lege pad op de pagina Pads. Bewaar vooraf je opstelling, zoals bij elke wijziging.' }
				]
			},
			{
				id: 'studio',
				title: '4. Studiomodus, take-pad en overgang',
				blocks: [
					{ p: 'In de studiomodus toont OBS naast de scène in de lucht een voorbeeld. Staat de studiomodus aan, dan zet een scènepad zijn scène in het voorbeeld en brengt het take-pad het voorbeeld in de lucht. Staat hij uit, dan brengt een scènepad zijn scène meteen in de lucht.' },
					{
						ul: [
							'‘Take-pad’: kies de pad die het voorbeeld in de lucht brengt. Buiten de studiomodus weigert OBS het en zegt OpenStentor het in woorden.',
							'‘Overgang’: Zoals in OBS, Cut of Fade. ‘Zoals in OBS’ laat de overgang die je daar koos met rust. Stel bij een fade de lengte in bij ‘Duur van de overgang’, in milliseconden.',
							'OpenStentor vindt de overgang aan zijn soort, dus de namen van je overgangen en de taal van OBS maken niet uit.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: de scène in de lucht zien',
				blocks: [
					{ p: 'Op de pagina heeft de pad van de scène in de lucht een rood lampje, ‘In de lucht’, en de pad in het voorbeeld een groen, ‘Voorbeeld’.' },
					{ p: '‘Pads laten oplichten volgens de scène in de lucht’ doet hetzelfde op de console: de pad in de lucht wordt rood en de pad in het voorbeeld groen. De console kan een pad niet dimmen, dus de andere houden hun kleur. Het staat standaard uit. De kleuren die de pads hadden, komen terug als je het uitzet, als OBS verdwijnt en als je OpenStentor afsluit, en bij de volgende start als OpenStentor is afgebroken.' }
				]
			},
			{
				id: 'fader',
				title: '6. Een fader die het volume van een OBS-ingang beweegt',
				blocks: [
					{ p: '‘Volumes van OBS op de virtuele faders’ koppelt elke virtuele fader van de console aan een ingang van OBS. Beweeg je de fader, dan volgt het volume van die ingang, van -100 tot +26 dB, het bereik van OBS.' },
					{ p: 'Een fysieke fader wordt zo nooit bewogen en er wordt niets naar de console geschreven. In de eerste ogenblikken nadat de console verbinding maakt, wordt niets verstuurd, dus het lezen van de faders beweegt OBS nooit.' }
				]
			},
			{
				id: 'video',
				title: '7. Videopads',
				blocks: [
					{ p: 'De console heeft videopads (Camera, Scene, Media, Overlay, Control), gemaakt voor een RØDECaster Video. Zonder die geeft ‘Videopads sturen OBS aan’ (standaard uit) ze een betekenis in OBS: Camera- en Scene-toetsen brengen de scène in de lucht die jij koos, Media-toetsen starten een mediabron opnieuw of stoppen hem, Overlay-toetsen tonen of verbergen een bron en Control-toetsen faden naar zwart, nemen het voorbeeld of cutten. Er is niets toegewezen tot je kiest. ‘De scènes van OBS in hun volgorde nemen’ doet het voor je: Camera 1 neemt de eerste scène, Camera 2 de tweede.' },
					{
						ul: [
							'‘Maak bank 8 de videobank’ maakt van de lege pads van bank 8 videopads. Een pad van een andere soort blijft ongemoeid.',
							'‘Toon de OBS-namen op de console’ hernoemt de videopads naar hun scène of bron, behalve die je zelf een naam gaf.',
							'‘Verlicht de videopads als de scène in de lucht’ kleurt ze als de tally. Het is niet getest, omdat videopads geen eigen paletkleur hebben.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Andere pads voor OBS',
				blocks: [
					{ p: 'In de editor van een pad is er onder ‘OBS bedienen’ meer dan de scène:' },
					{
						table: {
							head: ['Padactie', 'Wat ze doet'],
							rows: [
								['De OBS-scène wisselen', 'Brengt een scène in de lucht.'],
								['Opname in OBS starten of stoppen', 'Dezelfde pad start en stopt daarna.'],
								['Stream in OBS starten of stoppen', 'Dezelfde pad start en stopt daarna.'],
								['Een bron in OBS tonen of verbergen', 'In een scène die je noemt. Tonen, verbergen of omschakelen.'],
								['Een bron in OBS dempen of weer aanzetten', 'Een audio-ingang van OBS. Aan, uit of omschakelen.'],
								['De herhalingsbuffer van OBS opslaan', 'De herhalingsbuffer moet eerst in OBS zijn gestart.'],
								['Een schermafbeelding maken in OBS', 'Een PNG van de scène in de lucht, in je map Afbeeldingen. OBS schrijft het bestand, dus het moet op deze computer draaien.'],
								['De virtuele camera van OBS starten of stoppen', 'Dezelfde pad start en stopt daarna.']
							]
						}
					},
					{ p: 'Om er meerdere met één druk te starten, maak je een compositie: het tabblad Composities van de pagina OBS voert een lijst stappen uit (een OBS-scène, een mute, een mix, de opname) vanaf een pad, een sneltoets of zijn eigen regel.' }
				]
			},
			{
				id: 'dock',
				title: '9. De scènes en de pads in OBS',
				blocks: [
					{ p: 'Sinds 0.8.0 geeft de toepassing OBS een dock: een smal paneel met de scènes, de pads van de bank in hun kleuren, de recorder van de console en een muteknop voor elk kanaal. Zo leid je de uitzending zonder OBS te verlaten.' },
					{
						ol: [
							'Zet op de pagina OBS van de toepassing ‘Dock in OBS’ aan en druk op ‘Kopiëren’.',
							'Open in OBS Docks en dan Aangepaste browserdocks.',
							'Geef het dock een naam, plak het adres en klik op Toepassen.'
						]
					},
					{ p: 'Het dock antwoordt alleen op deze computer, en het adres bevat een geheime sleutel: laat het niet zien in je stream. ‘Nieuw adres’ vervangt het en verbreekt de open docks. Onder Linux met Wayland heeft OBS geen browserdocks: plak het adres dan in een browservenster. Het is in OBS 32.2 geprobeerd met de gesimuleerde console, nog niet met een echte.' }
				]
			},
			{
				id: 'trouble',
				title: 'Als iets niet antwoordt',
				blocks: [
					{
						table: {
							head: ['Wat je ziet', 'Wat je moet controleren'],
							rows: [
								['De pagina zegt dat OBS niet antwoordt', 'OBS is gesloten, of zijn server staat uit (stap 1), of het adres of de poort is fout. Een andere computer heeft misschien een firewall die de poort doorlaat nodig.'],
								['Een wachtwoord wordt geweigerd', 'Typ het opnieuw bij ‘OBS-wachtwoord’. Leeg laten werkt alleen als de server van OBS geen wachtwoord heeft.'],
								['Een scène bestaat niet', 'De naam moet de naam zijn die OBS toont. Kies hem uit de lijst die de editor van OBS laadt in plaats van hem te typen.'],
								['Het take-pad wordt geweigerd', 'De studiomodus staat uit in OBS.'],
								['Een pad doet niets', 'Het is geen triggerpad, de MIDI-koppelingen staan uit, ‘OBS bedienen’ staat uit of OpenStentor draait niet. Het werkt alleen zolang OpenStentor draait.'],
								['De pads lichten niet op', '‘Pads laten oplichten volgens de scène in de lucht’ staat uit, of je zit in de basismodus.']
							]
						}
					},
					{ p: 'Een probleem wordt één keer gemeld. Het wordt niet opnieuw gemeld tot een verzoek is gelukt of een instelling is veranderd.' }
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'De verzoeken en antwoorden volgen het protocol van OBS 32.1.1.',
							'Nog geen echte console heeft OBS bediend. OBS op een andere computer, OBS als Flatpak en OpenStentor op Windows en macOS zijn ook nog niet geprobeerd.',
							'De scènepads, de take, de fade en de tally moeten nog in een echte show worden gezien.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multitrack op Linux: de console in multitrackmodus zetten',
				blocks: [
					{ p: 'Zet multitrack aan en kies in de USB-instellingen van de console de uitgebreide USB 1-ingang (Outputs, Multitrack, USB, volgens RØDE’s handleiding). De console komt terug op de USB-bus met een andere id. Controleer het:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Je zou `19f7:0094` moeten zien: multitrack aan, pre- of post-fader, met de uitgebreide ingang. In deze modus is de opname gemaakt. Pre-fader en post-fader zijn niet vergeleken. In de drie andere modi (`0037`, `0092`, `0078`) hebben de apparaten misschien andere namen.' },
					{ p: 'RØDE documenteert voor zijn drivers op Windows en macOS een multitrackstream met 16 kanalen: de mix, de vier XLR- of TRS-ingangen, Bluetooth, de pads, daarna USB Main, USB Chat en USB Secondary. Volgens RØDE’s releasenotes volgt de multitrack sinds firmware 1.7.3 de indeling van de mixer. De ingangen hieronder zijn in PipeWire opgenomen met firmware 1.7.7, en hun indeling verschilt van die met 16 kanalen.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multitrack op Linux: de tien ingangen',
				blocks: [
					{ p: 'In het profiel `HiFi` van de kaart toont PipeWire deze stereo-ingangen voor de console. De USB-kanalen worden geteld vanaf 1, ALSA noemt ze AUX0 tot AUX19.' },
					{
						table: {
							head: ['Ingang', 'USB-kanalen', 'Einde van de naam van het knooppunt'],
							rows: [
								['`RODECaster Pro II Main`', '1 en 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 en 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 en 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 en 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 en 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 en 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 en 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 en 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 en 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 en 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Een andere ingang, ‘RODECaster Pro II Microphone’ (`HiFi__Mic__source`), hoort bij de tweede audio-interface van USB 1 en voert de gesprekken, samen met de uitgang ‘RODECaster Pro II Chat’. De volledige naam van een knooppunt begint met `alsa_input.usb-R__DE_RODECaster_Pro_II_` en het serienummer van je console, en de naam die apps tonen is die in de eerste kolom. Om ze op te sommen:' },
					{ code: 'wpctl status' },
					{ p: 'De namen komen uit de configuratie van de kaart. Door om beurten een signaal op elke fader te zetten moet nog worden gecontroleerd of elk paar echt de fader met dezelfde naam voert.' }
				]
			},
			{
				id: 'tracks',
				title: 'Multitrack op Linux: opnemen in OBS (nog niet geprobeerd)',
				blocks: [
					{ note: 'OBS is op Linux nog niet gestart met deze console, noch de gewone versie noch de Flatpak. De stappen hieronder zouden moeten werken, maar niemand heeft ze getest.' },
					{
						ol: [
							'Voeg in OBS voor elke gewenste fader een bron voor audio-opname toe, die zijn ingang uit PipeWire haalt, en kies de ingang bij zijn naam: ‘RODECaster Pro II Fader 1’ enzovoort.',
							'Geef in de audio-instellingen van OBS elke bron een eigen spoor en kies dan om al die sporen op te nemen. De documentatie van OBS legt uit hoe.',
							'Zet OBS op 48 kHz, de samplefrequentie die RØDE’s datasheet voor de console geeft (24 bit).',
							'Neem een paar seconden op, met telkens een signaal op één fader, en controleer dat elk spoor alleen die fader bevat.'
						]
					},
					{ p: 'Sinds 0.7.0 kan het eenvoudiger: zet ‘Elk kanaal aanbieden aan andere programma’s’ aan (pagina Computer, tabblad Virtuele kanalen, onderaan). Elk kanaal verschijnt dan in OBS als een eigen microfoon, genoemd zoals in de applicatie, bijvoorbeeld `RØDECaster: Alice`, en verder verandert er niets. Dit is geschreven, maar nog niet geprobeerd.' },
					{ p: 'RØDE heeft ook een pagina over OBS en multitrack, geschreven voor de Duo en zijn driver op Windows en macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multitrack: wat nog niet is geprobeerd',
				blocks: [
					{
						ul: [
							'OBS zelf, gewoon of als Flatpak, en elk ander opnameprogramma (Ardour, Audacity, Reaper).',
							'De drie andere USB-modi en het verschil tussen pre-fader en post-fader.',
							'Een signaal op elk kanaalpaar, om beurten per fader.',
							'Een andere PipeWire dan 1.6.12, PulseAudio alleen en elke andere distributie.'
						]
					},
					{ p: 'Bij de tests liep de console nooit vast door geluid op te nemen. De programma’s die hem besturen kunnen dat wel: zie [hoe je het voorkomt](guide:linux#freeze). Verschijnen de ingangen hierboven niet, lees dan [de ontbrekende of stille console](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Bronnen',
				blocks: [
					{
						ul: [
							'De namen, het profiel en de kanaalparen: een geanonimiseerde opname van de PipeWire-graaf van een Pro II (`pw-dump`), bewaard bij de testbestanden van het project (`crates/computer/tests/fixtures/dynamic.json`). Hij is gemaakt in de modus `19f7:0094` met PipeWire 1.6.12.',
							'De USB-id’s en de multitrackmodi: de protocolnotities van het project (`docs/protocol/values.md`).',
							'RØDE: de [handleiding voor USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), de [releasenotes van de firmware](https://update.rode.com/notes/rcp2/) en de datasheet van de console.'
						]
					}
				]
			},
		],
		questions: [
			['Kan ik elke fader van een RODECaster Pro 2 op Linux op een eigen spoor opnemen in OBS?', 'Het zou moeten werken, want PipeWire toont elke fader als eigen stereo-ingang en OBS kan ze een voor een nemen. Deze ingangen zijn op een echte console opgenomen, maar OBS is nog niet geprobeerd.'],
			['Heb ik RØDE’s driver voor virtuele apparaten nodig op Linux?', 'Nee, die driver is voor Windows en macOS. Op Linux zijn de ingangen gewone USB-kanalen, die PipeWire zelf vindt.'],
			['Waarom zie ik geen tien ingangen?', 'Controleer dat `lsusb -d 19f7:` `19f7:0094` toont, dus multitrack aan met de uitgebreide ingang, en dat de kaart op haar profiel `HiFi` staat ([de controles](guide:detect)). De andere modi zijn niet opgenomen.'],
			['Welke ingang is de hele mix?', '‘RODECaster Pro II Main’, de uitgang Main van de console, op de USB-kanalen 1 en 2.'],
			['Moet ik iets in OBS installeren?', 'Nee. OBS 28 en nieuwer heeft de WebSocket-server ingebouwd. Je zet hem alleen aan, in Tools, WebSocket Server Settings.'],
			['Kan OBS op een andere computer draaien?', 'Het adres neemt `host:port`, dus het zou moeten werken. Niemand heeft het nog geprobeerd. Gebruik dan een wachtwoord en laat de poort door de firewall.'],
			['Waarom doet een pad niets?', 'Alleen een triggerpad kan OBS bedienen, en OpenStentor moet draaien met ‘OBS bedienen’ aan. [De controles](#trouble) lopen de andere oorzaken langs.'],
			['Kan de app van RØDE dit?', 'Nee. De app van RØDE bedient OBS niet, en er is geen versie voor Linux.']
		]
	},

	phone: {
		slug: 'console-bedienen-met-een-telefoon',
		title: 'De console bedienen met een telefoon of tablet',
		seoTitle: 'De console bedienen met een telefoon of tablet',
		description: 'Faders bewegen, pads indrukken en opnemen vanaf een telefoon of tablet op hetzelfde netwerk, met OpenStentor 0.7.0: aanzetten, koppelen, veiligheid.',
		summary: 'Een pagina voor een telefoon of tablet op je netwerk: faders, dempen, pads en recorder, na het koppelen met een code van 6 cijfers.',
		lead: `Met ${NAME} 0.7.0 kan een telefoon of tablet op hetzelfde netwerk een pagina openen die de faders beweegt, de pads indrukt en de opname van de ${COMPATIBLE} start. Er hoeft niets op de telefoon te worden geïnstalleerd, op Android noch op iOS. Het staat uit totdat je het aanzet. De app van RØDE heeft zo’n pagina niet.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0, op basis van de documentatie en de code van het project. De pagina is nog niet met een echte console geprobeerd.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Aanzetten',
				blocks: [
					{ p: 'Zet in Instellingen, onder ‘Afstandsbediening’, ‘Bediening op afstand met een telefoon of tablet’ aan. De Instellingen tonen dan het adres van de pagina, dat er zo uitziet:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'Het getal na de dubbele punt is de poort, 9173 tenzij je die verandert bij ‘Poort voor bediening op afstand’. Deze pagina wordt aangeboden op alle adressen van de computer, omdat de telefoon een ander apparaat is. De rest van OpenStentor blijft op de computer.' }
				]
			},
			{
				id: 'pair',
				title: '2. De telefoon koppelen',
				blocks: [
					{
						ol: [
							'Open dat adres in de browser van de telefoon.',
							'De pagina vraagt om een code. Typ de code van 6 cijfers die de Instellingen tonen onder ‘Koppelcode’.',
							'De telefoon is gekoppeld. Hij bewaart een sleutel in zijn browser, je typt de code niet opnieuw.'
						]
					},
					{ p: 'Een code werkt één keer, 10 minuten lang. Na 5 foute pogingen werkt hij niet meer en tonen de Instellingen een nieuwe. ‘Nieuwe code’ maakt er op elk moment een.' }
				]
			},
			{
				id: 'page',
				title: 'Wat de pagina biedt',
				blocks: [
					{
						ul: [
							'De recorder: starten, stoppen, een markering en de tijd.',
							'De negen faders: dempen- en meeluistertoetsen voor elk, een schuif bij de virtuele en het niveau van de fysieke, dat wordt getoond en niet kan worden bewogen.',
							'De pads van de bank, in hun kleuren, met de vorige en de volgende bank. Een pad dat alleen speelt zolang je het vasthoudt, speelt zolang je vinger erop ligt.'
						]
					},
					{ p: 'De pagina volgt het lichte of donkere uiterlijk van de telefoon en spreekt de taal van de toepassing. Dezelfde regels gelden als in de toepassing: een toets van de recorder werkt alleen in de juiste toestand.' }
				]
			},
			{
				id: 'safety',
				title: 'Veiligheid, in gewone woorden',
				blocks: [
					{
						ul: [
							'Alleen een apparaat op hetzelfde netwerk kan de pagina bereiken. Ze is niet voor internet bedoeld: open de poort niet op je router.',
							'Een apparaat moet met de code gekoppeld zijn voordat het iets kan doen. Tot 16 apparaten kunnen gekoppeld worden.',
							'Het verkeer loopt over gewoon HTTP. Iedereen op hetzelfde netwerk kan het lezen. Gebruik een netwerk dat je vertrouwt, geen openbare wifi.',
							'De computer bewaart alleen een vingerafdruk van elke sleutel, in een bestand dat alleen jij kunt lezen.',
							'Een gekoppelde telefoon kan alleen doen wat de pagina toont. Hij komt niet bij de rest van de besturingsinterface van OpenStentor.'
						]
					},
					{ p: 'Om de telefoons te vergeten druk je in de Instellingen op ‘Gekoppelde apparaten vergeten’. Dat wist ze en sluit de geopende pagina’s. Om alles te stoppen zet je de schakelaar uit: er luistert niets meer.' }
				]
			},
			{
				id: 'problems',
				title: 'Als de pagina niet opent',
				blocks: [
					{
						ul: [
							'OpenStentor moet draaien, met de schakelaar aan.',
							'De telefoon moet op hetzelfde netwerk zitten. Een gastenwifi houdt zijn apparaten vaak van elkaar gescheiden.',
							'Typ het adres precies zoals de Instellingen het tonen, met `http://` en niet `https://`.',
							'Een firewall op de computer kan de poort blokkeren. Zeggen de Instellingen ‘Aan, luistert niet’, kies dan een andere poort bij ‘Poort voor bediening op afstand’.'
						]
					}
				]
			}
		],
		questions: [
			['Heb ik een app op de telefoon nodig?', 'Nee. De pagina opent in de browser, op Android en op iOS.'],
			['Werkt het buiten mijn huis?', 'Nee. Het is gemaakt voor een telefoon op hetzelfde netwerk als de computer en hoort niet op internet open te staan.'],
			['Kan iemand op mijn wifi de console overnemen?', 'Niet zonder de code, en een code werkt maar één keer. Maar het verkeer is niet versleuteld: iemand op hetzelfde netwerk kan lezen wat de telefoon verstuurt. Gebruik een netwerk dat je vertrouwt.'],
			['Kan de app van RØDE dit?', 'Nee. De app van RØDE heeft geen pagina voor een telefoon of tablet, en er is geen versie voor Linux.']
		]
	},

	radio: {
		slug: 'console-naar-een-internetradio-streamen',
		title: 'De console naar een internetradio streamen',
		seoTitle: 'De console naar een internetradio streamen',
		description: 'Stuur de mix van een RODECaster Pro 2 met OpenStentor 0.7.0 vanaf je computer naar Icecast, SHOUTcast of AzuraCast: één adres, één test, dan in de lucht.',
		summary: 'De mix van de console van de computer naar Icecast, SHOUTcast of AzuraCast: een adres plakken, testen, dan in de lucht.',
		lead: `Met ${NAME} 0.7.0 stuurt de computer de mix van de ${COMPATIBLE} naar een radioserver: Icecast, SHOUTcast of een AzuraCast-station. Het geluid wordt via de USB-kabel gelezen, op de computer gecodeerd en van daaruit verstuurd. Er gaat niets via de cloud van RØDE, er wordt niets naar de console geschreven en er gaat niets weg voordat je op ‘Uitzenden’ drukt. Het staat op de pagina Uitzenden, in het tabblad Radio.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0. Op 18 december 2026 zijn de verzoeken van de applicatie naar een echte Icecast 2.4.4-server gestuurd en is het lezen van AzuraCast-stations vergeleken met de openbare demo. SHOUTcast is nog niet op een echte server geprobeerd en er is nog geen uitzending vanaf een echte console gestreamd.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Wat je nodig hebt',
				blocks: [
					{
						ul: [
							'De console met USB aangesloten, met zijn USB-audio aan. De radio stuurt de hoofdmix van de console of een mix die op de computer is gemaakt, zoals je kiest.',
							'`ffmpeg` met de encoder van het gekozen formaat: `libmp3lame` voor MP3, `libopus` voor Opus, `aac` voor AAC. Op Fedora heeft het pakket `ffmpeg-free` geen MP3-encoder: gebruik de `ffmpeg` van RPM Fusion. Ontbreekt hij, dan zegt de pagina het.',
							'Een bronwachtwoord: dat van de Icecast- of SHOUTcast-server, of dat van een DJ-account in AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. De server opgeven: het adres plakken',
				blocks: [
					{
						ol: [
							'Open Uitzenden en dan het tabblad Radio. Zolang er geen server is opgegeven, staat er ‘Geef eerst hieronder de server van je radio op.’',
							'Kies in de instellingen van de server onder ‘Waar streamt u naartoe?’ AzuraCast, Icecast of SHOUTcast.',
							'Plak het adres dat je radio je gaf bij ‘Plak het adres dat u kreeg’ en druk op ‘Invullen’. De velden vullen zichzelf in: het type, het adres, de poort, het mountpoint, de gebruiker en het wachtwoord. Druk op ‘Opslaan’.'
						]
					},
					{ code: 'icecast://source:wachtwoord@radio.voorbeeld:8000/live\nshoutcast://radio.voorbeeld:8000\nhttps://radio.voorbeeld/public/mijn_station' },
					{ p: 'De derde vorm, het adres van een AzuraCast-station, zet de instellingen op AzuraCast. Het standaardformaat is MP3 met 128 kbit/s in stereo: elke server neemt het aan en elke speler kan het afspelen. Na het opslaan is de server een regel van de lijst ‘Servers’, met zijn toestand en de toetsen ‘Bewerken’ en ‘Verwijderen’.' }
				]
			},
			{
				id: 'air',
				title: '2. Testen, dan in de lucht gaan',
				blocks: [
					{
						ol: [
							'Druk in de instellingen van de server op ‘Verbinding testen’. De applicatie maakt verbinding en verbreekt die meteen weer, zonder iets uit te zenden, en zegt in woorden wat de server antwoordde. Bij SHOUTcast zoekt ze ook uit of de server versie 1 of 2 is.',
							'Druk bovenaan het tabblad op ‘Uitzenden’. De bovenste regel van de pagina zegt nu ‘In de lucht’, met een toets ‘Stop’ die het beëindigt.',
							'Druk om te stoppen op ‘Stop’. OpenStentor afsluiten stopt de stream ook.'
						]
					},
					{ p: 'De toestand staat in woorden: verbinden, live sinds 1:23 met 128 kbit/s, ‘Geweigerd: verkeerd wachtwoord’, ‘Geweigerd: het mountpoint is al in gebruik’ of ‘De server is onbereikbaar. Nieuwe poging over 8 s’. Met meerdere servers brengt ‘Alleen naar … uitzenden’ er maar één in de lucht.' }
				]
			},
			{
				id: 'mix',
				title: '3. Kiezen wat er wordt verzonden',
				blocks: [
					{ p: 'Onder ‘Mix’, ook in de basismodus, stuurt de radio de hoofdmix van de console. Ze kan in plaats daarvan een mix sturen die op de computer is gemaakt, bijvoorbeeld zonder het gesprekskanaal en met de muziek wat zachter: ‘Mix hiervoor maken’ maakt er een met de naam van de radio en stuurt hem erheen, en in het [tabblad Mixes](guide:network#mixes) stel je hem af. Een niveau dat tijdens de uitzending verandert, wordt meteen gevolgd, zonder onderbreking. Alle servers van de lijst krijgen dezelfde mix.' },
					{ p: 'Ook een [virtueel kanaal](guide:virtual) kan de mix van de radio zijn: je microfoons, opgeschoond, zonder de pads.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Met AzuraCast',
				blocks: [
					{
						ol: [
							'Maak in AzuraCast onder je account een API-sleutel. Plak hem bij ‘AzuraCast-API-sleutel’, met het ‘AzuraCast-adres’ van het paneel. Hij wordt bewaard in een bestand dat alleen jij kunt lezen.',
							'Druk op ‘Mijn stations zoeken’, kies een ‘Station’ en dan het mountpoint waarvan je het ‘Formaat’ wilt. De stream neemt zijn formaat en bitrate over.',
							'Open in het station Streamers/DJs en voeg een account toe. Typ zijn naam en wachtwoord bij ‘Naam van het DJ-account’ en ‘DJ-wachtwoord’: AzuraCast laat niemand een DJ-wachtwoord teruglezen. De verbinding gaat naar de DJ-poort van het station.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. In de geavanceerde modus',
				blocks: [
					{
						ul: [
							'Het ‘Audioformaat’: MP3, Opus of AAC, en de ‘Bitrate’. Opus klinkt beter bij een lage bitrate, maar alleen Icecast neemt het aan.',
							'‘Nog een server toevoegen’: meerdere radio’s tegelijk. Voor elk formaat en elke bitrate loopt één codering, gedeeld door alle bestemmingen die haar gebruiken.',
							'‘De naam van het geluid dat speelt tonen’ laat de naam van het soundboardgeluid de plaats van de ‘Naam van de uitzending’ innemen zolang het speelt. De ‘Naam van de uitzending’, ook in de basismodus zichtbaar, wordt als lopend nummer gestuurd naar de servers die het aannemen. Een Opus-stream krijgt geen titel.',
							'‘Uitzenden wanneer de console de opname start’, standaard uit: de stream start met de recorder van de console en stopt ermee.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Als de verbinding wegvalt',
				blocks: [
					{ p: 'Een bestemming die haar server kwijtraakt, probeert het opnieuw na 2, 4, 8 en 16 seconden, daarna elke 30 seconden. Een verkeerd wachtwoord of een geweigerd formaat wordt niet opnieuw geprobeerd: de pagina toont het en jij lost het op. Verdwijnt de console of stopt `ffmpeg`, dan stopt alles en zegt de pagina waarom.' }
				]
			},
			{
				id: 'safety',
				title: 'Wachtwoorden',
				blocks: [
					{
						ul: [
							'De wachtwoorden en de AzuraCast-sleutel staan in bestanden die alleen jij kunt lezen, nooit in een logboek of een foutmelding.',
							'De verbinding met de radioserver wordt door OpenStentor niet versleuteld. Een wachtwoord dat via internet naar een server gaat, reist in leesbare tekst, tenzij je de server via een tunnel bereikt. De TLS-poort van Icecast wordt niet ondersteund.',
							'De AzuraCast-sleutel gaat naar het adres dat je opgaf: gebruik liever een `https://`-adres.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows en macOS',
				blocks: [
					{ p: 'De radio werkt op de drie systemen hetzelfde: de console wordt onder Linux via PipeWire gelezen en onder Windows en macOS via de geluidsapparaten van de console, geschreven en daar nog niet geprobeerd. Draait de console op 44,1 kHz, dan volgt de encoder haar frequentie. Onder macOS wacht de eerste leesbeurt op de toestemming om de microfoon te gebruiken.' }
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'Op 18 december 2026, tegen Icecast 2.4.4: een bron die verbinding maakt, een mountpoint dat al in gebruik is geweigerd, een verkeerd wachtwoord geweigerd, de oudere methode van servers van vóór 2.4 en de verstuurde titel.',
							'De lijst met AzuraCast-stations, vergeleken met die van de openbare demo.',
							'Nog niet geprobeerd: SHOUTcast 1 en 2 op een echte server, een hele uitzending vanaf een echte console en de radio onder Windows en macOS.'
						]
					}
				]
			}
		],
		questions: [
			['Gaat het geluid via de cloud van RØDE?', 'Nee. Het wordt via de USB-kabel gelezen, op de computer gecodeerd en rechtstreeks naar je radioserver gestuurd.'],
			['Waarom ontbreekt MP3 op Fedora?', 'Het pakket `ffmpeg-free` van Fedora heeft geen MP3-encoder. Installeer de `ffmpeg` van RPM Fusion of kies Opus als je server een Icecast is.'],
			['Kan ik naar twee radio’s tegelijk streamen?', 'Ja, met ‘Nog een server toevoegen’, in de geavanceerde modus. Twee servers met hetzelfde formaat en dezelfde bitrate kosten één codering.'],
			['Kan ik de gesprekken buiten de stream houden?', 'Ja. Maak een [mix op de computer](guide:network#mixes) zonder het gesprekskanaal en kies hem dan onder ‘Mix’.']
		]
	},

	network: {
		slug: 'geluid-delen-op-het-lokale-netwerk',
		title: 'Het geluid van de console delen op je netwerk',
		seoTitle: 'Het geluid van de console delen op je netwerk',
		description: 'Luister naar een RODECaster Pro 2 op een telefoon, tv of in VLC op hetzelfde netwerk, of stuur hem via RTSP of NDI naar een regie, met OpenStentor 0.7.0.',
		summary: 'Een luisterlink voor elk apparaat in huis, een mix die voor de gelegenheid is gemaakt en streams met lage vertraging voor een regie: RTP, RTSP, NDI.',
		lead: `Met ${NAME} 0.7.0 deelt de computer het geluid van de ${COMPATIBLE} met de andere apparaten van het netwerk: een telefoon, een televisie, een andere computer, een regie. Alles staat standaard uit, er gaat niets naar internet en er wordt niets naar de console geschreven. Het staat op de pagina Uitzenden, in het tabblad Lokaal netwerk: één regel per manier van luisteren, met zijn schakelaar, wat inschakelen doet en voor wie, de toestand in woorden, het adres en ‘Adres kopiëren’.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0, op basis van de documentatie en de code van het project. Niets op deze pagina is al met een echte console geprobeerd en de NDI-uitgang is nergens geprobeerd.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Luisteren op een telefoon of in VLC',
				blocks: [
					{
						ol: [
							'Open Uitzenden, dan het tabblad Lokaal netwerk, en zet de regel ‘Luisteren in een browser of VLC’ aan.',
							'Druk op die regel op ‘Instellingen’ en kies de ‘Kwaliteit’: Normaal (MP3 met 128 kbit/s), Hoog (MP3 met 320 kbit/s) of Zonder verlies (FLAC).',
							'Druk op ‘Adres kopiëren’ en open het op het andere apparaat.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'Een browser, VLC, mpv, Kodi of een televisie speelt het af, ongeveer een seconde achter. Zonder `/listen` opent het adres een pagina met een speler en de stappen voor VLC en OBS. In OBS: voeg een mediabron toe, vink Lokaal bestand uit en plak het adres. De regel zegt hoeveel mensen meeluisteren: ‘Aan, 3 luisteren mee’.' },
					{ p: 'MP3, Opus, AAC en FLAC hebben `ffmpeg` nodig; ontbreekt het, dan zegt de pagina hoe je het installeert. De eerste keer vraagt Windows of de applicatie erdoor mag: sta alleen privénetwerken toe.' }
				]
			},
			{
				id: 'who',
				title: '2. Kiezen wie er mag luisteren',
				blocks: [
					{
						ul: [
							'Standaard iedereen op je netwerk: ‘Iedereen op uw netwerk’. Een internetadres krijgt nooit antwoord.',
							'‘Privélink’ voegt een willekeurige sleutel aan het adres toe: zonder die sleutel hoor je niets. ‘Een nieuwe privélink maken’ maakt een andere en het oude adres werkt niet meer.',
							'In de geavanceerde modus: ‘Gebruikersnaam en wachtwoord’ en ‘Alleen deze adressen’, een lijst met adressen of reeksen.'
						]
					},
					{ p: 'Een weigering zegt nooit welke controle faalde. De pagina van de telefoonafstandsbediening biedt ‘Mix beluisteren’ alleen aan als het luisteren geen sleutel, geen wachtwoord en geen lijst heeft.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Een mix versturen die op de computer is gemaakt',
				blocks: [
					{ p: 'Wat naar buiten gaat, hoeft niet de mix van de console te zijn. Het tabblad Mixes van de pagina Uitzenden maakt aparte mixes van de multitrackkanalen, om precies te sturen wat nodig is en kanalen weg te laten. Het is niet de pagina Mixes van de console: daar wordt niets geschreven.' },
					{
						ol: [
							'Druk in het tabblad Mixes op ‘Mix toevoegen’ en geef hem een ‘Naam’, bijvoorbeeld ‘Radio’.',
							'De tafel heeft voor elk kanaal van de console een strip, genoemd zoals in de applicatie. De toets van een strip brandt zolang het kanaal in de mix zit; erop drukken haalt het kanaal eruit of zet het terug. Beweeg de fader voor het niveau; een meter volgt elk kanaal en de mix.',
							'Kies in de instellingen van een uitgang de mix onder ‘Mix’. ‘Mix hiervoor maken’ doet beide ineens: het maakt een mix met de naam van de uitgang en stuurt hem erheen.'
						]
					},
					{ p: 'In de geavanceerde modus heeft elke strip ook een panorama, en heeft de mix de effecten van één kanaal (gain, lage, middelste en hoge tonen, hoogdoorlaatfilter, compressor), een ‘Vertraging (ms)’, een mono- of stereo-‘Uitgang’ en een ‘Limiter’ op -1 dBFS, die je het best aan laat. ‘Hier meeluisteren’ speelt de mix af op deze computer (Linux): de microfoons zitten erin, draag dus een koptelefoon. Een niveau dat beweegt, wordt binnen ongeveer tien milliseconden gevolgd, zonder de uitgang te onderbreken. Alleen het wisselen tussen mono en stereo, of het verwijderen van de mix, start opnieuw wat hem verstuurt.' }
				]
			},
			{
				id: 'channels',
				title: '4. In de geavanceerde modus: meerdere kanalen versturen',
				blocks: [
					{ p: '‘Wat er wordt verzonden’ biedt ook ‘Hoofdmix en faders 1 tot 8’ of ‘Een andere lijst met kanalen’, met komma’s geschreven: `main,fader-1,fader-2`. Hoeveel kanalen er doorgaan, hangt van de uitgang af:' },
					{
						table: {
							head: ['Uitgang', 'Kanalen'],
							rows: [
								['Luisteren in MP3 of AAC', 'hoogstens 2'],
								['Luisteren in Opus of FLAC', 'hoogstens 8'],
								['Luisteren in WAV', 'zoveel als de lijst'],
								['Stream met lage vertraging', 'hoogstens 64, 8 geadviseerd voor AES67-ontvangers'],
								['RTSP en NDI', 'zoveel als de lijst']
							]
						}
					},
					{ p: 'De namen van de kanalen staan in de beschrijving van de stream, maar de meeste spelers negeren ze.' }
				]
			},
			{
				id: 'rtp',
				title: '5. Een stream met lage vertraging voor VLC en PipeWire',
				blocks: [
					{ p: 'De regel ‘Lage vertraging voor VLC en Linux’ stuurt het geluid ongecomprimeerd naar een multicastgroep, ongeveer 100 ms achter de console, en kondigt het elke 5 seconden aan. PipeWire vindt het op een andere computer die naar deze aankondigingen luistert.' },
					{ p: 'VLC kan deze stream niet openen via een `rtp://`-adres. Drie manieren, op de regel getoond zolang hij loopt:' },
					{
						ul: [
							'In VLC: Afspeellijst, Lokaal netwerk, Netwerkstreams (SAP).',
							'‘Een bestand voor VLC opslaan’ schrijft `OpenStentor.sdp` naar je map Downloads. In VLC: Media, Bestand openen, kies het.',
							'Staat ook ‘Luisteren in een browser of VLC’ aan, dan is ‘Openen in VLC’ een adres om te plakken bij Netwerkstream openen. Het heeft dezelfde bescherming als de andere HTTP-adressen.'
						]
					},
					{ note: 'Een multicaststream kan niet worden beschermd: het hele netwerk kan hem ontvangen. In de instellingen van de regel stuurt ‘Slechts één computer (privé)’ hem naar één adres en kondigt hem niet aan.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. Een RTSP-stream voor een regie',
				blocks: [
					{ p: 'De regel ‘Voor VLC en OBS’ geeft een adres dat VLC, ffplay en de mediabron van OBS (Lokaal bestand uitgevinkt) kunnen openen. Het geluid is ongecomprimeerd, komt ongeveer 100 ms na de console aan en 8 spelers kunnen tegelijk luisteren, hoogstens 64. In de geavanceerde modus kunnen de poort en het pad worden gewijzigd.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Blokkeert het netwerk UDP, vraag de speler dan om TCP, bijvoorbeeld `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. ‘Alleen deze adressen’ en ‘Gebruikersnaam en wachtwoord’ beschermen ook RTSP, maar het wachtwoord reist daar in leesbare tekst en er is geen privélink voor.' }
				]
			},
			{
				id: 'ndi',
				title: '7. NDI®-geluid voor een regie (nog niet geprobeerd)',
				blocks: [
					{ p: 'De regel ‘Voor videosoftware’ laat de console verschijnen in de NDI-software van het netwerk: OBS met zijn NDI-plug-in, vMix, NDI Studio Monitor. De bron draagt de naam van de computer, gevolgd door de ‘Naam van de NDI-bron’ die je in de geavanceerde modus kiest, bijvoorbeeld ‘STUDIO (OpenStentor)’.' },
					{
						ul: [
							'Het heeft GStreamer, zijn NDI-plug-in (`gst-plugin-ndi` in sommige distributies) en de NDI-runtime nodig, geïnstalleerd van ndi.video. OpenStentor levert de bibliotheek van NDI nooit mee.',
							'Ontbreekt er een onderdeel, dan zegt de pagina welk en blijft de schakelaar uit.',
							'NDI kan niet met een wachtwoord worden beschermd.'
						]
					},
					{ note: 'Deze uitgang is geschreven op basis van de documentatie van de GStreamer-plug-in, zonder NDI-plug-in om hem mee te proberen. NDI® is een geregistreerd handelsmerk van Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows en macOS',
				blocks: [
					{ p: 'Op Linux, en op BSD met PipeWire, werkt alles. Op Windows en macOS wordt de console via zijn geluidsapparaten gelezen, één stream die alle uitgangen delen: geschreven en daar nog niet geprobeerd. De netwerkuitgangen, de mixes die op de computer zijn gemaakt en de intercom hebben de console op 48 kHz nodig en zeggen het als hij op 44,1 kHz draait. Onder macOS wacht de eerste leesbeurt op de toestemming om de microfoon te gebruiken. ‘Hier meeluisteren’ bestaat voorlopig alleen op Linux.' }
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'Niets op deze pagina heeft al met een echte console gedraaid.',
							'Nog te zien met echte spelers: de RTSP-velden in VLC, ffplay en OBS, de aankondiging die VLC leest en het bestand voor VLC, de `ffmpeg`-instellingen van elk formaat en de NDI-uitgang met een echte plug-in.'
						]
					}
				]
			}
		],
		questions: [
			['Heb ik een app op de telefoon nodig?', 'Nee. Het adres opent in de browser, op Android en op iOS.'],
			['Gaat het geluid naar internet?', 'Nee. Alles blijft op het lokale netwerk. Open deze poorten niet op je router.'],
			['Hoeveel vertraging moet ik verwachten?', 'Ongeveer een seconde bij luisteren in een browser, ongeveer 100 ms bij de stream met lage vertraging, RTSP en NDI, en een twintigtal milliseconden bij [de intercom](guide:intercom).'],
			['Kan ik een kanaal uit wat wordt verzonden laten?', 'Ja. Maak een [mix op de computer](#mixes) zonder dat kanaal en kies hem dan onder ‘Mix’.']
		]
	},

	intercom: {
		slug: 'intercom-met-een-regie',
		title: 'Met de regie praten via een intercom',
		seoTitle: 'Met de regie praten via een intercom',
		description: 'Praat met een regie of een andere computer vanaf een RODECaster Pro 2, in beide richtingen, via VBAN met OpenStentor 0.7.0: Voicemeeter of een telefoon-app.',
		summary: 'Het geluid van de console naar een regie en de stem van de regie op een kanaal van de console, een twintigtal milliseconden vertraagd, via VBAN.',
		lead: `Met ${NAME} 0.7.0 praten de ${COMPATIBLE} en een regie in beide richtingen met elkaar op het lokale netwerk, een twintigtal milliseconden vertraagd. De intercom gebruikt VBAN, het protocol van Voicemeeter en zijn telefoon-apps, en werkt ook tussen twee computers met ${NAME}. Hij staat op de pagina Uitzenden, in het tabblad Lokaal netwerk, met twee regels: ‘Praten met iemand in een andere kamer’ en ‘Iemand in een andere kamer horen’.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0. De VBAN-header is op 18 december 2026 vergeleken met de specificatie van VB-Audio, revisie 13. Praten met Voicemeeter en de VBAN-apps is nog niet geprobeerd, en de intercom met een echte console ook niet.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Het geluid naar de regie sturen',
				blocks: [
					{
						ol: [
							'Open Uitzenden, dan het tabblad Lokaal netwerk, en zoek de regel ‘Praten met iemand in een andere kamer’.',
							'Druk op die regel op ‘Instellingen’ en typ het ‘Adres van de andere computer’. Zonder adres wordt niets verstuurd, en een internetadres wordt geweigerd.',
							'Zet de regel aan. Zijn toestand zegt waarheen hij stuurt: ‘Aan, stuurt naar …’.'
						]
					},
					{ p: 'Geef in de geavanceerde modus een ‘Naam van de stream’ van 1 tot 16 tekens: de andere kant moet dezelfde naam verwachten. ‘Wat er wordt verzonden’ is standaard de stereomix. Het kan een lijst met kanalen zijn of een [mix die op de computer is gemaakt](guide:network#mixes), bijvoorbeeld een return voor de regie zonder de muziek.' }
				]
			},
			{
				id: 'receive',
				title: '2. De regie in de console horen',
				blocks: [
					{
						ol: [
							'Druk op de regel ‘Iemand in een andere kamer horen’ op ‘Instellingen’ en kies het ‘Kanaal van de console’: standaard Chat. De stem van de regie heeft dan een eigen fader op de console.',
							'‘Accepteren van deze adressen’: leeg, dan wordt alleen het adres geaccepteerd dat op de andere regel is getypt.',
							'Zet de regel aan. Hij toont het niveau van wat binnenkomt: ‘Aan, niveau … dB’ of ‘Aan, wacht op geluid’.'
						]
					},
					{ p: 'In de geavanceerde modus is ‘Naam van de af te spelen stream’ degene die de regie stuurt, en als het geluid knettert, kun je de ‘Buffer (ms)’ verhogen: standaard 20, van 5 tot 500. Alleen 48 kHz wordt afgespeeld en het afspelen sluit zichzelf na een seconde zonder aankomst. Op Linux verandert het nooit de standaarduitgang of een andere stream.' }
				]
			},
			{
				id: 'other',
				title: '3. Aan de andere kant',
				blocks: [
					{
						ul: [
							'Met Voicemeeter, op Windows: in zijn VBAN-venster een binnenkomende stream met het adres van deze computer en de naam die je stuurt, en een uitgaande stream naar deze computer, onder de naam die je afspeelt, op 48 kHz.',
							'Met een VBAN-telefoon-app: dezelfde twee namen en dezelfde twee adressen.',
							'Met een andere computer met OpenStentor: dezelfde instellingen, met de namen gekruist.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Wat de intercom beschermt',
				blocks: [
					{ p: 'VBAN heeft geen wachtwoord en is niet versleuteld. De lijst met geaccepteerde adressen en de naam van de stream zijn de enige bescherming, en het adres van een zender kan op een lokaal netwerk worden vervalst: houd de intercom op een netwerk dat je vertrouwt.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows en macOS',
				blocks: [
					{ p: 'Op Linux wordt de stem door `pw-cat` in de console afgespeeld. Op Windows en macOS wordt ze afgespeeld in de geluidsuitgang van de console waarvan de naam de naam van het kanaal draagt (Chat, System, Game, Music, Virtual A, Virtual B); past er geen, dan toont de pagina de uitgangen die ze ziet. Beide zijn geschreven, daar niet geprobeerd, en hebben de console op 48 kHz nodig.' }
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'De header van de pakketten, vergeleken met revisie 13 van de VBAN-specificatie: 28 bytes, de samplefrequenties in de volgorde van de specificatie, hoogstens 256 samples en 1436 bytes per pakket, poort 6980.',
							'Nog niet geprobeerd: Voicemeeter, de telefoon-apps en de intercom met een echte console.'
						]
					}
				]
			}
		],
		questions: [
			['Hoeveel vertraging moet ik verwachten?', 'Een twintigtal milliseconden op een lokaal netwerk, plus de buffer die je kiest.'],
			['Heb ik Voicemeeter nodig?', 'Nee. Elke VBAN-software voldoet, een telefoon-app of een andere computer met OpenStentor.'],
			['Kan ik het via internet gebruiken?', 'Nee. Een internetadres wordt geweigerd, en VBAN heeft geen wachtwoord en geen versleuteling.'],
			['Waarom knettert de stem van de regie?', 'Het netwerk kan het niet bijhouden. Verhoog in de geavanceerde modus de ‘Buffer (ms)’, bijvoorbeeld naar 40.']
		]
	},

	guest: {
		slug: 'een-gast-op-afstand-ontvangen',
		title: 'Een gast op afstand ontvangen',
		seoTitle: 'Een gast op afstand ontvangen',
		description: 'Haal een gast op afstand op een RODECaster Pro 2 met een VDO.Ninja-link, of met Discord of Zoom, zonder account, met OpenStentor 0.7.0. Stap voor stap.',
		summary: 'Een link voor de gast, zijn stem op het kanaal Chat en een return waarin hij iedereen hoort behalve zichzelf. Met VDO.Ninja of je eigen bel-app.',
		lead: `Met ${NAME} 0.7.0 komt een gast vanuit zijn browser bij je met een simpele link, zonder account en zonder iets te installeren, en zijn stem komt aan op het kanaal Chat van de console. Het tabblad Gasten van de pagina Uitzenden maakt de link met VDO.Ninja, een gratis open-sourcedienst, of laat je de bel-app van je keuze gebruiken. CallMe en de cloud van RØDE worden niet gebruikt.`,
		credit: `Geschreven door Baptiste Gosselin voor ${NAME} 0.7.0, op basis van de documentatie en de code van het project. De links volgen de documentatie van VDO.Ninja. Het tabblad is nog niet met een echte console geprobeerd.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Hem een link sturen',
				blocks: [
					{
						ol: [
							'Open Uitzenden, dan het tabblad Gasten, en druk op ‘Gast uitnodigen’. Er wordt een ruimte gemaakt met een willekeurige naam van 20 tekens.',
							'Kopieer de ‘Link voor uw gast’ met ‘Kopiëren’ en stuur hem in een bericht. ‘Link gekopieerd’ bevestigt het.',
							'Je eigen link opent in je browser. Sta de microfoon toe.'
						]
					},
					{ p: 'De gast heeft alleen de link nodig: geen account, niets te installeren. Er is geen QR-code.' }
				]
			},
			{
				id: 'console',
				title: '2. Het gesprek naar de console sturen',
				blocks: [
					{
						ol: [
							'Zodra je browser geluid afspeelt, verschijnt hij onder ‘Het gesprek naar de console sturen’. Spelen meerdere browsers geluid, kies dan degene met jouw link.',
							'Druk op ‘Gebruiken voor het gesprek’.',
							'Druk aan het eind op ‘Stop’: wat was vervangen, komt terug.'
						]
					},
					{ p: 'De browser speelt dan op het kanaal Chat en de gast is op de console te horen als elke andere stem. Hij luistert naar USB 1 chat, dat alles bevat behalve de gast: hij hoort iedereen behalve zichzelf. Geen enkele andere applicatie wordt verplaatst.' },
					{ note: 'De console moet in de dynamische multitrackmodus staan, net als voor de rest van de geluidsroutering. Het tabblad Controles van de pagina Computer zegt hoe.' }
				]
			},
			{
				id: 'own',
				title: 'Met je eigen bel-app',
				blocks: [
					{ p: '‘Bellen met je eigen app’ toont de applicaties met geluid: Discord, Zoom, Jitsi of een telefoon die via Bluetooth is verbonden. Kies de jouwe en druk op ‘Gebruiken voor het gesprek’. OpenStentor doet alleen de routering hierboven; het gesprek blijft in de applicatie.' }
				]
			},
			{
				id: 'terminal',
				title: 'Vanuit een terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'De eerste opdracht toont de link van de gast, dan die van jou, en opent die van jou. De tweede toont ze alleen.' }
				]
			},
			{
				id: 'privacy',
				title: 'Wat privé blijft',
				blocks: [
					{
						ul: [
							'De stemmen gaan van browser naar browser. De servers van VDO.Ninja helpen de twee browsers elkaar te vinden en geven het geluid door als er geen direct pad is.',
							'De naam van de ruimte is het enige geheim: wie de link heeft, kan binnenkomen. Geef hem alleen aan je gast en druk op ‘Nieuwe ruimte’ om hem te veranderen.',
							'Noch CallMe, noch de cloud van RØDE, noch enige registratie wordt gebruikt.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Wat is gecontroleerd',
				blocks: [
					{
						ul: [
							'De parameters van de links (`room`, `director`, `showdirector`, `audioonly`, `novideo`) zijn die welke VDO.Ninja documenteert.',
							'Nog niet geprobeerd: het tabblad met een echte console, de routering naar Chat en USB 1 chat en een heel gesprek.'
						]
					}
				]
			}
		],
		questions: [
			['Moet de gast iets installeren?', 'Nee. Een recente browser en de link volstaan.'],
			['Heb ik een VDO.Ninja-account nodig?', 'Nee. VDO.Ninja vraagt geen account, noch van jou noch van de gast.'],
			['Waarom hoort de gast een echo?', 'Zijn browser luistert niet naar USB 1 chat. ‘Gebruiken voor het gesprek’ stelt dat in voor de gekozen applicatie; controleer of het de browser met jouw link is.'],
			['Kan ik in plaats daarvan Discord gebruiken?', 'Ja. Kies Discord onder ‘Bellen met je eigen app’: de stem komt op dezelfde manier op Chat aan.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Handleidingen: de RØDECaster Pro II op je computer' };
