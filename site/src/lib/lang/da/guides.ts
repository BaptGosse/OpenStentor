import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Korte sider, der hver svarer på ét spørgsmål om ${COMPATIBLE} og en computer. De er nyttige, uanset om du installerer ${NAME} eller ej.`,
	home: 'Forside',
	onThisPage: 'På denne side',
	questions: 'Ofte stillede spørgsmål',
	related: 'Læs videre',
	checkedOn: 'Senest kontrolleret: {date}.',
	independence: `${NAME} er et uafhængigt projekt. Det er ikke tilknyttet RØDE Microphones og er hverken godkendt eller understøttet af virksomheden. RØDE og RØDECaster er varemærker, der tilhører deres ejer, og de nævnes her kun for at fortælle, hvad softwaren virker sammen med.`,
	more: 'Alt det andet',
	moreText: 'Installation og automatisering står på hjælpesiderne. Hver funktion og dens status står på listen over funktioner.',
	status: `${NAME} er under udvikling. Programmets funktioner bliver kontrolleret på en rigtig ${COMPATIBLE}: hver side fortæller, hvor langt arbejdet er.`,
	back: 'Alle guides'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Brug ${COMPATIBLE} på Linux`,
		seoTitle: `Brug ${COMPATIBLE} på Linux`,
		description: `Virker RODECaster Pro 2 på Linux? Hvad der kører uden driver, hvilken USB-tilstand der giver hvilke PipeWire-kanaler, og hvordan du undgår, at konsollen fryser.`,
		summary: 'Hvad der virker uden noget program, USB-tilstandene, multitrack i PipeWire, og hvad du gør, når konsollen fryser.',
		lead: `Kort svar: lyden og hukommelseskortet virker, men RØDEs eget program findes ikke til Linux. Konsollen optræder som et almindeligt USB-lydkort, og dens microSD-kort er en almindelig exFAT-disk. RØDECaster App er lavet til Windows og macOS, og RØDE siger, at Linux ikke understøttes officielt. Denne side fortæller, hvad du kan i dag, og hvad du skal være opmærksom på. Den er skrevet ud fra en konsol med firmware 1.7.7 og PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'Overblik',
				blocks: [
					{
						table: {
							head: ['Hvad du vil', 'På Linux'],
							rows: [
								['Afspille lyd til konsollen og optage fra den over USB', 'Virker uden driver'],
								['Optage hver fader på sit eget spor (multitrack)', 'Virker: [se kanalerne](#multitrack), og [optag dem i OBS](guide:obs)'],
								['Fadere, mix, effekter, pads og optagelse til kortet', 'Virker på selve konsollen, med eller uden computer'],
								['Kopiere optagelser over på computeren', 'Virker: [tre måder](guide:recordings)'],
								['Lægge lyde på padsene', 'RØDEs program gør det på Windows og macOS. På Linux: [sådan](guide:pads)'],
								['Sende hvert program til sin egen fader', `Virker gennem PipeWire: [sådan](guide:faders)`],
								['Ændre indstillinger fra computeren', `Der findes intet RØDE-program til Linux. ${NAME} dækker en del af det: [listen](features)`],
								['Undgå, at konsollen fryser', 'Kræver en kerneindstilling: [se nedenfor](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Hvad der virker uden noget program',
				blocks: [
					{
						ul: [
							'**Lyd over USB.** Afspil og optag gennem PipeWire, PulseAudio eller ALSA som med ethvert USB-interface. RØDEs hjælpecenter siger, at deres USB-produkter med stor sandsynlighed genkendes som almindelige USB-lydenheder på Linux, uden RØDEs eget program ([RØDE: Linux-understøttelse](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alt det, der kører på selve konsollen.** Fadere, mute, mix, effekter, SMART pads og optagelse til kortet er ikke afhængige af en computer.',
							'**Kortet.** Tag microSD-kortet ud, og læs det i en kortlæser, eller bed konsollen stille det til rådighed over USB: se [kopier optagelser](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Hvad der mangler',
				blocks: [
					{
						ul: [
							'**RØDECaster App.** Den indstiller konsollen fra en computer (indstillinger, pads, shows, firmware) og findes kun til Windows og macOS. RØDE Central, programmet før den, er også til Windows og macOS.',
							'**Virtuelle enheder.** På Windows og macOS tilføjer RØDEs driver Game, Music, A og B som separate udgange. På Linux skal der ingen driver til, de ekstra udgange er helt almindelige USB-kanaler: [se, hvordan du bruger dem](guide:faders).',
							`**Firmwareopdateringer.** De går gennem RØDEs program. ${NAME} opdaterer ikke firmwaren.`
						]
					},
					{ p: `${NAME} er et gratis open source-program, der fylder en del af hullet ud, med Linux først. [Listen over funktioner](features) fortæller linje for linje, hvad det gør, hvad det kun gør i tests, og hvad det overlader til konsollen.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'USB-tilstandene',
				blocks: [
					{ p: 'Konsollen skifter USB-identitet, når du ændrer dens USB-indstillinger. Leverandør-id er altid `19f7`. Forbind konsollens USB 1-port med computeren, og læs så id’et:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Indstilling på konsollen', 'USB-id', 'På Linux'],
							rows: [
								['Multitrack slået fra, standard USB 1-indgang', '`19f7:0037`', 'Stereomix. Endnu ikke registreret af os.'],
								['Multitrack slået til (pre- eller post-fader), standard USB 1-indgang', '`19f7:0092`', 'Multitrack-optagelse. Endnu ikke registreret af os.'],
								['Multitrack slået fra, udvidet USB 1-indgang', '`19f7:0078`', 'Endnu ikke registreret af os.'],
								['Multitrack slået til, udvidet USB 1-indgang', '`19f7:0094`', 'Registreret på en rigtig konsol: [kanalerne](#multitrack).'],
								['USB 2-port', '`19f7:0026`', 'Et andet, separat lydkort. Det tager ikke imod kommandoer.'],
								['Firmwareopdatering', '`19f7:0030`', 'Konsollen er ved at opdatere: lad den være i fred.']
							]
						}
					},
					{ p: 'Multitrack slås til i konsollens indstillinger under Outputs, Multitrack, USB, ifølge RØDEs guide. Når tilstanden ændres, forlader konsollen USB-bussen og kommer tilbage med et andet id: vent et par sekunder.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack i PipeWire',
				blocks: [
					{ p: 'Med multitrack slået til og den udvidede USB 1-indgang (`19f7:0094`) viser PipeWire disse enheder for konsollen, registreret på en Pro II med firmware 1.7.7:' },
					{
						table: {
							head: ['Retning', 'Navne', 'Antal'],
							rows: [
								['Afspilning (til konsollen)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 stereoudgange'],
								['Optagelse (fra konsollen)', 'Main, Fader 1 til 6, Virtual Fader 1 til 3', '10 stereoindgange'],
								['Opkald', '»Chat« som udgang, »Microphone« som indgang', 'Et separat stereopar']
							]
						}
					},
					{ p: 'Siden firmware 1.7.3 følger de nummererede spor rækkefølgen af faderne på konsollen, og hovedmixet bliver på det første par. Åbn `wpctl status`, `pavucontrol` eller `qpwgraph` for at se dem, og vælg så hver af dem som indgang i OBS, Ardour, Reaper eller Audacity.' },
					{ p: 'Hvis du kun ser en enhed med navnet »Analog stereo« eller »Digital stereo«, kender dit system måske ikke konsollen endnu: opdater det først. Åbn derefter kortets profilliste (fanen Configuration i `pavucontrol`), og prøv profilen Pro Audio, som viser hver kanal som sin egen port. En bruger fortæller, at det virker med denne konsol.' }
				]
			},
			{
				id: 'freeze',
				title: 'Når konsollen fryser, og hvordan du undgår det',
				blocks: [
					{ p: `I vores tests er konsollen aldrig frosset af at afspille lyd eller læse kortet. Det sker på grund af programmer, der taler med konsollens kontrolgrænseflade, og det gør ${NAME} og ethvert andet værktøj, der indstiller konsollen fra computeren. Når sådan et program har åbnet en session, melder konsollen hver ændring (en fader, der flyttes, en mute-knap, der trykkes ned) og venter på, at computeren læser den. Hvis intet længere læser med, fordi programmet blev lukket eller gik ned, venter konsollen i det uendelige: fadere og knapper reagerer ikke, før du genstarter den.` },
					{ p: 'Løsningen er at sørge for, at noget bliver ved med at læse den grænseflade. Linux kan selv gøre det med en kerneparameter, `HID_QUIRK_ALWAYS_POLL`. For en Pro II, med de fire USB-tilstande fra tabellen ovenfor:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora og andre med grubby: `sudo grubby --update-kernel=ALL --args="…"` med parameteren ovenfor.',
							'GRUB andre steder: tilføj den til `GRUB_CMDLINE_LINUX` i `/etc/default/grub`, og kør så `update-grub` eller `grub2-mkconfig`.',
							'systemd-boot: tilføj den til `/etc/kernel/cmdline`, og installer så kernens opstartsposter igen.'
						]
					},
					{ p: 'Genstart computeren: kernen læser kun parameteren, mens den starter. Kernen har i alt plads til fire af den slags poster, for alle enheder tilsammen, og en ekstra `usbhid.quirks` erstatter den første: flet den sammen med din egen, hvis du har en. Kopier ikke en længere liste.' },
					{ note: `En anden løsning er ved at blive testet: en lille tjeneste i baggrunden, som udev starter, når konsollen sluttes til, og som læser alt, hvad konsollen sender, og smider det væk. Den kommer hverken til at kræve genstart eller kerneparameter. Brug parameteren, indtil den udkommer. ${NAME} nægter også at åbne konsollen, når ingen af beskyttelserne er aktive, og hjælpeprogrammet \`openstentor-protect\` viser sin plan, før den ændrer noget.` },
					{ p: 'Hvis konsollen er frosset, så genstart den. Detaljerne står på [hjælpesiden om at beskytte konsollen mod at fryse](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Hvor ${NAME} kommer ind`,
				blocks: [
					{ p: `${NAME} læser konsollen live og indstiller den fra computeren: stemmer, fadere, mix, pads, optagelser og shows. Linux kommer først, og versionerne til Windows og macOS er endnu ikke prøvet med en konsol. Det er software under MPL-2.0, og det koster ingenting. [Download det](downloads), eller læs, [hvad det kan](features).` }
				]
			}
		],
		questions: [
			[`Findes der et officielt RØDE-program til ${COMPATIBLE} på Linux?`, 'Nej. RØDECaster App findes til Windows og macOS, og RØDE siger, at deres software ikke understøttes officielt på Linux. Selve konsollen bliver genkendt som en USB-lydenhed.'],
			['Virker RODECaster Pro 2 med PipeWire?', 'Ja, til lyd. På en konsol med firmware 1.7.7 i multitrack-tilstand med udvidet indgang viser PipeWire seks stereoudgange og ti stereoindgange. De andre tilstande har vi endnu ikke registreret.'],
			['Min RODECaster Pro 2 bliver ikke fundet på Linux. Hvad skal jeg tjekke?', 'Brug et datakabel i USB 1-porten, kør `lsusb -d 19f7:` for at se, om systemet overhovedet ser den, og kig derefter på `wpctl status`. Opdater PipeWire og systemets lydprofiler, og prøv kortets Pro Audio-profil. USB 2-porten er et separat, andet lydkort. Tjekkene, ét for ét, står på siden [konsollen bliver ikke fundet eller har ingen lyd](guide:detect).'],
			['Hvorfor fryser faderne på min konsol?', 'Et program, der talte med konsollens kontrolgrænseflade, holdt op med at læse den, og konsollen venter i det uendelige. Sørg for, at noget bliver ved med at læse den: det gør kerneparameteren på denne side. Er konsollen allerede frosset, så genstart den.'],
			['Kan jeg optage hver fader på sit eget spor på Linux?', 'Ja. Med multitrack slået til er hver fader sin egen indgangsenhed i PipeWire, så OBS, Ardour, Reaper eller Audacity kan optage dem hver for sig. Indgangene står i [OBS-guiden](guide:obs), som også fortæller, hvad vi ikke har prøvet.'],
			['Jeg har lige tilsluttet konsollen. Hvor begynder jeg?', 'Slut den til USB 1-porten, og åbn OpenStentor. Ved allerførste start, når en konsol svarer, åbner opsætningsguiden af sig selv, i seks trin, som du hver især kan springe over: sprog og tema, konsollen og dens firmware, mikrofonerne, hovedtelefonerne, ordningen af faderne og det, der er indstillet. Den åbner igen fra Indstillinger og Om. Der oprettes, slettes eller nulstilles intet på konsollen. Det er skrevet og endnu ikke prøvet på en rigtig konsol.']
		]
	},

	pads: {
		slug: 'rodecaster-lyde-til-pads-fra-computer',
		title: `Læg lyde på padsene i ${COMPATIBLE}`,
		seoTitle: `Læg lyde på padsene i ${COMPATIBLE}`,
		description: `Læg WAV- eller MP3-filer på padsene i en RODECaster Pro 2 fra en computer: hvad konsollen tager imod, og hvordan du gør det på Linux, hvor RØDEs program ikke kører.`,
		summary: 'Hvad padsene tager imod, måderne at fylde dem på, og hvordan du gør det fra Linux.',
		lead: `Padsene i ${COMPATIBLE} afspiller WAV- eller MP3-filer. RØDEs program lægger dem på med træk og slip på Windows og macOS. På Linux skal du gøre det på en anden måde, og sådan en findes. Konsollen kan også optage direkte på en pad, helt uden computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Hvad konsollen tager imod',
				blocks: [
					{
						ul: [
							'Kun WAV- eller MP3-filer. Det står i RØDEs guide, og konsollen fjerner en fil, den ikke kan læse.',
							'Otte pads i en bank og otte banker: 64 lyde, gemt på 4 GB intern hukommelse.',
							'Når du lægger en lyd på en pad, erstatter den den lyd, der lå der.'
						]
					},
					{ p: `Konsollen afspiller stereo-WAV i 48 kHz og 24 bit. ${NAME} konverterer alt andet til det for dig. Sådan gør du det i hånden med ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Måderne at fylde en pad på',
				blocks: [
					{
						ul: [
							'**På konsollen.** Optag en vilkårlig kilde fra mixeren på en pad. Der skal ingen computer til. Se RØDEs [guide til SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Med RØDEs program** på Windows eller macOS: forbind konsollens USB 1-port med computeren, og træk en fil hen på padden.',
							`**Med ${NAME}** på Linux: det samme, fra siden Pads.`
						]
					},
					{ p: 'I teorien kan ethvert filhåndteringsprogram kopiere til konsollen, for i overførselstilstand stiller den padsenes hukommelse til rådighed som en USB-disk. I praksis offentliggør RØDE ikke, hvordan den er opbygget, så vi fraråder at kopiere i hånden.' }
				]
			},
			{
				id: 'linux',
				title: `På Linux med ${NAME}`,
				blocks: [
					{
						ol: [
							'Forbind konsollens USB 1-port med computeren, og åbn programmet.',
							'Åbn siden Pads, og vælg en pad eller en tom plads.',
							'Klik på »Tilføj en lyd«, og vælg din fil.'
						]
					},
					{ p: 'Programmet gør derefter selv følgende. Det sætter konsollen i overførselstilstand, venter på, at dens hukommelse dukker op som et USB-drev (og monterer det med `udisksctl`, hvis dit skrivebordsmiljø ikke gjorde det), kopierer filen til paddens mappe, afmonterer drevet og tager konsollen ud af overførselstilstand.' },
					{ p: 'Det skal bruge `ffmpeg` til konverteringen, `udisks2` til monteringen og `zenity` eller `kdialog` til fildialogen. RPM- og deb-pakkerne installerer dem. Uden et dialogværktøj viser siden i stedet et felt til stien.' },
					{ note: 'Mens konsollen er i overførselstilstand, er dens egen lyd og dens betjening sat på pause: gør det aldrig, mens du er i luften. Konsollen tages altid ud af overførselstilstand bagefter, også efter en fejl, en annullering eller når programmet lukkes. Hvis den alligevel bliver stående i den, så tag USB-kablet ud, og sæt det i igen.' },
					{ p: `Status: funktionen er skrevet, og kontrollen på en rigtig ${COMPATIBLE} er i gang. Se [listen over funktioner](features) og [testresultaterne](tests).` }
				]
			}
		],
		questions: [
			['Hvilke filer kan jeg lægge på padsene?', 'WAV og MP3. Andre formater skal konverteres først; programmet gør det med ffmpeg.'],
			['Hvor mange lyde kan RODECaster Pro 2 rumme?', 'Fireogtres, én pr. pad: otte pads i hver af otte banker. Den interne hukommelse er på 4 GB.'],
			['Kan jeg lægge lyde på padsene uden RØDEs program?', 'Ja. Optag direkte på padden på konsollen, eller brug et program, der håndterer konsollens overførselstilstand, som OpenStentor gør på Linux.'],
			['Hvorfor stopper lyden, mens jeg lægger en lyd på en pad?', 'Konsollen sætter sin lyd og sin betjening på pause i overførselstilstand, og det er sådan, den stiller sin hukommelse til rådighed for computeren. Det hele kommer tilbage, så snart overførslen er slut.'],
			['Kan en pad afspille en lyd, der ligger på computeren?', 'Ja, med OpenStentor: editoren af en udløserpad har “På denne computer”, som afspiller en lyd, trykker en genvej eller kører en kommando, når padden trykkes. OpenStentor skal køre. Det er skrevet og endnu ikke prøvet på en rigtig konsol.'],
			['Hvordan afspiller jeg en lyd, der ikke er på konsollen?', 'I OpenStentor har siden Pads en anden side, “På denne computer”: fliser, der hver afspiller en lyd fra dit bibliotek, så mange du vil. En flise spiller ved et klik, fra en MIDI-udløser-pad på konsollen, en tastaturgenvej eller kommandolinjen, gennem den sædvanlige udgang eller en kanal på konsollen, så lyden når ind i streamen. Der skrives intet til konsollen. Det er skrevet og endnu ikke prøvet på en rigtig konsol.']
		]
	},

	recordings: {
		slug: 'rodecaster-optagelser-til-computer',
		title: `Kopier optagelser fra ${COMPATIBLE}`,
		seoTitle: `Kopier optagelser fra ${COMPATIBLE}`,
		description: 'Kopier optagelser fra en RODECaster Pro 2 til en Linux-computer: kortet i en læser, konsollens USB-overførselstilstand eller OpenStentor med en kontrolleret kopi.',
		summary: 'Kortet i en læser, overførselstilstand over USB og en kopi, der kontrolleres fil for fil.',
		lead: `Optagelserne fra ${COMPATIBLE} ligger på dens microSD-kort (eller på et USB-drev), som WAV-filer i 24 bit og 48 kHz. Du kan læse kortet i en læser, bede konsollen stille det til rådighed over USB eller bruge ${NAME}, som også kontrollerer, at hver kopi er hel.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'Kortet i en læser',
				blocks: [
					{
						ol: [
							'Stop optagelsen, og sluk konsollen, eller skub kortet ud via konsollens menu.',
							'Tag microSD-kortet ud, og sæt det i en kortlæser.',
							'Åbn det i dit filhåndteringsprogram, og kopier filerne. Linux-kerner fra 5.7 læser kortets exFAT-format direkte; ældre kræver pakken `exfatprogs` eller `exfat-fuse`.',
							'Skub kortet ud via filhåndteringsprogrammet, før du tager det ud af læseren.'
						]
					},
					{ p: 'Filerne ligger i en mappe med navnet `RODECaster`, med én undermappe pr. optagelse, navngivet med et nummer og datoen. Sådan beskriver RØDE det i sit hjælpecenter ([overførsel af en podcast til en computer](https://help.rode.com/hc/en-us/articles/10983661939471)). Med multitrack-optagelse slået til rummer hver optagelse også sporene fra sine kanaler.' }
				]
			},
			{
				id: 'transfer',
				title: 'Overførselstilstand, over USB',
				blocks: [
					{ p: 'Forbind konsollens USB 1-port med computeren. Konsollen stiller kun sit kort til rådighed, når den bliver bedt om det: det er »overførselstilstand«, som RØDEs program slår til på Windows og macOS. Kortet dukker så op på computeren som en separat USB-disk med navnet `RodeCaster`, med samme exFAT-format og samme mapper som ovenfor.' },
					{ p: 'Så længe det er tilfældet, opfører konsollen sig, som om kortet var taget ud, og sætter sin lyd på pause, så gør det ikke under et show. Hvis du trækker kablet ud midtvejs, så sæt det i igen, og start forfra.' }
				]
			},
			{
				id: 'app',
				title: `Med ${NAME}`,
				blocks: [
					{
						ol: [
							'Åbn siden Optagelser.',
							'Sæt kryds ved de optagelser, du vil have.',
							'Klik på »Kopiér til denne computer«, og vælg mappen.'
						]
					},
					{
						ul: [
							'Det beder konsollen om overførselstilstand, finder konsollens kort og ingen anden disk, og giver kortet tilbage, når det er færdigt.',
							'Det skriver aldrig til kortet og sletter aldrig noget fra det.',
							'Hver fil kontrolleres på størrelse og med SHA-256, når den er kopieret.',
							'En kopi, der blev afbrudt, fortsætter, hvor den stoppede, og en optagelse, der allerede er kopieret, vises som det.',
							'Det kan også afspille en kopieret optagelse og eksportere spor som FLAC eller MP3 med ffmpeg.'
						]
					},
					{ note: `Status: funktionen er skrevet, og kontrollen på en rigtig ${COMPATIBLE} er i gang. Hvis konsollen bliver stående i overførselstilstand, så tag USB-kablet ud, og sæt det i igen.` }
				]
			}
		],
		questions: [
			['Hvor gemmer RODECaster Pro 2 sine optagelser?', 'På microSD-kortet eller på et USB-C-drev, som WAV-filer i 24 bit og 48 kHz. Konsollen kan optage til begge på samme tid.'],
			['Skal jeg bruge RØDEs program for at kopiere optagelser?', 'Nej. Det kræver ingenting at tage kortet ud og læse det i en kortlæser. Vil du kopiere over USB-kablet, skal et program bede konsollen om overførselstilstand.'],
			['Kan Linux læse konsollens kort?', 'Ja. Kortet er exFAT, som Linux-kerner fra 5.7 læser uden ekstra pakker.'],
			['Er det sikkert at tage kortet ud, mens konsollen er tændt?', 'Skub det først ud via konsollens menu, eller sluk konsollen, som RØDE anbefaler. Tag det aldrig ud under en optagelse.']
		]
	},

	faders: {
		slug: 'rodecaster-et-program-per-fader',
		title: 'Giv hvert program sin egen RØDECaster-fader',
		seoTitle: 'Giv hvert program sin egen RØDECaster-fader',
		description: 'Send en Linux-computers spil, musik og chat til hver sin fader på en RODECaster Pro 2 med PipeWire, og skru ned for én uden at røre de andre.',
		summary: 'Spil, musik og chat på hver sin fader, med PipeWire og uden nogen driver.',
		lead: `Hvis du vil skrue ned for spillet, men ikke for vennerne, kræver det, at hvert program har sin egen kanal. På Windows og macOS sørger RØDEs driver for det. På Linux tilbyder ${COMPATIBLE} allerede kanalerne som almindelige USB-udgange, og PipeWire kan sende hvert program til en af dem.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Indstil konsollen',
				blocks: [
					{ p: `Slå multitrack til, og vælg den udvidede USB 1-indgang i konsollens USB-indstillinger. Konsollen kommer så tilbage på USB-bussen som \`19f7:0094\`. Det er den eneste tilstand, vi har registreret; de andre [står her](guide:linux#usb-modes). Tjek det:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Under afspilning skal der stå seks udgange: RODECaster Pro II System, Chat, Game, Music, Virtual A og Virtual B. På konsollen kommer hver af dem som sin egen kanal i mixeren, så giv hver sin fader der.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Flyt et program i hånden',
				blocks: [
					{ p: 'Start programmet, og afspil noget. Så enten:' },
					{
						ul: [
							'åbn `pavucontrol`, gå til fanen Afspilning, og vælg hvert programs udgang i dets rulleliste, eller',
							'find lydstrømmen og udgangen i en terminal, og flyt så den ene over på den anden:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Det virker på PipeWire gennem dets PulseAudio-lag. Flytningen varer, til programmet genstarter.' },
					{
						ul: [
							'**Opkald.** Brug Chat-parret i begge retninger: RODECaster Pro II Chat som udgang og RODECaster Pro II Microphone som indgang i opkaldsprogrammet. Konsollen fjerner den, der ringer, fra det, vedkommende selv hører. Vi har endnu ikke prøvet et rigtigt opkald på Linux.',
							'**Et program, der har valgt sin egen enhed** (det gør nogle opkaldsprogrammer og spil), kan ikke flyttes udefra: skift enhed i programmets egne indstillinger.',
							'**Lydsløjfer.** Send ikke det, konsollen optager, tilbage i konsollens egne udgange: så kommer du til at høre dig selv.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Med ${NAME}`,
				blocks: [
					{ p: 'Siden Computer viser én kolonne for hver af konsollens udgange, i farverne fra dens fadere, og hvert kørende program som et kort med navn, lydstyrke og mute. Træk et kort over i en anden kolonne, eller brug dets menu. »Altid her« husker valget, så programmet kommer tilbage til den samme fader efter en genstart. Har et program selv låst sin enhed fast, står det på kortet sammen med den indstilling, der skal ændres.' },
					{ note: `Status: siden er skrevet. Det mangler stadig at blive kontrolleret, at en rigtig lydstrøm kan flyttes på en rigtig ${COMPATIBLE}, og intet flytter sig, før du beder om det.` }
				]
			}
		],
		questions: [
			['Kan jeg lægge Discord, et spil og Spotify på hver sin fader på Linux?', 'Ja, med konsollen i sin udvidede multitrack-tilstand: dens udgange Chat, Game og Music er almindelige PipeWire-udgange, og hvert program kan sendes til en af dem.'],
			['Skal jeg bruge RØDEs driver til virtuelle enheder på Linux?', 'Nej. Driveren er til Windows og macOS. På Linux dukker kanalerne op af sig selv.'],
			['Hvorfor vender et program tilbage til hovedudgangen efter en genstart?', 'En flytning i pavucontrol eller med pactl bliver ikke husket. OpenStentors »Altid her« husker den.'],
			['Hvilken udgang bruger jeg til opkald?', 'Chat-parret, som både udgang og indgang i opkaldsprogrammet. Konsollen fjerner den, der ringer, fra vedkommendes eget retursignal.'],
			['Kan jeg give en kanal et navn, jeg selv vælger?', 'På konsollen bærer en kanal navnet på sin kilde. I OpenStentor skriver du et navn på siden Kanaler: det vises overalt, hvor kanalen nævnes, bliver på computeren og skrives aldrig til konsollen.'],
			['Hvordan lægger jeg en mikrofon på en anden fader?', 'I OpenStentor trykker du på “Ordn kanalerne” øverst på siden Kanaler og trækker kilden hen på den fader, du vil have, eller trykker på en og så på, hvor den skal hen. Der skrives intet, mens du ordner. Før noget anvendes, spørger siden, når en kilde ville blive hørt med det samme, og den siger det for en mikrofon, der kunne give tilbagekobling. Det er skrevet og endnu ikke prøvet på en rigtig konsol.']
		]
	},

	detect: {
		slug: 'rodecaster-ikke-fundet-ingen-lyd-linux',
		title: 'Linux: RØDECaster bliver ikke fundet eller har ingen lyd',
		seoTitle: 'Linux: RØDECaster bliver ikke fundet eller har ingen lyd',
		description: 'RODECaster Pro 2 bliver ikke fundet eller har ingen lyd på Linux: hvad du skal tjekke med lsusb og wpctl, hvilken profil og udgang du skal vælge, og hvad vi ikke har prøvet.',
		summary: 'Fem tjek, fra USB-porten til mixerens kanaler, og hvad vi endnu ikke har prøvet.',
		lead: `Denne side handler om to problemer: computeren ser slet ikke konsollen, eller den ser den, og der kommer ingen lyd ind eller ud. Tjekkene går fra kablet til mixeren. De bygger på én konsol, en ${COMPATIBLE} med firmware 1.7.7, og på et øjebliksbillede af dens PipeWire-graf. Hvert tjek fortæller, hvad vi har set, og hvad vi ikke har prøvet.`,
		credit: `Skrevet af Baptiste Gosselin, kontrolleret den 16. december 2026 på en ${COMPATIBLE} med firmware 1.7.7. PipeWire-grafen, der er brugt her, blev registreret med PipeWire 1.6.12. Maskinens distribution og kerne blev ikke noteret, så denne side nævner ingen af dem.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'Tjekkene, i rækkefølge',
				blocks: [
					{
						table: {
							head: ['Tjek', 'Hvordan', 'Hvis det fejler'],
							rows: [
								['Computeren ser konsollen på USB-bussen', '`lsusb -d 19f7:`', '[USB-bussen](#usb)'],
								['Lydsystemet ser kortet', '`wpctl status`', '[Kortet](#card)'],
								['Kortet står på en profil, der viser kanalerne', 'Lydindstillinger eller `pavucontrol`', '[Profilen](#profile)'],
								['Programmets lyd går til konsollen', '`wpctl status`, `pavucontrol`', '[Udgangen](#output)'],
								['Konsollen lader lyden igennem', 'Konsollens skærm', '[Konsollen](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. Ser computeren konsollen?',
				blocks: [
					{ p: 'Forbind konsollens USB 1-port med computeren, vent et par sekunder, og kør så:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Leverandør-id er altid `19f7`. Produkt-id afhænger af konsollens USB-indstillinger. Det er dem, du kan støde på:' },
					{
						table: {
							head: ['USB-id', 'Hvad det er'],
							rows: [
								['`19f7:0037`', 'Multitrack slået fra, standard USB 1-indgang'],
								['`19f7:0092`', 'Multitrack slået til (pre- eller post-fader), standard USB 1-indgang'],
								['`19f7:0078`', 'Multitrack slået fra, udvidet USB 1-indgang'],
								['`19f7:0094`', 'Multitrack slået til (pre- eller post-fader), udvidet USB 1-indgang'],
								['`19f7:0026`', 'USB 2-porten: et andet, separat lydkort, der ikke tager imod kommandoer'],
								['`19f7:0030`', 'Konsollen opdaterer sin firmware: lad den være i fred']
							]
						}
					},
					{ p: 'Når USB-indstillingerne ændres, forlader konsollen bussen og kommer tilbage med et andet id, så vent, før du læser det. Et af de første fire id’er betyder, at computeren ser konsollen: kablet og porten er ikke problemet. `19f7:0026` betyder, at kablet sidder i USB 2-porten. Ifølge RØDE tilbyder kun USB 1 multitrack og dataoverførsel fra kortet, og USB 2 er et andet lydkort med to ind og to ud ([RØDE: USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Hvis `lsusb` ikke viser noget, ser computeren ikke konsollen, uanset hvad lydsystemet gør: se på kablet, porten og computeren. Vi har ikke prøvet defekte kabler eller hubs, så vi siger ikke mere.' }
				]
			},
			{
				id: 'card',
				title: '2. Ser lydsystemet kortet?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'På den konsol, vi registrerede, hedder kortet »RODECaster Pro II«, bruger driveren `snd_usb_audio` og har USB-tilstandens id blandt sine komponenter (`USB19f7:0094`).' },
					{ p: 'Hvis `lsusb` viser konsollen, og `wpctl status` ikke viser kortet, har vi intet øjebliksbillede, der forklarer det, og vi vil ikke gætte. Vi har kun prøvet én opsætning: PipeWire 1.6.12. Vi har ikke prøvet PulseAudio alene, en ældre PipeWire eller en anden distribution. Når du beder om hjælp, så vedlæg outputtet af `lsusb -d 19f7:` og af `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. Står kortet på en profil, der viser kanalerne?',
				blocks: [
					{ p: 'Det kort, vi registrerede, tilbyder tre profiler:' },
					{
						ul: [
							'`off`: kortet findes, men intet afspilles eller optages.',
							'`HiFi`, med navnet »RODECaster Pro II«: PipeWire viser 6 udgange og 11 indgange for konsollen, opkaldt efter dens kanaler. Navnene kommer fra kortets use-case-fil i systemets ALSA-konfiguration.',
							'`pro-audio`, med navnet »Pro Audio«: 2 udgange og 2 indgange. Deres porte har vi ikke registreret.'
						]
					},
					{ p: 'Vælg profilen i skrivebordsmiljøets lydindstillinger eller på fanen Configuration i `pavucontrol`. Fra en terminal gør `pactl set-card-profile` det samme: kortets navn ligner `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, hvor SERIAL er din konsols serienummer. Vi har ikke prøvet det på et kort, der er sat til `off`.' },
					{ p: 'Hvis du kun ser en enhed med navnet »Analog stereo« eller »Digital stereo«, kender dit system måske ikke konsollens profil endnu: opdater først systemet. Det tilfælde har vi ikke selv set.' }
				]
			},
			{
				id: 'output',
				title: '4. Går programmets lyd til konsollen?',
				blocks: [
					{ p: 'I profilen `HiFi` og multitrack-tilstanden med den udvidede indgang (`19f7:0094`) findes disse udgange i PipeWire:' },
					{
						table: {
							head: ['Udgang', 'Hvad RØDE kalder den'],
							rows: [
								['`RODECaster Pro II System`', 'USB 1-kanalen ([RØDE: virtuelle enheder](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): »System«)'],
								['`RODECaster Pro II Chat`', 'USB 1-kanalen Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'De virtuelle enheder Game, Music, A og B, som en kanal kan tage som sin indgang']
							]
						}
					},
					{ p: 'Hvis dit systems standardudgang er computerens lydkort eller et headset, når intet frem til konsollen. Vælg »RODECaster Pro II System« som udgang, i lydindstillingerne eller på fanen Outputenheder i `pavucontrol`, eller fra en terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'hvor ID er det nummer, som `wpctl status` viser foran udgangen. Vi har ikke sendt lyd ind i hver af de seks udgange: navnene ovenfor er registreret, ikke deres virkning.' }
				]
			},
			{
				id: 'console',
				title: '5. Lader konsollen lyden igennem?',
				blocks: [
					{ p: 'Lyd, der forlader computeren, ankommer på en kanal i konsollens mixer. Ifølge RØDE tildeler en Pro II som standard kanal 7 til USB 1, kanal 8 til USB 1 Chat og kanal 9 til USB 2. Tjek på konsollens skærm, at kanalen findes med USB-indgangen, at den ikke er mutet, og at den udgang, du lytter til (hovedtelefoner, monitor), modtager den.' },
					{ p: 'En udgang kan indeholde Main Mix, et Mix-Minus eller et Custom mix. Mix-minus er som standard slået til for USB Chat, USB 2 og CallMe: den kilde, det gælder, er udeladt af det, der sendes tilbage til den. Det er netop meningen ved et opkald, og det er en grund til, at en kanal kan virke tavs.' },
					{ p: 'Denne del afhænger mere af konsollen end af Linux. Den er den samme på enhver computer, og det er den del, RØDEs guides forklarer ([kanaler og udgange](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Et andet problem: konsollen reagerer ikke længere',
				blocks: [
					{ p: 'Hvis konsollen virkede, og dens fadere og knapper så holdt op med at reagere, efter at et program havde talt med den, er den frosset. Det har sin egen årsag og løsning: [når konsollen fryser, og hvordan du undgår det](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Hvor oplysningerne kommer fra',
				blocks: [
					{
						ul: [
							'USB-id’erne: projektets protokolnoter (`docs/protocol/values.md`, »Models and USB ids«).',
							'Navnene, profilerne og kanalerne: et anonymiseret øjebliksbillede af PipeWire-grafen fra en Pro II (`pw-dump`), gemt som testfil i projektet (`crates/computer/tests/fixtures/dynamic.json`).',
							'Konsollens standardindstillinger: RØDEs brugerguides, som projektet læste dem i december 2026 ([kanaler og udgange](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtuelle enheder](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDEs hjælpeartikel om Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), som siger, at genkendelse og drift ikke er garanteret.'
						]
					}
				]
			}
		],
		questions: [
			['Min RODECaster Pro 2 bliver ikke fundet på Linux. Hvor starter jeg?', 'Kør `lsusb -d 19f7:`. Hvis den viser konsollen, ser computeren den, og problemet ligger i lydsystemet eller på konsollen. Hvis den ikke viser noget, så se først på kablet, porten og computeren.'],
			['`lsusb` viser 19f7:0026. Hvorfor virker intet, som det skal?', 'Det er USB 2-porten, et andet, almindeligt lydkort. Brug USB 1-porten til multitrack og til konsollens data.'],
			['Konsollen står på listen, men jeg hører ingenting. Hvad nu?', 'Vælg »RODECaster Pro II System« som dit systems udgang, og tjek så på konsollen, at USB 1-kanalen er tildelt, ikke er mutet og bliver sendt til den udgang, du lytter til.'],
			['Hvilke opsætninger har I prøvet?', 'Kun én: PipeWire 1.6.12 med en konsol på firmware 1.7.7. Vi har ikke prøvet PulseAudio alene, en ældre PipeWire, en anden distribution eller de tre andre USB-tilstande.'],
			['Er det samme problem som en konsol, der fryser?', 'Nej. En konsol, der fryser, holder op med at reagere, efter at et program har talt med den. Her ser computeren ikke konsollen, eller der kommer ingen lyd igennem.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Optag hver fader på sit eget spor i OBS',
		seoTitle: 'Optag hver fader på sit eget spor i OBS',
		description: 'Optag hver fader på en RODECaster Pro 2 på sit eget spor i OBS på Linux med PipeWire: de ti indgange, konsollen viser, og hvad vi ikke har prøvet.',
		summary: 'Konsollens ti stereoindgange i PipeWire, hvilket kanalpar der er hvilket, og OBS-delen, som vi endnu ikke har prøvet.',
		lead: `På Windows og macOS giver RØDEs driver OBS hver fader på ${COMPATIBLE} som sin egen indgang. På Linux skal der ingen driver til: PipeWire viser allerede hver fader som en stereoindgang. Denne side fortæller hvilke, hvad de hedder, og hvilket par USB-kanaler hver af dem bruger, registreret på én konsol. Vi har endnu ikke prøvet dem i OBS, og det står også i OBS-delen.`,
		credit: `Skrevet af Baptiste Gosselin, kontrolleret den 16. december 2026 på en ${COMPATIBLE} med firmware 1.7.7. PipeWire-grafen, der er brugt her, blev registreret med PipeWire 1.6.12. Maskinens distribution og kerne blev ikke noteret, så denne side nævner ingen af dem.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Sæt konsollen i multitrack-tilstand',
				blocks: [
					{ p: 'Slå multitrack til, og vælg den udvidede USB 1-indgang i konsollens USB-indstillinger (Outputs, Multitrack, USB, ifølge RØDEs guide). Konsollen kommer tilbage på USB-bussen med et andet id. Tjek det:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du skal bruge `19f7:0094`: multitrack slået til, pre- eller post-fader, med den udvidede indgang. Det er tilstanden i vores øjebliksbillede. Vi har ikke sammenlignet, hvad pre-fader og post-fader optager. De tre andre tilstande (`0037`, `0092`, `0078`) har vi ikke registreret: deres enheder kan hedde noget andet.' },
					{ p: 'RØDE dokumenterer en multitrack-stream på 16 kanaler til sine drivere på Windows og macOS: mixet, de fire XLR- eller TRS-indgange, Bluetooth, padsene, så USB Main, USB Chat og USB Secondary. Ifølge RØDEs udgivelsesnoter har multitrack fulgt mixerens opbygning siden firmware 1.7.3. Det, PipeWire viser nedenfor, er det, vi registrerede på firmware 1.7.7. Det er ikke opbygningen med 16 kanaler.' }
				]
			},
			{
				id: 'inputs',
				title: '2. De ti indgange',
				blocks: [
					{ p: 'I kortets profil `HiFi` viser PipeWire disse stereoindgange for konsollen. USB-kanalerne tælles fra 1; ALSA kalder dem AUX0 til AUX19.' },
					{
						table: {
							head: ['Indgang', 'USB-kanaler', 'Slutningen af nodens navn'],
							rows: [
								['`RODECaster Pro II Main`', '1 og 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 og 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 og 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 og 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 og 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 og 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 og 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 og 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 og 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 og 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'En anden indgang, »RODECaster Pro II Microphone« (`HiFi__Mic__source`), hører til USB 1’s andet lydinterface og bærer opkaldene sammen med udgangen »RODECaster Pro II Chat«. Nodens fulde navn begynder med `alsa_input.usb-R__DE_RODECaster_Pro_II_` og din konsols serienummer, og det navn, programmerne viser, er det i første kolonne. Sådan får du dem på en liste:' },
					{ code: 'wpctl status' },
					{ p: 'Navnene og parrene er registreret. Vi har ikke kontrolleret, med et signal på én fader ad gangen, om hvert par indeholder kanalen fra faderen med samme navn. Navnene kommer fra kortets konfiguration.' }
				]
			},
			{
				id: 'obs',
				title: '3. I OBS: en plan, endnu ikke prøvet',
				blocks: [
					{ note: 'Vi har ikke prøvet OBS med denne konsol på Linux, hverken som native program eller som Flatpak. Alt ovenfor er registreret, planen nedenfor er ikke testet.' },
					{
						ol: [
							'Tilføj i OBS en kilde af typen Lydinputoptagelse for hver fader, du vil have, lad den hente sin indgang fra PipeWire, og vælg indgangen efter navn: »RODECaster Pro II Fader 1« og så videre.',
							'Giv i OBS’ lydindstillinger hver kilde sit eget spor, og optag alle de spor. OBS’ egen dokumentation forklarer, hvordan du gør.',
							'Sæt OBS til 48 kHz, den samplingshastighed, RØDEs datablad angiver for konsollen (24 bit).',
							'Optag nogle sekunder med et signal på én fader ad gangen, og tjek, at hvert spor kun indeholder den fader.'
						]
					},
					{ p: 'RØDEs egen side om OBS og multitrack er skrevet til Duo med dens driver på Windows og macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Hvad vi ikke har prøvet',
				blocks: [
					{
						ul: [
							'OBS selv, som native program eller Flatpak, og ethvert andet optageprogram (Ardour, Audacity, Reaper).',
							'De tre andre USB-tilstande og forskellen på pre-fader og post-fader.',
							'Et signal på hvert kanalpar, én fader ad gangen.',
							'En anden PipeWire end 1.6.12, PulseAudio alene og enhver anden distribution.'
						]
					},
					{ p: 'I vores tests fryser konsollen ikke af at optage lyd. Det gør den af programmer, der taler med dens kontrolgrænseflade: [se, hvordan du undgår det](guide:linux#freeze). Hvis indgangene ovenfor ikke dukker op, så start med siden [konsollen bliver ikke fundet eller har ingen lyd](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Hvor oplysningerne kommer fra',
				blocks: [
					{
						ul: [
							'Navnene, profilen og kanalparrene: et anonymiseret øjebliksbillede af PipeWire-grafen fra en Pro II (`pw-dump`), gemt som testfil i projektet (`crates/computer/tests/fixtures/dynamic.json`). Det blev lavet i tilstanden `19f7:0094` med PipeWire 1.6.12.',
							'USB-id’erne og multitrack-tilstandene: projektets protokolnoter (`docs/protocol/values.md`).',
							'RØDE: [brugerguiden til USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [udgivelsesnoterne til firmwaren](https://update.rode.com/notes/rcp2/) og konsollens datablad.'
						]
					}
				]
			}
		],
		questions: [
			['Kan jeg optage hver fader på en RODECaster Pro 2 på sit eget spor i OBS på Linux?', 'PipeWire viser hver fader som sin egen stereoindgang, så OBS har det, der skal til for at optage dem hver for sig. Vi har registreret de indgange på en konsol. Vi har endnu ikke prøvet dem i OBS.'],
			['Skal jeg bruge RØDEs driver til virtuelle enheder på Linux?', 'Nej. Driveren er til Windows og macOS. På Linux er indgangene almindelige USB-kanaler, som PipeWire selv viser.'],
			['Hvorfor ser jeg ikke ti indgange?', 'Tjek, at `lsusb -d 19f7:` viser `19f7:0094`, altså multitrack slået til med den udvidede indgang, og at kortet står på sin profil `HiFi`: [tjekkene](guide:detect). De andre tilstande har vi ikke registreret.'],
			['Hvilken indgang er hele mixet?', '»RODECaster Pro II Main«, konsollens Main-udgang, på USB-kanal 1 og 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides: RØDECaster Pro II og din computer' };
