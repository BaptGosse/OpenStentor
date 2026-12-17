import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Handleidingen',
	guidesIntro: `Korte pagina’s die elk één vraag beantwoorden over de ${COMPATIBLE} op een computer. Ze zijn nuttig, of je ${NAME} nu installeert of niet.`,
	home: 'Startpagina',
	onThisPage: 'Op deze pagina',
	questions: 'Veelgestelde vragen',
	related: 'Lees verder',
	checkedOn: 'Laatst gecontroleerd: {date}.',
	independence: `${NAME} is een onafhankelijk project. Het is niet gelieerd aan RØDE Microphones en wordt door dat bedrijf niet goedgekeurd of ondersteund. RØDE en RØDECaster zijn handelsmerken van hun eigenaar, hier alleen genoemd om te zeggen waarmee de software werkt.`,
	more: 'De rest',
	moreText: 'Installeren en automatiseren staan op de helppagina’s. Elke functie en de status ervan staan in de lijst met functies.',
	status: `${NAME} is in ontwikkeling. De functies worden gecontroleerd op een echte ${COMPATIBLE}: elke pagina zegt hoe ver het ermee staat.`,
	back: 'Alle handleidingen'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-op-linux',
		title: `De ${COMPATIBLE} gebruiken op Linux`,
		seoTitle: `De ${COMPATIBLE} gebruiken op Linux`,
		description: `Werkt de RODECaster Pro 2 op Linux? Wat zonder driver draait, welke USB-modus welke PipeWire-kanalen geeft en hoe je het vastlopen voorkomt.`,
		summary: 'Wat zonder software werkt, de USB-modi, multitrack in PipeWire en het vastlopen met de remedie.',
		lead: `Kort antwoord: geluid en de geheugenkaart werken, maar de app van RØDE bestaat niet voor Linux. De console meldt zich als een gewone USB-geluidskaart en de microSD-kaart is een gewone exFAT-schijf. De RØDECaster App is gemaakt voor Windows en macOS en RØDE zegt Linux niet officieel te ondersteunen. Deze pagina zegt wat je nu kunt doen en waar je op moet letten. De tekst is geschreven met een console op firmware 1.7.7 en PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'In één oogopslag',
				blocks: [
					{
						table: {
							head: ['Wat je wilt', 'Op Linux'],
							rows: [
								['Geluid naar de console sturen en ervan opnemen via USB', 'Werkt zonder driver'],
								['Elke fader op een eigen spoor opnemen (multitrack)', 'Werkt: [bekijk de kanalen](#multitrack) en [neem ze op in OBS](guide:obs)'],
								['Faders, mixes, effecten, pads en opnemen op de kaart', 'Werken op de console zelf, met of zonder computer'],
								['Opnames naar de computer kopiëren', 'Werkt: [drie manieren](guide:recordings)'],
								['Geluiden op de pads zetten', 'De app van RØDE doet het op Windows en macOS. Op Linux: [zo](guide:pads)'],
								['Elke app naar een eigen fader sturen', `Werkt via PipeWire: [zo](guide:faders)`],
								['Instellingen vanaf de computer wijzigen', `Geen RØDE-app voor Linux. ${NAME} dekt een deel: [de lijst](features)`],
								['Voorkomen dat de console vastloopt', 'Vraagt een kernelinstelling: [zie hieronder](#freeze)']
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
							'**Geluid via USB.** Afspelen en opnemen via PipeWire, PulseAudio of ALSA, zoals met elke USB-interface. Het helpcentrum van RØDE zegt dat de USB-producten op Linux zeer waarschijnlijk worden herkend als algemene USB-audioapparaten, zonder software van RØDE zelf ([RØDE: Linux-ondersteuning](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alles wat op de console zelf draait.** Faders, mutes, mixes, effecten, SMART pads en opnemen op de kaart hangen niet van een computer af.',
							'**De kaart.** Haal de microSD-kaart eruit en lees hem in een kaartlezer, of laat de console hem via USB beschikbaar stellen: zie [opnames kopiëren](guide:recordings).'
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
							'**De RØDECaster App.** Daarmee stel je de console in vanaf een computer (instellingen, pads, shows, firmware). De app bestaat alleen voor Windows en macOS. RØDE Central, de app van daarvoor, is ook voor Windows en macOS.',
							'**Virtuele apparaten.** Op Windows en macOS voegt de driver van RØDE Game, Music, A en B toe als aparte uitgangen. Op Linux is geen driver nodig, de extra uitgangen zijn gewone USB-kanalen: [zo gebruik je ze](guide:faders).',
							`**Firmware-updates.** Die lopen via de app van RØDE. ${NAME} werkt de firmware niet bij.`
						]
					},
					{ p: `${NAME} is een gratis opensource-app die een deel van dat gat vult, eerst voor Linux. De [lijst met functies](features) zegt regel voor regel wat de app doet, wat hij alleen in tests doet en wat hij aan de console overlaat.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'De USB-modi',
				blocks: [
					{ p: 'De console verandert van USB-identiteit als je zijn USB-instellingen wijzigt. De vendor-id is altijd `19f7`. Sluit de console aan via zijn USB 1-poort en lees dan de id:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Instelling van de console', 'USB-id', 'Op Linux'],
							rows: [
								['Multitrack uit, standaard USB 1-ingang', '`19f7:0037`', 'Stereomix. Door ons nog niet vastgelegd.'],
								['Multitrack aan (pre- of post-fader), standaard USB 1-ingang', '`19f7:0092`', 'Multitrack-opname. Door ons nog niet vastgelegd.'],
								['Multitrack uit, uitgebreide USB 1-ingang', '`19f7:0078`', 'Door ons nog niet vastgelegd.'],
								['Multitrack aan, uitgebreide USB 1-ingang', '`19f7:0094`', 'Vastgelegd op een echte console: [de kanalen](#multitrack).'],
								['USB 2-poort', '`19f7:0026`', 'Een tweede geluidskaart. Die neemt geen commando’s aan.'],
								['Firmware-update', '`19f7:0030`', 'De console wordt bijgewerkt: laat hem met rust.']
							]
						}
					},
					{ p: 'Volgens de handleiding van RØDE zet je multitrack aan in de instellingen van de console, onder Outputs, Multitrack, USB. Bij een andere modus verlaat de console de USB-bus en komt hij terug met een andere id: wacht een paar seconden.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack in PipeWire',
				blocks: [
					{ p: 'Met multitrack aan en de uitgebreide USB 1-ingang (`19f7:0094`) toont PipeWire deze apparaten voor de console, zoals vastgelegd op een Pro II met firmware 1.7.7:' },
					{
						table: {
							head: ['Richting', 'Namen', 'Aantal'],
							rows: [
								['Afspelen (naar de console)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 stereo-uitgangen'],
								['Opnemen (van de console)', 'Main, Fader 1 tot 6, Virtual Fader 1 tot 3', '10 stereo-ingangen'],
								['Gesprekken', '‘Chat’ als uitgang, ‘Microphone’ als ingang', 'Een apart stereopaar']
							]
						}
					},
					{ p: 'Sinds firmware 1.7.3 volgen de genummerde sporen de volgorde van de faders op de console en blijft de hoofdmix op het eerste paar. Open `wpctl status`, `pavucontrol` of `qpwgraph` om ze te zien en kies ze dan elk als ingang in OBS, Ardour, Reaper of Audacity.' },
					{ p: 'Als je alleen een apparaat ‘Analoog stereo’ of ‘Digitaal stereo’ ziet, kent je systeem de console misschien nog niet: werk het eerst bij. Open daarna de lijst met profielen van de kaart (het tabblad Configuration van `pavucontrol`) en probeer het profiel Pro Audio, dat elk kanaal als eigen poort toont. Eén gebruiker meldt dat het met deze console werkt.' }
				]
			},
			{
				id: 'freeze',
				title: 'Het vastlopen, en hoe je het voorkomt',
				blocks: [
					{ p: `In onze tests liep de console nooit vast door het afspelen van geluid of het lezen van de kaart. Het vastlopen komt van programma’s die met de besturingsinterface van de console praten. Dat doen ${NAME} en elke andere tool die de console vanaf de computer instelt. Zodra zo’n programma een sessie heeft geopend, meldt de console elke wijziging (een fader die beweegt, een mute-knop die wordt ingedrukt) en wacht hij tot de computer dat leest. Als niets meer meeleest, omdat het programma is gesloten of gecrasht, blijft de console eindeloos wachten: faders en knoppen reageren niet meer tot je de console herstart.` },
					{ p: 'De remedie: zorg dat iets die interface blijft lezen. Linux kan dat zelf doen met een kernelparameter, `HID_QUIRK_ALWAYS_POLL`. Voor een Pro II, met de vier USB-modi uit de tabel hierboven:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora en andere systemen met grubby: `sudo grubby --update-kernel=ALL --args="…"` met bovenstaande parameter.',
							'GRUB elders: voeg hem toe aan `GRUB_CMDLINE_LINUX` in `/etc/default/grub` en voer dan `update-grub` of `grub2-mkconfig` uit.',
							'systemd-boot: voeg hem toe aan `/etc/kernel/cmdline` en installeer daarna de kernelitems opnieuw.'
						]
					},
					{ p: 'Start de computer opnieuw op: de kernel leest de parameter alleen tijdens het opstarten. De kernel heeft in totaal plaats voor vier van zulke items, voor alle apparaten samen, en een tweede `usbhid.quirks` vervangt de eerste: voeg hem samen met die van jou als je er al een hebt. Kopieer geen langere lijst.' },
					{ note: `Een tweede remedie wordt getest: een kleine achtergronddienst die udev start zodra de console wordt aangesloten, en die alles leest en weggooit wat de console stuurt. Daarvoor zal geen herstart en geen kernelparameter nodig zijn. Tot die uitkomt, gebruik je de parameter. ${NAME} weigert ook de console te openen zolang geen van beide beveiligingen actief is, en het hulpprogramma \`openstentor-protect\` toont eerst wat het van plan is voordat het iets wijzigt.` },
					{ p: 'Als de console is vastgelopen, herstart hem dan. De details staan op de [helppagina over bescherming tegen vastlopen](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Waar ${NAME} in beeld komt`,
				blocks: [
					{ p: `${NAME} leest de console live uit en stelt hem in vanaf de computer: stemmen, faders, mixes, pads, opnames en shows. Linux komt eerst, de versies voor Windows en macOS zijn nog niet met een console geprobeerd. De software valt onder de MPL-2.0 en kost niets. [Download de app](downloads) of lees [wat hij doet](features).` }
				]
			}
		],
		questions: [
			[`Is er een officiële RØDE-app voor de ${COMPATIBLE} op Linux?`, 'Nee. De RØDECaster App is er voor Windows en macOS en RØDE zegt zijn software niet officieel te ondersteunen op Linux. De console zelf wordt gezien als een USB-audioapparaat.'],
			['Werkt de RODECaster Pro 2 met PipeWire?', 'Ja, voor geluid. Op een console met firmware 1.7.7 in de multitrackmodus met uitgebreide ingang toont PipeWire zes stereo-uitgangen en tien stereo-ingangen. Andere modi hebben wij nog niet vastgelegd.'],
			['Mijn RODECaster Pro 2 wordt niet herkend op Linux. Wat moet ik controleren?', 'Gebruik een datakabel op de USB 1-poort, voer `lsusb -d 19f7:` uit om te zien of het systeem hem wel ziet en kijk dan naar `wpctl status`. Werk PipeWire en de audioprofielen van het systeem bij en probeer het profiel Pro Audio van de kaart. De USB 2-poort is een aparte, tweede geluidskaart. De controles, een voor een, staan in [console niet herkend of geen geluid](guide:detect).'],
			['Waarom lopen de faders van mijn console vast?', 'Een programma dat met de besturingsinterface van de console praatte, is gestopt met lezen en de console blijft eindeloos wachten. Zorg dat iets die interface blijft lezen: de kernelparameter op deze pagina doet dat. Is de console al vastgelopen, herstart hem dan.'],
			['Kan ik op Linux elke fader op een eigen spoor opnemen?', 'Ja. Met multitrack aan is elke fader een eigen ingangsapparaat in PipeWire, dus OBS, Ardour, Reaper of Audacity kunnen ze apart opnemen. De ingangen staan in [de OBS-handleiding](guide:obs), die ook zegt wat we niet hebben geprobeerd.'],
			['Ik heb de console net aangesloten. Waar begin ik?', 'Sluit hem aan op de USB 1-poort en open OpenStentor. Bij de allereerste start, zodra een console antwoordt, gaat de installatiegids vanzelf open, in zes stappen die je elk kunt overslaan: taal en thema, de console en haar firmware, de microfoons, de hoofdtelefoons, de indeling van de faders en wat is ingesteld. Hij gaat opnieuw open vanuit Instellingen en Info. Er wordt niets aangemaakt, gewist of hersteld op de console. Het is geschreven en nog niet op een echte console geprobeerd.']
		]
	},

	pads: {
		slug: 'rodecaster-geluiden-op-pads-zetten',
		title: `Geluiden op de pads van de ${COMPATIBLE} zetten`,
		seoTitle: `Geluiden op de pads van de ${COMPATIBLE} zetten`,
		description: `WAV- of MP3-bestanden vanaf een computer op de pads van een RODECaster Pro 2 zetten: wat de console accepteert en hoe het op Linux kan, waar de app van RØDE niet draait.`,
		summary: 'Wat de pads accepteren, de manieren om ze te vullen en hoe dat vanaf Linux kan.',
		lead: `De pads van de ${COMPATIBLE} spelen WAV- of MP3-bestanden af. De app van RØDE zet ze erop door te slepen, op Windows en macOS. Op Linux heb je een andere manier nodig, en die is er. De console neemt ook rechtstreeks op een pad op, helemaal zonder computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Wat de console accepteert',
				blocks: [
					{
						ul: [
							'Alleen WAV- of MP3-bestanden. Zo staat het in de handleiding van RØDE, en de console verwijdert een bestand dat hij niet kan lezen.',
							'Acht pads per bank en acht banken: 64 geluiden, bewaard in 4 GB interne opslag.',
							'Een nieuw geluid op een pad vervangt het geluid dat er stond.'
						]
					},
					{ p: `De console speelt stereo-WAV van 48 kHz en 24 bits af. ${NAME} zet al het andere daarnaar om. Zo doe je het met de hand met ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'De manieren om een pad te vullen',
				blocks: [
					{
						ul: [
							'**Op de console.** Neem vanuit de mixer een bron naar keuze op een pad op. Een computer is niet nodig. Zie de [handleiding voor de SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads) van RØDE.',
							'**Met de app van RØDE,** op Windows of macOS: sluit de console aan via USB 1 en sleep een bestand naar de pad.',
							`**Met ${NAME},** op Linux: hetzelfde, vanaf de pagina Pads.`
						]
					},
					{ p: 'In theorie kan elke bestandsbeheerder naar de console kopiëren, want die stelt zijn padopslag in overdrachtsmodus beschikbaar als USB-schijf. In de praktijk publiceert RØDE niet hoe die opslag is ingedeeld, dus raden we kopiëren met de hand af.' }
				]
			},
			{
				id: 'linux',
				title: `Op Linux met ${NAME}`,
				blocks: [
					{
						ol: [
							'Sluit de console aan via zijn USB 1-poort en open de app.',
							'Open de pagina Pads en kies een pad of een lege plek.',
							'Klik op ‘Een geluid toevoegen’ en kies je bestand.'
						]
					},
					{ p: 'De app doet dan zelf het volgende. Hij zet de console in overdrachtsmodus, wacht tot de opslag als USB-schijf verschijnt (en koppelt die aan met `udisksctl` als je bureaublad dat niet deed), kopieert het bestand naar de map van de pad, koppelt de schijf af en haalt de console uit de overdrachtsmodus.' },
					{ p: 'De app heeft `ffmpeg` nodig voor de omzetting, `udisks2` voor het aankoppelen en `zenity` of `kdialog` voor het bestandsvenster. De RPM- en deb-pakketten installeren ze. Zonder zo’n programma voor bestandsvensters toont de pagina in plaats daarvan een veld voor het bestandspad.' },
					{ note: 'Zolang de console in overdrachtsmodus staat, staan zijn eigen audio en bediening op pauze: doe dit dus nooit tijdens een uitzending. De console wordt daarna altijd uit de overdrachtsmodus gehaald, ook na een fout, een annulering of als de app wordt gesloten. Blijft hij er toch in staan, trek dan de USB-kabel los en steek hem er weer in.' },
					{ p: `Stand van zaken: de functie is geschreven en de controle op een echte ${COMPATIBLE} loopt. Zie de [lijst met functies](features) en de [testresultaten](tests).` }
				]
			}
		],
		questions: [
			['Welke bestanden kan ik op de pads zetten?', 'WAV en MP3. Andere formaten moeten eerst worden omgezet; de app doet dat met ffmpeg.'],
			['Hoeveel geluiden passen er op de RODECaster Pro 2?', 'Vierenzestig, één per pad: acht pads in elk van de acht banken. De interne opslag is 4 GB.'],
			['Kan ik pads vullen zonder de app van RØDE?', 'Ja. Neem op de console rechtstreeks op de pad op, of gebruik een app die met de overdrachtsmodus van de console overweg kan, zoals OpenStentor dat op Linux doet.'],
			['Waarom stopt het geluid terwijl ik een pad vul?', 'In overdrachtsmodus zet de console zijn audio en bediening op pauze: zo stelt hij zijn opslag beschikbaar aan de computer. Zodra de overdracht eindigt, is alles terug.'],
			['Kan een pad een geluid afspelen dat op de computer staat?', 'Ja, met OpenStentor: de editor van een triggerpad heeft “Op deze computer”, dat bij een druk op het pad een geluid afspeelt, een sneltoets indrukt of een opdracht uitvoert. OpenStentor moet dan draaien. Het is geschreven en nog niet op een echte console geprobeerd.'],
			['Hoe speel ik een geluid af dat niet op de console staat?', 'In OpenStentor heeft de pagina Pads een tweede kant, „Op deze computer”: tegels die elk een geluid uit je bibliotheek afspelen, zoveel je wilt. Een tegel speelt na een klik, een MIDI-triggerpad van de console, een sneltoets of de opdrachtregel, op de gebruikelijke uitgang of op een kanaal van de console, zodat het geluid in de stream komt. Er wordt niets naar de console geschreven. Het is geschreven en nog niet op een echte console geprobeerd.']
		]
	},

	recordings: {
		slug: 'rodecaster-opnames-naar-computer',
		title: `Opnames van de ${COMPATIBLE} kopiëren`,
		seoTitle: `Opnames van de ${COMPATIBLE} kopiëren`,
		description: 'Opnames van een RODECaster Pro 2 naar een Linux-computer kopiëren: de kaart in een lezer, de USB-overdrachtsmodus van de console, of OpenStentor met een gecontroleerde kopie.',
		summary: 'De kaart in een lezer, overdrachtsmodus via USB en een kopie die bestand voor bestand wordt gecontroleerd.',
		lead: `De opnames van de ${COMPATIBLE} staan op zijn microSD-kaart (of op een USB-schijf), als WAV-bestanden van 24 bits en 48 kHz. Je kunt de kaart in een lezer lezen, hem via USB door de console beschikbaar laten stellen, of ${NAME} gebruiken, dat ook controleert of elke kopie compleet is.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'De kaart in een lezer',
				blocks: [
					{
						ol: [
							'Stop de opname en zet de console uit, of werp de kaart uit via het menu van de console.',
							'Haal de microSD-kaart eruit en steek hem in een kaartlezer.',
							'Open hem in je bestandsbeheerder en kopieer de bestanden. Linux-kernels vanaf 5.7 lezen het exFAT-formaat van de kaart zonder extra’s; oudere hebben het pakket `exfatprogs` of `exfat-fuse` nodig.',
							'Werp de kaart uit in de bestandsbeheerder voordat je hem eruit trekt.'
						]
					},
					{ p: 'De bestanden staan in een map met de naam `RODECaster`, met per opname een submap, met een nummer en de datum als naam. Zo beschrijft RØDE het in zijn helpcentrum ([een podcast naar een computer overbrengen](https://help.rode.com/hc/en-us/articles/10983661939471)). Bij multitrack-opnames bevat elke opname ook de sporen van zijn kanalen.' }
				]
			},
			{
				id: 'transfer',
				title: 'Overdrachtsmodus, via USB',
				blocks: [
					{ p: 'Verbind de USB 1-poort van de console met de computer. De console stelt zijn kaart alleen op verzoek beschikbaar: dat is de ‘overdrachtsmodus’, die de app van RØDE op Windows en macOS inschakelt. De kaart verschijnt dan op de computer als aparte USB-schijf met het label `RodeCaster`, met hetzelfde exFAT-formaat en dezelfde mappen als hierboven.' },
					{ p: 'Zolang de kaart zo beschikbaar is, gedraagt de console zich alsof die eruit is en zet hij zijn audio op pauze: doe het dus niet tijdens een show. Als je halverwege de kabel lostrekt, steek hem er weer in en begin opnieuw.' }
				]
			},
			{
				id: 'app',
				title: `Met ${NAME}`,
				blocks: [
					{
						ol: [
							'Open de pagina Opnames.',
							'Vink de opnames aan die je wilt hebben.',
							'Klik op ‘Naar deze computer kopiëren’ en kies de map.'
						]
					},
					{
						ul: [
							'De app vraagt de console om de overdrachtsmodus, zoekt de kaart van de console op en geen enkele andere schijf, en geeft de kaart terug als het kopiëren klaar is.',
							'Hij schrijft nooit naar de kaart en wist er nooit iets van.',
							'Elk bestand wordt na het kopiëren gecontroleerd op grootte en met SHA-256.',
							'Een onderbroken kopie gaat verder waar hij was gestopt, en een opname die al is gekopieerd wordt als zodanig getoond.',
							'De app kan ook een gekopieerde opname afspelen en sporen als FLAC of MP3 exporteren met ffmpeg.'
						]
					},
					{ note: `Stand van zaken: de functie is geschreven en de controle op een echte ${COMPATIBLE} loopt. Blijft de console in overdrachtsmodus staan, trek dan de USB-kabel los en steek hem er weer in.` }
				]
			}
		],
		questions: [
			['Waar bewaart de RODECaster Pro 2 zijn opnames?', 'Op de microSD-kaart, of op een USB-C-schijf, als 24-bits WAV-bestanden van 48 kHz. De console kan op beide tegelijk opnemen.'],
			['Heb ik de app van RØDE nodig om opnames te kopiëren?', 'Nee. Om de kaart eruit te halen en in een lezer te lezen heb je niets nodig. Voor een kopie via de USB-kabel moet een app de console om de overdrachtsmodus vragen.'],
			['Kan Linux de kaart van de console lezen?', 'Ja. De kaart is exFAT, dat Linux-kernels vanaf 5.7 zonder extra pakketten lezen.'],
			['Is het veilig de kaart te verwijderen terwijl de console aanstaat?', 'Werp hem eerst uit via het menu van de console of zet de console uit, zoals RØDE aanraadt. Haal hem er nooit uit tijdens een opname.']
		]
	},

	faders: {
		slug: 'rodecaster-een-fader-per-app',
		title: 'Elke app op een eigen fader van de RØDECaster zetten',
		seoTitle: 'Elke app op een eigen fader van de RØDECaster zetten',
		description: 'Stuur de game, de muziek en de chat van een Linux-computer met PipeWire naar aparte faders van een RODECaster Pro 2 en zet er een zachter zonder de rest aan te raken.',
		summary: 'Game, muziek en chat op aparte faders, met PipeWire en zonder driver.',
		lead: `Om de game zachter te zetten zonder je vrienden zachter te zetten, moet elke app een eigen kanaal hebben. Op Windows en macOS zorgt de driver van RØDE daarvoor. Op Linux biedt de ${COMPATIBLE} de kanalen al aan als gewone USB-uitgangen, en PipeWire kan elke app naar een ervan sturen.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'De console instellen',
				blocks: [
					{ p: `Zet multitrack aan en kies de uitgebreide USB 1-ingang in de USB-instellingen van de console. De console komt dan terug op de USB-bus als \`19f7:0094\`. Dit is de enige modus die we hebben vastgelegd; de andere staan [hier](guide:linux#usb-modes). Controleer het:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Bij het afspelen horen zes uitgangen te staan: RODECaster Pro II System, Chat, Game, Music, Virtual A en Virtual B. Op de console komt elk daarvan als eigen kanaal in de mixer aan, dus geef ze daar elk een fader.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Een app met de hand verplaatsen',
				blocks: [
					{ p: 'Start de app en speel iets af. Doe dan een van deze twee dingen:' },
					{
						ul: [
							'open `pavucontrol`, ga naar het tabblad Afspelen en kies de uitgang van elke app in de keuzelijst, of',
							'zoek in een terminal de stream en de uitgang en verplaats de ene naar de andere:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Dit werkt op PipeWire via zijn PulseAudio-laag. De verplaatsing geldt tot de app opnieuw start.' },
					{
						ul: [
							'**Gesprekken.** Gebruik het paar Chat in beide richtingen: RODECaster Pro II Chat als uitgang en RODECaster Pro II Microphone als ingang van de app waarmee je belt. De console laat de beller weg uit wat hij zelf hoort. We hebben nog geen echt gesprek op Linux geprobeerd.',
							'**Een app die zelf een apparaat heeft gekozen** (sommige bel-apps en games doen dat) kan niet van buitenaf worden verplaatst: wijzig het apparaat in de instellingen van die app zelf.',
							'**Lussen.** Stuur wat de console opneemt niet terug naar de eigen uitgangen van de console: je zou jezelf horen.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Met ${NAME}`,
				blocks: [
					{ p: 'De pagina Computer toont een kolom voor elke uitgang van de console, in de kleuren van zijn faders, en elke draaiende app als een kaart met naam, volume en mute. Sleep een kaart naar een andere kolom, of gebruik het menu. ‘Altijd hier’ onthoudt de keuze, zodat de app na een herstart weer op dezelfde fader terechtkomt. Legt een app zelf zijn apparaat vast, dan staat dat op de kaart, met de instelling die je moet wijzigen.' },
					{ note: `Stand van zaken: de pagina is geschreven. Een echte stream verplaatsen op een echte ${COMPATIBLE} moet nog worden gecontroleerd, en er wordt niets verplaatst totdat jij erom vraagt.` }
				]
			}
		],
		questions: [
			['Kan ik Discord, een game en Spotify op aparte faders zetten op Linux?', 'Ja, met de console in zijn uitgebreide multitrackmodus: zijn uitgangen Chat, Game en Music zijn gewone PipeWire-uitgangen en elke app kan naar een ervan worden gestuurd.'],
			['Heb ik de driver voor virtuele apparaten van RØDE nodig op Linux?', 'Nee. De driver is voor Windows en macOS. Op Linux verschijnen de kanalen vanzelf.'],
			['Waarom gaat een app na een herstart terug naar de hoofduitgang?', 'Een verplaatsing in pavucontrol of met pactl wordt niet bewaard. ‘Altijd hier’ van OpenStentor onthoudt die wel.'],
			['Welke uitgang gebruik ik voor gesprekken?', 'Het paar Chat, als uitgang en als ingang van de app waarmee je belt. De console haalt de beller uit zijn eigen retoursignaal.'],
			['Kan ik een kanaal een eigen naam geven?', 'De console noemt een kanaal naar zijn bron. In OpenStentor typ je op de pagina Kanalen een naam: hij verschijnt overal waar het kanaal wordt genoemd, blijft op de computer en wordt nooit naar de console geschreven.'],
			['Hoe zet ik een microfoon op een andere fader?', 'Druk in OpenStentor bovenaan de pagina Kanalen op „Kanalen indelen” en sleep de bron naar de fader die je wilt, of druk op een bron en dan op de plek waar hij heen moet. Tijdens het indelen wordt niets geschreven. Voordat iets wordt toegepast, vraagt de pagina het als een bron meteen te horen zou zijn, en ze zegt het bij een microfoon die kan terugkoppelen. Het is geschreven en nog niet op een echte console geprobeerd.']
		]
	},

	detect: {
		slug: 'rodecaster-niet-herkend-linux',
		title: `Linux: RØDECaster niet herkend of geen geluid`,
		seoTitle: `Linux: RØDECaster niet herkend of geen geluid`,
		description: 'RODECaster Pro 2 niet herkend of geen geluid op Linux: wat je controleert met lsusb en wpctl, welk profiel en welke uitgang je kiest en wat we niet hebben geprobeerd.',
		summary: 'Vijf controles, van de USB-poort tot de kanalen van de mixer, en wat we nog niet hebben geprobeerd.',
		lead: `Deze pagina gaat over twee problemen: de computer ziet de console helemaal niet, of hij ziet hem en er gaat geen geluid in of uit. De controles lopen van de kabel naar de mixer. Ze berusten op één console, een ${COMPATIBLE} met firmware 1.7.7, en op een momentopname van zijn PipeWire-graph. Elke controle zegt wat we hebben gezien en wat we niet hebben geprobeerd.`,
		credit: `Geschreven door Baptiste Gosselin, gecontroleerd op 16 december 2026 op een ${COMPATIBLE} met firmware 1.7.7. De hier gebruikte PipeWire-graph is vastgelegd met PipeWire 1.6.12. De distributie en de kernel van die machine zijn niet genoteerd, dus deze pagina noemt er geen.`,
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
								['Het geluid van de app gaat naar de console', '`wpctl status`, `pavucontrol`', '[De uitgang](#output)'],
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
					{ p: 'Sluit de console aan via zijn USB 1-poort, wacht een paar seconden en voer dan uit:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'De vendor-id is altijd `19f7`. De product-id hangt af van de USB-instellingen van de console. Dit zijn de id’s die je kunt tegenkomen:' },
					{
						table: {
							head: ['USB-id', 'Wat het is'],
							rows: [
								['`19f7:0037`', 'Multitrack uit, standaard USB 1-ingang'],
								['`19f7:0092`', 'Multitrack aan (pre- of post-fader), standaard USB 1-ingang'],
								['`19f7:0078`', 'Multitrack uit, uitgebreide USB 1-ingang'],
								['`19f7:0094`', 'Multitrack aan (pre- of post-fader), uitgebreide USB 1-ingang'],
								['`19f7:0026`', 'De USB 2-poort: een tweede geluidskaart die geen commando’s aanneemt'],
								['`19f7:0030`', 'De console werkt zijn firmware bij: laat hem met rust']
							]
						}
					},
					{ p: 'Als je de USB-instellingen wijzigt, verlaat de console de bus en komt hij terug met een andere id, dus wacht even voordat je die leest. Elk van de eerste vier id’s betekent dat de computer de console ziet: de kabel en de poort zijn het probleem niet. `19f7:0026` betekent dat de kabel in de USB 2-poort zit. Volgens RØDE biedt alleen USB 1 multitrack en gegevensoverdracht van de kaart, en is USB 2 een tweede geluidskaart met twee ingangen en twee uitgangen ([RØDE: USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Als `lsusb` niets toont, ziet de computer de console niet, wat het geluidssysteem ook doet: kijk naar de kabel, de poort en de computer. Defecte kabels of hubs hebben we niet geprobeerd, dus we zeggen er niet meer over.' }
				]
			},
			{
				id: 'card',
				title: '2. Ziet het geluidssysteem de kaart?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Op de console die we hebben vastgelegd, heet de kaart ‘RODECaster Pro II’, gebruikt hij de driver `snd_usb_audio` en staat de id van de USB-modus in zijn componenten (`USB19f7:0094`).' },
					{ p: 'Als `lsusb` de console toont en `wpctl status` de kaart niet, hebben we geen momentopname die dat verklaart en gaan we niet gokken. We hebben maar één opstelling geprobeerd: PipeWire 1.6.12. PulseAudio alleen, een oudere PipeWire of een andere distributie hebben we niet geprobeerd. Geef bij een hulpvraag de uitvoer van `lsusb -d 19f7:` en van `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. Staat de kaart op een profiel dat de kanalen toont?',
				blocks: [
					{ p: 'De kaart die we hebben vastgelegd, biedt drie profielen:' },
					{
						ul: [
							'`off`: de kaart bestaat en er wordt niets afgespeeld of opgenomen.',
							'`HiFi`, genaamd ‘RODECaster Pro II’: PipeWire toont 6 uitgangen en 11 ingangen voor de console, genoemd naar zijn kanalen. De namen komen uit het use-case-bestand van de kaart in de ALSA-configuratie van het systeem.',
							'`pro-audio`, genaamd ‘Pro Audio’: 2 uitgangen en 2 ingangen. Hun poorten hebben we niet vastgelegd.'
						]
					},
					{ p: 'Kies het profiel in de geluidsinstellingen van je bureaublad, of in het tabblad Configuration van `pavucontrol`. Vanaf een terminal doet `pactl set-card-profile` hetzelfde: de naam van de kaart lijkt op `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, waarbij SERIAL het serienummer van je console is. We hebben dat niet geprobeerd met een kaart die op `off` stond.' },
					{ p: 'Als je alleen een apparaat ‘Analoog stereo’ of ‘Digitaal stereo’ ziet, kent je systeem het profiel van de console misschien nog niet: werk eerst het systeem bij. Dat geval hebben we zelf niet gezien.' }
				]
			},
			{
				id: 'output',
				title: '4. Gaat het geluid van de app naar de console?',
				blocks: [
					{ p: 'In het profiel `HiFi` en de multitrackmodus met de uitgebreide ingang (`19f7:0094`) bestaan deze uitgangen in PipeWire:' },
					{
						table: {
							head: ['Uitgang', 'Hoe RØDE het noemt'],
							rows: [
								['`RODECaster Pro II System`', 'Het USB 1-kanaal ([RØDE: virtuele apparaten](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): ‘System’)'],
								['`RODECaster Pro II Chat`', 'Het USB 1-kanaal Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'De virtuele apparaten Game, Music, A en B, die een kanaal als ingang kan nemen']
							]
						}
					},
					{ p: 'Als de standaarduitgang van je systeem de geluidskaart van de computer of een headset is, komt er niets bij de console aan. Kies ‘RODECaster Pro II System’ als uitgang, in de geluidsinstellingen of in het tabblad Uitvoerapparaten van `pavucontrol`, of vanaf een terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'waarbij ID het nummer is dat `wpctl status` voor de uitgang toont. We hebben niet op elk van de zes uitgangen geluid afgespeeld: de namen hierboven zijn vastgelegd, hun werking niet.' }
				]
			},
			{
				id: 'console',
				title: '5. Laat de console het geluid door?',
				blocks: [
					{ p: 'Geluid dat de computer verlaat, komt aan op een kanaal van de mixer van de console. Volgens RØDE wijst een Pro II standaard kanaal 7 toe aan USB 1, kanaal 8 aan USB 1 Chat en kanaal 9 aan USB 2. Controleer op het scherm van de console dat het kanaal bestaat met de USB-ingang, dat het niet gemute is en dat de uitgang waarnaar je luistert (koptelefoon, monitor) het ontvangt.' },
					{ p: 'Een uitgang kan de Main Mix, een Mix-Minus of een Custom-mix bevatten. Mix-minus staat standaard aan voor USB Chat, USB 2 en CallMe: de bron waar het om gaat, ontbreekt in wat ernaar terug wordt gestuurd. Bij een gesprek is dat precies de bedoeling, en het is een reden waarom een kanaal stil kan lijken.' },
					{ p: 'Dit deel hangt meer van de console af dan van Linux. Het is op elke computer hetzelfde, en het is wat de handleidingen van RØDE uitleggen ([kanalen en uitgangen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Een ander probleem: de console reageert niet meer',
				blocks: [
					{ p: 'Als de console werkte en zijn faders en knoppen daarna niet meer reageerden nadat een programma ermee had gepraat, dan is hij vastgelopen. Dat heeft een eigen oorzaak en remedie: [het vastlopen, en hoe je het voorkomt](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Waar dit vandaan komt',
				blocks: [
					{
						ul: [
							'De USB-id’s: de protocolnotities van het project (`docs/protocol/values.md`, ‘Models and USB ids’).',
							'De namen, de profielen en de kanalen: een geanonimiseerde momentopname van de PipeWire-graph van een Pro II (`pw-dump`), bewaard als testbestand van het project (`crates/computer/tests/fixtures/dynamic.json`).',
							'De standaardwaarden van de console: de gebruikershandleidingen van RØDE, zoals het project ze in december 2026 las ([kanalen en uitgangen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtuele apparaten](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [het helpartikel van RØDE over Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), dat zegt dat herkenning en werking niet gegarandeerd zijn.'
						]
					}
				]
			}
		],
		questions: [
			['Mijn RODECaster Pro 2 wordt niet herkend op Linux. Waar begin ik?', 'Voer `lsusb -d 19f7:` uit. Als het de console toont, ziet de computer hem en zit het probleem in het geluidssysteem of op de console. Toont het niets, kijk dan eerst naar de kabel, de poort en de computer.'],
			['`lsusb` toont 19f7:0026. Waarom werkt niets zoals verwacht?', 'Dat is de USB 2-poort, een tweede gewone geluidskaart. Gebruik de USB 1-poort voor multitrack en voor de gegevens van de console.'],
			['De console staat in de lijst maar ik hoor niets. Wat nu?', 'Kies ‘RODECaster Pro II System’ als uitgang van je systeem en controleer dan op de console dat het USB 1-kanaal is toegewezen, niet gemute is en naar de uitgang gaat waarnaar je luistert.'],
			['Welke opstellingen hebben jullie geprobeerd?', 'Maar één: PipeWire 1.6.12 met een console op firmware 1.7.7. PulseAudio alleen, een oudere PipeWire, een andere distributie en de drie andere USB-modi hebben we niet geprobeerd.'],
			['Is dit hetzelfde probleem als het vastlopen?', 'Nee. Bij vastlopen reageert de console niet meer nadat een programma ermee heeft gepraat. Hier ziet de computer de console niet, of er gaat geen geluid doorheen.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Elke fader op een eigen spoor opnemen in OBS',
		seoTitle: 'Elke fader op een eigen spoor opnemen in OBS',
		description: 'Neem elke fader van een RODECaster Pro 2 op een eigen spoor op in OBS op Linux met PipeWire: de tien ingangen die de console toont en wat we niet hebben geprobeerd.',
		summary: 'De tien stereo-ingangen van de console in PipeWire, welk kanaalpaar bij welke ingang hoort en de OBS-kant, die we nog niet hebben geprobeerd.',
		lead: `Op Windows en macOS geeft de driver van RØDE OBS elke fader van de ${COMPATIBLE} als eigen ingang. Op Linux is geen driver nodig: PipeWire toont elke fader al als stereo-ingang. Deze pagina zegt welke, hoe ze heten en welk paar USB-kanalen elk gebruikt, zoals vastgelegd op één console. Met OBS hebben we dit nog niet geprobeerd, en het OBS-deel zegt dat ook.`,
		credit: `Geschreven door Baptiste Gosselin, gecontroleerd op 16 december 2026 op een ${COMPATIBLE} met firmware 1.7.7. De hier gebruikte PipeWire-graph is vastgelegd met PipeWire 1.6.12. De distributie en de kernel van die machine zijn niet genoteerd, dus deze pagina noemt er geen.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Zet de console in multitrackmodus',
				blocks: [
					{ p: 'Zet multitrack aan en kies de uitgebreide USB 1-ingang in de USB-instellingen van de console (Outputs, Multitrack, USB, volgens de handleiding van RØDE). De console komt terug op de USB-bus met een andere id. Controleer het:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Je hebt `19f7:0094` nodig: multitrack aan, pre- of post-fader, met de uitgebreide ingang. Dat is de modus van onze momentopname. We hebben niet vergeleken wat pre-fader en post-fader opnemen. De drie andere modi (`0037`, `0092`, `0078`) hebben we niet vastgelegd: hun apparaten kunnen anders heten.' },
					{ p: 'RØDE documenteert een multitrackstream met 16 kanalen voor zijn drivers op Windows en macOS: de mix, de vier XLR- of TRS-ingangen, Bluetooth, de pads, daarna USB Main, USB Chat en USB Secondary. Sinds firmware 1.7.3 zeggen de release notes van RØDE dat de multitrack de indeling van de mixer volgt. Wat PipeWire hieronder toont, is wat we op firmware 1.7.7 hebben vastgelegd. Het is niet de indeling met 16 kanalen.' }
				]
			},
			{
				id: 'inputs',
				title: '2. De tien ingangen',
				blocks: [
					{ p: 'In het profiel `HiFi` van de kaart toont PipeWire deze stereo-ingangen voor de console. De USB-kanalen worden vanaf 1 geteld; ALSA noemt ze AUX0 tot AUX19.' },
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
					{ p: 'Een andere ingang, ‘RODECaster Pro II Microphone’ (`HiFi__Mic__source`), hoort bij de tweede audio-interface van USB 1 en is voor de gesprekken, samen met de uitgang ‘RODECaster Pro II Chat’. De volledige naam van een knooppunt begint met `alsa_input.usb-R__DE_RODECaster_Pro_II_` en het serienummer van je console, en de naam die apps tonen is die in de eerste kolom. Zo zet je ze op een rij:' },
					{ code: 'wpctl status' },
					{ p: 'De namen en de paren zijn vastgelegd. We hebben niet gecontroleerd, met om de beurt een signaal op elke fader, of elk paar het kanaal van de fader met dezelfde naam bevat. De namen komen uit de configuratie van de kaart.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS: een plan, nog niet geprobeerd',
				blocks: [
					{ note: 'We hebben OBS op Linux niet met deze console geprobeerd, niet als native build en niet als Flatpak. Alles hierboven is vastgelegd, het plan hieronder is niet getest.' },
					{
						ol: [
							'Voeg in OBS voor elke fader die je wilt een bron Audioinvoer-opname toe die zijn invoer uit PipeWire haalt, en kies de ingang bij zijn naam: ‘RODECaster Pro II Fader 1’, enzovoort.',
							'Geef in de audio-instellingen van OBS elke bron een eigen spoor en neem al die sporen op. De documentatie van OBS legt uit hoe.',
							'Zet OBS op 48 kHz, de samplefrequentie die het gegevensblad van RØDE voor de console geeft (24 bits).',
							'Neem een paar seconden op met telkens een signaal op één fader en controleer of elk spoor alleen die fader bevat.'
						]
					},
					{ p: 'De eigen pagina van RØDE over OBS en multitrack is geschreven voor de Duo met zijn driver op Windows en macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Wat we niet hebben geprobeerd',
				blocks: [
					{
						ul: [
							'OBS zelf, native of in Flatpak, en elk ander opnameprogramma (Ardour, Audacity, Reaper).',
							'De drie andere USB-modi en het verschil tussen pre-fader en post-fader.',
							'Een signaal op elk kanaalpaar, de ene fader na de andere.',
							'Een andere PipeWire dan 1.6.12, PulseAudio alleen en elke andere distributie.'
						]
					},
					{ p: 'In onze tests loopt de console niet vast door het opnemen van geluid. Wel door programma’s die met de besturingsinterface praten: [zo voorkom je het](guide:linux#freeze). Verschijnen de ingangen hierboven niet, begin dan met [console niet herkend of geen geluid](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Waar dit vandaan komt',
				blocks: [
					{
						ul: [
							'De namen, het profiel en de kanaalparen: een geanonimiseerde momentopname van de PipeWire-graph van een Pro II (`pw-dump`), bewaard als testbestand van het project (`crates/computer/tests/fixtures/dynamic.json`). Die is gemaakt in de modus `19f7:0094` met PipeWire 1.6.12.',
							'De USB-id’s en de multitrackmodi: de protocolnotities van het project (`docs/protocol/values.md`).',
							'RØDE: de [gebruikershandleiding voor USB-verbindingen](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), de [release notes van de firmware](https://update.rode.com/notes/rcp2/) en het gegevensblad van de console.'
						]
					}
				]
			}
		],
		questions: [
			['Kan ik elke fader van een RODECaster Pro 2 op een eigen spoor opnemen in OBS op Linux?', 'PipeWire toont elke fader als eigen stereo-ingang, dus OBS heeft wat het nodig heeft om ze een voor een op te nemen. We hebben die ingangen op een console vastgelegd. Met OBS hebben we het nog niet geprobeerd.'],
			['Heb ik de driver voor virtuele apparaten van RØDE nodig op Linux?', 'Nee. De driver is voor Windows en macOS. Op Linux zijn de ingangen gewone USB-kanalen die PipeWire vanzelf toont.'],
			['Waarom zie ik geen tien ingangen?', 'Controleer dat `lsusb -d 19f7:` `19f7:0094` toont, dat is multitrack aan met de uitgebreide ingang, en dat de kaart op zijn profiel `HiFi` staat: [de controles](guide:detect). De andere modi hebben we niet vastgelegd.'],
			['Welke ingang is de hele mix?', '‘RODECaster Pro II Main’, de Main-uitgang van de console, op USB-kanalen 1 en 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Handleidingen: de RØDECaster Pro II op je computer' };
