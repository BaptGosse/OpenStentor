import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Korte svar på de spørgsmål, man får, når man slutter en ${COMPATIBLE} til en computer, mest på Linux. De hjælper også uden ${NAME}.`,
	home: 'Forside',
	onThisPage: 'På denne side',
	questions: 'Ofte stillede spørgsmål',
	related: 'Flere guides',
	checkedOn: 'Senest kontrolleret: {date}.',
	independence: `${NAME} er et uafhængigt projekt. Det er ikke tilknyttet RØDE Microphones og er hverken godkendt eller understøttet af virksomheden. RØDE og RØDECaster er varemærker, der tilhører deres ejer, og de nævnes her kun for at fortælle, hvad softwaren virker sammen med.`,
	more: 'Alt det andet',
	moreText: `Installer ${NAME}, automatiser det eller se, hvad der allerede virker:`,
	status: `${NAME} er under udvikling. Funktionerne bliver kontrolleret én ad gangen på en rigtig ${COMPATIBLE}, og hver side siger, hvad der stadig mangler at blive prøvet.`,
	back: 'Alle guides'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Brug ${COMPATIBLE} på Linux`,
		seoTitle: `Brug ${COMPATIBLE} på Linux`,
		description: 'RODECaster Pro 2 virker på Linux som USB-lydkort, uden driver. USB-tilstandene, multitrack i PipeWire og indstillingen mod frysning.',
		summary: 'Hvad der virker uden at installere noget, USB-tilstandene, multitrack i PipeWire, og hvordan du forhindrer, at konsollen fryser.',
		lead: `Lyd og microSD-kortet virker, uden at du installerer noget: computeren ser et USB-lydkort og en exFAT-disk, begge helt almindelige. RØDECaster App findes derimod kun til Windows og macOS, og RØDE siger, at Linux ikke understøttes officielt. Det, der står her, er optaget på en konsol med firmware 1.7.7 og PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'at-a-glance',
				title: 'Med et blik',
				blocks: [
					{
						table: {
							head: ['Hvad du vil', 'På Linux'],
							rows: [
								['Sende lyd til konsollen over USB og optage fra den', 'Virker uden driver'],
								['Optage hver fader på sit eget spor (multitrack)', 'Virker: [se kanalerne](#multitrack), og [optag dem i OBS](guide:obs)'],
								['Fadere, mix, effekter, pads og optagelse på kortet', 'Virker på konsollen, med eller uden computer'],
								['Kopiere optagelser til computeren', 'Virker: [tre måder](guide:recordings)'],
								['Lægge lyde på padsene', 'RØDEs program gør det på Windows og macOS. På Linux: [sådan gør du](guide:pads)'],
								['Sende hvert program til sin egen fader', `Virker via PipeWire: [sådan gør du](guide:faders)`],
								['Ændre indstillinger fra computeren', `Der findes intet RØDE-program til Linux. ${NAME} dækker en del: [listen](features)`],
								['Forhindre, at konsollen fryser', 'Med vagten i OpenStentor-pakkerne eller en kerneindstilling: [se nedenfor](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Hvad der virker uden software',
				blocks: [
					{
						ul: [
							'**Lyd over USB.** Afspilning og optagelse går via PipeWire, PulseAudio eller ALSA som med ethvert USB-interface. RØDEs hjælpecenter siger, at deres USB-produkter på Linux højst sandsynligt genkendes som almindelige USB-lydenheder, uden RØDEs eget program ([RØDE: Linux-understøttelse](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Alt det, du gør på konsollen.** Fadere, mutes, mix, effekter, SMART pads og optagelse på kortet kræver ikke en computer.',
							'**Kortet.** Tag microSD-kortet ud og læs det i en kortlæser, eller lad konsollen låne det ud over USB: se [kopier optagelser](guide:recordings).'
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
							'**RØDECaster App.** Med den indstiller du konsollen fra en computer (indstillinger, pads, shows, firmware). Den findes kun til Windows og macOS. RØDE Central, programmet før den, findes også kun til Windows og macOS.',
							'**Virtuelle enheder.** På Windows og macOS tilføjer RØDEs driver Game, Music, A og B som egne udgange. På Linux behøver du ingen driver, for de udgange er helt almindelige USB-kanaler: [sådan bruger du dem](guide:faders).',
							`**Firmwareopdateringer.** De går gennem RØDEs program. ${NAME} opdaterer ikke firmwaren.`
						]
					},
					{ p: `${NAME} er et gratis open source-program, hvor du kan klare en del af det på Linux. I [listen over funktioner](features) kan du se, hvad der virker, hvad der kun er prøvet med en simuleret konsol, og hvad der stadig foregår på konsollen.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'USB-tilstandene',
				blocks: [
					{ p: 'Konsollen skifter USB-identitet, når du ændrer dens USB-indstillinger. Leverandør-id’et er altid `19f7`. Sæt konsollen i USB 1-porten, og læs så id’et:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Indstilling på konsollen', 'USB-id', 'På Linux'],
							rows: [
								['Multitrack fra, standardindgang USB 1', '`19f7:0037`', 'Stereomix. Endnu ikke optaget.'],
								['Multitrack til (pre- eller post-fader), standardindgang USB 1', '`19f7:0092`', 'Multitrack-optagelse. Endnu ikke optaget.'],
								['Multitrack fra, udvidet indgang USB 1', '`19f7:0078`', 'Endnu ikke optaget.'],
								['Multitrack til, udvidet indgang USB 1', '`19f7:0094`', 'Optaget på en rigtig konsol: [kanalerne](#multitrack).'],
								['USB 2-port', '`19f7:0026`', 'Et andet lydkort. Det tager ikke imod kommandoer.'],
								['Firmwareopdatering', '`19f7:0030`', 'Konsollen opdaterer sig: lad den være.']
							]
						}
					},
					{ p: 'Ifølge RØDEs vejledning slår du multitrack til i konsollens indstillinger, under Outputs, Multitrack, USB. Når du skifter tilstand, forlader konsollen USB-bussen i nogle sekunder og kommer tilbage med et andet id.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multitrack i PipeWire',
				blocks: [
					{ p: 'Med multitrack til og den udvidede USB 1-indgang (`19f7:0094`) viser PipeWire disse enheder for konsollen, optaget på en Pro II med firmware 1.7.7:' },
					{
						table: {
							head: ['Retning', 'Navne', 'Antal'],
							rows: [
								['Afspilning (til konsollen)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 stereoudgange'],
								['Optagelse (fra konsollen)', 'Main, Fader 1 til 6, Virtual Fader 1 til 3', '10 stereoindgange'],
								['Opkald', '»Chat« at afspille til, »Microphone« at lytte til', 'Et særskilt stereopar']
							]
						}
					},
					{ p: 'Siden firmware 1.7.3 følger de nummererede spor rækkefølgen af faderne på konsollen, og hovedmixet bliver på det første par. Med `wpctl status`, `pavucontrol` eller `qpwgraph` kan du se dem. Vælg så hvert af dem som indgang i OBS, Ardour, Reaper eller Audacity.' },
					{ p: 'Ser du kun en stereoenhed »Analog« eller »Digital«, kender dit system måske ikke konsollen endnu: opdater det først. Åbn derefter kortets profilliste (fanen Konfiguration i `pavucontrol`), og prøv profilen Pro Audio, som viser hver kanal som en egen port. En bruger skriver, at det virker med denne konsol.' }
				]
			},
			{
				id: 'freeze',
				title: 'Forhindr, at konsollen fryser',
				blocks: [
					{ p: `Under testene frøs konsollen aldrig af at afspille lyd eller læse kortet. Problemet kommer fra de programmer, der styrer den fra computeren, ${NAME} medregnet. Når sådan et program har åbnet en session, melder konsollen hver ændring til det, for eksempel en flyttet fader, og venter på, at computeren læser den. Lukker programmet eller går det ned, er der ingen, der læser mere, og konsollen venter i det uendelige. Faderne og knapperne svarer ikke længere, og du må genstarte den.` },
					{ p: 'For at undgå det skal noget blive ved med at læse. Linux-kernen kan gøre det med en parameter, `HID_QUIRK_ALWAYS_POLL`. Her er linjen til en Pro II, med de fire USB-tilstande fra tabellen ovenfor:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora og andre med grubby: `sudo grubby --update-kernel=ALL --args="…"` med parameteren ovenfor.',
							'GRUB andre steder: føj den til `GRUB_CMDLINE_LINUX` i `/etc/default/grub`, og kør så `update-grub` eller `grub2-mkconfig`.',
							'systemd-boot: føj den til `/etc/kernel/cmdline`, og installer derefter kerneindgangene igen.'
						]
					},
					{ p: 'Genstart så computeren, for kernen læser først denne parameter, når den starter. Den tager imod fire sådanne poster i alt, for alle enheder samlet, så kopier ikke en længere liste. Har du allerede en `usbhid.quirks`, så slå de to sammen, ellers erstatter den anden den første.' },
					{ note: `Pakkerne til rpm, deb og Arch fra ${NAME} installerer en lille tjeneste, vagten, som klarer det uden kerneparameter og uden genstart. Den starter, når du slutter konsollen til, læser alt, hvad konsollen sender, og smider det væk. Den er stadig under afprøvning. Er hverken vagten eller parameteren aktiv, nægter ${NAME} at åbne konsollen, og dens hjælpeprogram \`openstentor-protect\` kan sætte parameteren, efter at det har vist dig, hvad det ændrer.` },
					{ p: 'Er konsollen allerede frosset, så genstart den. Der er flere detaljer på [hjælpesiden om beskyttelse mod frysning](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Hvad ${NAME} gør`,
				blocks: [
					{ p: `${NAME} viser konsollen live og lader dig styre den fra computeren: stemmebehandling, fadere, mix, pads, optagelser og shows. Det er gratis, under MPL 2.0-licensen, og lavet til Linux først. Versionerne til Windows og macOS er endnu ikke prøvet med en konsol. Du kan [downloade det](downloads) eller læse [listen over dets funktioner](features).` }
				]
			}
		],
		questions: [
			[`Findes der et officielt RØDE-program til ${COMPATIBLE} på Linux?`, 'Nej. RØDECaster App findes til Windows og macOS, og RØDE siger, at deres software ikke understøttes officielt på Linux. Selve konsollen genkendes som en USB-lydenhed.'],
			['Virker RODECaster Pro 2 med PipeWire?', 'Til lyd, ja. På en konsol med firmware 1.7.7 i multitrack-tilstand med udvidet indgang viser PipeWire seks stereoudgange og ti stereoindgange. De andre tilstande er ikke optaget endnu.'],
			['Min RODECaster Pro 2 dukker ikke op på Linux. Hvad skal jeg tjekke?', 'Slut et datakabel til USB 1-porten, og kør `lsusb -d 19f7:` for at se, om systemet kan se den. Kig derefter på `wpctl status`, opdater PipeWire og lydprofilerne, og prøv kortets profil Pro Audio. USB 2-porten er et eget, andet lydkort. Guiden om [konsollen, der mangler eller er tavs](guide:detect), gennemgår hvert trin.'],
			['Hvorfor fryser faderne på min konsol?', 'Et program styrede konsollen og holdt så op med at læse, hvad den sender, og konsollen venter stadig. Genstart den, så virker den igen. Vagten i OpenStentor-pakkerne eller kerneparameteren på denne side forhindrer, at det sker igen.'],
			['Kan jeg optage hver fader på sit eget spor på Linux?', 'Ja. Med multitrack til er hver fader sin egen indgang i PipeWire, og OBS, Ardour, Reaper eller Audacity skulle kunne optage dem hver for sig. [OBS-guiden](guide:obs) opregner indgangene og siger, hvad der endnu ikke er prøvet.'],
			['Jeg har lige tilsluttet konsollen. Hvor begynder jeg?', 'Slut den til USB 1-porten, og åbn OpenStentor. Første gang, når en konsol svarer, åbner opsætningsguiden af sig selv. Den har seks trin, og du kan springe hvert af dem over: sprog og tema, konsollen og dens firmware, mikrofonerne, hovedtelefonerne, ordningen af faderne og det, der er indstillet. Du kan åbne den igen fra Indstillinger og Om. Der oprettes, slettes eller nulstilles intet på konsollen. Det er endnu ikke prøvet på en rigtig konsol.']
		]
	},

	pads: {
		slug: 'rodecaster-lyde-til-pads-fra-computer',
		title: `Læg lyde på padsene i ${COMPATIBLE}`,
		seoTitle: `Læg lyde på padsene i ${COMPATIBLE}`,
		description: 'Læg WAV- eller MP3-filer fra en computer på padsene i en RODECaster Pro 2: hvad konsollen tager imod, og hvordan det går på Linux.',
		summary: 'De filer, padsene tager imod, og måderne at lægge dem på, også fra Linux.',
		lead: `Padsene i ${COMPATIBLE} afspiller WAV- eller MP3-filer. På Windows og macOS lægger du dem på ved at trække dem ind i RØDEs program. På Linux kan ${NAME} gøre det. Du kan også optage en lyd ind på en pad på selve konsollen, uden computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Hvad konsollen tager imod',
				blocks: [
					{
						ul: [
							'WAV- eller MP3-filer, ifølge RØDEs vejledning. En fil, konsollen ikke kan læse, sletter den.',
							'Otte pads pr. bank og otte banker: 64 lyde, gemt i 4 GB intern hukommelse.',
							'Når du lægger en lyd på en pad, erstatter den lyden, der lå der.'
						]
					},
					{ p: `Konsollen afspiller stereo-WAV med 48 kHz og 24 bit. ${NAME} konverterer andre filer af sig selv. Vil du selv gøre det, kan du bruge ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Måder at lægge en lyd på en pad',
				blocks: [
					{
						ul: [
							'**På konsollen.** Optag en kilde fra mixeren ind på en pad, uden computer. Se RØDEs [vejledning til SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Med RØDEs program,** på Windows eller macOS: slut konsollen til USB 1, og træk en fil hen på padden.',
							`**Med ${NAME},** på Linux: vælg filen på siden Pads.`
						]
					},
					{ p: 'I overførselstilstand låner konsollen padsenes hukommelse ud som USB-drev, så en filhåndtering kunne kopiere lyde over på den. Lad hellere være, for RØDE offentliggør ikke, hvordan hukommelsen er opbygget.' }
				]
			},
			{
				id: 'linux',
				title: `På Linux med ${NAME}`,
				blocks: [
					{
						ol: [
							'Slut konsollen til dens USB 1-port, og åbn programmet.',
							'Åbn siden Pads, og vælg en pad eller en tom plads.',
							'Tryk på »Tilføj en lyd«, og vælg din fil.'
						]
					},
					{ p: 'Resten klarer programmet. Det sætter konsollen i overførselstilstand, venter på, at dens hukommelse dukker op som USB-drev (det monterer det med `udisksctl`, hvis dit skrivebord ikke gjorde det), kopierer filen til padens mappe, afmonterer drevet og tager konsollen ud af overførselstilstand.' },
					{ p: 'Det skal bruge `ffmpeg` til konverteringen, `udisks2` til monteringen og `zenity` eller `kdialog` til fildialogen. RPM- og deb-pakkerne installerer dem. Uden et dialogværktøj viser siden i stedet et felt til stien.' },
					{ note: 'Under overførslen har konsollen ingen lyd, og dens betjening svarer ikke, så gør det ikke under en udsendelse. Til sidst forlader den overførselstilstand, også efter en fejl, hvis du annullerer, eller hvis du lukker programmet. Hvis den alligevel bliver hængende, så træk USB-kablet ud og sæt det i igen.' },
					{ p: `At sende en lyd til en pad er prøvet på en rigtig ${COMPATIBLE} og virker. De andre padindstillinger er indtil videre kun prøvet med den simulerede konsol: se [listen over funktioner](features) og [testresultaterne](tests).` }
				]
			}
		],
		questions: [
			['Hvilke filer kan jeg lægge på padsene?', 'WAV og MP3. Andre formater skal konverteres først, og det gør programmet med ffmpeg.'],
			['Hvor mange lyde kan RODECaster Pro 2 rumme?', 'Fireogtres, én pr. pad: otte pads i hver af de otte banker. Den interne hukommelse er på 4 GB.'],
			['Kan jeg lægge lyde på padsene uden RØDEs program?', 'Ja. Du kan optage ind på padden på konsollen eller bruge et program, der kan håndtere overførselstilstanden, som OpenStentor på Linux.'],
			['Hvorfor forsvinder lyden, mens jeg lægger en lyd på en pad?', 'For at låne sin hukommelse ud til computeren går konsollen i overførselstilstand og slår så sin lyd og betjening fra. Når overførslen er færdig, er alt tilbage.'],
			['Kan en pad afspille en lyd, der ligger på computeren?', 'Ja, med OpenStentor. I editoren til en trigger-pad kan »På denne computer« afspille en lyd, sende en tastaturgenvej eller køre en kommando. OpenStentor skal være åbent. Det er endnu ikke prøvet på en rigtig konsol.'],
			['Hvordan afspiller jeg en lyd, der ikke er på konsollen?', 'På siden Pads i OpenStentor er der en anden side, »På denne computer«. Den har fliser, og hver flise afspiller en lyd fra dit bibliotek. Du kan lave så mange, du vil. En flise spiller ved et klik, fra en MIDI-trigger-pad på konsollen, med en tastaturgenvej eller fra kommandolinjen. Lyden går til den sædvanlige udgang eller til en kanal på konsollen, så den når ind i streamen. Der skrives intet til konsollen. Det er endnu ikke prøvet på en rigtig konsol.']
		]
	},

	recordings: {
		slug: 'rodecaster-optagelser-til-computer',
		title: `Kopier optagelser fra ${COMPATIBLE}`,
		seoTitle: `Kopier optagelser fra ${COMPATIBLE}`,
		description: 'Tre måder at kopiere optagelserne fra en RODECaster Pro 2 til en Linux-computer: med kortlæser, over USB-kablet eller med OpenStentor.',
		summary: 'Med en kortlæser, over USB-kablet eller med OpenStentor, som tjekker hver kopieret fil.',
		lead: `Optagelserne fra ${COMPATIBLE} ligger på dens microSD-kort (eller på et USB-drev), som WAV-filer med 24 bit og 48 kHz. For at kopiere dem kan du sætte kortet i en kortlæser, bede konsollen låne det ud over USB eller bruge ${NAME}, som også tjekker, at kopierne er komplette.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'reader',
				title: 'Kortet i en kortlæser',
				blocks: [
					{
						ol: [
							'Stop optagelsen, og sluk konsollen, eller skub kortet ud fra konsollens menu.',
							'Tag microSD-kortet ud, og sæt det i en kortlæser.',
							'Åbn det i din filhåndtering, og kopier filerne. Kortet er exFAT, som Linux læser uden ekstra pakker siden kerne 5.7. Med en ældre kerne installerer du `exfatprogs` eller `exfat-fuse`.',
							'Skub kortet ud i filhåndteringen, før du trækker det ud.'
						]
					},
					{ p: 'Filerne ligger i en mappe med navnet `RODECaster`, med én undermappe pr. optagelse, navngivet med et nummer og datoen. Det er sådan, RØDE beskriver det i sit hjælpecenter ([overfør en podcast til en computer](https://help.rode.com/hc/en-us/articles/10983661939471)). Med multitrack-optagelse slået til indeholder hver optagelse også sporene fra sine kanaler.' }
				]
			},
			{
				id: 'transfer',
				title: 'Overførselstilstand, over USB',
				blocks: [
					{ p: 'Forbind konsollens USB 1-port med computeren. Konsollen låner kun sit kort ud, når et program beder om det. Det er »overførselstilstanden«, som RØDEs program starter på Windows og macOS. Kortet dukker så op på computeren som et eget USB-drev med navnet `RodeCaster`, med samme exFAT-format og de samme mapper som ovenfor.' },
					{ p: 'Så længe det varer, opfører konsollen sig, som om kortet var taget ud, og slår sin lyd fra, så gør det ikke under et show. Hvis kablet går løs undervejs, så sæt det i igen og begynd forfra.' }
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
							'Tryk på »Kopiér til denne computer«, og vælg mappen.'
						]
					},
					{
						ul: [
							'Programmet beder konsollen om overførselstilstand, åbner kun dens kort og giver det tilbage til sidst.',
							'Det skriver ikke noget på kortet og sletter ikke noget fra det.',
							'Efter kopieringen sammenligner det størrelsen og SHA-256 for hver fil.',
							'Bliver kopieringen afbrudt, fortsætter det, hvor det slap. Optagelser, der allerede er kopieret, er markeret på listen.',
							'»Lyt på denne computer« afspiller kopien af en optagelse, der ligger på denne computer. Hvis der ikke er nogen, kopierer »Kopiér og lyt her« den og afspiller den, når kopieringen er slut. Den kan også eksportere spor som FLAC eller MP3 med ffmpeg.',
							'Når konsollen selv afspiller en optagelse fra sit kort, går lyden til konsollens egne udgange, ikke til denne computer, og siden siger det: En tavs computer er ikke en fejl.'
						]
					},
					{ note: `Kopiering med ${NAME} er indtil videre kun prøvet med den simulerede konsol og mangler stadig at blive bekræftet på en rigtig ${COMPATIBLE}. Bliver konsollen hængende i overførselstilstand, så træk USB-kablet ud og sæt det i igen.` }
				]
			}
		],
		questions: [
			['Hvor gemmer RODECaster Pro 2 sine optagelser?', 'På microSD-kortet eller på et USB-C-drev, som WAV-filer med 24 bit og 48 kHz. Konsollen kan optage på begge på én gang.'],
			['Har jeg brug for RØDEs program for at kopiere optagelser?', 'Nej, du kan bare tage kortet ud og sætte det i en kortlæser. Over USB-kablet skal du dog bruge et program, der beder konsollen om overførselstilstand.'],
			['Kan Linux læse konsollens kort?', 'Ja. Kortet er exFAT, som Linux-kerner fra 5.7 læser uden ekstra pakker.'],
			['Er det sikkert at tage kortet ud, mens konsollen er tændt?', 'RØDE anbefaler at skubbe det ud fra konsollens menu eller at slukke konsollen først. Tag det aldrig ud under en optagelse.']
		]
	},

	faders: {
		slug: 'rodecaster-et-program-per-fader',
		title: 'Giv hvert program sin egen RØDECaster-fader',
		seoTitle: 'Giv hvert program sin egen RØDECaster-fader',
		description: 'På Linux med PipeWire kan du sende spillet, musikken og chatten til hver sin fader på RODECaster Pro 2 og indstille lydstyrken for hver for sig.',
		summary: 'Spillet, musikken og chatten på hver sin fader, med PipeWire og uden driver.',
		lead: `For at skrue ned for spillet uden at skrue ned for vennerne skal hvert program komme ind på sin egen kanal. På Windows og macOS klarer RØDEs driver det. På Linux behøver du ingen: kanalerne i ${COMPATIBLE} er allerede der som USB-udgange, og PipeWire kan sende et program til den, du vil.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'setup',
				title: 'Indstil konsollen',
				blocks: [
					{ p: `Slå multitrack til, og vælg den udvidede USB 1-indgang i konsollens USB-indstillinger. Konsollen kommer så tilbage på USB-bussen som \`19f7:0094\`. Det er den eneste tilstand, der er optaget indtil nu, de andre er [opregnet her](guide:linux#usb-modes). Sådan tjekker du:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'På afspilningssiden skulle der stå seks udgange: RODECaster Pro II System, Chat, Game, Music, Virtual A og Virtual B. På konsollen er hver af dem en kanal i mixeren, og du må give den en fader.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Flyt et program med hånden',
				blocks: [
					{ p: 'Start programmet, og afspil noget. Gør så ét af to:' },
					{
						ul: [
							'åbn `pavucontrol`, gå til fanen Afspilning, og vælg hvert programs udgang i dets rullemenu, eller',
							'find streamen og udgangen i en terminal, og flyt så den ene over på den anden:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Begge går gennem PipeWires PulseAudio-lag. Ændringen holder, til du lukker programmet.' },
					{
						ul: [
							'**Opkald.** Brug Chat-parret i begge retninger: RODECaster Pro II Chat som udgang og RODECaster Pro II Microphone som indgang i opkaldsprogrammet. Konsollen holder den, der ringer, uden for det, vedkommende selv hører. Et rigtigt opkald er endnu ikke prøvet på Linux.',
							'**Et program, der selv har valgt en enhed** (nogle opkalds- og spilprogrammer gør det), kan ikke flyttes udefra. Du må ændre enheden i programmets egne indstillinger.',
							'**Sløjfer.** Send ikke det, konsollen optager, tilbage til dens egne udgange, ellers hører du dig selv.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Med ${NAME}`,
				blocks: [
					{ p: 'Siden Computer har under fanen Afspilning et bånd for hver af konsollens kanaler, det ene under det andet, i farven på dens fader. Hvert program er en linje i det bånd, det spiller på, med sit navn, »Afspiller« og en lampe, så længe det laver lyd, sin lydstyrke og sin mute-tast. Programmer, der spiller, kommer først. Træk en linje til et andet bånd (et tomt bånd siger »Træk et program hertil«), eller brug dens menu. Med »Altid her« vender programmet tilbage til samme fader næste gang, og dets linje siger »Spiller på …«. Hvis et program insisterer på sin egen enhed, siger dets linje det og fortæller, hvilken indstilling du skal ændre.' },
					{ p: 'Når et program fortæller systemet, hvad det afspiller, viser dets linje sangen eller videoen i stedet for »Afspiller«. Sådan genkender du en webapp, som bærer navnet på sin browser. Når et program giver flere lyde, for eksempel to faner i en browser, så vælg »En linje for hver lyd« i dets menu: Hver lyd får så sin egen kanal, lydstyrke og lydløs-tast.' },
					{ note: 'OpenStentor flytter ikke noget, før du beder om det.' }
				]
			}
		],
		questions: [
			['Kan jeg lægge Discord, et spil og Spotify på hver sin fader på Linux?', 'Ja, med konsollen i den udvidede multitrack-tilstand. Chat, Game og Music er så PipeWire-udgange som alle andre, og du sender hvert program til den, du vil.'],
			['Har jeg brug for RØDEs driver til virtuelle enheder på Linux?', 'Nej. Den driver er til Windows og macOS. På Linux dukker kanalerne op, så snart konsollen er sluttet til i den rigtige tilstand.'],
			['Hvorfor går et program tilbage til hovedudgangen efter en genstart?', 'Fordi en flytning med pavucontrol eller pactl ikke bliver gemt. I OpenStentor husker »Altid her« den.'],
			['Hvilken udgang bruger jeg til opkald?', 'Chat-parret, både som udgang og som indgang i opkaldsprogrammet. Konsollen tager den, der ringer, ud af det, vedkommende hører.'],
			['Kan jeg give en kanal et eget navn?', 'På konsollen bærer en kanal navnet på sin kilde. I OpenStentor kan du skrive et andet navn på siden Kanaler. Det vises overalt i programmet, men bliver på computeren, og konsollen ved ikke noget om det.'],
			['Hvordan lægger jeg en mikrofon på en anden fader?', 'I OpenStentor trykker du på »Ordn kanalerne« øverst på siden Kanaler og trækker kilden hen på den fader, du vil have. Du kan også trykke på en kilde og så på stedet, den skal hen. Der skrives intet, mens du ordner. Før noget anvendes, spørger siden, hvis en kilde ville blive hørt med det samme, og den siger det, når det er en mikrofon, der kunne give tilbagekobling. Det er endnu ikke prøvet på en rigtig konsol.']
		]
	},

	virtual: {
		slug: 'rens-dine-mikrofoner-til-discord-eller-obs',
		title: 'Rens dine mikrofoner til Discord eller OBS',
		seoTitle: 'Rens dine mikrofoner til Discord eller OBS',
		description: 'Lav en virtuel kanal med OpenStentor 0.7.0: dine mikrofoner på RODECaster Pro 2 uden ventilatorstøj som én mikrofon til Discord, OBS eller et opkald.',
		summary: 'Én mikrofon lavet af de kanaler, du vælger, med lavafskæring, støjreduktion og andre effekter, som Discord, OBS eller et opkald kan vælge.',
		lead: `En virtuel kanal er én mikrofon, der er lavet af flere kanaler fra ${COMPATIBLE}. Du vælger, hvad der går ind, hvad der sker med det, og hvor det kommer ud: dine to mikrofoner uden ventilatorens støj, med padsene lagt til, som de er, til Discord. Der skrives intet til konsollen, og kanalerne selv ændrer sig ikke. Det er en fane på siden Computer, mellem Afspilning og Mikrofoner, i ${NAME} 0.7.0.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0 ud fra projektets dokumentation og kode. Effekterne er afprøvet på fremstillede lyde. En rigtig stemme i et rigtigt opkald, Windows, macOS og de virtuelle kabler er endnu ikke prøvet.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Lav en',
				blocks: [
					{
						ol: [
							'Åbn Computer, derefter fanen Virtuelle kanaler, og tryk på »Opret en virtuel kanal«.',
							'Vælg en start: »Mine mikrofoner, renset« (de kanaler, der bærer en mikrofon, går ind, lavafskæringen og støjreduktionen er slået til), »Mikrofoner og pads«, »Alt« (alle kanaler, uden nogen effekt) eller »Tom«.',
							'Ret dens »Navn«, hvis du vil. Det er det navn, andre programmer viser.'
						]
					},
					{ p: 'Fra Kanaler åbner knappen »Rens denne mikrofon til opkald…« under Stemme den samme fane for netop den mikrofon.' }
				]
			},
			{
				id: 'in',
				title: '2. Hvad der går ind',
				blocks: [
					{ p: 'Under »Hvad der går ind« er tasterne konsollens kanaler med deres farve og nummer: Tryk på en tast for at tage en kanal ud eller sætte den ind igen. En fader uden kilde vises ikke. Hver kanal, der går ind, har sit »Niveau for …«, fra slukket til +10 dB, og en tast:' },
					{
						ul: [
							'»Effekter«: Kanalen går gennem effekterne;',
							'»Som den er«: Den lægges til efter dem. Det er den sædvanlige plads for pads, musik og opkald, for støjreduktionen tager alt, der ikke er en stemme, for støj.'
						]
					},
					{ p: 'Det, der går uden om effekterne, venter lige så længe som de, så de to holder takt.' }
				]
			},
			{
				id: 'effects',
				title: '3. Hvad der sker med det',
				blocks: [
					{ p: 'Under »Hvad der sker med det« er der otte effekter, hver én gang, i en rækkefølge, du ændrer med »Tidligere« og »Senere«. Lyden går gennem de tændte taster, oppefra og ned, og derefter gennem mixets master og dets limiter. »Indstillinger for …« åbner en effekts indstillinger: nogle få i enkel tilstand, alle i avanceret tilstand.' },
					{
						table: {
							head: ['Effekt', 'Hvad den gør'],
							rows: [
								['Lavafskæring', 'Fjerner rumlen.'],
								['Støjreduktion', 'Fjerner det, der ikke er en stemme: ventilatoren, tastaturet, rummet.'],
								['Noise gate', 'Lukker for lyden, mens ingen taler.'],
								['De-esser', 'Dæmper »s« og »sj«.'],
								['Equalizer', 'Fyldigere, klarere eller lysere.'],
								['Kompressor', 'Bringer svage og kraftige ord tættere på hinanden.'],
								['Gain', 'Højere eller lavere.'],
								['Limiter', 'Aldrig over et niveau.']
							]
						}
					},
					{ p: 'At tænde eller slukke en effekt, flytte den eller ændre en indstilling sker med en glidende overgang, så intet klikker. Aflæsningen ved siden af en tændt tast siger, hvad effekten fjerner lige nu.' },
					{ p: 'Støjreduktionen er [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), den samme på Linux, Windows og macOS, uden noget at installere. Den holder lyden tilbage i 20 ms, og siden siger det: De andre effekter tilføjer intet. Ved 90 %, den sædvanlige styrke, kan støjen højst falde 20 dB; ved 100 % kan en stemme lyde hul.' }
				]
			},
			{
				id: 'out',
				title: '4. Hvor det kommer ud',
				blocks: [
					{ p: 'Slå kontakten til under »Mikrofon til andre programmer«, og Discord, OBS eller et opkald kan vælge denne kanal som mikrofon. »Vælg denne mikrofon i det andet program:« viser dens navn, med »Kopiér navnet«.' },
					{
						ul: [
							'I Discord: Brugerindstillinger, Stemme og video, Inputenhed, og så det viste navn.',
							'I OBS: Tilføj en lydindgangsoptagelse og vælg det samme navn.',
							'Når et program allerede bruger en mikrofon, står det under »Hvor det kommer ud«, og »Brug her« giver det denne kanal.'
						]
					},
					{ p: 'Til radioen eller netværket vælger du den virtuelle kanal som »Mix« for radioen eller en udgang i Udsendelse: En virtuel kanal er også et mix i fanen Mix. »Lyt her« afspiller den på denne computer (Linux): Mikrofonerne er med, så brug hovedtelefoner.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows og macOS',
				blocks: [
					{
						ul: [
							'På Linux er mikrofonen en kilde, der hedder »RØDECaster: kanalens navn«, og som laves, mens OpenStentor kører.',
							'Windows og macOS lader kun en driver tilføje en mikrofon, og OpenStentor installerer ingen. Installér et virtuelt kabel, [VB-CABLE](https://vb-audio.com/Cable/) på Windows eller [BlackHole](https://github.com/ExistentialAudio/BlackHole) på macOS: OpenStentor finder det, en kontakt dukker op, og siden siger, hvilken mikrofon du skal vælge i det andet program. Et kabel bærer én kanal.',
							'Uden kabel sender udgangene i Udsendelse stadig kanalen, og OBS kan læse dem. Optagelsen af konsollen ændrer sig ikke.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Andre måder at lave en mikrofon på',
				blocks: [
					{ p: 'Nederst i fanen rummer »Andre måder at lave en mikrofon på« to andre. »Ny kombineret kilde« laves af PipeWire selv: Den virker, også når OpenStentor er lukket, og kan bruge DeepFilterNet, en stærkere støjreduktion, men den har hverken niveauer eller andre effekter og dukker først op, når PipeWire er genstartet. »Tilbyd hver kanal til andre programmer« giver hver kanal sin egen mikrofon, som den er.' }
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'På fremstillede lyde: En hvislen falder mere end 12 dB, mens en syntetisk stemme holder sit niveau inden for 3 dB, forsinkelsen er den, siden oplyser, rækkefølgen af effekterne har betydning, og at tænde, flytte eller indstille en effekt efterlader intet trin i lyden.',
							'Endnu ikke prøvet: en rigtig stemme i et rigtigt opkald, Windows, macOS og de virtuelle kabler.'
						]
					}
				]
			}
		],
		questions: [
			['Ændrer det noget på konsollen?', 'Nej. Der skrives intet til konsollen, og kanalerne selv ændrer sig ikke. Den virtuelle kanal findes kun på computeren, mens OpenStentor kører.'],
			['Virker det i Discord og OBS?', 'På Linux dukker mikrofonen op i begge. På Windows og macOS kræver det et virtuelt kabel. Et rigtigt opkald med det er endnu ikke prøvet.'],
			['Hvorfor står padsene og musikken på »Som den er«?', 'Støjreduktionen tager alt, der ikke er en stemme, for støj: Musik og lyde ville blive skåret væk. Taster på »Som den er« lægges til efter effekterne.'],
			['Tilføjer støjreduktionen en forsinkelse?', 'Ja, 20 ms. Siden siger det, og det, der går uden om effekterne, venter lige så længe, så alt holder takt.']
		]
	},

	detect: {
		slug: 'rodecaster-ikke-fundet-ingen-lyd-linux',
		title: 'Linux: RØDECaster bliver ikke fundet eller har ingen lyd',
		seoTitle: 'Linux: RØDECaster bliver ikke fundet eller har ingen lyd',
		description: 'RODECaster Pro 2 ikke fundet eller uden lyd på Linux: hvad du tjekker med lsusb og wpctl, og hvilken profil og udgang du vælger.',
		summary: 'Fem tjek i rækkefølge, fra USB-porten til mixeren.',
		lead: `Enten ser computeren slet ikke konsollen, eller også ser den den, men der går ingen lyd ind eller ud. Begynd ved kablet, og arbejd dig frem til mixeren. Alt herunder stammer fra én enkelt konsol, en ${COMPATIBLE} med firmware 1.7.7, og fra en optagelse af dens PipeWire-graf. Det, der ikke er prøvet, er markeret som sådan.`,
		credit: `Skrevet af Baptiste Gosselin, tjekket den 16. december 2026 på en ${COMPATIBLE} med firmware 1.7.7. PipeWire-grafen, der er brugt her, blev optaget med PipeWire 1.6.12. Distributionen og kernen på den maskine blev ikke noteret.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'Tjekkene, i rækkefølge',
				blocks: [
					{
						table: {
							head: ['Tjek', 'Hvordan', 'Hvis det mislykkes'],
							rows: [
								['Computeren ser konsollen på USB-bussen', '`lsusb -d 19f7:`', '[USB-bussen](#usb)'],
								['Lydsystemet ser kortet', '`wpctl status`', '[Kortet](#card)'],
								['Kortet står på en profil, der viser kanalerne', 'Lydindstillinger eller `pavucontrol`', '[Profilen](#profile)'],
								['Programmet afspiller til konsollen', '`wpctl status`, `pavucontrol`', '[Udgangen](#output)'],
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
					{ p: 'Sæt konsollen i USB 1-porten, vent et par sekunder, og kør så:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Leverandør-id’et er altid `19f7`. Produkt-id’et afhænger af konsollens USB-indstillinger. De mulige id’er er:' },
					{
						table: {
							head: ['USB-id', 'Hvad det er'],
							rows: [
								['`19f7:0037`', 'Multitrack fra, standardindgang USB 1'],
								['`19f7:0092`', 'Multitrack til (pre- eller post-fader), standardindgang USB 1'],
								['`19f7:0078`', 'Multitrack fra, udvidet indgang USB 1'],
								['`19f7:0094`', 'Multitrack til (pre- eller post-fader), udvidet indgang USB 1'],
								['`19f7:0026`', 'USB 2-porten: et andet lydkort, der ikke tager imod kommandoer'],
								['`19f7:0030`', 'Konsollen opdaterer sin firmware: lad den være']
							]
						}
					},
					{ p: 'Har du lige ændret USB-indstillingerne, så vent lidt: konsollen forlader bussen og kommer tilbage med et andet id. Ved hvert af de første fire id’er ser computeren konsollen, og kabel og port er i orden. `19f7:0026` betyder, at kablet sidder i USB 2-porten. Ifølge RØDE har kun USB 1 multitrack og kortets dataoverførsel, og USB 2 er et andet lydkort med to ind- og to udgange ([RØDE: USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Viser `lsusb` ingenting, ser computeren ikke konsollen, og lydsystemet kan ikke hjælpe. Prøv et andet kabel, en anden port eller en anden computer. Defekte kabler og USB-hubs er ikke prøvet.' }
				]
			},
			{
				id: 'card',
				title: '2. Ser lydsystemet kortet?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'På den konsol, der er brugt her, hedder kortet »RODECaster Pro II«, bruger driveren `snd_usb_audio` og har id’et for sin USB-tilstand i sine komponenter (`USB19f7:0094`).' },
					{ p: 'Viser `lsusb` konsollen, men `wpctl status` ikke kortet, kender man ikke årsagen lige nu. Kun PipeWire 1.6.12 er prøvet, på én maskine, og ikke PulseAudio alene, en ældre PipeWire eller en anden distribution. Beder du om hjælp, så oplys, hvad `lsusb -d 19f7:` og `wpctl status` skriver.' }
				]
			},
			{
				id: 'profile',
				title: '3. Står kortet på en profil, der viser kanalerne?',
				blocks: [
					{ p: 'Kortet har tre profiler:' },
					{
						ul: [
							'`off`: kortet findes, og der afspilles eller optages ingenting.',
							'`HiFi`, kaldet »RODECaster Pro II«: PipeWire viser 6 udgange og 11 indgange for konsollen, opkaldt efter dens kanaler. Navnene kommer fra kortets use-case-fil i systemets ALSA-konfiguration.',
							'`pro-audio`, kaldet »Pro Audio«: 2 udgange og 2 indgange. Deres porte blev ikke optaget.'
						]
					},
					{ p: 'Vælg profilen i dit skrivebords lydindstillinger eller i fanen Konfiguration i `pavucontrol`. I en terminal gør `pactl set-card-profile` det samme: kortets navn ligner `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, hvor SERIAL er din konsols serienummer. Den kommando er ikke prøvet på et kort, der står på `off`.' },
					{ p: 'Ser du kun en stereoenhed »Analog« eller »Digital«, kender dit system måske ikke konsollens profil endnu. Opdater det først. Det skete ikke under testene.' }
				]
			},
			{
				id: 'output',
				title: '4. Afspiller programmet til konsollen?',
				blocks: [
					{ p: 'I profilen `HiFi` og multitrack-tilstanden med udvidet indgang (`19f7:0094`) findes disse udgange i PipeWire:' },
					{
						table: {
							head: ['Udgang', 'Hvad RØDE kalder den'],
							rows: [
								['`RODECaster Pro II System`', 'Kanalen USB 1 ([RØDE: virtuelle enheder](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): »System«)'],
								['`RODECaster Pro II Chat`', 'Kanalen USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'De virtuelle enheder Game, Music, A og B, som en kanal kan tage som indgang']
							]
						}
					},
					{ p: 'Er dit systems standardudgang computerens lydkort eller et headset, når intet frem til konsollen. Vælg »RODECaster Pro II System« som udgang, i lydindstillingerne eller i fanen Udgangsenheder i `pavucontrol`, eller i en terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'hvor ID er det nummer, `wpctl status` viser foran udgangen. Navnene i tabellen kommer fra optagelsen, men ingen har endnu afspillet lyd til hver af de seks udgange.' }
				]
			},
			{
				id: 'console',
				title: '5. Lader konsollen lyden igennem?',
				blocks: [
					{ p: 'Lyd, der forlader computeren, kommer ind på en kanal i konsollens mixer. Ifølge RØDE tildeler en Pro II som standard kanal 7 til USB 1, kanal 8 til USB 1 Chat og kanal 9 til USB 2. Tjek på konsollens skærm, at kanalen med USB-indgangen findes, at den ikke er mutet, og at den udgang, du lytter til (hovedtelefoner, monitor), modtager den.' },
					{ p: 'En udgang kan føre Main Mix, et mix-minus eller et Custom-mix. Mix-minus er som standard slået til for USB Chat, USB 2 og CallMe: kilden udelades af det, der sendes tilbage til den, så den, du ringer til, ikke hører sig selv. En kanal kan derfor virke tavs, selv om intet er galt.' },
					{ p: 'Dette trin er det samme på enhver computer, og RØDEs vejledninger forklarer det ([kanaler og udgange](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Hvis konsollen holdt op med at svare',
				blocks: [
					{ p: 'Svarer faderne og knapperne ikke længere, efter at et program har styret konsollen, er det et andet problem: konsollen er frosset. Se [hvordan du forhindrer, at konsollen fryser](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Kilder',
				blocks: [
					{
						ul: [
							'USB-id’erne: projektets protokolnoter (`docs/protocol/values.md`, »Models and USB ids«).',
							'Navnene, profilerne og kanalerne: en anonymiseret optagelse af PipeWire-grafen fra en Pro II (`pw-dump`), opbevaret sammen med projektets testfiler (`crates/computer/tests/fixtures/dynamic.json`).',
							'Konsollens standardværdier: RØDEs vejledninger, som projektet læste dem i december 2026 ([kanaler og udgange](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [virtuelle enheder](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [RØDEs hjælpeartikel om Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), som siger, at genkendelse og drift ikke er garanteret.'
						]
					}
				]
			}
		],
		questions: [
			['Min RODECaster Pro 2 dukker ikke op på Linux. Hvor begynder jeg?', 'Kør `lsusb -d 19f7:`. Viser den konsollen, ser computeren den, og problemet ligger i lydsystemet eller på konsollen. Viser den ingenting, så se først på kablet, porten og computeren.'],
			['`lsusb` viser 19f7:0026. Hvorfor virker intet som forventet?', 'Kablet sidder i USB 2-porten, som kun er et andet lydkort. Sæt det i USB 1-porten for at få multitrack og konsollens data.'],
			['Konsollen vises, men jeg hører ingenting. Hvad nu?', 'Vælg »RODECaster Pro II System« som dit systems udgang, og tjek så på konsollen, at kanalen USB 1 er tildelt, ikke er mutet og går til den udgang, du lytter til.'],
			['Hvilke opsætninger er prøvet?', 'Kun én: PipeWire 1.6.12 med en konsol på firmware 1.7.7. PulseAudio alene, en ældre PipeWire, andre distributioner og de tre andre USB-tilstande mangler stadig at blive prøvet.'],
			['Er det det samme som en frossen konsol?', 'Nej. En frossen konsol svarer ikke længere på sine egne knapper, efter at et program har styret den. Her virker knapperne, men computeren ser ikke konsollen, eller der går ingen lyd igennem.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitrack-pipewire',
		title: 'Kør et show i OBS fra konsollen',
		seoTitle: 'Kør et show i OBS fra konsollen',
		description: 'Skift OBS-scener med padsene på en RODECaster Pro 2, send forhåndsvisningen i luften, lad den aktive scene lyse og styr en OBS-lydstyrke med en fader.',
		summary: 'Scener på padsene, studietilstand med en take-pad, en tally og en fader, der styrer en OBS-lydstyrke. Derefter, på Linux, hver fader på sit eget spor.',
		lead: `Med ${NAME} 0.7.0 virker ${COMPATIBLE} som en lille videomixer til OBS. Padsene er scenetasterne, én pad sender forhåndsvisningen i luften, padden for scenen i luften lyser, og en fader kan styre lydstyrken på en OBS-indgang. ${NAME} taler med den WebSocket-server, der er indbygget i OBS siden version 28, så du skal ikke installere noget i OBS. RØDEs egen app styrer ikke OBS. Den sidste del af siden viser for Linux, hvordan du optager hver fader på sit eget spor.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0. Forespørgslerne til OBS er kontrolleret mod protokollen i OBS 32.1.1. Styringen af OBS er endnu ikke prøvet med en rigtig konsol. Multitrack-delen blev kontrolleret den 16. december 2026 på en ${COMPATIBLE} med firmware 1.7.7 og PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Slå WebSocket-serveren til i OBS',
				blocks: [
					{ p: 'Du skal bruge OBS 28 eller nyere. Serveren er allerede en del af OBS og er slået fra som standard. Menunavnene nedenfor er dem fra OBS på engelsk.' },
					{
						ol: [
							'Åbn Tools i OBS, derefter WebSocket Server Settings.',
							'Sæt kryds ved Enable WebSocket server. Porten er 4455, medmindre du ændrer den.',
							'Kører OBS på den computer, hvor du bruger OpenStentor, er en adgangskode valgfri. Kører OBS på en anden computer, så brug en.',
							'Knappen Show Connect Info viser adressen og adgangskoden, så du kan kopiere dem.'
						]
					},
					{ p: 'Protokollen er beskrevet i [dokumentationen til obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) (på engelsk).' }
				]
			},
			{
				id: 'connect',
				title: '2. Fortæl OpenStentor, hvor OBS er',
				blocks: [
					{
						ol: [
							'Åbn siden OBS, derefter fanen Scener og pads. Den første linje, »Styr OBS«, har en kontakt, slået fra som standard, og en knap »Forbindelse«.',
							'Tryk på »Forbindelse«. Skriv adressen som `host:port` i »OBS-adresse«, for eksempel `192.168.1.20:4455`. Tom betyder denne computer, port 4455. Tryk på »Anvend«.',
							'Skriv serverens adgangskode i »OBS-adgangskode«, hvis den har en, og tryk på »Anvend«. Den opbevares i en fil, som kun du kan læse, og aldrig i en log. »Glem den« fjerner den.',
							'Slå »Styr OBS« til.'
						]
					},
					{ p: 'Siden siger med ord, hvor forbindelsen står. Hvis OBS er lukket, prøver OpenStentor igen af sig selv, efter 1, 2, 4 og 8 sekunder og derefter hvert 15. sekund. Det venter aldrig på OBS, så brugerfladen går ikke i stå.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Vælg banken og scenerne',
				blocks: [
					{ p: 'Er dine pads videopads, så gå til [trin 7](#video): Dette trin har du ikke brug for. Til almindelige pads slår du »Scener på almindelige pads« til og vælger en bank på konsollen og en scene til hver pad, du vil bruge. Intet tildeles af sig selv; »Udfyld i rækkefølgen fra OBS« tager de første scener i den rækkefølge, OBS viser dem.' },
					{ p: 'Kun en triggerpad kan gøre det, fordi kun en triggerpad sender en besked, som OpenStentor kan svare på. Siden siger, hvilke af de pads, der har en scene, der er tomme, og hvilke der gør noget andet.' },
					{
						ul: [
							'»Gør de tomme pads til triggerpads« laver en triggerpad på hver tom plads, der har en scene. Den ændrer aldrig en pad, der har en lyd eller en effekt.',
							'En pad får sin scene, så snart du vælger den, og MIDI-bindingerne i Indstillinger slås til. En pad, der allerede gør noget andet, lades være, som den er, og nævnes.',
							'Knappen »Test« ved siden af en pad gør det, padden gør.'
						]
					},
					{ note: '»Gør de tomme pads til triggerpads« skriver til konsollen, ligesom når man vælger typen af en tom pad på siden Pads. Gem din opsætning først, som ved enhver ændring.' }
				]
			},
			{
				id: 'studio',
				title: '4. Studietilstand, take-pad og overgang',
				blocks: [
					{ p: 'I studietilstand viser OBS en forhåndsvisning ved siden af scenen i luften. Er studietilstand slået til, lægger en scenepad sin scene i forhåndsvisningen, og take-padden sender forhåndsvisningen i luften. Er den slået fra, sender en scenepad straks sin scene i luften.' },
					{
						ul: [
							'»Take-pad«: Vælg den pad, der sender forhåndsvisningen i luften. Uden for studietilstand afviser OBS det, og OpenStentor siger det med ord.',
							'»Overgang«: Som i OBS, Klip eller Fade. »Som i OBS« lader den overgang, du har valgt der, være i fred. For en fade angiver du dens længde i »Overgangens varighed«, i millisekunder.',
							'OpenStentor finder overgangen ud fra dens art, så navnene på dine overgange og OBS’ sprog betyder ikke noget.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: se scenen i luften',
				blocks: [
					{ p: 'På siden har padden med scenen i luften en rød lampe, »I luften«, og padden i forhåndsvisning en grøn, »Forhåndsvisning«.' },
					{ p: '»Lad padsene lyse efter scenen i luften« gør det samme på konsollen: Padden i luften bliver rød og padden i forhåndsvisning grøn. Konsollen kan ikke dæmpe en pad, så de andre beholder deres farve. Det er slået fra som standard. De farver, padsene havde, kommer tilbage, når du slår det fra, når OBS forsvinder, og når du lukker OpenStentor, og ved næste start, hvis OpenStentor blev slået ihjel.' }
				]
			},
			{
				id: 'fader',
				title: '6. En fader, der flytter lydstyrken på en OBS-indgang',
				blocks: [
					{ p: '»OBS’ lydstyrker på de virtuelle fadere« kobler hver virtuel fader på konsollen til en indgang i OBS. Når du flytter faderen, følger den pågældende indgangs lydstyrke med, fra -100 til +26 dB, OBS’ område.' },
					{ p: 'En fysisk fader flyttes aldrig på denne måde, og der skrives intet til konsollen. Der sendes intet i de første øjeblikke, efter konsollen har fået forbindelse, så aflæsning af faderne flytter aldrig OBS.' }
				]
			},
			{
				id: 'video',
				title: '7. Videopads',
				blocks: [
					{ p: 'Konsollen har videopads (Camera, Scene, Media, Overlay, Control), lavet til en RØDECaster Video. Uden en giver »Videopads styrer OBS« (slået fra som standard) dem en betydning i OBS: Camera- og Scene-taster sender den scene, du har valgt, i luften, Media-taster genstarter eller stopper en mediekilde, Overlay-taster viser eller skjuler en kilde, og Control-taster laver en fade til sort, tager forhåndsvisningen eller klipper. Intet er tildelt, før du vælger. »Tag scenerne i OBS i deres rækkefølge« gør det for dig: Kamera 1 tager den første scene, Kamera 2 den anden.' },
					{
						ul: [
							'»Gør bank 8 til videobank« gør de tomme pads i bank 8 til videopads. En pad af en anden art lades i fred.',
							'»Vis OBS-navnene på konsollen« omdøber videopadsene efter deres scene eller kilde, undtagen dem, du selv har navngivet.',
							'»Tænd videopads efter scenen i luften« farver dem som tally. Det er uprøvet, fordi videopads ikke har nogen egen paletfarve.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Andre pads til OBS',
				blocks: [
					{ p: 'I en pads editor er der under »Styr OBS« mere end scenen:' },
					{
						table: {
							head: ['Padhandling', 'Hvad den gør'],
							rows: [
								['Skift OBS-scene', 'Sætter en scene i luften.'],
								['Start eller stop optagelse i OBS', 'Den samme pad starter og stopper bagefter.'],
								['Start eller stop streaming i OBS', 'Den samme pad starter og stopper bagefter.'],
								['Vis eller skjul en kilde i OBS', 'I en scene, du nævner. Vis, skjul eller skift.'],
								['Slå lyden fra eller til for en kilde i OBS', 'En lydindgang i OBS. Til, fra eller skift.'],
								['Gem OBS’ replay-buffer', 'Replay-bufferen skal først startes i OBS.'],
								['Tag et skærmbillede i OBS', 'En PNG af scenen i luften i din mappe Billeder. OBS skriver filen, så den skal køre på denne computer.'],
								['Start eller stop OBS’ virtuelle kamera', 'Den samme pad starter og stopper bagefter.']
							]
						}
					},
					{ p: 'Hvis du vil starte flere af dem med ét tryk, så lav en komposition: Fanen Kompositioner på siden OBS kører en liste af trin (en OBS-scene, en mute, et mix, optagelsen) fra en pad, en genvej eller sin egen linje.' }
				]
			},
			{
				id: 'dock',
				title: '9. Scenerne og pads inde i OBS',
				blocks: [
					{ p: 'Siden 0.8.0 giver programmet OBS en dok: et smalt panel med scenerne, bankens pads i deres farver, konsollens optager og en mutetast til hver kanal. Du styrer udsendelsen uden at forlade OBS.' },
					{
						ol: [
							'Slå »Dok i OBS« til på siden OBS i programmet, og tryk på »Kopiér«.',
							'Åbn Dokker i OBS og derefter Brugerdefinerede browserdokker.',
							'Giv dokken et navn, indsæt adressen, og klik på Anvend.'
						]
					},
					{ p: 'Dokken svarer kun på denne computer, og dens adresse indeholder en hemmelig nøgle: vis den ikke i din stream. »Ny adresse« erstatter den og afbryder de åbne dokker. På Linux med Wayland har OBS ingen browserdokker: indsæt i stedet adressen i et browservindue. Den er prøvet i OBS 32.2 med den simulerede konsol, endnu ikke med en rigtig.' }
				]
			},
			{
				id: 'trouble',
				title: 'Når noget ikke svarer',
				blocks: [
					{
						table: {
							head: ['Det, du ser', 'Hvad du skal tjekke'],
							rows: [
								['Siden siger, at OBS ikke svarer', 'OBS er lukket, eller dets server er slået fra (trin 1), eller adressen eller porten er forkert. En anden computer kan have brug for, at firewallen lader porten igennem.'],
								['En adgangskode afvises', 'Skriv den igen i »OBS-adgangskode«. At lade den stå tom virker kun, hvis OBS’ server ikke har nogen adgangskode.'],
								['En scene findes ikke', 'Navnet skal være det, OBS viser. Vælg det fra den liste, editoren henter fra OBS, i stedet for at skrive det.'],
								['Take-padden afvises', 'Studietilstand er slået fra i OBS.'],
								['En pad gør ingenting', 'Det er ikke en triggerpad, MIDI-bindingerne er slået fra, »Styr OBS« er slået fra, eller OpenStentor kører ikke. Det virker kun, mens OpenStentor kører.'],
								['Padsene lyser ikke', '»Lad padsene lyse efter scenen i luften« er slået fra, eller du er i enkel tilstand.']
							]
						}
					},
					{ p: 'Et problem fortælles én gang. Det fortælles ikke igen, før en forespørgsel er lykkedes, eller en indstilling er ændret.' }
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'Forespørgslerne og svarene følger protokollen i OBS 32.1.1.',
							'Ingen rigtig konsol har endnu styret OBS. OBS på en anden computer, OBS i Flatpak og OpenStentor på Windows og macOS er heller ikke prøvet.',
							'Scenepadsene, take, fade og tally skal stadig ses i et rigtigt show.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multitrack på Linux: sæt konsollen i multitrack-tilstand',
				blocks: [
					{ p: 'Slå multitrack til, og vælg den udvidede USB 1-indgang i konsollens USB-indstillinger (Outputs, Multitrack, USB, ifølge RØDEs vejledning). Konsollen kommer tilbage på USB-bussen med et andet id. Tjek det:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du skulle se `19f7:0094`: multitrack til, pre- eller post-fader, med den udvidede indgang. Optagelsen er lavet i denne tilstand. Pre-fader og post-fader er ikke sammenlignet. I de tre andre tilstande (`0037`, `0092`, `0078`) hedder enhederne måske noget andet.' },
					{ p: 'RØDE dokumenterer en multitrack-stream med 16 kanaler til sine drivere på Windows og macOS: mixet, de fire XLR- eller TRS-indgange, Bluetooth, padsene, så USB Main, USB Chat og USB Secondary. Ifølge RØDEs udgivelsesnoter følger multitrack siden firmware 1.7.3 mixerens opbygning. Indgangene herunder er optaget i PipeWire med firmware 1.7.7, og deres opbygning er en anden end den med 16 kanaler.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multitrack på Linux: de ti indgange',
				blocks: [
					{ p: 'I kortets profil `HiFi` viser PipeWire disse stereoindgange for konsollen. USB-kanalerne tælles fra 1, ALSA kalder dem AUX0 til AUX19.' },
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
					{ p: 'En anden indgang, »RODECaster Pro II Microphone« (`HiFi__Mic__source`), hører til det andet lydinterface på USB 1 og fører opkaldene, sammen med udgangen »RODECaster Pro II Chat«. Nodens fulde navn begynder med `alsa_input.usb-R__DE_RODECaster_Pro_II_` og din konsols serienummer, og det navn, programmerne viser, er det i første kolonne. Sådan opregner du dem:' },
					{ code: 'wpctl status' },
					{ p: 'Navnene kommer fra kortets konfiguration. Det mangler stadig at blive tjekket ved at sende et signal til én fader ad gangen, om hvert par virkelig fører den fader med det samme navn.' }
				]
			},
			{
				id: 'tracks',
				title: 'Multitrack på Linux: optag dem i OBS (endnu ikke prøvet)',
				blocks: [
					{ note: 'OBS er endnu ikke kørt med denne konsol på Linux, hverken den almindelige version eller Flatpak. Trinene herunder burde virke, men ingen har testet dem.' },
					{
						ol: [
							'Tilføj i OBS en lydoptagelseskilde for hver fader, du vil have, som henter sin indgang fra PipeWire, og vælg indgangen efter dens navn: »RODECaster Pro II Fader 1« og så videre.',
							'Giv i OBS’ lydindstillinger hver kilde et eget spor, og vælg så at optage alle de spor. OBS’ dokumentation forklarer hvordan.',
							'Sæt OBS til 48 kHz, den samplingsfrekvens, som RØDEs datablad angiver for konsollen (24 bit).',
							'Optag nogle sekunder, med et signal på kun én fader ad gangen, og tjek, at hvert spor kun indeholder den fader.'
						]
					},
					{ p: 'Fra 0.7.0 er der en enklere vej: slå »Tilbyd hver kanal til andre programmer« til (siden Computer, fanen Virtuelle kanaler, nederst). Hver kanal dukker så op i OBS som sin egen mikrofon, navngivet som i programmet, for eksempel `RØDECaster: Alice`, og intet andet flyttes. Det er skrevet, men endnu ikke prøvet.' },
					{ p: 'RØDE har også en side om OBS og multitrack, skrevet til Duo og dens driver på Windows og macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multitrack: hvad der ikke er prøvet',
				blocks: [
					{
						ul: [
							'OBS selv, almindeligt eller som Flatpak, og ethvert andet optageprogram (Ardour, Audacity, Reaper).',
							'De tre andre USB-tilstande og forskellen på pre-fader og post-fader.',
							'Et signal på hvert kanalpar, én fader ad gangen.',
							'En anden PipeWire end 1.6.12, PulseAudio alene og enhver anden distribution.'
						]
					},
					{ p: 'Under testene frøs konsollen aldrig af at optage lyd. Det kan de programmer, der styrer den: se [hvordan du undgår det](guide:linux#freeze). Dukker indgangene ovenfor ikke op, så læs [konsollen, der mangler eller er tavs](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Kilder',
				blocks: [
					{
						ul: [
							'Navnene, profilen og kanalparrene: en anonymiseret optagelse af PipeWire-grafen fra en Pro II (`pw-dump`), opbevaret sammen med projektets testfiler (`crates/computer/tests/fixtures/dynamic.json`). Den blev optaget i tilstanden `19f7:0094` med PipeWire 1.6.12.',
							'USB-id’erne og multitrack-tilstandene: projektets protokolnoter (`docs/protocol/values.md`).',
							'RØDE: [vejledningen til USB-forbindelser](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [udgivelsesnoterne til firmwaren](https://update.rode.com/notes/rcp2/) og konsollens datablad.'
						]
					}
				]
			},
		],
		questions: [
			['Kan jeg optage hver fader på en RODECaster Pro 2 på sit eget spor i OBS på Linux?', 'Det burde virke, for PipeWire viser hver fader som en egen stereoindgang, og OBS kan tage dem én ad gangen. Disse indgange er optaget på en rigtig konsol, men OBS er endnu ikke prøvet.'],
			['Har jeg brug for RØDEs driver til virtuelle enheder på Linux?', 'Nej, den driver er til Windows og macOS. På Linux er indgangene almindelige USB-kanaler, som PipeWire finder af sig selv.'],
			['Hvorfor ser jeg ikke ti indgange?', 'Tjek, at `lsusb -d 19f7:` viser `19f7:0094`, altså multitrack til med den udvidede indgang, og at kortet står på sin profil `HiFi` ([tjekkene](guide:detect)). De andre tilstande er ikke optaget.'],
			['Hvilken indgang er hele mixet?', '»RODECaster Pro II Main«, konsollens udgang Main, på USB-kanal 1 og 2.'],
			['Skal jeg installere noget i OBS?', 'Nej. OBS 28 og nyere har WebSocket-serveren indbygget. Du slår den bare til, under Tools, WebSocket Server Settings.'],
			['Kan OBS køre på en anden computer?', 'Adressen tager `host:port`, så det burde virke. Ingen har prøvet det endnu. Brug i så fald en adgangskode, og luk porten igennem firewallen.'],
			['Hvorfor gør en pad ingenting?', 'Kun en triggerpad kan styre OBS, og OpenStentor skal køre med »Styr OBS« slået til. [Kontrollerne](#trouble) gennemgår de andre årsager.'],
			['Kan RØDEs egen app det her?', 'Nej. RØDEs app styrer ikke OBS, og den findes ikke til Linux.']
		]
	},

	phone: {
		slug: 'styr-konsollen-fra-en-telefon',
		title: 'Styr konsollen fra en telefon eller tablet',
		seoTitle: 'Styr konsollen fra en telefon eller tablet',
		description: 'Flyt faderne, tryk på padsene og optag fra en telefon eller tablet på samme netværk, med OpenStentor 0.7.0: slå det til, par, sikkerhed.',
		summary: 'En side til en telefon eller tablet på dit netværk: fadere, lyd fra, pads og optager, efter parring med en kode på 6 cifre.',
		lead: `Med ${NAME} 0.7.0 kan en telefon eller tablet på samme netværk åbne en side, der flytter faderne, trykker på padsene og starter optagelsen på ${COMPATIBLE}. Der skal ikke installeres noget på telefonen, hverken på Android eller iOS. Det er slået fra, indtil du slår det til. RØDEs egen app har ikke en sådan side.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0 ud fra projektets dokumentation og kode. Siden er endnu ikke prøvet med en rigtig konsol.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Slå det til',
				blocks: [
					{ p: 'I Indstillinger slår du under »Fjernstyring« »Fjernbetjening fra en telefon eller tablet« til. Indstillinger viser så sidens adresse, der ser sådan ud:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'Tallet efter kolonet er porten, 9173, medmindre du ændrer den under »Port til fjernbetjening«. Siden udbydes på alle computerens adresser, fordi telefonen er en anden enhed. Alt andet i OpenStentor bliver på computeren.' }
				]
			},
			{
				id: 'pair',
				title: '2. Par telefonen',
				blocks: [
					{
						ol: [
							'Åbn adressen i telefonens browser.',
							'Siden beder om en kode. Skriv den på 6 cifre, som Indstillinger viser under »Parringskode«.',
							'Telefonen er parret. Den gemmer en nøgle i sin browser, så du skriver ikke koden igen.'
						]
					},
					{ p: 'En kode virker én gang, i 10 minutter. Efter 5 forkerte forsøg virker den ikke mere, og Indstillinger viser en ny. »Ny kode« laver en når som helst.' }
				]
			},
			{
				id: 'page',
				title: 'Hvad siden tilbyder',
				blocks: [
					{
						ul: [
							'Optageren: start, stop, en markør og tiden.',
							'De ni fadere: taster til lyd fra og aflytning for hver, en skyder på de virtuelle og niveauet på de fysiske, som vises og ikke kan flyttes.',
							'Bankens pads i deres farver, med forrige og næste bank. En pad, der kun spiller, mens man holder den, spiller, mens din finger er på den.'
						]
					},
					{ p: 'Siden følger telefonens lyse eller mørke udseende og taler programmets sprog. Der gælder de samme regler som i programmet: en tast på optageren virker kun i den rigtige tilstand.' }
				]
			},
			{
				id: 'safety',
				title: 'Sikkerhed, med almindelige ord',
				blocks: [
					{
						ul: [
							'Kun en enhed på samme netværk kan nå siden. Den er ikke lavet til internettet: åbn ikke porten på din router.',
							'En enhed skal være parret med koden, før den kan gøre noget. Op til 16 enheder kan parres.',
							'Trafikken er almindelig HTTP. Alle på samme netværk kan læse den. Brug et netværk, du stoler på, ikke et offentligt wifi.',
							'Computeren gemmer kun et fingeraftryk af hver nøgle, i en fil som kun du kan læse.',
							'En parret telefon kan kun det, siden viser. Den når ikke resten af OpenStentors styregrænseflade.'
						]
					},
					{ p: 'For at glemme telefonerne trykker du på »Glem de parrede enheder« i Indstillinger. Det sletter dem og lukker de åbne sider. For at stoppe alt slår du kontakten fra: Intet lytter mere.' }
				]
			},
			{
				id: 'problems',
				title: 'Hvis siden ikke åbner',
				blocks: [
					{
						ul: [
							'OpenStentor skal køre, med kontakten slået til.',
							'Telefonen skal være på samme netværk. Et gæste-wifi holder ofte sine enheder adskilt.',
							'Skriv adressen præcis, som Indstillinger viser den, med `http://` og ikke `https://`.',
							'En firewall på computeren kan blokere porten. Siger Indstillinger »Til, lytter ikke«, så vælg en anden port under »Port til fjernbetjening«.'
						]
					}
				]
			}
		],
		questions: [
			['Skal jeg have en app på telefonen?', 'Nej. Siden åbner i browseren, på Android og på iOS.'],
			['Virker det uden for hjemmet?', 'Nej. Det er lavet til en telefon på samme netværk som computeren og bør ikke åbnes mod internettet.'],
			['Kan nogen på mit wifi overtage konsollen?', 'Ikke uden koden, og en kode virker kun én gang. Men trafikken er ikke krypteret: Nogen på samme netværk kunne læse, hvad telefonen sender. Brug et netværk, du stoler på.'],
			['Kan RØDEs egen app det her?', 'Nej. RØDEs app har ikke en side til en telefon eller tablet og findes ikke til Linux.']
		]
	},

	radio: {
		slug: 'stream-konsollen-til-en-netradio',
		title: 'Stream konsollen til en netradio',
		seoTitle: 'Stream konsollen til en netradio',
		description: 'Send mixet fra en RODECaster Pro 2 til Icecast, SHOUTcast eller AzuraCast fra computeren med OpenStentor 0.7.0: én adresse, én test, og så i luften.',
		summary: 'Konsollens mix sendes til Icecast, SHOUTcast eller AzuraCast fra computeren: en adresse at indsætte, en test og så i luften.',
		lead: `Med ${NAME} 0.7.0 sender computeren mixet fra ${COMPATIBLE} til en radioserver: Icecast, SHOUTcast eller en AzuraCast-station. Lyden læses over USB-kablet, kodes på computeren og sendes derfra. Intet går gennem RØDEs sky, intet skrives til konsollen, og intet forlader computeren, før du trykker på »Gå i luften«. Det hele ligger på siden Udsendelse, under fanen Radio.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0. Den 18. december 2026 blev programmets forespørgsler sendt til en rigtig Icecast 2.4.4-server, og læsningen af AzuraCast-stationer blev sammenlignet med den offentlige demo. SHOUTcast er endnu ikke prøvet mod en rigtig server, og der er endnu ikke streamet et helt program fra en rigtig konsol.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Hvad du skal bruge',
				blocks: [
					{
						ul: [
							'Konsollen tilsluttet med USB, med USB-lyden slået til. Radioen sender konsollens hovedmix eller et mix, der er lavet på computeren, efter dit valg.',
							'`ffmpeg` med kodeken til det valgte format: `libmp3lame` til MP3, `libopus` til Opus, `aac` til AAC. På Fedora har pakken `ffmpeg-free` ingen MP3-koder: brug `ffmpeg` fra RPM Fusion. Mangler den, siger siden det.',
							'En kildeadgangskode: den fra Icecast- eller SHOUTcast-serveren eller den fra en DJ-konto i AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Angiv serveren: indsæt adressen',
				blocks: [
					{
						ol: [
							'Åbn Udsendelse og derefter fanen Radio. Så længe der ikke er angivet en server, står der »Angiv først din radios server herunder.«',
							'Vælg AzuraCast, Icecast eller SHOUTcast under »Hvor streamer du hen?« i serverens indstillinger.',
							'Indsæt den adresse, din radio har givet dig, i »Indsæt den adresse, du har fået«, og tryk på »Udfyld«. Felterne udfyldes af sig selv: typen, adressen, porten, mountpointet, brugeren og adgangskoden. Tryk på »Gem«.'
						]
					},
					{ code: 'icecast://source:kode@radio.eksempel:8000/live\nshoutcast://radio.eksempel:8000\nhttps://radio.eksempel/public/min_station' },
					{ p: 'Den tredje form, adressen på en AzuraCast-station, skifter indstillingerne til AzuraCast. Standardformatet er MP3 i 128 kbit/s i stereo: alle servere tager imod det, og alle afspillere kan spille det. Når serveren er gemt, er den en linje på listen »Servere«, med sin tilstand og knapperne »Rediger« og »Fjern«.' }
				]
			},
			{
				id: 'air',
				title: '2. Test, og gå så i luften',
				blocks: [
					{
						ol: [
							'Tryk på »Test forbindelsen« i serverens indstillinger. Programmet opretter forbindelse og afbryder den med det samme uden at sende noget og siger med ord, hvad serveren svarede. For SHOUTcast finder det også ud af, om serveren er version 1 eller 2.',
							'Tryk på »Gå i luften« øverst i fanen. Sidens øverste linje siger nu »I luften« med en knap »Stop«, der afslutter det.',
							'Tryk på »Stop« for at slutte. Hvis du lukker OpenStentor, stopper streamen også.'
						]
					},
					{ p: 'Tilstanden vises med ord: opretter forbindelse, live i 1:23 med 128 kbit/s, »Afvist: forkert adgangskode«, »Afvist: mountpointet er allerede i brug« eller »Serveren kan ikke nås. Prøver igen om 8 s«. Med flere servere sætter »Gå kun i luften på …« kun én af dem i luften.' }
				]
			},
			{
				id: 'mix',
				title: '3. Vælg, hvad der sendes',
				blocks: [
					{ p: 'Under »Mix«, også i enkel tilstand, sender radioen konsollens hovedmix. Den kan sende et mix, der er lavet på computeren, i stedet, for eksempel uden opkaldskanalen og med musikken lidt lavere: »Lav et mix til dette« laver et med radioens navn og sender det dertil, og [fanen Mix](guide:network#mixes) bruges til at forme det. Et niveau, der ændres i luften, følges med det samme uden afbrydelse. Alle serverne på listen får det samme mix.' },
					{ p: 'En [virtuel kanal](guide:virtual) kan også være radioens mix: dine mikrofoner, renset, uden padsene.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Med AzuraCast',
				blocks: [
					{
						ol: [
							'Lav en API-nøgle i AzuraCast under din konto. Indsæt den i »AzuraCast API-nøgle« sammen med panelets »AzuraCast-adresse«. Den opbevares i en fil, som kun du kan læse.',
							'Tryk på »Find mine stationer«, vælg en station og derefter det mountpoint, hvis »Format« du vil have. Streamen overtager dets format og bitrate.',
							'Åbn Streamers/DJs i stationen og tilføj en konto. Skriv dens navn og adgangskode i »Navn på DJ-kontoen« og »DJ-adgangskode«: AzuraCast lader ingen læse en DJ-adgangskode tilbage. Forbindelsen går til stationens DJ-port.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. I avanceret tilstand',
				blocks: [
					{
						ul: [
							'»Lydformat«: MP3, Opus eller AAC, og »Bitrate«. Opus lyder bedre ved lav bitrate, men kun Icecast tager imod det.',
							'»Tilføj endnu en server«: flere radioer på én gang. Der kører én kodning for hvert format og hver bitrate, delt af alle de destinationer, der bruger den.',
							'»Vis navnet på den lyd, der afspilles« lader navnet på lydbrættets lyd træde i stedet for »Programnavn«, mens den afspilles. »Programnavn«, som også er synligt i enkel tilstand, sendes som aktuelt nummer til de servere, der tager imod det. En Opus-stream får ingen titel.',
							'»Gå i luften, når konsollen starter optagelsen«, slået fra som standard: streamen starter med konsollens optager og stopper med den.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Når forbindelsen bryder',
				blocks: [
					{ p: 'En destination, der mister sin server, prøver igen efter 2, 4, 8 og 16 sekunder og derefter hvert 30. sekund. En forkert adgangskode eller et afvist format prøves ikke igen: siden viser det, og du retter det. Hvis konsollen forsvinder, eller `ffmpeg` stopper, stopper alt, og siden siger hvorfor.' }
				]
			},
			{
				id: 'safety',
				title: 'Adgangskoder',
				blocks: [
					{
						ul: [
							'Adgangskoderne og AzuraCast-nøglen opbevares i filer, som kun du kan læse, aldrig i en log eller en fejlbesked.',
							'Forbindelsen til radioserveren krypteres ikke af OpenStentor. En adgangskode, der sendes til en server over internettet, rejser i klar tekst, medmindre du når serveren gennem en tunnel. Icecasts TLS-port understøttes ikke.',
							'AzuraCast-nøglen går til den adresse, du har angivet: foretræk en `https://`-adresse.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows og macOS',
				blocks: [
					{ p: 'Radioen virker ens på de tre systemer: Konsollen læses gennem PipeWire på Linux og gennem konsollens lydenheder på Windows og macOS, skrevet og endnu ikke prøvet dér. Kører konsollen med 44,1 kHz, følger koderen dens frekvens. På macOS venter den første læsning på tilladelsen til at bruge mikrofonen.' }
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'Den 18. december 2026, mod Icecast 2.4.4: en kilde, der opretter forbindelse, et mountpoint, der allerede er i brug, afvist, en forkert adgangskode afvist, den ældre metode hos servere før 2.4 og titlen, der blev sendt.',
							'Listen over AzuraCast-stationer, sammenlignet med den fra den offentlige demo.',
							'Endnu ikke prøvet: SHOUTcast 1 og 2 mod en rigtig server, et helt program fra en rigtig konsol og radioen på Windows og macOS.'
						]
					}
				]
			}
		],
		questions: [
			['Går lyden gennem RØDEs sky?', 'Nej. Den læses over USB-kablet, kodes på computeren og sendes direkte til din radioserver.'],
			['Hvorfor mangler MP3 på Fedora?', 'Fedoras pakke `ffmpeg-free` har ingen MP3-koder. Installér `ffmpeg` fra RPM Fusion, eller vælg Opus, hvis din server er en Icecast.'],
			['Kan jeg streame til to radioer på én gang?', 'Ja, med »Tilføj endnu en server« i avanceret tilstand. To servere i samme format og med samme bitrate koster én kodning.'],
			['Kan jeg holde opkaldene ude af streamen?', 'Ja. Lav et [mix på computeren](guide:network#mixes) uden opkaldskanalen, og vælg det så under »Mix«.']
		]
	},

	network: {
		slug: 'del-lyden-paa-det-lokale-netvaerk',
		title: 'Del konsollens lyd på dit netværk',
		seoTitle: 'Del konsollens lyd på dit netværk',
		description: 'Lyt til en RODECaster Pro 2 på en telefon, et tv eller i VLC på samme netværk, eller send den til et kontrolrum over RTSP eller NDI, med OpenStentor 0.7.0.',
		summary: 'Et lytte-link til hver enhed i huset, et mix lavet til lejligheden og streams med lav forsinkelse til et kontrolrum: RTP, RTSP, NDI.',
		lead: `Med ${NAME} 0.7.0 deler computeren lyden fra ${COMPATIBLE} med netværkets andre enheder: en telefon, et fjernsyn, en anden computer, et kontrolrum. Alt er slået fra som standard, intet går ud på internettet, og intet skrives til konsollen. Det hele ligger på siden Udsendelse, under fanen Lokalt netværk: én linje for hver måde at lytte på, med sin kontakt, hvad det gør at slå den til og for hvem, sin tilstand med ord, sin adresse og »Kopiér adressen«.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0 ud fra projektets dokumentation og kode. Intet på denne side er endnu prøvet med en rigtig konsol, og NDI-udgangen er ikke prøvet nogen steder.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Lyt på en telefon eller i VLC',
				blocks: [
					{
						ol: [
							'Åbn Udsendelse, derefter fanen Lokalt netværk, og slå linjen »Lyt i en browser eller VLC« til.',
							'Tryk på »Indstillinger« på linjen og vælg »Kvalitet«: Normalt (MP3 i 128 kbit/s), Høj (MP3 i 320 kbit/s) eller Tabsfri (FLAC).',
							'Tryk på »Kopiér adressen« og åbn den på den anden enhed.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'En browser, VLC, mpv, Kodi eller et fjernsyn afspiller den, omkring et sekund bagud. Uden `/listen` åbner adressen en side med en afspiller og trinnene til VLC og OBS. I OBS: tilføj en mediekilde, fjern markeringen ved Lokal fil og indsæt adressen. Linjen siger, hvor mange der lytter: »Til, 3 lytter«.' },
					{ p: 'MP3, Opus, AAC og FLAC kræver `ffmpeg`; mangler det, siger siden, hvordan du installerer det. Første gang spørger Windows, om programmet må slippe igennem: tillad kun private netværk.' }
				]
			},
			{
				id: 'who',
				title: '2. Vælg, hvem der må lytte',
				blocks: [
					{
						ul: [
							'Som standard alle på dit netværk: »Alle på dit netværk«. En adresse fra internettet får aldrig svar.',
							'»Privat link« føjer en tilfældig nøgle til adressen: uden den høres intet. »Lav et nyt privat link« laver et andet, og den gamle adresse holder op med at virke.',
							'I avanceret tilstand: »Brugernavn og adgangskode« og »Kun disse adresser«, en liste over adresser eller intervaller.'
						]
					},
					{ p: 'En afvisning siger aldrig, hvilken kontrol der slog fejl. Telefonfjernbetjeningens side tilbyder kun »Lyt til mixet«, når lytningen ikke har nogen nøgle, ingen adgangskode og ingen liste.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Send et mix lavet på computeren',
				blocks: [
					{ p: 'Det, der sendes ud, behøver ikke at være konsollens mix. Fanen Mix på siden Udsendelse laver særskilte mix af multispor-kanalerne, så du sender præcis det, der er brug for, og lader kanaler ude. Det er ikke konsollens side Mix: der skrives intet dér.' },
					{
						ol: [
							'Tryk på »Tilføj et mix« i fanen Mix og giv det et »Navn«, for eksempel »Radio«.',
							'Bordet har en strimmel for hver af konsollens kanaler, navngivet som i programmet. En strimmels tast lyser, så længe kanalen er med i mixet; tryk på den for at tage kanalen ud eller sætte den ind igen. Flyt dens fader for niveauet; en måler følger hver kanal og mixet.',
							'Vælg mixet under »Mix« i en udgangs indstillinger. »Lav et mix til dette« gør begge dele på én gang: Det laver et mix opkaldt efter udgangen og sender det dertil.'
						]
					},
					{ p: 'I avanceret tilstand har hver strimmel også en panorering, og mixet har en kanals effekter (gain, lave, mellem og høje toner, højpasfilter, kompressor), en »Forsinkelse (ms)«, en mono- eller stereo-»Udgang« og en »Limiter« ved -1 dBFS, som du helst lader være slået til. »Lyt her« afspiller mixet på denne computer (Linux): Mikrofonerne er med, så brug hovedtelefoner. Et niveau, der flytter sig, følges inden for omkring ti millisekunder uden at afbryde udgangen. Kun skift mellem mono og stereo eller sletning af mixet genstarter det, der sender det.' }
				]
			},
			{
				id: 'channels',
				title: '4. I avanceret tilstand: send flere kanaler',
				blocks: [
					{ p: '»Hvad der sendes« tilbyder også »Hovedmix og faders 1 til 8« eller »En anden liste over kanaler«, skrevet med kommaer: `main,fader-1,fader-2`. Hvor mange kanaler der kommer igennem, afhænger af udgangen:' },
					{
						table: {
							head: ['Udgang', 'Kanaler'],
							rows: [
								['Lytning i MP3 eller AAC', 'højst 2'],
								['Lytning i Opus eller FLAC', 'højst 8'],
								['Lytning i WAV', 'lige så mange som på listen'],
								['Stream med lav forsinkelse', 'højst 64, 8 anbefales til AES67-modtagere'],
								['RTSP og NDI', 'lige så mange som på listen']
							]
						}
					},
					{ p: 'Kanalernes navne står i streamens beskrivelse, men de fleste afspillere ignorerer dem.' }
				]
			},
			{
				id: 'rtp',
				title: '5. En stream med lav forsinkelse til VLC og PipeWire',
				blocks: [
					{ p: 'Linjen »Lav forsinkelse til VLC og Linux« sender lyden ukomprimeret til en multicast-gruppe, omkring 100 ms efter konsollen, og annoncerer den hvert 5. sekund. PipeWire finder den på en anden computer, der lytter efter disse annonceringer.' },
					{ p: 'VLC kan ikke åbne denne stream fra en `rtp://`-adresse. Tre måder, vist på linjen, mens den kører:' },
					{
						ul: [
							'I VLC: Afspilningsliste, Lokalt netværk, Netværksstreams (SAP).',
							'»Gem en fil til VLC« skriver `OpenStentor.sdp` i din mappe Overførsler. I VLC: Medie, Åbn fil, vælg den.',
							'Når »Lyt i en browser eller VLC« også er slået til, er »Åbn i VLC« en adresse, du kan indsætte i Åbn netværksstream. Den har samme beskyttelse som de andre HTTP-adresser.'
						]
					},
					{ note: 'En multicast-stream kan ikke beskyttes: Hele netværket kan modtage den. I linjens indstillinger sender »Kun én computer (privat)« den til én enkelt adresse og annoncerer den ikke.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. En RTSP-stream til et kontrolrum',
				blocks: [
					{ p: 'Linjen »Til VLC og OBS« giver en adresse, som VLC, ffplay og OBS’ mediekilde (Lokal fil fravalgt) kan åbne. Lyden er ukomprimeret, kommer omkring 100 ms efter konsollen, og 8 afspillere kan lytte samtidig, højst 64. I avanceret tilstand kan port og sti ændres.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Blokerer netværket UDP, så bed afspilleren om TCP, for eksempel `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. »Kun disse adresser« og »Brugernavn og adgangskode« beskytter også RTSP, men adgangskoden rejser i klar tekst dér, og der findes intet privat link til den.' }
				]
			},
			{
				id: 'ndi',
				title: '7. NDI®-lyd til et kontrolrum (endnu ikke prøvet)',
				blocks: [
					{ p: 'Linjen »Til videoprogrammer« får konsollen til at dukke op i netværkets NDI-software: OBS med sit NDI-plugin, vMix, NDI Studio Monitor. Kilden bærer computerens navn efterfulgt af »Navn på NDI-kilden«, som du vælger i avanceret tilstand, for eksempel »STUDIO (OpenStentor)«.' },
					{
						ul: [
							'Den kræver GStreamer, dens NDI-plugin (`gst-plugin-ndi` i nogle distributioner) og NDI-runtime, installeret fra ndi.video. OpenStentor leverer aldrig NDI-biblioteket.',
							'Når en del mangler, siger siden hvilken, og kontakten forbliver slået fra.',
							'NDI kan ikke beskyttes med en adgangskode.'
						]
					},
					{ note: 'Denne udgang er skrevet ud fra dokumentationen til GStreamer-pluginnet, uden et NDI-plugin at prøve den med. NDI® er et registreret varemærke tilhørende Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows og macOS',
				blocks: [
					{ p: 'På Linux og på BSD med PipeWire virker alt. På Windows og macOS læses konsollen gennem sine lydenheder, én stream, som alle udgange deler: skrevet og endnu ikke prøvet dér. Netværksudgangene, mixene lavet på computeren og samtaleanlægget kræver konsollen på 48 kHz og siger det, når den kører på 44,1 kHz. På macOS venter den første læsning på tilladelsen til at bruge mikrofonen. »Lyt her« findes foreløbig kun på Linux.' }
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'Intet på denne side har endnu kørt med en rigtig konsol.',
							'Mangler at blive set med rigtige afspillere: RTSP-felterne i VLC, ffplay og OBS, annonceringen læst af VLC og filen til VLC, `ffmpeg`-indstillingerne for hvert format og NDI-udgangen med et rigtigt plugin.'
						]
					}
				]
			}
		],
		questions: [
			['Skal jeg bruge en app på telefonen?', 'Nej. Adressen åbnes i browseren, på Android og på iOS.'],
			['Går lyden ud på internettet?', 'Nej. Alt bliver på det lokale netværk. Åbn ikke disse porte på din router.'],
			['Hvor stor forsinkelse skal jeg regne med?', 'Omkring et sekund, når du lytter i en browser, omkring 100 ms for streamen med lav forsinkelse, RTSP og NDI og en snes millisekunder for [samtaleanlægget](guide:intercom).'],
			['Kan jeg lade en kanal være ude af det, der sendes?', 'Ja. Lav et [mix på computeren](#mixes) uden den kanal, og vælg det så under »Mix«.']
		]
	},

	intercom: {
		slug: 'samtaleanlaeg-med-et-kontrolrum',
		title: 'Tal med kontrolrummet over et samtaleanlæg',
		seoTitle: 'Tal med kontrolrummet over et samtaleanlæg',
		description: 'Tal med et kontrolrum eller en anden computer fra en RODECaster Pro 2, begge veje, over VBAN med OpenStentor 0.7.0: Voicemeeter eller en telefon-app.',
		summary: 'Konsollens lyd til et kontrolrum og kontrolrummets stemme på en kanal på konsollen, en snes millisekunder forsinket, over VBAN.',
		lead: `Med ${NAME} 0.7.0 taler ${COMPATIBLE} og et kontrolrum sammen begge veje på det lokale netværk, en snes millisekunder forsinket. Samtaleanlægget bruger VBAN, protokollen fra Voicemeeter og dets telefon-apps, og virker også mellem to computere, der har ${NAME}. Det ligger på siden Udsendelse, under fanen Lokalt netværk, med to linjer: »Tal med nogen i et andet rum« og »Hør nogen i et andet rum«.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0. VBAN-headeren blev den 18. december 2026 sammenlignet med VB-Audios specifikation, revision 13. At tale med Voicemeeter og VBAN-apps er endnu ikke prøvet, og det er samtaleanlægget med en rigtig konsol heller ikke.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Send lyden til kontrolrummet',
				blocks: [
					{
						ol: [
							'Åbn Udsendelse, derefter fanen Lokalt netværk, og find linjen »Tal med nogen i et andet rum«.',
							'Tryk på »Indstillinger« på linjen og skriv »Den anden computers adresse«. Der sendes intet, før der er en adresse, og en adresse på internettet afvises.',
							'Slå linjen til. Dens tilstand siger, hvor den sender hen: »Til, sender til …«.'
						]
					},
					{ p: 'Giv i avanceret tilstand et »Streamnavn« på 1 til 16 tegn: Den anden side skal forvente det samme navn. »Hvad der sendes« er som standard stereomixet. Det kan være en liste over kanaler eller et [mix lavet på computeren](guide:network#mixes), for eksempel et returmix til kontrolrummet uden musikken.' }
				]
			},
			{
				id: 'receive',
				title: '2. Hør kontrolrummet i konsollen',
				blocks: [
					{
						ol: [
							'Tryk på »Indstillinger« på linjen »Hør nogen i et andet rum« og vælg »Konsollens kanal«: Chat som standard. Kontrolrummets stemme har så sin egen fader på konsollen.',
							'»Modtag fra disse adresser«: er den tom, accepteres kun den adresse, der er skrevet på den anden linje.',
							'Slå linjen til. Den viser niveauet af det, der kommer ind: »Til, niveau … dB« eller »Til, venter på lyd«.'
						]
					},
					{ p: 'I avanceret tilstand er »Navn på den stream, der skal afspilles« det, kontrolrummet sender, og hvis lyden knitrer, kan du hæve »Buffer (ms)«: 20 som standard, fra 5 til 500. Der afspilles kun 48 kHz, og afspilningen lukker af sig selv efter et sekund uden noget indgående. På Linux ændrer den aldrig standardudgangen eller en anden stream.' }
				]
			},
			{
				id: 'other',
				title: '3. På den anden side',
				blocks: [
					{
						ul: [
							'Med Voicemeeter på Windows: i dets VBAN-vindue en indgående stream med denne computers adresse og det navn, du sender, og en udgående stream til denne computer under det navn, du afspiller, ved 48 kHz.',
							'Med en VBAN-telefon-app: de samme to navne og de samme to adresser.',
							'Med en anden computer, der har OpenStentor: de samme indstillinger, med navnene byttet om.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Hvad der beskytter samtaleanlægget',
				blocks: [
					{ p: 'VBAN har ingen adgangskode og er ikke krypteret. Listen over accepterede adresser og streamnavnet er den eneste beskyttelse, og en afsenders adresse kan forfalskes på et lokalt netværk: Hold samtaleanlægget på et netværk, du stoler på.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows og macOS',
				blocks: [
					{ p: 'På Linux afspilles stemmen i konsollen af `pw-cat`. På Windows og macOS afspilles den i den af konsollens lydudgange, hvis navn indeholder kanalens navn (Chat, System, Game, Music, Virtual A, Virtual B); passer ingen, viser siden de udgange, den kan se. Begge dele er skrevet, ikke prøvet dér, og kræver konsollen på 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'Pakkernes header, sammenlignet med revision 13 af VBAN-specifikationen: 28 bytes, samplingfrekvenserne i specifikationens rækkefølge, højst 256 samples og 1436 bytes pr. pakke, port 6980.',
							'Endnu ikke prøvet: Voicemeeter, telefon-apps og samtaleanlægget med en rigtig konsol.'
						]
					}
				]
			}
		],
		questions: [
			['Hvor stor forsinkelse skal jeg regne med?', 'En snes millisekunder på et lokalt netværk plus den buffer, du vælger.'],
			['Skal jeg bruge Voicemeeter?', 'Nej. Enhver VBAN-software kan bruges, en telefon-app eller en anden computer med OpenStentor.'],
			['Kan jeg bruge det over internettet?', 'Nej. En adresse på internettet afvises, og VBAN har hverken adgangskode eller kryptering.'],
			['Hvorfor knitrer kontrolrummets stemme?', 'Netværket kan ikke følge med. Hæv »Buffer (ms)« i avanceret tilstand, for eksempel til 40.']
		]
	},

	guest: {
		slug: 'tag-imod-en-gaest-paa-afstand',
		title: 'Tag imod en gæst på afstand',
		seoTitle: 'Tag imod en gæst på afstand',
		description: 'Få en gæst på afstand ind på en RODECaster Pro 2 med et VDO.Ninja-link eller med Discord eller Zoom, uden konto, med OpenStentor 0.7.0. Trin for trin.',
		summary: 'Et link til gæsten, hans stemme på kanalen Chat og et retur, hvor han hører alle undtagen sig selv. Med VDO.Ninja eller dit eget opkaldsprogram.',
		lead: `Med ${NAME} 0.7.0 kommer en gæst med fra sin browser via et enkelt link, uden konto og uden at installere noget, og hans stemme kommer ind på konsollens kanal Chat. Fanen Gæster på siden Udsendelse laver linket med VDO.Ninja, en gratis tjeneste med åben kildekode, eller lader dig bruge det opkaldsprogram, du selv vælger. CallMe og RØDEs sky bruges ikke.`,
		credit: `Skrevet af Baptiste Gosselin til ${NAME} 0.7.0 ud fra projektets dokumentation og kode. Linkene følger VDO.Ninjas dokumentation. Fanen er endnu ikke prøvet med en rigtig konsol.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Send ham et link',
				blocks: [
					{
						ol: [
							'Åbn Udsendelse, derefter fanen Gæster, og tryk på »Inviter en gæst«. Der laves et rum med et tilfældigt navn på 20 tegn.',
							'Kopiér »Link til din gæst« med »Kopiér« og send det i en besked. »Link kopieret« bekræfter det.',
							'Dit eget link åbnes i din browser. Tillad dens mikrofon.'
						]
					},
					{ p: 'Gæsten behøver kun linket: ingen konto, intet at installere. Der er ingen QR-kode.' }
				]
			},
			{
				id: 'console',
				title: '2. Send opkaldet til konsollen',
				blocks: [
					{
						ol: [
							'Så snart din browser afspiller lyd, dukker den op under »Send opkaldet til konsollen«. Hvis flere browsere gør det, så vælg den, der har dit link.',
							'Tryk på »Brug til opkaldet«.',
							'Tryk på »Stop« til sidst: Det, der var blevet erstattet, vender tilbage.'
						]
					},
					{ p: 'Browseren afspiller så på kanalen Chat, og gæsten høres på konsollen som enhver anden stemme. Den lytter til USB 1 chat, som indeholder alt undtagen gæsten: Han hører alle undtagen sig selv. Intet andet program flyttes.' },
					{ note: 'Konsollen skal være i dynamisk multispor-tilstand, som for resten af lydrutningen. Fanen Kontrol på siden Computer siger hvordan.' }
				]
			},
			{
				id: 'own',
				title: 'Med dit eget opkaldsprogram',
				blocks: [
					{ p: '»Ring op med dit eget program« viser de programmer, der har lyd: Discord, Zoom, Jitsi eller en telefon forbundet via Bluetooth. Vælg dit og tryk på »Brug til opkaldet«. OpenStentor står kun for rutningen ovenfor; selve opkaldet bliver i programmet.' }
				]
			},
			{
				id: 'terminal',
				title: 'Fra en terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'Den første kommando skriver gæstens link, så dit, og åbner dit. Den anden skriver dem kun ud.' }
				]
			},
			{
				id: 'privacy',
				title: 'Hvad der forbliver privat',
				blocks: [
					{
						ul: [
							'Stemmerne går fra browser til browser. VDO.Ninjas servere hjælper de to browsere med at finde hinanden og videresender lyden, når der ikke er nogen direkte vej.',
							'Rummets navn er den eneste hemmelighed: Alle, der har linket, kan komme ind. Giv det kun til din gæst, og tryk på »Nyt rum« for at ændre det.',
							'Hverken CallMe, RØDEs sky eller nogen registrering bruges.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Hvad der er kontrolleret',
				blocks: [
					{
						ul: [
							'Linkenes parametre (`room`, `director`, `showdirector`, `audioonly`, `novideo`) er dem, VDO.Ninja dokumenterer.',
							'Endnu ikke prøvet: fanen med en rigtig konsol, rutningen til Chat og USB 1 chat og et helt opkald.'
						]
					}
				]
			}
		],
		questions: [
			['Skal gæsten installere noget?', 'Nej. En nyere browser og linket er nok.'],
			['Skal jeg have en VDO.Ninja-konto?', 'Nej. VDO.Ninja beder ikke om nogen konto, hverken fra dig eller fra gæsten.'],
			['Hvorfor hører gæsten et ekko?', 'Hans browser lytter ikke til USB 1 chat. »Brug til opkaldet« indstiller det for det valgte program; tjek, at det er den browser, der har dit link.'],
			['Kan jeg bruge Discord i stedet?', 'Ja. Vælg Discord under »Ring op med dit eget program«: Stemmen kommer ind på Chat på samme måde.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides: RØDECaster Pro II og din computer' };
