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
		modified: '2026-12-16',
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
							'Ze kan ook een gekopieerde opname afspelen en sporen met ffmpeg exporteren als FLAC of MP3.'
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
		modified: '2026-12-17',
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
					{ p: 'De pagina Computer heeft voor elke uitgang van de console een kolom, in de kleur van zijn fader. Elke geopende app heeft daar een kaart met haar volume en haar mute. Sleep de kaart naar een andere kolom of gebruik haar menu. Met ‘Altijd hier’ komt de app de volgende keer op dezelfde fader terug. Staat een app op haar eigen apparaat, dan staat dat op haar kaart, met de instelling die je moet wijzigen.' },
					{ note: `Een app verplaatsen is nog niet gecontroleerd met een echte ${COMPATIBLE}. OpenStentor verplaatst niets totdat je erom vraagt.` }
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
		title: 'Elke fader op een eigen spoor opnemen in OBS',
		seoTitle: 'Elke fader op een eigen spoor opnemen in OBS',
		description: 'Neem elke fader van een RODECaster Pro 2 op een eigen spoor op in OBS op Linux met PipeWire: de USB-modus die je kiest en de tien ingangen van de console.',
		summary: 'De tien stereo-ingangen van de console in PipeWire en hoe je ze in OBS gebruikt. Het OBS-deel is nog niet geprobeerd.',
		lead: `Op Windows en macOS geeft RØDE’s driver OBS elke fader van de ${COMPATIBLE} als eigen ingang. Op Linux doet PipeWire dat zonder driver: elke fader is een stereo-ingang. De namen en USB-kanalen hier zijn op een echte console opgenomen, maar OBS is er nog niet mee geprobeerd.`,
		credit: `Geschreven door Baptiste Gosselin, gecontroleerd op 16 december 2026 op een ${COMPATIBLE} met firmware 1.7.7. De hier gebruikte PipeWire-graaf is opgenomen met PipeWire 1.6.12. De distributie en de kernel van die machine zijn niet genoteerd.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. De console in multitrackmodus zetten',
				blocks: [
					{ p: 'Zet multitrack aan en kies in de USB-instellingen van de console de uitgebreide USB 1-ingang (Outputs, Multitrack, USB, volgens RØDE’s handleiding). De console komt terug op de USB-bus met een andere id. Controleer het:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Je zou `19f7:0094` moeten zien: multitrack aan, pre- of post-fader, met de uitgebreide ingang. In deze modus is de opname gemaakt. Pre-fader en post-fader zijn niet vergeleken. In de drie andere modi (`0037`, `0092`, `0078`) hebben de apparaten misschien andere namen.' },
					{ p: 'RØDE documenteert voor zijn drivers op Windows en macOS een multitrackstream met 16 kanalen: de mix, de vier XLR- of TRS-ingangen, Bluetooth, de pads, daarna USB Main, USB Chat en USB Secondary. Volgens RØDE’s releasenotes volgt de multitrack sinds firmware 1.7.3 de indeling van de mixer. De ingangen hieronder zijn in PipeWire opgenomen met firmware 1.7.7, en hun indeling verschilt van die met 16 kanalen.' }
				]
			},
			{
				id: 'inputs',
				title: '2. De tien ingangen',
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
				id: 'obs',
				title: '3. In OBS (nog niet geprobeerd)',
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
					{ p: 'RØDE heeft ook een pagina over OBS en multitrack, geschreven voor de Duo en zijn driver op Windows en macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Wat niet is geprobeerd',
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
			}
		],
		questions: [
			['Kan ik elke fader van een RODECaster Pro 2 op Linux op een eigen spoor opnemen in OBS?', 'Het zou moeten werken, want PipeWire toont elke fader als eigen stereo-ingang en OBS kan ze een voor een nemen. Deze ingangen zijn op een echte console opgenomen, maar OBS is nog niet geprobeerd.'],
			['Heb ik RØDE’s driver voor virtuele apparaten nodig op Linux?', 'Nee, die driver is voor Windows en macOS. Op Linux zijn de ingangen gewone USB-kanalen, die PipeWire zelf vindt.'],
			['Waarom zie ik geen tien ingangen?', 'Controleer dat `lsusb -d 19f7:` `19f7:0094` toont, dus multitrack aan met de uitgebreide ingang, en dat de kaart op haar profiel `HiFi` staat ([de controles](guide:detect)). De andere modi zijn niet opgenomen.'],
			['Welke ingang is de hele mix?', '‘RODECaster Pro II Main’, de uitgang Main van de console, op de USB-kanalen 1 en 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Handleidingen: de RØDECaster Pro II op je computer' };
