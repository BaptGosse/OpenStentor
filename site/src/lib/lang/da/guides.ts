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
		modified: '2026-12-16',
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
							'Det kan også afspille en kopieret optagelse og eksportere spor som FLAC eller MP3 med ffmpeg.'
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
		modified: '2026-12-17',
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
					{ p: 'Siden Computer har en kolonne for hver udgang på konsollen, i farven fra dens fader. Hvert åbent program har et kort dér med sin lydstyrke og sin mute. Træk kortet over i en anden kolonne, eller brug dets menu. Med »Altid her« vender programmet næste gang tilbage til den samme fader. Hvis et program insisterer på sin egen enhed, står det på dets kort, sammen med den indstilling, du skal ændre.' },
					{ note: `At flytte et program er endnu ikke tjekket med en rigtig ${COMPATIBLE}. OpenStentor flytter ikke noget, før du beder om det.` }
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
		title: 'Optag hver fader på sit eget spor i OBS',
		seoTitle: 'Optag hver fader på sit eget spor i OBS',
		description: 'Optag hver fader på en RODECaster Pro 2 på sit eget spor i OBS på Linux med PipeWire: den USB-tilstand, du skal vælge, og konsollens ti indgange.',
		summary: 'Konsollens ti stereoindgange i PipeWire, og hvordan du bruger dem i OBS. OBS-delen er endnu ikke prøvet.',
		lead: `På Windows og macOS giver RØDEs driver OBS hver fader på ${COMPATIBLE} som en egen indgang. På Linux gør PipeWire det uden driver: hver fader er en stereoindgang. Navnene og USB-kanalerne her er optaget på en rigtig konsol, men OBS er endnu ikke prøvet med dem.`,
		credit: `Skrevet af Baptiste Gosselin, tjekket den 16. december 2026 på en ${COMPATIBLE} med firmware 1.7.7. PipeWire-grafen, der er brugt her, blev optaget med PipeWire 1.6.12. Distributionen og kernen på den maskine blev ikke noteret.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Sæt konsollen i multitrack-tilstand',
				blocks: [
					{ p: 'Slå multitrack til, og vælg den udvidede USB 1-indgang i konsollens USB-indstillinger (Outputs, Multitrack, USB, ifølge RØDEs vejledning). Konsollen kommer tilbage på USB-bussen med et andet id. Tjek det:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Du skulle se `19f7:0094`: multitrack til, pre- eller post-fader, med den udvidede indgang. Optagelsen er lavet i denne tilstand. Pre-fader og post-fader er ikke sammenlignet. I de tre andre tilstande (`0037`, `0092`, `0078`) hedder enhederne måske noget andet.' },
					{ p: 'RØDE dokumenterer en multitrack-stream med 16 kanaler til sine drivere på Windows og macOS: mixet, de fire XLR- eller TRS-indgange, Bluetooth, padsene, så USB Main, USB Chat og USB Secondary. Ifølge RØDEs udgivelsesnoter følger multitrack siden firmware 1.7.3 mixerens opbygning. Indgangene herunder er optaget i PipeWire med firmware 1.7.7, og deres opbygning er en anden end den med 16 kanaler.' }
				]
			},
			{
				id: 'inputs',
				title: '2. De ti indgange',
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
				id: 'obs',
				title: '3. I OBS (endnu ikke prøvet)',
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
					{ p: 'RØDE har også en side om OBS og multitrack, skrevet til Duo og dens driver på Windows og macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Hvad der ikke er prøvet',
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
			}
		],
		questions: [
			['Kan jeg optage hver fader på en RODECaster Pro 2 på sit eget spor i OBS på Linux?', 'Det burde virke, for PipeWire viser hver fader som en egen stereoindgang, og OBS kan tage dem én ad gangen. Disse indgange er optaget på en rigtig konsol, men OBS er endnu ikke prøvet.'],
			['Har jeg brug for RØDEs driver til virtuelle enheder på Linux?', 'Nej, den driver er til Windows og macOS. På Linux er indgangene almindelige USB-kanaler, som PipeWire finder af sig selv.'],
			['Hvorfor ser jeg ikke ti indgange?', 'Tjek, at `lsusb -d 19f7:` viser `19f7:0094`, altså multitrack til med den udvidede indgang, og at kortet står på sin profil `HiFi` ([tjekkene](guide:detect)). De andre tilstande er ikke optaget.'],
			['Hvilken indgang er hele mixet?', '»RODECaster Pro II Main«, konsollens udgang Main, på USB-kanal 1 og 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides: RØDECaster Pro II og din computer' };
