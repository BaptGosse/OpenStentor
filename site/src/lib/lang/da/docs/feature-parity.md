# Ligestilling i funktioner med RØDEs officielle værktøjer

Denne side viser, hvad RØDECaster Pro II (og dens mindre søster, RØDECaster Duo) kan, gennem sin egen
berøringsskærm og gennem RØDEs skrivebordsprogram, og hvor meget af det OpenStentor dækker i dag. Den er skrevet ud fra
RØDEs offentlige brugervejledninger, hjælpeartikler og udgivelsesnoter til firmwaren (kilder og talværdier i
[reference-values.md](reference-values.md)). Den gengiver ikke RØDEs tekst.

Sådan læses kolonnerne:

- **Hvor officielt**: `console` (kun berøringsskærm og knapper), `app` (kun det officielle skrivebordsprogram), `both`.
- **Siden FW**: den første firmware, der har funktionen, når RØDE dokumenterer det; `1.0.0` betyder »fra lanceringen«;
  en bindestreg betyder, at kilderne ikke siger det.
- **OpenStentor i dag**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` eller `n/a`, vurderet ud fra koden og testbogen.
  `yes` betyder set virke på en rigtig konsol. `yes (sim)` betyder skrevet
  og brugbart med den indbyggede simulerede konsol, men endnu ikke bekræftet på en rigtig. Testene er skrevet, men er endnu ikke
  kørt, så `(sim)` betyder ikke testet. `partial` siger i Noterne, hvad der mangler. Betragt denne kolonne som et øjebliksbillede: koden ændrer sig hurtigt.
- Punkter, som kun det officielle værktøj kan klare af natur, er mærket **out of scope** med en henvisning til det officielle værktøj.

Navne: RØDE kalder nu sit skrivebordsprogram »RØDECaster App« (indført med app 2.0.94, maj 2025). Ældre vejledninger
og nogle sider siger stadig »RØDE Central«, som i dag er navnet på RØDEs separate program til flere produkter.

## 1. Indgange og mikrofoner

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Fire XLR/TRS-kombiindgange (mikrofon, line, instrument) | both | 1.0.0 | yes (sim) | Listen over indgange og hver indgangs tilstand læses; se rækkerne nedenfor for det, der kan skrives. |
| Mikrofongain i dB (trin op og ned) | both | 1.0.0 | yes (sim) | Forforstærkerens område er 0 til 76 dB. |
| Fantomstrøm (48 V) til og fra | both | 1.0.0 | yes (sim) | |
| Mikrofontype (»mic locker«: niveau og klang for hver mikrofon) | both | 1.0.0 | yes (sim) | De elleve typer, som konsollen tilbyder, kan vælges. |
| Tilstandene universal dynamisk / kondensator, Line-in og Instrument | both | 1.0.0 | yes (sim) | Gain og behandlingens tilstand huskes for hver indgangstype siden 1.2.0. |
| Vending af fase (polaritet) | console | - | yes (sim) | Ikke dokumenteret i den offentlige vejledning. |
| Stereokobling af nabo-indgange (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | Det koblede par panoreres helt til venstre og højre, to målere pr. fader. |
| Kanalfarve | both | 1.0.0 | yes (sim) | |
| Egne kanalnavne | console | - | partial | Du kan give en kanal et navn fra titlen på siden Kanaler; navnet bliver på denne computer, for hver konsol og hver kanal, og skrives aldrig til konsollen. Det vises, så længe kanalen afspiller den kilde, det blev givet til; tømmer du det, kommer kildens navn tilbage. |
| Bluetooth-kanal (én enhed ad gangen) | both | 1.0.0 | yes (sim) | Gain/trim aktiv siden 1.1.2. |
| Kanalerne USB 1 Main, USB 1 Chat og USB 2 | both | 1.0.0 | yes (sim) | Kilden kan vælges, og dens niveau kan indstilles. |
| Trådløse kanaler: indbyggede RØDE Series IV-modtagere (to på Pro II, én på Duo) | both | 1.2.0 | partial | En trådløs kanal kan gives til en fader. Indstillinger, Trådløse mikrofoner, og siden Kanaler viser hver modtagers sender: forbundet eller ej, batteri, mutet og optagelse, så vidt konsollen sender dem. Der er endnu ikke læst noget fra en rigtig sender, så betydningen af disse værdier er den bedste læsning af deres navne (se [values.md](protocol/values.md), afsnit 2.4). Navnet på en sender sendes ikke: kun dens model, og det er en sandsynlig læsning. |
| Par en ny trådløs sender eller fjern parringen, status (forbindelse, optagelse, mute, batteri) | both | 1.2.0 | partial | Status læses, aldrig skrives. Parring og afkobling sker på konsollen. Serienumre er skjult, til du beder om dem, og kommer aldrig i en log eller en eksport. Signalværdierne vises i avanceret tilstand, som de sendes: deres skala kendes ikke. |
| Styring af en trådløs PRO-sender fra konsollen | console | 1.3.2 | no | |
| Modtager til Wireless GO II / GO (Gen 3) / ME / PRO på USB 2 som en ekstra stereokanal | both | 1.5.0 | no | |
| Modtager til Wireless MICRO CAMERA på USB 2 | both | 1.6.5 | no | |
| RØDE USB-mikrofoner på USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | Konsollens egen behandling gælder ikke for dem; mikrofonens egen behandling styres fra kanalskærmen. USB-mikrofoner fra andre fabrikanter understøttes ikke af RØDE. |
| CallMe-kanaler (gæster på afstand) som mixerindgange | both | 1.6.3 | partial | Opkaldskanaler kan tildeles en fader, og deres niveau kan indstilles. Se afsnit 9. |
| Indgange fra virtuelle enheder (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | På Linux flytter siden Computer programmer over på dem. |
| 3,5 mm TRRS-headsetindgang (kun Duo) | console | Duo launch | yes (sim) | Deler mixet Headphones 1. |

## 2. Kanalbehandling

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Behandling til og fra pr. kanal (alle kanaler undtagen SMART pads) | both | 1.0.0 | yes (sim) | Rettet i 1.3.3: behandlingen blev ved med at være slået til efter genstart, når den var slået fra. |
| Enkel editor (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | Den viste skala er antaget og skal bekræftes på udstyret. |
| Avanceret editor, én side pr. APHEX-processor, visning i realtid | both | 1.0.0 | yes (sim) | Der tegnes kurver for equalizeren, filteret, gaten, de-esseren og kompressoren. Gain reduction vises ikke: konsollen sender ingen værdi for den (se rækken om Broadcast-måling). |
| Højpasfilter | both | 1.0.0 | yes (sim) | Nogle flag for udvidet område har ukendt betydning. |
| Noise gate (threshold, attack, hold, release, range, hysteresis) | both | 1.0.0 | yes (sim) | Enhederne i visningen kalibreres stadig. Mærkater rettet i 1.0.6. |
| De-esser (dæmper hvislelyde) | both | 1.0.0 | yes (sim) | |
| Kompressor | both | 1.0.0 | yes (sim) | Håndteringen af ratio rettet i 1.6.3 og 1.7.0. Visningskurven for ratio er ikke bekræftet. |
| Parametrisk EQ med tre bånd (low shelf, mid bell, high bell, gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Støjproblem rettet i 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Pan | both | 1.0.0 | yes (sim) | Stereokoblede kanaler panoreres helt ud til siden. |
| Forudindstillinger for behandling: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | Valget af forudindstilling skrives; forudindstillinger bliver ikke nulstillet ved nyt show før 1.0.8. |
| Gem og slet egne forudindstillinger for behandling | console | 1.0.0 | partial | Dine presets gemmes på computeren, ikke på konsollen. |
| Effekter, der altid er slået til på kanalen: rumklang og ekko | console | 1.0.0 | yes (sim) | Rumklang og ekko findes i trinnet Effects på siden Channels. |
| Måler for gain reduction, vist i målertilstanden Broadcast | console | 1.0.0 | no | Intet at tegne: konsollens tilstand har kun niveau- og peakmålere, og intet dokument om protokollen nævner en værdi for det, kompressoren, gaten eller de-esseren tager væk. Vises ikke frem for at blive opfundet. Testbogen (E05-40) spørger en konsol om den. |
| Finjustering af stemmeeffekter | console | 1.0.9 | yes (sim) | Trinnet Effects på siden Channels har dem. |

## 3. Fadere og mix

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Seks fysiske fadere og tre virtuelle fadere (Pro II); fire plus tre (Duo) | both | 1.0.0 | yes | Faderes aktuelle placeringer, farver og mute vises. |
| Tildel enhver indgang til enhver fader; opsætning med træk og slip | both | 1.0.0 | partial | Kilden til en kanal vælges på siden Kanaler. “Ordn kanalerne” (knappen øverst på siden) viser faderne i rækkefølge sammen med de kilder, der ikke ligger på nogen: Træk en kilde eller en fader hen på en fader for at lægge den dér eller bytte plads, slip en fader på listen for at frigøre den, eller vælg én og derefter, hvor den skal hen, også med tastaturet. Der skrives intet, mens du ordner: Ændringerne står på en liste (“Fader 3: Music i stedet for Game”), en kilde, der ville blive hørt, så snart den kommer, bliver varslet før anvendelsen (en fader, der er oppe, en hvis position konsollen ikke oplyser, en kanal i aflytning, en kilde med eget niveau i en mix), derefter skrives trinnene ét ad gangen i en rækkefølge, der aldrig beder om en kilde på to fadere; det stopper, hvis en kilde i mellemtiden ændres på konsollen, og resultatet sammenlignes med hele konsollens tilstand, før det meldes som udført. Kun kilden flytter sig: Siden siger, at gate, EQ, kompressor, de-esser, preset, pan og mute bliver hos faderen. Ét Fortryd med samme spørgsmål bringer den tidligere ordning tilbage, og efter et stop halvvejs kan den bringes tilbage i udkastet. Ordninger kan gemmes under et navn for hver konsol, og “som på en ny konsol” tilbydes til Pro II og Duo (vejledninger). Skrevet; endnu ikke prøvet i simulatoren eller på en rigtig konsol. |
| Styring af faderniveau fra computeren | app | - | yes | Set på de virtuelle fadere. Niveauet på en fysisk fader kan først skrives, når du har slået det til i indstillingerne. |
| Mute pr. kanal | both | 1.0.0 | yes | Fra siden Console, siden Mixes og kommandolinjen. |
| Listen (solo) pr. kanal, efter eller før fader | both | 1.0.0 | yes | Solo høres kun på Headphones 1. |
| Back-channel ved at trykke på Listen og Mute samtidig | console | 1.0.0 | no | |
| Niveaumålere: Default eller Broadcast (dBFS plus gain reduction) | console | 1.0.0 | partial | Stilen kan vælges i Indstillinger; gain reduction vises ikke, konsollen sender ingen værdi for den. |
| Markeringer for unity gain, visning af »fader på nul« | console | 1.0.5 | yes (sim) | På de fadere, der er tegnet i Mix og Computer og på siden Konsol: det lange mærke står ved 0 dB og et andet står over for det; begge bliver tykkere, når faderknappen står på 0 dB, og det laveste mærke bliver langt og rødt, når faderen står i bund. Der skrives intet. |
| Encoder: et tryk skifter mellem monitorudgange og virtuelle kanaler, et langt tryk mute'r den valgte virtuelle kanal | console | 1.0.5 / 1.0.6 | no | Kun en handling på selve udstyret. |
| Eget undermix pr. udgang: niveau pr. kanal, kobling til hovedmixet med forskydning, mute | both | 1.0.8 | yes (sim) | Niveau, kobling til hovedmixet og mute indstilles i matrixen på siden Mixes. |
| Mix-minus pr. udgang (slået til som standard for USB Chat, USB 2 og CallMe) | both | 1.0.0 | yes (sim) | Hver udgang kan udelade sin egen kilde. |
| Valget Main Mix pr. udgang (standard for hovedtelefoner siden 1.1.2) | both | 1.1.2 | yes (sim) | |
| Egen routing for USB 1 Main, USB 1 Chat, USB 2 og Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (styring af dybde, gælder også lydkanaler) | console | 1.3.2 / 1.3.3 | yes (sim) | Duckerens dybde kan indstilles på siden Mixes. |
| Nødmute | console | - | partial | Kun læsning. |

## 4. Udgange og aflytning

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Fire hovedtelefonudgange (Pro II), to (Duo), uafhængige hardwareknapper til niveau | console | 1.0.0 | partial | Niveauer læses. |
| Hovedtelefontype: høj eller lav følsomhed | both | 1.0.0 | yes (sim) | Optimerer gain staging. |
| Hovedtelefonernes mixtilstand (Main Mix som standard; eget) | both | 1.1.2 | yes (sim) | |
| Balanceret stereoudgang til monitor (højttaler) med encoder til niveau | console | 1.0.0 | partial | Niveauet følger konsollens encoder; mute, automatisk mute og fast niveau kan indstilles. |
| Automatisk mute af monitoren, når en mikrofonfader er oppe | both | 1.0.0 | yes (sim) | Automatisk mute udløses kun af mikrofonfadere siden 1.0.4. |
| Automatisk mute af Bluetooth-udgangen | both | 1.0.4 | yes (sim) | |
| Fast monitorudgangsniveau (line-niveau) | both | 1.0.0 | yes (sim) | |
| Styring af udgangsniveau for monitor og Bluetooth på skærmen til afspilning af optagelser | console | 1.0.5 | no | |
| Master Compellor (kompressor på udgangene for Main Mix) | both | 1.0.0 | yes (sim) | Anvendt på hovedmixets optagelsesfiler siden 1.3.2. |
| Forsinkelse af udgang, 0 til 2 s, i trin på 1 ms (knapper på 100 ms) | both | 1.0.0 | partial | Forsinkelsen af hovedmixet går på millisekundet eller med taster på 100 ms, fra 0 til 2 s. Konsollen har kun én forsinkelse (`masterDelayOn`, `masterDelaySeconds`), og ingen egenskab for nogen anden udgang er kendt, så der er ingen forsinkelse pr. udgang at tilbyde. |
| Skift mellem stereo og multitrack på USB 1 Main | both | 1.0.5 | yes (sim) | Konsollen afbrydes et øjeblik, når det ændres; OpenStentor spørger først. |
| Udvidet USB 1-indgangstilstand (virtuel enhed) | both | 1.3.4 | partial | Funktion i driveren til Windows og macOS. På Linux laver kontakten »Tilbyd hver kanal til andre programmer« (siden Computer, nederst under Virtuelle kanaler) en virtuel mikrofon til hovedmixet og til hver fader, der bærer en kilde, navngivet som i programmet, med en knap, der kopierer navnet. Skrevet, endnu ikke prøvet; se [platforms.md](platforms.md#channels-offered-to-other-software). |
| Listen-tilstand (pre/post-fader) | both | 1.0.0 | yes (sim) | |

## 5. SMART pads (alle typer)

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| 8 pads pr. bank, 8 banker (64 handlinger) på Pro II; 6 pads, 48 handlinger på Duo | both | 1.0.0 | yes | Skift af bank og liste over pads. |
| Navne og farver på pads | both | 1.0.0 | yes (sim) | |
| Ryd en pad, skift padtype | both | 1.0.0 | yes (sim) | |
| Padindstillinger ryddes ved skift af bank (adfærd) | console | 1.0.5 | n/a | |
| Lydpad: tildel en WAV- eller MP3-fil | both | 1.0.0 | yes | Via overførselstilstand; konverterer til 48 kHz 24-bit stereo-WAV med ffmpeg. |
| Lydpad: eksporter lyden til computeren | app | 1.0.0 | yes (sim) | Gemt helt eller beskåret ved sine grænser. |
| Afspilning af lydpad: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Lydpad: Loop (ikke i One Shot) | both | 1.0.0 | yes (sim) | |
| Lydpad: Replay eller Continue (i Toggle) | both | 1.0.2 | yes (sim) | |
| Lydpad: beskær start og slut, ind- og udtoning, skubber | both | 1.0.0 | yes (sim) | Egen side. |
| Lydpad: trim (gain) pr. pad | both | 1.3.2 | yes (sim) | Trim bevares over genstarter siden 1.4.4. |
| Lydpad: optag direkte på en pad fra mixeren | console | 1.0.0 | yes | Computeren optager fra hovedmixet, én kanal eller computerens egen lyd og lægger det derefter på padden. Linux først. |
| Lydpad: routing til back-channel, også CallMe | both | 1.6.4 | no | |
| Effektpad: vælg én mikrofonkanal (én pr. pad siden 1.1.1) | both | 1.1.1 | yes (sim) | Fire mikrofoner og to trådløse kanaler kan vælges. |
| Effektpad: Latching eller momentary | both | 1.0.0 | yes (sim) | |
| Effektpad: rumklang (low cut, high cut, størrelse/type) | both | 1.0.0 | partial | Mængde, low cut og high cut kan indstilles. Størrelsen vælges blandt konsollens fem, kaldt 1 til 5, fordi navnene ikke kendes; den ligger bag Under afprøvning. |
| Effektpad: ekko (niveau, low cut, high cut, forsinkelse op til 1 s, decay) | both | 1.0.0 | yes (sim) | |
| Effektpad: megafon (intensitet) | both | 1.0.0 | yes (sim) | |
| Effektpad: robot (tre stemmetyper, niveau), stemmeforvrængning, pitch shift (grov og fin, plus eller minus 12 halvtoner) | both | 1.0.0 (more control 1.0.9) | partial | Robot, stemmeforvrængning og pitch shift kan indstilles. De tre robottyper vælges bag Under afprøvning, kaldt 1 til 3, fordi navnene ikke kendes. Robotniveauet vises, og padeditoren ændrer det aldrig, fordi dets betydning kun er gættet; at kopiere, flytte eller bytte en pad, en ny effektpad, en board-import og en gendannelse tager dets værdi med, og en board-import afviser en værdi uden for egenskabens område. |
| Mixerpad: Censor (standardbip eller egen indspillet lyd, latching eller momentary, niveautrim siden 1.6.9) | both | 1.0.0 | partial | Bippets niveau og tilstand kan indstilles; din egen lyd vælges på konsollen. |
| Mixerpad: Trash Talk (afbryder tilførslen til kanalerne for mix-minus USB og Bluetooth) | both | 1.0.0 | yes (sim) | |
| Mixerpad: Fade In/Out (tider for udtoning, valget Exclude Host) | both | 1.0.0 | yes (sim) | |
| Mixerpad: Back Channel (vælg de kilder, der deltager) | both | 1.0.0 | yes (sim) | De kilder, der hører dig, mens der holdes på paden, kan afkrydses. |
| Mixerpad: Ducking | both | 1.0.0 | yes (sim) | |
| Udløserpad: MIDI-meddelelse (CC eller Note, nummer, kanal, værdi, on / off / both) | both | 1.0.0 | yes (sim) | MIDI-tildelingen begynder på kanal 1 siden 1.0.8. |
| Udløserpad: afspil en lyd på computeren | none | - | partial | Editoren af en udløserpad har “På denne computer”: en lyd fra biblioteket, udgangen (den sædvanlige eller en kanal på konsollen, Linux), lydstyrken (Linux og macOS), toggle, one shot eller hold, og stop alt. Ikke en officiel funktion. Endnu aldrig hørt på en rigtig konsol. |
| Udløserpad: tastaturgenvej | none | - | partial | Genvejen optages ved at trykke på den. Den trykkes gennem skrivebordets RemoteDesktop-portal (GNOME, KDE), som spørger én gang, eller af selve systemet på Windows, macOS (tilladelse til hjælpemidler) og X11-skriveborde uden portal; Wayland uden portal kan ikke trykke på den, og siden siger det. Skrevet, endnu ikke prøvet på Windows og macOS. Ikke en officiel funktion. |
| Udløserpad: kør en kommando eller en handling i OpenStentor | none | - | yes (sim) | Indstilles fra padden; bindingen er den fra Indstillinger, MIDI-bindinger. Virker kun, mens OpenStentor kører. |
| Quick Dial-pad (CallMe, med visning af opkaldets tilstand siden 1.7.0) | both | 1.6.5 | partial | Telefonbogsposten og opkaldspladsen kan indstilles. |
| Videopad (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) i Sync-tilstand | console | 1.7.3 | yes (sim) | Handlingen og dens indgang eller bogstav kan vælges. |
| Afspilningens fremdrift for en pad vist på skærmen | console | - | yes (sim) | En bjælke løber langs foden af padden, mens dens lyd afspilles, på siden Pads og på siden Konsol, fra `padProgress`. Der skrives intet. Det vides ikke, om en rigtig konsol sender denne værdi, mens en lyd afspilles: testbogen (E07-116) undersøger det. |
| Kopier, flyt, importer og eksporter en hel bank | none | - | yes (sim) | Import forbliver slået fra, indtil du slår den til i Settings. |

## 6. Optagelse og lager

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Optag til microSD (SDHC/SDXC) og til et USB-C-drev samtidig | console | 1.0.0 | partial | Volumener, ledig plads og mål læses. |
| Kortets tilstand og sikker udskydning af SD-kortet | app | - | partial | En tilstandslinje (ledig plads, filsystem, fejl, som computeren kan læse uden at skrive) og »Skub kortet ud«, når konsollen låner det ud. Skrevet, ikke prøvet på en rigtig konsol. |
| Formater / slet et kort eller drev | console, app | 1.0.0 | no | Udeladt med vilje, indtil hver skrivning er forstået. |
| Start, stop, pause med REC-knappen; to knaptilstande (pause ved kort tryk eller stop ved kort tryk) | console | 1.0.0 | yes (sim) | Start, pause, genoptag og stop fra siderne Console og Recordings. |
| Mindste længde på en optagelse er 3 s | console | - | n/a | |
| Sæt en markør under optagelse (tryk på tælleren; pause sætter også en siden 1.0.2, i optagelser lavet på pause siden 1.6.3) | console | 1.0.2 | yes (sim) | Der kan sættes markører under optagelsen. |
| Multitrack på microSD / USB: fra, pre-fader eller post-fader | both | 1.0.0 | yes (sim) | |
| Spring behandlingen over i multitrackfiler | console | 1.0.0 | yes (sim) | Filen med hovedmixet er stadig behandlet. |
| Multitrackindholdet følger mixerens opsætning af kanaler (CallMe og Wireless med) | console | 1.7.3 | no | CallMe-kanaler er ikke med i USB-multitrack. |
| Liste over optagelser og afspilning på enheden, spring på 15 s og 30 s, spring mellem markører | console | 1.0.0 | partial | På konsollen: listen, afspilning og stop. På kopierne: afspilning fra et vilkårligt sted, spring på 15 og 30 sekunder, 1x til 2x, markører. |
| Ikke-destruktiv beskæring og ind- og udtoning på enheden | console | 1.0.0 | partial | Gøres på kopierne på computeren, som aldrig ændres: klippene anvendes ved eksporten. |
| Slet optagelser (på konsollen eller fra programmet) | both | 1.0.0 | yes | En kopi på computeren kommer i papirkurven. Sletning på konsollen spørger først, nævner optagelserne og siger, at det ikke kan fortrydes (bekræftet på en konsol, 18. dec. 2026). |
| Hent optagelser fra SD-kortet | app | 1.0.0 | yes (sim) | Hver fil kontrolleres, efter den er kopieret. |
| Eksport med forudindstillinger til platforme eller eget format, samplingfrekvens, bitrate, lydstyrke; beskæring; eksport af mange filer | app | - | partial | WAV, FLAC, MP3, AAC eller Opus, med den lydstyrke, podcasts eller videosider beder om, med klip, cover og kapitler; i avanceret tilstand kan samplingfrekvensen være 44,1 eller 48 kHz (som optaget som standard; Opus er altid 48 kHz, og MP3 aldrig over 48 kHz). |
| USB-multitrack til en DAW: 16 kanaler | both | 1.0.0 | partial | På Linux viser PipeWire enheden som én indgang med 20 kanaler (16 i det ældre layout), hvis porte hedder `AUX0` og så videre; i en DAW står der så »Line 3«. OpenStentor kan tilbyde hver kanal som sin egen mikrofon med navn (se den udvidede tilstand ovenfor). Skrevet, endnu ikke prøvet. |
| REC-knappen sender MIDI CC 17 (kanal 1) for at starte en DAW | console | 1.0.0 | no | |
| Upload optagelser til RØDECaster Studio | both | 1.8.0 beta | out of scope | RØDEs skytjeneste; out of scope. |

## 7. Shows (øjebliksbilleder af opsætningen)

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Eksporter hele opsætningen som et show til microSD eller USB-drev | console | 1.0.0 | yes | OpenStentor gemmer i stedet på computeren og fjerner adgangsoplysninger. |
| Importer et show | console | 1.0.0 | partial | OpenStentor gendanner de shows, det selv har gemt; gendannelse forbliver slået fra, indtil du slår den til. |
| Nyt show med opsætningsguiden; bevarer mute og solo (1.0.2) | console | 1.0.0 | n/a | Sker på konsollen: OpenStentor opretter, sletter eller nulstiller aldrig et show dér. Opsætningsguiden siger det og tilbyder at gemme konsollen, som den er nu. |
| Opsætningsguide (sprog, tid, firmware, hovedtelefoner, mixerens opsætning) | console | 1.0.0 | partial | En opsætningsguide i OpenStentor i seks trin, som hvert kan springes over: programmets sprog og tema, konsollen med model og firmware, mikrofonerne med 48 V og gain-assistenten, hovedtelefonmodellerne, ordningen af faderne, derefter det, der er indstillet, og et forslag om at gemme et show. Den åbner af sig selv én gang, ved første start med en konsol, som denne computer ikke har set, og fra Indstillinger og Om. Den skriver kun gennem de andre siders betjeningselementer med deres spørgsmål og deres Fortryd. Konsollens sprog og klokkeslæt indstiller den ikke. Endnu ikke set på en rigtig konsol. |
| Kompatibilitet med shows eksporteret fra ældre firmware | console | 1.0.7, 1.6.4 | n/a | Skal håndteres, når gamle shows genskabes. |
| Sammenlign, omdøb og dupliker shows | none | - | yes (sim) | Gøres på de shows, der er gemt på denne computer. |

## 8. Soundboard og filoverførsel

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Overførselstilstand (konsollen viser sit lager; lyden er sat på pause) | app | 1.0.1 | yes | Tages altid ud af overførselstilstand efter brug. |
| Træk og slip lydfiler på pads | app | 1.0.0 | yes (sim) | Filvindue (zenity eller kdialog) eller felt til sti. |
| Kun WAV og MP3 accepteres; ødelagte filer fjernes | both | 1.0.1 | yes (sim) | OpenStentor konverterer til konsollens eget WAV-format. |
| 4 GB intern hukommelse til lyde på pads | both | 1.0.0 | partial | Pladsen kontrolleres før afsendelsen; ubrugte filer kan vises på en liste og slettes. |
| Soundboard på pc'en, udløst af pads | none | - | yes (sim) | Siden Pads har en anden side, “På denne computer”: fliser på sider, som du selv navngiver, hver med et navn, en farve, en lyd fra biblioteket, en lydstyrke og Skift, Én gang eller Hold. En flise spiller ved et klik, fra en MIDI-udløser-pad på konsollen, fra en global tastaturgenvej, fra kommandolinjen (`openstentor sound play NAME`) eller fra den lokale API. Lydene spiller på computeren, gennem den sædvanlige udgang eller en kanal på konsollen, og der skrives intet til konsollen. En flise kan kopieres til en pad, og en pad, hvis lyd ligger i biblioteket, kan blive til en flise. |

## 9. Bluetooth, netværk og opkald

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Bluetooth-parring (Settings, System, Bluetooth) med bredbåndstale; én enhed ad gangen | console | 1.0.0 | partial | Status læst: forbundet eller ej, hvor mange enheder der er parret, synlig eller ej, med det, der skal gøres, når intet er forbundet. Telefonens adresse vises aldrig, og parringen sker på konsollen. |
| Understøttelse af Bluetooth-headset som udgang, automatisk mute, håndtering af omgivende støj | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2,4 og 5 GHz) og Ethernet, med samtidige forbindelser | console | 1.6.3 | partial | Indstillinger, Netværk og Bluetooth, siger, hvad der er forbundet (Ethernet, Wi-Fi), med det, der skal gøres, når intet er det, og en afvist Wi-Fi-adgangskode nævnes. Navne og adresser er skjult, til du beder om dem; adgangskoder læses, vises eller logges aldrig. Signalstyrken sender konsollen ikke. WEP understøttet siden 1.0.4; WPA3-netværk vises ikke (1.6.6). |
| Dato og tid, NTP-synkronisering, tidszone, visning på startskærmen | console | 1.0.7 | partial | Tidszone, sommertid, klokkeformat og uret på startskærmen vises. Datoen, klokkeslættet og NTP-indstillingen er ikke i konsollens tilstand, så programmet siger det i stedet for at vise en værdi. Klokkeformatet og uret på startskærmen skrives kun bag Indstillinger, Under afprøvning. Tidszonen læses, aldrig skrives: kun én zone er navngivet, og en skrivning flytter ikke uret. |
| Sprog (10 sprog i brugerfladen) | both | 1.0.0 | yes (sim) | Indstiller sproget på konsollens skærm. |
| RØDE CallMe: opkald fra RØDECaster til RØDECaster med kode | console | 1.6.3 (final 1.6.5) | partial | Ikke genskabt: det kræver, at enheden registreres på RØDEs portal. Alternativet er fanen Gæster på siden Udsendelse, der sender enhver opkaldsapp (Discord, Zoom, Jitsi, en telefon via Bluetooth) til kanalen Chat og lader den lytte til USB 1 chat, et mix-minus. Skrevet, endnu ikke prøvet. Se [guests.md](guests.md). |
| CallMe-gæster i en webbrowser (URL og QR-kode) | console | 1.6.3 | partial | Alternativet er »Inviter en gæst«: et VDO.Ninja-rum med et tilfældigt navn, et link at kopiere til gæsten og værtens link åbnet i browseren, hvorefter værtens browser sendes til Chat og USB 1 chat. Også `openstentor guest invite`. Ingen QR-kode. Skrevet, endnu ikke prøvet. Se [guests.md](guests.md). |
| CallMe: slå værtsrollen til og fra, tag imod eller afvis, kø på op til to, der ringer | console | 1.6.3 | partial | Værtskontakten og tilstanden for hver opkaldsplads (ledig, forbinder, i samtale, samtalen slutter snart) vises med almindelige ord og ændres aldrig. Den anden side af et opkald læses aldrig. |
| CallMe Quick Dial-pladser, bekræftelse af sletning (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, automatisk svar), codecs (Opus, G.722, G.711, PCM), jitter buffer, op til tre kanaler | console | 1.6.3 | partial | Det vises, om en konto er udfyldt, og om konsollen er registreret; kontoens navn er skjult, til du beder om det, og adgangskoderne læses aldrig. Ikke ændret. Betalinger er uden for omfanget. |
| CallMe: udgang med Icecast-streaming (»CALLME ICECAST«) | console | 1.7.4 beta | partial | Skrevet, endnu ikke prøvet. OpenStentor streamer selv konsollens hovedmix til Icecast-, SHOUTcast- og AzuraCast-servere fra denne computer i stedet for at gå gennem RØDEs sky: se [streaming.md](streaming.md). |
| Ende-til-ende-kryptering af CallMe-lyd | console | 1.6.3 | n/a | |
| Brug af Tailscale eller et andet privat netværk | none | - | n/a | Ikke en officiel funktion. |

## 10. MIDI

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| USB MIDI-enhed (»RØDECaster Pro MIDI« på USB 1) slås til i systemindstillingerne | both | 1.0.0 | yes (sim) | |
| Standardmeddelelser fra pads: CC på kanal 1, nummereret efter placering | console | 1.0.0 | partial | Udløserpads kan redigeres. |
| Kontrolmeddelelser, som konsollen modtager: REC (CC 17), padbank (CC 0), kanalknap (CC 20), listen (CC 24), mute (CC 27), pad (CC 35), padfarve (CC 37) | console | - | no | Fra RØDEs hjælpeartikler; kontroller, før du stoler på dem. |
| Rettelser af dobbelte meddelelser og Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| MIDI-skabeloner til DAW og Stream Deck | none | - | no | RØDE udgiver kun vejledninger. |

## 11. RØDECaster Sync og Video

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Sync-tilstand: ét USB-C-kabel til en RØDECaster Video CORE; fælles mixer med ni kanaler | console | 1.7.3 | partial | Sync-tilstanden og videokanalerne vises; Sync slås til på konsollen. |
| Udvidet kompatibilitet med RØDECaster Video og Video S (kræver deres firmware 1.4) | console | 1.7.6 | no | |
| Rettelse af automatisk mute med trådløst og Sync | console | 1.7.7 | n/a | |
| Videopads (se afsnit 5), REC starter videooptagelsen | console | 1.7.3 | partial | Videopads kan indstilles, se afsnit 5. |
| Scene Builder, ISO, skift til og lyd i scener | app | app 2.0.65 | out of scope | Out of scope: et videoprodukt. |
| Styr to RØDECaster-enheder fra ét program | app | 1.3.4 | yes (sim) | Flere konsoller kan tilsluttes på én gang. |

## 12. Streamer X

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Fadere til streammix og monitormix pr. kanal | app | - | partial | Presets til streammixet vises og kan vælges. |
| Profiler: Streaming, Presentation, Video Call, Gaming, Custom (gemt i programmet) | app | app 2.0.62 | partial | Forvalget for streammixet kan vælges. Dine egne profiler af et mix gemmes på denne computer: det, en udgang afspiller, gemmes under et navn og kaldes frem på en hvilken som helst udgang, efter et spørgsmål, der siger, hvad der ville ændre sig; fabriksprofilerne gengives ikke. |
| APHEX-behandling, fantomstrøm, instrumenttilstand og trådløs parring pr. kanal | app | - | partial | Behandlingen, fantomstrømmen og indgangstilstandene indstilles på siden Kanaler (se afsnit 1 og 2). Parring af en trådløs sender sker på konsollen (se afsnit 1). |
| Præsentationstilstand for pads | app | - | partial | Skrevet, endnu ikke prøvet: tasten »Præsentation« på siden Pads (eller Ctrl+Skift+P) viser bankens pads alene, så store som vinduet tillader, til en berøringsskærm eller en ekstra skærm; Esc eller »Forlad« går tilbage, med en tast til fuld skærm. |
| Firmware til Streamer X | app | - | out of scope | Brug den officielle RØDECaster App. |

## 13. Hovedtelefoner og skærmen til aflytning (kun konsollen)

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Ikon for show på startskærmen, adgang til optagelser, ikon for lager | console | 1.0.0 | n/a | |
| Tilbagemelding med lysring på hovedtelefonens lydstyrke på Duo | console | 1.3.3 | n/a | |
| RØDECaster Duos hovedtelefoniveauer registreres ved opstart | console | 1.5.0 | n/a | |
| Forhåndsvisning af lydpads på bank 2 og senere (Duo) | console | 1.5.0 | n/a | |

## 14. Systemindstillinger

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Skærmens lysstyrke | both | 1.4.4 persistent | yes (sim) | |
| Knappernes LED-lysstyrke | both | - | yes (sim) | |
| Timer for dæmpning | console | - | yes (sim) | Der vælges fra en fast liste af tider. |
| Tema | console | - | partial | Temanummeret vises i avanceret tilstand. Hvordan hvert nummer ser ud, vides ikke, så det ændres ikke. |
| Målerstil (Default eller Broadcast) | both | 1.0.0 | yes (sim) | |
| REC-knappens adfærd | console | 1.0.0 | yes (sim) | |
| Oplysninger om enheden (serienummer, firmware, lager) | both | 1.0.0 | partial | Firmware, lager og buildoplysninger vises; serienummeret er skjult. |
| Fabriksnulstilling (»Erase and Reset Device«) | both | 1.0.0 | out of scope | Versionen i programmet installerer firmwaren igen (bruges også til at forlade beta). Out of scope for OpenStentor: kræver mange skrivninger og er destruktiv. |
| Strøm: 30 W USB-C PD (15 V, 2 A); advarsel om lav effekt | console | 1.0.0 | n/a | |
| Slukning ved dobbelttryk på tænd/sluk-knappen | console | 1.0.6 | n/a | |
| Samplingfrekvens, buffer, latenstid, antal USB-kanaler | none | - | yes (sim) | Diagnostik, kun læsning. |
| Konsollens navn | both | - | partial | Konsollen sender kun sin model (“RODECaster Pro II”), ikke et navn, nogen har givet den; Indstillinger viser den derfor som modellen. |

## 15. Firmware

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Firmwareopdatering fra konsollen (Wi-Fi eller Ethernet) | console | 1.0.0 | out of scope | Brug konsollen eller den officielle RØDECaster App. |
| Firmwareopdatering gennem skrivebordsprogrammet over USB | app | 1.0.0 | out of scope | OpenStentor linker til det officielle værktøj. |
| Betakanal (tryk cirka et dusin gange på infofeltet i Device Information) | console | - | out of scope | |
| Gå tilbage til den stabile version med fabriksnulstilling i programmet | app | - | out of scope | |
| Kontrol af den installerede version mod den seneste udgivelse, med et link | none | - | partial | OpenStentor viser firmwarens status og åbner opdateringens URL. |
| Valgfrie firmwareopdateringer kan slås fra (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Genveje og automatisering

| Funktion | Hvor officielt | Siden FW | OpenStentor i dag | Noter |
|---|---|---|---|---|
| Styring af Stream Deck gennem MIDI | none (help article) | - | partial | Et Stream Deck kan køre OpenStentors kommandoer; det går ikke gennem MIDI. |
| Stream Deck-plugin til konsollen (RØDEs eget plugin) | app | - | partial | OpenStentors Bitfocus Companion-modul styrer mute, virtuelle fadere, pads, banker og optageren med live-feedback og niveaubjælker. Alt, hvad API’en ikke viser, er ikke dækket (OBS, streaming, shows). RØDEs eget plugin er ikke undersøgt, og intet er prøvet på en rigtig konsol. |
| Tastaturgenveje og scripts, der udløses af pads | none | - | partial | Pads starter kommandoer, lyde og genveje gennem MIDI-bindinger, indstillet fra siden Pads eller fra Indstillinger. Globale genveje virker, hvor skrivebordet tilbyder dem (GNOME 48 og senere, KDE). |
| Kommandolinje: `save-show`, `info` | none | - | yes (sim) | Ikke en officiel funktion. |
| Systembakke, start ved login, meddelelser om afbrudt forbindelse | none | - | yes (sim) | Hver besked har sin egen kontakt. GNOME viser intet ikon i meddelelsesfeltet uden sin udvidelse. |
| OBS Studio: scener skiftet af en bank af pads, studietilstand med en take-pad, klip eller fade og en tally på padsene | none | - | partial | Fra 0.7.0, gennem den WebSocket-server, der er indbygget i OBS 28 og nyere, så der installeres intet i OBS. OBS, Scener og pads: hver pad i en bank får en scene, en take-pad sender forhåndsvisningen i luften, overgangen er et klip eller en fade, og padden for scenen i luften lyser på siden og, hvis du beder om det, på konsollen. Skrevet; endnu ikke prøvet med OBS og en rigtig konsol. |
| OBS Studio: vise eller skjule en kilde, slå lyden fra på en indgang, replay-buffer, skærmbillede, virtuelt kamera, optagelse og streaming fra en pad; en virtuel fader, der styrer lydstyrken på en indgang | none | - | partial | Hver af dem er en padhandling under »Styr OBS« i en pads editor. I avanceret tilstand kan en virtuel fader knyttes til en indgang i OBS, og en fysisk fader flyttes aldrig. Skrevet; endnu ikke prøvet med OBS og en rigtig konsol. |
| Fjernbetjening fra en telefon eller tablet: fadere, lyd fra, pads, optager | none | - | partial | En side, som OpenStentor udbyder på samme netværk, til Android og iOS uden at installere noget. Den er slået fra, indtil du slår den til, en kode på 6 cifre parrer hver enhed, og trafikken er almindelig HTTP, så brug et netværk, du stoler på. Indstillinger, Fjernstyring viser de parrede enheder og glemmer dem. Skrevet; endnu ikke prøvet med en rigtig konsol. |
| Fortryd og gentag for de konsolindstillinger, der er ændret fra OpenStentor | none | - | partial | Indstillinger har tasterne Fortryd og Gentag ved siden af søgefeltet, med Ctrl+Z, Ctrl+Skift+Z og Ctrl+Y. Et træk på en skyder er ét trin. Historikken slutter med konsollen, og OpenStentors egne indstillinger er ikke med. Skrevet; endnu ikke prøvet med en rigtig konsol. |
| Del mixet på det lokale netværk: en HTTP-stream (browser, VLC, OBS), en RTP-stream med lav latenstid annonceret via SAP, VBAN-samtaleanlægget begge veje | none | - | partial | Ikke i de officielle værktøjer. Slået fra, indtil du slår det til, kun lokalt netværk, intet skrives til konsollen. Udsendelse, Lokalt netværk. Skrevet uden konsol og uden kompilering: se [local-network.md](local-network.md) for det, der ikke er kontrolleret. |
| Lydudgange på netværket: en RTSP-server (VLC, ffplay, OBS’ Media Source; UDP og TCP, adgangskode og adresseliste) og NDI-lyd via GStreamer, når dets NDI-plugin og NDI-runtimen er installeret | none | - | partial | Ikke i de officielle værktøjer. Avanceret, slået fra som standard. NDI’s bibliotek medfølger aldrig, og NDI® er et registreret varemærke tilhørende Vizrt NDI AB. Skrevet uden konsol og uden compiler: se [local-network.md](local-network.md). |
| Mix lavet på denne computer ud fra konsollens kanaler, så hver udgang får det, den skal bruge, og kanaler kan holdes ude | none | - | partial | Intet skrives til konsollen: mixene findes kun på denne computer. Hver kanal har en kontakt og et niveau, og i avanceret tilstand mute og panorering; mixet er mono eller stereo, med en limiter ved -1 dBFS. Netværksudgangene, samtaleanlægget og radiostreaming kan sende det, og på Linux kan det tilbydes til andre programmer. Skrevet uden konsol og uden compiler: se [local-network.md](local-network.md). |
| Virtuelle kanaler: én mikrofon lavet af flere af konsollens kanaler, med lavafskæring, støjreduktion og andre effekter, til Discord, OBS eller et opkald | none | - | partial | En fane på siden Computer, mellem Afspilning og Mikrofoner; den er også et mix i Udsendelse, Mix, så radioen og netværksudgangene kan sende den. Otte effekter i en rækkefølge, du vælger, og en støjreduktion (RNNoise), der er ens på alle systemer og tilføjer 20 ms. På Linux er det en mikrofon for sig; på Windows og macOS afspilles den i et virtuelt kabel, som du installerer. Der skrives intet til konsollen. Skrevet, effekterne er afprøvet på fremstillede lyde, ikke prøvet i et rigtigt opkald, på Windows eller på macOS: se [virtual-channels.md](virtual-channels.md). |
| macOS og Windows | app | - | partial | Begge kan installeres og åbnes på testmaskiner; ingen af dem er brugt med en konsol endnu. |

## Ikke gengivet med vilje

RØDECaster Studio (upload til skyen, login til konto), håndtering af abonnementer og betalinger til CallMe, oprettelse af en RØDE-konto
og videosiden af RØDECaster Video er out of scope: de afhænger af RØDEs onlinetjenester eller af et andet produkt.
