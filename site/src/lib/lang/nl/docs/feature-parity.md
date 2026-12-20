# Functionele gelijkwaardigheid met de officiële RØDECaster-tools

Deze pagina somt op wat de RØDECaster Pro II (en zijn kleinere broertje, de RØDECaster Duo) kan, via zijn eigen
touchscreen en via de desktopsoftware van RØDE, en hoeveel daarvan OpenStentor vandaag dekt. Ze is geschreven op basis van
de openbare handleidingen, helpartikelen en firmware-release-notes van RØDE (bronnen en numerieke details in
[reference-values.md](reference-values.md)). De tekst van RØDE wordt niet overgenomen.

Zo lees je de kolommen:

- **Waar officieel**: `console` (alleen touchscreen en knoppen), `app` (alleen de officiële desktopapp), `both`.
- **Sinds FW**: de eerste firmware die de functie biedt, wanneer RØDE dat documenteert; `1.0.0` betekent "vanaf de lancering";
  een streepje betekent dat de bronnen het niet zeggen.
- **OpenStentor nu**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` of `n/a`, beoordeeld op basis van de code en het testboek.
  `yes` betekent dat het op een echte console werkend is gezien. `yes (sim)` betekent geschreven
  en bruikbaar met de ingebouwde gesimuleerde console, maar nog niet bevestigd op een echte. De tests zijn geschreven maar nog niet
  uitgevoerd, dus `(sim)` betekent niet getest. Bij `partial` staat in de Opmerkingen wat ontbreekt. Beschouw deze kolom als een momentopname: de code verandert snel.
- Items die van nature alleen met de officiële tool kunnen, zijn gemarkeerd als **buiten bereik** met een verwijzing naar de officiële tool.

Naamgeving: RØDE noemt zijn desktopapp nu de "RØDECaster App" (geïntroduceerd met app 2.0.94, mei 2025). Oudere handleidingen
en sommige pagina’s zeggen nog "RØDE Central", wat nu de naam is van de aparte multiproduct-app van RØDE.

## 1. Ingangen en microfoons

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Vier XLR/TRS-combo-ingangen (microfoon, line, instrument) | both | 1.0.0 | yes (sim) | Lijst met ingangen en toestand per ingang worden gelezen; zie de rijen hieronder voor wat kan worden geschreven. |
| Microfoongain in dB (stappen + en -) | both | 1.0.0 | yes (sim) | Het bereik van de voorversterker is 0 tot 76 dB. |
| Fantoomvoeding (48 V) aan/uit | both | 1.0.0 | yes (sim) | |
| Microfoontype ("mic locker": niveau en klankkleur per microfoon) | both | 1.0.0 | yes (sim) | De elf typen die de console biedt, kunnen worden gekozen. |
| Universele dynamische / condensatormicrofoon, Line-in, Instrument-ingangsmodi | both | 1.0.0 | yes (sim) | Gain en processing worden sinds 1.2.0 per invoertype onthouden. |
| Fase omkeren (polariteit) | console | - | yes (sim) | Niet beschreven in de openbare handleiding. |
| Stereokoppeling van aangrenzende ingangen (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | Het gekoppelde paar staat hard links en rechts gepand, twee niveaumeters per fader. |
| Kanaalkleur | both | 1.0.0 | yes (sim) | |
| Eigen kanaalnamen | console | - | partial | Je kunt een kanaal een naam geven via de titel van de pagina Kanalen; de naam blijft op deze computer, voor elke console en elk kanaal, en wordt nooit naar de console geschreven. Hij wordt getoond zolang het kanaal de bron afspeelt waarvoor hij is gegeven; maak je hem leeg, dan komt de naam van de bron terug. |
| Bluetooth-kanaal (één apparaat tegelijk) | both | 1.0.0 | yes (sim) | Gain/trim actief sinds 1.1.2. |
| Kanalen USB 1 Main, USB 1 Chat, USB 2 | both | 1.0.0 | yes (sim) | De bron kan worden gekozen en het niveau ingesteld. |
| Draadloze kanalen: ingebouwde RØDE Series IV-ontvangers (twee op de Pro II, één op de Duo) | both | 1.2.0 | partial | Een draadloos kanaal kan aan een fader worden gegeven. Instellingen, Draadloze microfoons, en de pagina Kanalen tonen de zender van elke ontvanger: verbonden of niet, batterij, gedempt en opname, voor zover de console ze stuurt. Van een echte zender is nog niets gelezen, dus de betekenis van deze waarden is de beste lezing van hun namen (zie [values.md](protocol/values.md), sectie 2.4). De naam van een zender wordt niet gestuurd, alleen het model, en dat is een waarschijnlijke lezing. |
| Een nieuwe draadloze zender koppelen / ontkoppelen, status (verbinding, opname, mute, batterij) | both | 1.2.0 | partial | De status wordt gelezen, nooit geschreven. Koppelen en ontkoppelen doe je op de console. Serienummers blijven verborgen tot je ze vraagt en komen nooit in een logboek of een export. De signaalwaarden worden in de geavanceerde modus getoond zoals ze zijn gestuurd: hun schaal is onbekend. |
| Bediening van de draadloze PRO-zender vanaf de console | console | 1.3.2 | no | |
| Ontvanger Wireless GO II / GO (Gen 3) / ME / PRO op USB 2 als extra stereokanaal | both | 1.5.0 | no | |
| Ontvanger Wireless MICRO CAMERA op USB 2 | both | 1.6.5 | no | |
| RØDE USB-microfoons op USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | De eigen processing van de console geldt niet voor deze microfoons; de processing van de microfoon zelf wordt vanaf het kanaalscherm bediend. USB-microfoons van andere merken worden door RØDE niet ondersteund. |
| CallMe-kanalen (gasten op afstand) als mixeringangen | both | 1.6.3 | partial | Call-kanalen kunnen aan een fader worden toegewezen en hun niveau kan worden ingesteld. Zie sectie 9. |
| Ingangen van virtuele apparaten (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | Op Linux verplaatst de Computer-pagina applicaties ernaartoe. |
| 3,5 mm TRRS-headsetingang (alleen Duo) | console | Duo launch | yes (sim) | Deelt de mix van Headphones 1. |

## 2. Kanaalbewerking

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Processing aan/uit per kanaal (elk kanaal behalve SMART pads) | both | 1.0.0 | yes (sim) | Opgelost in 1.3.3: processing bleef aan na een herstart terwijl ze was uitgezet. |
| Eenvoudige editor (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | De getoonde schaal is aangenomen, nog te bevestigen op hardware. |
| Geavanceerde editor, één pagina per APHEX-processor, live visualisatie | both | 1.0.0 | yes (sim) | Er worden curves getekend voor de EQ, het filter, de gate, de de-esser en de compressor. De gain reduction wordt niet getoond: de console stuurt er geen waarde voor (zie de regel over de Broadcast-meting). |
| Hoogdoorlaatfilter | both | 1.0.0 | yes (sim) | De betekenis van sommige vlaggen voor bereikuitbreiding is onbekend. |
| Noise gate (threshold, attack, hold, release, range, hysteresis) | both | 1.0.0 | yes (sim) | De weergegeven eenheden worden nog gekalibreerd. Labels gecorrigeerd in 1.0.6. |
| De-esser (tegen scherpe s-klanken) | both | 1.0.0 | yes (sim) | |
| Compressor | both | 1.0.0 | yes (sim) | Behandeling van de ratio opgelost in 1.6.3 en 1.7.0. Weergavecurve van de ratio niet bevestigd. |
| Parametrische EQ met drie banden (low shelf, mid bell, high bell, gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Ruisprobleem opgelost in 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Pan | both | 1.0.0 | yes (sim) | Stereogekoppelde kanalen staan hard gepand. |
| Presets voor processing: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | De keuze van de preset wordt geschreven; presets werden vóór 1.0.8 niet gewist bij een nieuwe show. |
| Eigen presets voor processing opslaan en verwijderen | console | 1.0.0 | partial | Je presets worden op de computer opgeslagen, niet op de console. |
| Altijd actieve kanaaleffecten: reverb en echo | console | 1.0.0 | yes (sim) | Galm en echo staan in de stap Effects van de Channels-pagina. |
| Gain-reductiemeter getoond in de meetmodus Broadcast | console | 1.0.0 | no | Niets om te tekenen: de toestand van de console bevat alleen niveau- en piekmeters, en geen enkel document van het protocol noemt een waarde voor wat de compressor, de gate of de de-esser wegnemen. Niet getoond in plaats van verzonnen. Het testboek (E05-40) vraagt het aan een console. |
| Fijne regeling van stemeffecten | console | 1.0.9 | yes (sim) | De stap Effects van de Channels-pagina heeft ze. |

## 3. Faders en mixes

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Zes fysieke faders en drie virtuele faders (Pro II); vier plus drie (Duo) | both | 1.0.0 | yes | Live standen, kleuren en mutes worden getoond. |
| Elke ingang aan elke fader toewijzen; indeling met slepen en neerzetten | both | 1.0.0 | partial | De bron van een kanaal kies je op de pagina Kanalen. „Kanalen indelen” (de toets bovenaan die pagina) toont de faders op volgorde met de bronnen die op geen enkele liggen: sleep een bron of een fader op een fader om hem daar te zetten of van plaats te wisselen, zet een fader op de lijst om hem vrij te maken, of kies er een en kies dan waar hij heen gaat, ook met het toetsenbord. Tijdens het indelen wordt niets geschreven: de wijzigingen staan in een lijst („Fader 3: Music in plaats van Game”), een bron die meteen te horen zou zijn, wordt vóór het toepassen aangekondigd (een fader die open staat, een fader waarvan de console de stand niet doorgeeft, een kanaal in luistermodus, een bron met een eigen niveau in een mix), daarna worden de stappen één voor één geschreven, in een volgorde die nooit een bron op twee faders vraagt; het stopt als er tussendoor een bron op de console verandert, en het resultaat wordt met de hele toestand van de console vergeleken voordat het als klaar wordt gemeld. Alleen de bron verhuist: de pagina zegt dat gate, EQ, compressor, de-esser, preset, pan en mute bij de fader blijven. Eén keer Ongedaan, met dezelfde vraag, brengt de vorige indeling terug, en na een stop halverwege kan ze in het concept worden teruggezet. Indelingen kunnen per console onder een naam worden bewaard, en „zoals op een nieuwe console” wordt aangeboden voor de Pro II en de Duo (gidsen). Geschreven; nog niet op de simulator of op een echte console geprobeerd. |
| Niveau van een fader regelen vanaf de computer | app | - | yes | Gezien op de virtuele faders. Het niveau van een fysieke fader kan pas worden geschreven nadat je dat in de instellingen hebt ingeschakeld. |
| Mute per kanaal | both | 1.0.0 | yes | Vanaf de Console-pagina, de Mixes-pagina en de opdrachtregel. |
| Listen (solo) per kanaal, na de fader of vóór de fader | both | 1.0.0 | yes | Solo is alleen te horen op Headphones 1. |
| Back-channel door Listen en Mute samen in te drukken | console | 1.0.0 | no | |
| Niveaumeters: Default of Broadcast (dBFS plus gain reduction) | console | 1.0.0 | partial | De stijl kan in Instellingen worden gekozen; de gain reduction wordt niet getoond, de console stuurt er geen waarde voor. |
| Markeringen voor unity gain, aanduiding "fader op nul" | console | 1.0.5 | yes (sim) | Op de faders die zijn getekend in Mixes en Computer en op de pagina Console: de lange markering staat op 0 dB en een tweede staat ertegenover; beide worden dikker als de dop op 0 dB staat, en de laagste markering wordt lang en rood als de fader helemaal onderaan staat. Er wordt niets geschreven. |
| Encoder: indrukken wisselt tussen monitoruitgangen en virtuele kanalen, ingedrukt houden muet het gekozen virtuele kanaal | console | 1.0.5 / 1.0.6 | no | Alleen een hardwarehandeling. |
| Eigen submix per uitgang: niveau per kanaal, koppeling aan de hoofdmix met offset, mute | both | 1.0.8 | yes (sim) | Niveau, koppeling aan de main mix en mute worden ingesteld in de matrix van de Mixes-pagina. |
| Mix-minus per uitgang (standaard aan voor USB Chat, USB 2 en CallMe) | both | 1.0.0 | yes (sim) | Elke uitgang kan zijn eigen bron weglaten. |
| Optie Main Mix per uitgang (standaard voor hoofdtelefoons sinds 1.1.2) | both | 1.1.2 | yes (sim) | |
| Eigen routing voor USB 1 Main, USB 1 Chat, USB 2 en Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (regeling van de diepte, geldt ook voor geluidskanalen) | console | 1.3.2 / 1.3.3 | yes (sim) | De ducker-diepte kan op de Mixes-pagina worden ingesteld. |
| Noodmute | console | - | partial | Alleen gelezen. |

## 4. Uitgangen en monitoring

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Vier hoofdtelefoonuitgangen (Pro II), twee (Duo), onafhankelijke hardwarevolumeknoppen | console | 1.0.0 | partial | Niveaus gelezen. |
| Type hoofdtelefoon: hoge of lage gevoeligheid | both | 1.0.0 | yes (sim) | Optimaliseert de gain staging. |
| Mixmodus van de hoofdtelefoon (Main Mix standaard; aangepast) | both | 1.1.2 | yes (sim) | |
| Gebalanceerde stereomonitoruitgang (speakers) met niveau via de encoder | console | 1.0.0 | partial | Het niveau volgt de encoder van de console; mute, auto-mute en vast niveau kunnen worden ingesteld. |
| Monitor-automute wanneer een microfoonfader openstaat | both | 1.0.0 | yes (sim) | Automute wordt sinds 1.0.4 alleen door microfoonfaders geactiveerd. |
| Automute van de Bluetooth-uitgang | both | 1.0.4 | yes (sim) | |
| Vast (line-level) niveau van de monitoruitgang | both | 1.0.0 | yes (sim) | |
| Niveauregeling van monitor en Bluetooth op het afspeelscherm van opnames | console | 1.0.5 | no | |
| Master Compellor (compressor op de uitgangen van de Main Mix) | both | 1.0.0 | yes (sim) | Sinds 1.3.2 toegepast op de opnamebestanden van de main mix. |
| Uitgangsvertraging, 0 tot 2 s, stappen van 1 ms (knoppen van 100 ms) | both | 1.0.0 | partial | De vertraging van de hoofdmix gaat per milliseconde of met toetsen van 100 ms, van 0 tot 2 s. De console houdt één vertraging bij (`masterDelayOn`, `masterDelaySeconds`) en van geen enkele andere uitgang is een eigenschap bekend, dus er is geen vertraging per uitgang aan te bieden. |
| Schakelaar USB 1 Main stereo of multitrack | both | 1.0.5 | yes (sim) | De console wordt even losgekoppeld als dit verandert; OpenStentor vraagt eerst. |
| Uitgebreide invoermodus (virtueel apparaat) van USB 1 | both | 1.3.4 | partial | Functie van het stuurprogramma voor Windows en macOS. Op Linux maakt de schakelaar ‘Elk kanaal aanbieden aan andere programma’s’ (pagina Computer, onderaan Virtuele kanalen) een virtuele microfoon voor de hoofdmix en voor elke fader met een bron, genoemd zoals in de applicatie, met een knop die de naam kopieert. Geschreven, nog niet geprobeerd; zie [platforms.md](platforms.md#channels-offered-to-other-software). |
| Listen-modus (pre/post-fader) | both | 1.0.0 | yes (sim) | |

## 5. SMART pads (alle typen)

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| 8 pads per bank, 8 banken (64 acties) op de Pro II; 6 pads, 48 acties op de Duo | both | 1.0.0 | yes | Wisselen van bank en padlijst. |
| Padnamen, kleuren | both | 1.0.0 | yes (sim) | |
| Pad wissen, padtype wijzigen | both | 1.0.0 | yes (sim) | |
| Padopties gewist bij het wisselen van bank (gedrag) | console | 1.0.5 | n/a | |
| Geluidspad: een WAV- of MP3-bestand toewijzen | both | 1.0.0 | yes | Via de overdrachtsmodus; converteert met ffmpeg naar stereo-WAV van 48 kHz en 24 bit. |
| Geluidspad: de audio naar de computer exporteren | app | 1.0.0 | yes (sim) | Volledig opgeslagen of bijgesneden op zijn grenzen. |
| Afspelen van een geluidspad: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Geluidspad: Loop (niet in One Shot) | both | 1.0.0 | yes (sim) | |
| Geluidspad: Replay of Continue (in Toggle) | both | 1.0.2 | yes (sim) | |
| Geluidspad: begin en einde bijsnijden, in- en uitfaden, scrubber | both | 1.0.0 | yes (sim) | Eigen pagina. |
| Geluidspad: trim (gain) per pad | both | 1.3.2 | yes (sim) | Trim blijft sinds 1.4.4 behouden na herstarts. |
| Geluidspad: rechtstreeks in een pad opnemen vanuit de mixer | console | 1.0.0 | yes | De computer neemt op uit de main mix, uit één kanaal of uit het eigen geluid van de computer en zet het dan op het pad. Eerst op Linux. |
| Geluidspad: back-channel-routing, inclusief CallMe | both | 1.6.4 | no | |
| Effectpad: één microfoonkanaal kiezen (één per pad sinds 1.1.1) | both | 1.1.1 | yes (sim) | Vier microfoons en twee draadloze kanalen kunnen worden gekozen. |
| Effectpad: vergrendelend (latching) of kortstondig | both | 1.0.0 | yes (sim) | |
| Effectpad: reverb (low cut, high cut, grootte/type) | both | 1.0.0 | partial | Hoeveelheid, low cut en high cut kunnen worden ingesteld. De grootte wordt gekozen uit de vijf van de console, genoemd 1 tot 5 omdat de namen niet bekend zijn; ze zit achter In test. |
| Effectpad: echo (niveau, low cut, high cut, vertraging tot 1 s, decay) | both | 1.0.0 | yes (sim) | |
| Effectpad: megafoon (intensiteit) | both | 1.0.0 | yes (sim) | |
| Effectpad: robot (drie stemtypen, niveau), stemvermomming, pitch shift (grof en fijn, plus of min 12 halve tonen) | both | 1.0.0 (more control 1.0.9) | partial | Robot, stemvermomming en pitch shift kunnen worden ingesteld. De drie robottypen worden gekozen achter In test, genoemd 1 tot 3 omdat de namen niet bekend zijn. Het robotniveau wordt getoond en de padeditor verandert het nooit, omdat de betekenis alleen wordt vermoed; een pad kopiëren, verplaatsen of verwisselen, een nieuw effectpad, een boardimport en een herstel nemen de waarde mee, en een boardimport weigert een waarde buiten het bereik van de eigenschap. |
| Mixerpad: Censor (standaard piep of eigen opgenomen geluid, vergrendelend of kortstondig, niveautrim sinds 1.6.9) | both | 1.0.0 | partial | Niveau en modus van de pieptoon kunnen worden ingesteld; het eigen geluid kies je op de console. |
| Mixerpad: Trash Talk (onderbreekt de aanvoer naar de mix-minus-kanalen USB en Bluetooth) | both | 1.0.0 | yes (sim) | |
| Mixerpad: Fade In/Out (fadetijden, optie Exclude Host) | both | 1.0.0 | yes (sim) | |
| Mixerpad: Back Channel (de deelnemende bronnen kiezen) | both | 1.0.0 | yes (sim) | De bronnen die je horen terwijl de pad wordt ingedrukt gehouden, kunnen worden aangevinkt. |
| Mixerpad: Ducking | both | 1.0.0 | yes (sim) | |
| Triggerpad: MIDI-bericht (CC of Note, nummer, kanaal, waarde, aan / uit / beide) | both | 1.0.0 | yes (sim) | De MIDI-toewijzing begint sinds 1.0.8 bij kanaal 1. |
| Triggerpad: een geluid afspelen op de computer | none | - | partial | De editor van een triggerpad heeft “Op deze computer”: een geluid uit de bibliotheek, de uitgang (de gebruikelijke of een kanaal van de console, Linux), het volume (Linux en macOS), toggle, one shot of hold, en alles stoppen. Geen officiële functie. Nog nooit gehoord op een echte console. |
| Triggerpad: sneltoets op het toetsenbord | none | - | partial | De sneltoets wordt opgenomen door hem in te drukken. Hij wordt ingedrukt via het RemoteDesktop-portaal van het bureaublad (GNOME, KDE), dat één keer vraagt, of door het systeem zelf op Windows, macOS (toestemming voor toegankelijkheid) en X11-bureaubladen zonder portaal; Wayland zonder portaal kan hem niet indrukken en de pagina zegt dat. Geschreven, op Windows en macOS nog niet geprobeerd. Geen officiële functie. |
| Triggerpad: een opdracht of een actie van OpenStentor uitvoeren | none | - | yes (sim) | Ingesteld vanaf het pad; de koppeling is die van Instellingen, MIDI-koppelingen. Werkt alleen zolang OpenStentor draait. |
| Quick Dial-pad (CallMe, met aanduiding van de gespreksstatus sinds 1.7.0) | both | 1.6.5 | partial | De telefoonboekregel en de belplek kunnen worden ingesteld. |
| Videopad (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) in Sync-modus | console | 1.7.3 | yes (sim) | De actie en de bijbehorende ingang of letter kunnen worden gekozen. |
| Voortgang van het afspelen van een pad op het scherm | console | - | yes (sim) | Een balk loopt langs de voet van het pad zolang zijn geluid speelt, op de pagina Pads en op de pagina Console, uit `padProgress`. Er wordt niets geschreven. Het is niet bekend of een echte console deze waarde stuurt tijdens het afspelen van een geluid: het testboek (E07-116) zoekt het uit. |
| Een hele bank kopiëren, verplaatsen, importeren en exporteren | none | - | yes (sim) | Importeren blijft uit totdat je het in Settings inschakelt. |

## 6. Opnemen en opslag

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Opnemen op microSD (SDHC/SDXC) en op een USB-C-schijf, tegelijk | console | 1.0.0 | partial | Volumes, vrije ruimte en bestemming worden gelezen. |
| Gezondheid van de kaart en veilig uitwerpen van de SD-kaart | app | - | partial | Een gezondheidsregel (vrije ruimte, bestandssysteem, fouten die de computer kan lezen zonder te schrijven) en ‘De kaart uitwerpen’ als de console haar uitleent. Geschreven, niet op een echte console geprobeerd. |
| Een kaart of schijf formatteren / wissen | console, app | 1.0.0 | no | Bewust weggelaten tot elke schrijfactie begrepen is. |
| Starten, stoppen, pauzeren met de REC-knop; twee knopmodi (pauze bij kort indrukken, of stop bij kort indrukken) | console | 1.0.0 | yes (sim) | Starten, pauzeren, hervatten en stoppen vanaf de pagina's Console en Recordings. |
| Minimale opnamelengte 3 s | console | - | n/a | |
| Een markering plaatsen tijdens het opnemen (tik op de timer; pauzeren plaatst er sinds 1.0.2 ook een, in opnames die in pauze zijn gemaakt sinds 1.6.3) | console | 1.0.2 | yes (sim) | Markers kunnen tijdens het opnemen worden geplaatst. |
| Multitrack op microSD / USB: uit, pre-fader of post-fader | both | 1.0.0 | yes (sim) | |
| Processing omzeilen in multitrackbestanden | console | 1.0.0 | yes (sim) | Het bestand met de hoofdmix blijft bewerkt. |
| Multitrackinhoud volgt de indeling van de mixerkanalen (CallMe en Wireless inbegrepen) | console | 1.7.3 | no | CallMe-kanalen zitten niet in de USB-multitrack. |
| Opnamelijst en afspelen op het apparaat, sprongen van 15 s en 30 s, sprongen naar markeringen | console | 1.0.0 | partial | Op de console: de lijst, afspelen en stoppen. Op de kopieën: afspelen vanaf elke plek, sprongen van 15 en 30 seconden, 1x tot 2x, markers. |
| Niet-destructief bijsnijden en faden op het apparaat | console | 1.0.0 | partial | Gebeurt op de kopieën op de computer, die nooit worden gewijzigd: de sneden worden bij het exporteren toegepast. |
| Opnames verwijderen (op de console of vanuit de app) | both | 1.0.0 | yes | Een kopie op de computer gaat naar de prullenbak. Verwijderen op de console vraagt eerst om bevestiging, noemt de opnames en zegt dat het niet ongedaan kan worden gemaakt (bevestigd op een console, 18 dec. 2026). |
| Opnames downloaden van de SD-kaart | app | 1.0.0 | yes (sim) | Elk bestand wordt na het kopiëren gecontroleerd. |
| Exporteren met platformpresets of eigen formaat, samplefrequentie, bitrate, loudness; bijsnijden; batchexport | app | - | partial | WAV, FLAC, MP3, AAC of Opus, op het volume dat podcasts of videosites vragen, met knippen, cover en hoofdstukken; in de geavanceerde modus kan de samplefrequentie 44,1 of 48 kHz zijn (standaard zoals opgenomen; Opus is altijd 48 kHz en MP3 nooit hoger dan 48 kHz). |
| USB-multitrack naar een DAW: 16 kanalen | both | 1.0.0 | partial | Op Linux toont PipeWire het apparaat als één ingang van 20 kanalen (16 in de oudere indeling) met poorten die `AUX0` enzovoort heten; in een DAW staat dan ‘Line 3’. OpenStentor kan elk kanaal aanbieden als een eigen microfoon met een naam (zie de uitgebreide modus hierboven). Geschreven, nog niet geprobeerd. |
| REC-knop stuurt MIDI CC 17 (kanaal 1) om een DAW te starten | console | 1.0.0 | no | |
| Opnames uploaden naar RØDECaster Studio | both | 1.8.0 beta | out of scope | Clouddienst van RØDE; buiten bereik. |

## 7. Shows (momentopnames van de configuratie)

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| De volledige configuratie als show exporteren naar microSD of USB-schijf | console | 1.0.0 | yes | OpenStentor slaat in plaats daarvan op de computer op, met verwijdering van inloggegevens. |
| Een show importeren | console | 1.0.0 | partial | OpenStentor herstelt de shows die het zelf heeft opgeslagen; herstellen blijft uit totdat je het inschakelt. |
| Nieuwe show met de installatiewizard; behoudt mute en solo (1.0.2) | console | 1.0.0 | n/a | Gebeurt op de console: OpenStentor maakt daar nooit een show aan en wist of herstelt er geen. De installatiegids zegt dat en biedt aan de console te bewaren zoals ze nu is. |
| Installatiewizard (taal, tijd, firmware, hoofdtelefoons, mixerindeling) | console | 1.0.0 | partial | Een installatiegids van OpenStentor, in zes stappen die je kunt overslaan: taal en thema van de toepassing, de console met model en firmware, de microfoons met 48 V en de gainassistent, de hoofdtelefoonmodellen, de indeling van de faders, en dan wat is ingesteld met een voorstel om een show te bewaren. Hij gaat één keer vanzelf open, bij de eerste start met een console die deze computer nog niet kent, en vanuit Instellingen en Info. Hij schrijft alleen via de bediening van de andere pagina’s, met hun vragen en hun Ongedaan. Taal en tijd van de console stelt hij niet in. Nog niet gezien op een echte console. |
| Compatibiliteit met shows die met oudere firmware zijn geëxporteerd | console | 1.0.7, 1.6.4 | n/a | Moet worden afgehandeld bij het terugzetten van oude shows. |
| Shows vergelijken, hernoemen, dupliceren | none | - | yes (sim) | Gebeurt op de shows die op deze computer zijn opgeslagen. |

## 8. Soundboard en bestandsoverdracht

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Overdrachtsmodus (de console maakt de opslag beschikbaar; audio gepauzeerd) | app | 1.0.1 | yes | Wordt na gebruik altijd uit de overdrachtsmodus gehaald. |
| Geluidsbestanden naar pads slepen en neerzetten | app | 1.0.0 | yes (sim) | Bestandsdialoog (zenity of kdialog) of veld voor het bestandspad. |
| Alleen WAV en MP3 geaccepteerd; beschadigde bestanden worden verwijderd | both | 1.0.1 | yes (sim) | OpenStentor converteert naar het eigen WAV-formaat van de console. |
| 4 GB interne opslag voor padgeluiden | both | 1.0.0 | partial | De ruimte wordt gecontroleerd voordat er wordt verzonden; ongebruikte bestanden kunnen worden opgesomd en verwijderd. |
| Soundboard op de pc, geactiveerd door pads | none | - | yes (sim) | De pagina Pads heeft een tweede kant, „Op deze computer”: tegels in pagina’s die je zelf een naam geeft, elk met een naam, een kleur, een geluid uit de bibliotheek, een volume en Schakelen, Eenmalig of Vasthouden. Een tegel speelt na een klik, een MIDI-triggerpad van de console, een globale sneltoets, de opdrachtregel (`openstentor sound play NAME`) of de lokale API. De geluiden spelen op de computer, via de gebruikelijke uitgang of een kanaal van de console, en er wordt niets naar de console geschreven. Een tegel kan naar een pad worden gekopieerd, en een pad waarvan het geluid in de bibliotheek staat, kan een tegel worden. |

## 9. Bluetooth, netwerk en gesprekken

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Bluetooth koppelen (Settings, System, Bluetooth) met breedbandspraak; één apparaat tegelijk | console | 1.0.0 | partial | Status gelezen: verbonden of niet, hoeveel apparaten zijn gekoppeld, zichtbaar of niet, met wat je moet doen als er niets is verbonden. Het adres van de telefoon wordt nooit getoond en het koppelen doe je op de console. |
| Ondersteuning van Bluetooth-headsets als uitgang, automute, omgang met omgevingsgeluid | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wifi (2,4 en 5 GHz) en Ethernet, met gelijktijdige verbindingen | console | 1.6.3 | partial | Instellingen, Netwerk en Bluetooth, zegt wat er verbonden is (Ethernet, wifi), met wat je moet doen als er niets is, en een geweigerd wifi-wachtwoord wordt genoemd. Namen en adressen blijven verborgen tot je ze vraagt; wachtwoorden worden nooit gelezen, getoond of gelogd. De signaalsterkte stuurt de console niet. WEP wordt ondersteund sinds 1.0.4; WPA3-netwerken worden niet getoond (1.6.6). |
| Datum en tijd, NTP-synchronisatie, tijdzone, show op het beginscherm | console | 1.0.7 | partial | Tijdzone, zomertijd, klokformaat en de klok op het beginscherm worden getoond. De datum, de tijd en de NTP-instelling staan niet in de toestand van de console, dus de toepassing zegt dat in plaats van een waarde te tonen. Het klokformaat en de klok op het beginscherm worden alleen geschreven achter Instellingen, In test. De tijdzone wordt gelezen, nooit geschreven: er is maar één zone genoemd en een schrijfactie verplaatst de klok niet. |
| Taal (10 talen van de interface) | both | 1.0.0 | yes (sim) | Stelt de taal van het console-scherm in. |
| RØDE CallMe: gesprekken van RØDECaster naar RØDECaster met een code | console | 1.6.3 (final 1.6.5) | partial | Niet nagebouwd: het vereist registratie van het apparaat op het portaal van RØDE. Het alternatief is het tabblad Gasten van de pagina Uitzenden, dat elke gespreksapp (Discord, Zoom, Jitsi, een telefoon via Bluetooth) naar het kanaal Chat stuurt en laat luisteren naar USB 1 chat, een mix-minus. Geschreven, nog niet geprobeerd. Zie [guests.md](guests.md). |
| CallMe-gasten via een webbrowser (URL en QR-code) | console | 1.6.3 | partial | Het alternatief is ‘Gast uitnodigen’: een VDO.Ninja-ruimte met een willekeurige naam, een link om te kopiëren voor de gast en de link van de gastheer geopend in de browser, waarna de browser van de gastheer naar Chat en USB 1 chat gaat. Ook `openstentor guest invite`. Geen QR-code. Geschreven, nog niet geprobeerd. Zie [guests.md](guests.md). |
| CallMe-hosting aan/uit, accepteren of weigeren, wachtrij van maximaal twee bellers | console | 1.6.3 | partial | De hostingschakelaar en de toestand van elke gesprekspositie (vrij, verbinden, in gesprek, gesprek bijna afgelopen) worden in gewone woorden getoond, nooit gewijzigd. De andere kant van een gesprek wordt nooit gelezen. |
| CallMe Quick Dial-plaatsen, bevestiging bij verwijderen (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, automatisch opnemen), codecs (Opus, G.722, G.711, PCM), jitterbuffer, tot drie kanalen | console | 1.6.3 | partial | Of een account is ingevuld en of de console is geregistreerd, wordt getoond; de accountnaam blijft verborgen tot je hem vraagt en de wachtwoorden worden nooit gelezen. Niet gewijzigd. Betalingen vallen buiten het bereik. |
| CallMe: Icecast-streamuitgang ("CALLME ICECAST") | console | 1.7.4 beta | partial | Geschreven, nog niet geprobeerd. OpenStentor streamt de hoofdmix van de console zelf vanaf deze computer naar Icecast-, SHOUTcast- en AzuraCast-servers, in plaats van via de cloud van RØDE te gaan: zie [streaming.md](streaming.md). |
| End-to-endversleuteling van CallMe-audio | console | 1.6.3 | n/a | |
| Tailscale of ander gebruik van een privénetwerk | none | - | n/a | Geen officiële functie. |

## 10. MIDI

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| USB-MIDI-apparaat ("RØDECaster Pro MIDI" op USB 1) inschakelen in de systeeminstellingen | both | 1.0.0 | yes (sim) | |
| Standaardberichten van pads: CC op kanaal 1, genummerd op positie | console | 1.0.0 | partial | Triggerpads zijn bewerkbaar. |
| Besturingsberichten die de console ontvangt: REC (CC 17), padbank (CC 0), kanaalknop (CC 20), listen (CC 24), mute (CC 27), pad (CC 35), padkleur (CC 37) | console | - | no | Uit de helpartikelen van RØDE; controleer voordat je erop vertrouwt. |
| Correcties voor dubbele berichten en Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| MIDI-toewijzingssjablonen voor DAW en Stream Deck | none | - | no | RØDE publiceert alleen handleidingen. |

## 11. RØDECaster Sync en Video

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Sync-modus: één USB-C-kabel naar een RØDECaster Video CORE; gedeelde mixer met negen kanalen | console | 1.7.3 | partial | De Sync-status en de videokanalen worden getoond; Sync schakel je op de console in. |
| Uitgebreide compatibiliteit met RØDECaster Video en Video S (vraagt hun firmware 1.4) | console | 1.7.6 | no | |
| Correctie van automute met wireless en Sync | console | 1.7.7 | n/a | |
| Videopads (zie sectie 5), REC start de video-opname | console | 1.7.3 | partial | Videopads kunnen worden ingesteld, zie sectie 5. |
| Scene Builder, ISO, switch-to en items voor scene-audio | app | app 2.0.65 | out of scope | Buiten bereik: videoproduct. |
| Twee RØDECaster-apparaten vanuit één app bedienen | app | 1.3.4 | yes (sim) | Meerdere consoles kunnen tegelijk worden verbonden. |

## 12. Streamer X

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Faders voor streammix en monitormix per kanaal | app | - | partial | De presets van de streammix worden getoond en kunnen worden gekozen. |
| Profielen: Streaming, Presentation, Video Call, Gaming, Custom (opgeslagen in de app) | app | app 2.0.62 | partial | De voorinstelling van de streammix kan worden gekozen. Je eigen profielen van een mix worden op deze computer bewaard: wat een uitgang afspeelt, wordt onder een naam opgeslagen en teruggezet op elke uitgang, na een vraag die zegt wat er zou veranderen; de fabrieksprofielen worden niet nagebouwd. |
| APHEX-processing per kanaal, fantoomvoeding, instrumentmodus, koppelen van draadloos | app | - | partial | De verwerking, de phantomvoeding en de ingangsmodi stel je in op de pagina Kanalen (zie de secties 1 en 2). Een draadloze zender koppelen gebeurt op de console (zie sectie 1). |
| Presentatiemodus voor pads | app | - | partial | Geschreven, nog niet geprobeerd: de toets ‘Presentatie’ van de pagina Pads (of Ctrl+Shift+P) toont alleen de pads van de bank, zo groot als het venster toestaat, voor een aanraakscherm of een tweede scherm; Esc of ‘Sluiten’ brengt je terug, met een toets voor volledig scherm. |
| Firmware van de Streamer X | app | - | out of scope | Gebruik de officiële RØDECaster App. |

## 13. Hoofdtelefoon en monitorscherm (alleen console)

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Show-pictogram op het beginscherm, toegang tot opnames, opslagpictogram | console | 1.0.0 | n/a | |
| Ledring als terugkoppeling bij het hoofdtelefoonvolume van de Duo | console | 1.3.3 | n/a | |
| Hoofdtelefoonniveaus van de RØDECaster Duo onthouden bij het opstarten | console | 1.5.0 | n/a | |
| Voorbeeldweergave van geluidspads op bank 2 en verder (Duo) | console | 1.5.0 | n/a | |

## 14. Systeeminstellingen

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Schermhelderheid | both | 1.4.4 persistent | yes (sim) | |
| Helderheid van de knopleds | both | - | yes (sim) | |
| Dimtimer | console | - | yes (sim) | Je kiest uit een vaste lijst met tijden. |
| Thema | console | - | partial | Het themanummer wordt in de geavanceerde modus getoond. Hoe elk nummer eruitziet, is niet bekend, dus het wordt niet gewijzigd. |
| Meterstijl (Default of Broadcast) | both | 1.0.0 | yes (sim) | |
| Gedrag van de REC-knop | console | 1.0.0 | yes (sim) | |
| Apparaatinformatie (serienummer, firmware, opslag) | both | 1.0.0 | partial | Firmware, opslag en builddetails worden getoond; het serienummer is verborgen. |
| Fabrieksreset ("Erase and Reset Device") | both | 1.0.0 | out of scope | De appversie installeert de firmware opnieuw (ook gebruikt om de bèta te verlaten). Buiten bereik voor OpenStentor: veel schrijfacties en destructief. |
| Voeding: 30 W USB-C PD (15 V, 2 A); waarschuwing bij laag vermogen | console | 1.0.0 | n/a | |
| Uitschakelen door tweemaal op de aan/uit-knop te drukken | console | 1.0.6 | n/a | |
| Samplefrequentie, buffer, latency, aantal USB-kanalen van de audio | none | - | yes (sim) | Diagnose, alleen-lezen. |
| Naam van de console | both | - | partial | De console stuurt alleen haar model (“RODECaster Pro II”), geen naam die iemand haar heeft gegeven; Instellingen toont het daarom als model. |

## 15. Firmware

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Firmware-update vanaf de console (wifi of Ethernet) | console | 1.0.0 | out of scope | Gebruik de console of de officiële RØDECaster App. |
| Firmware-update via de desktopapp over USB | app | 1.0.0 | out of scope | OpenStentor verwijst naar het officiële hulpmiddel. |
| Bètakanaal (tik ongeveer twaalf keer op het infovak in Device Information) | console | - | out of scope | |
| Terug naar stabiel via een fabrieksreset in de app | app | - | out of scope | |
| Controle van de geïnstalleerde versie tegen de nieuwste release, met een link | none | - | partial | OpenStentor toont de firmwarestatus en opent de URL van de updater. |
| Optionele firmware-updates kunnen worden uitgeschakeld (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Sneltoetsen en automatisering

| Functie | Waar officieel | Sinds FW | OpenStentor nu | Opmerkingen |
|---|---|---|---|---|
| Stream Deck-bediening via MIDI | none (help article) | - | partial | Een Stream Deck kan opdrachten van OpenStentor uitvoeren; het loopt niet via MIDI. |
| Stream Deck-plug-in voor de console (de eigen plug-in van RØDE) | app | - | partial | De Bitfocus Companion-module van OpenStentor bedient dempknoppen, virtuele faders, pads, banken en de recorder met live terugkoppeling en niveaubalken. Niet gedekt is alles wat de API niet aanbiedt (OBS, streaming, shows). De plug-in van RØDE is niet onderzocht en er is niets op een echte console geprobeerd. |
| Sneltoetsen en scripts die door pads worden geactiveerd | none | - | partial | Pads starten opdrachten, geluiden en sneltoetsen via MIDI-koppelingen, ingesteld vanaf de pagina Pads of in Instellingen. Globale sneltoetsen werken waar het bureaublad ze aanbiedt (GNOME 48 en nieuwer, KDE). |
| Opdrachtregel: `save-show`, `info` | none | - | yes (sim) | Geen officiële functie. |
| Systeemvak, starten bij inloggen, meldingen bij loskoppelen | none | - | yes (sim) | Elke melding heeft haar eigen schakelaar. GNOME toont zonder zijn extensie geen pictogram in het systeemvak. |
| OBS Studio: scènes wisselen met een bank pads, studiomodus met een take-pad, cut of fade, en een tally op de pads | none | - | partial | Vanaf 0.7.0, via de WebSocket-server die in OBS 28 en nieuwer zit, dus er wordt niets in OBS geïnstalleerd. OBS, Scènes en pads: elk pad van een bank krijgt een scène, een take-pad zet het voorbeeld in de lucht, de overgang is een cut of een fade, en het pad van de scène in de lucht licht op op de pagina en, als je dat vraagt, op de console. Geschreven; nog niet geprobeerd met OBS en een echte console. |
| OBS Studio: een bron tonen of verbergen, een ingang dempen, herhalingsbuffer, schermafbeelding, virtuele camera, opname en stream vanaf een pad; een virtuele fader die het volume van een ingang regelt | none | - | partial | Elk daarvan is een padactie onder ‘OBS bedienen’ in de editor van een pad. In de geavanceerde modus kan een virtuele fader aan een ingang van OBS worden gekoppeld, en een fysieke fader wordt nooit bewogen. Geschreven; nog niet geprobeerd met OBS en een echte console. |
| Bediening op afstand met een telefoon of tablet: faders, dempen, pads, recorder | none | - | partial | Een pagina die OpenStentor op hetzelfde netwerk aanbiedt, voor Android en iOS zonder iets te installeren. Ze staat uit totdat je haar aanzet, een code van 6 cijfers koppelt elk apparaat, en het verkeer loopt over gewoon HTTP, dus gebruik een netwerk dat je vertrouwt. Instellingen, Afstandsbediening toont de gekoppelde apparaten en vergeet ze. Geschreven; nog niet geprobeerd met een echte console. |
| Ongedaan maken en opnieuw uitvoeren van de consoleinstellingen die in OpenStentor zijn gewijzigd | none | - | partial | De Instellingen hebben naast het zoekveld de toetsen Ongedaan en Opnieuw, met Ctrl+Z, Ctrl+Shift+Z en Ctrl+Y. Het slepen van een schuif is één stap. De geschiedenis eindigt met de console, en de instellingen van OpenStentor zelf horen er niet bij. Geschreven; nog niet geprobeerd met een echte console. |
| De mix delen op het lokale netwerk: een HTTP-stream (browser, VLC, OBS), een RTP-stream met lage latentie aangekondigd via SAP, de VBAN-intercom in twee richtingen | none | - | partial | Niet in de officiële hulpmiddelen. Uit tot je het aanzet, alleen lokaal netwerk, er wordt niets op de console geschreven. Uitzenden, Lokaal netwerk. Zonder console en zonder compileren geschreven: zie [local-network.md](local-network.md) voor wat niet is gecontroleerd. |
| Geluidsuitgangen op het netwerk: een RTSP-server (VLC, ffplay, Media Source van OBS; UDP en TCP, wachtwoord en adressenlijst) en NDI-geluid via GStreamer als de NDI-plug-in en de NDI-runtime zijn geïnstalleerd | none | - | partial | Niet in de officiële hulpmiddelen. Geavanceerd, standaard uit. De bibliotheek van NDI wordt nooit meegeleverd, en NDI® is een geregistreerd handelsmerk van Vizrt NDI AB. Zonder console en zonder compiler geschreven: zie [local-network.md](local-network.md). |
| Mixen op deze computer uit de kanalen van de console, om elke uitgang te sturen wat hij nodig heeft en kanalen weg te laten | none | - | partial | Er wordt niets in de console geschreven: de mixen bestaan alleen op deze computer. Elk kanaal heeft een schakelaar en een niveau, en in de expertmodus een mute en een panning; de mix is mono of stereo, met een limiter op -1 dBFS. De netwerkuitgangen, de intercom en het radiostreamen kunnen hem versturen, en op Linux kan hij aan andere programma’s worden aangeboden. Geschreven zonder console en zonder compiler: zie [local-network.md](local-network.md). |
| Virtuele kanalen: één microfoon van meerdere kanalen van de console, met low cut, ruisonderdrukking en andere effecten, voor Discord, OBS of een gesprek | none | - | partial | Een tabblad van de pagina Computer, tussen Afspelen en Microfoons; het is ook een mix van Uitzenden, Mixes, dus de radio en de netwerkuitgangen kunnen het sturen. Acht effecten in een volgorde naar keuze en een ruisonderdrukking (RNNoise) die op elk systeem hetzelfde is en 20 ms toevoegt. Op Linux is het een eigen microfoon; op Windows en macOS wordt het afgespeeld in een virtuele kabel die je installeert. Er wordt niets naar de console geschreven. Geschreven, effecten getest op gemaakte geluiden, niet geprobeerd in een echt gesprek, op Windows of op macOS: zie [virtual-channels.md](virtual-channels.md). |
| macOS en Windows | app | - | partial | Beide worden op testmachines geïnstalleerd en geopend; geen van beide is al met een console gebruikt. |

## Bewust niet overgenomen

RØDECaster Studio (upload naar de cloud, inloggen met een account), beheer van CallMe-abonnementen en betalingen, registratie van een RØDE-account
en de videokant van RØDECaster Video vallen buiten bereik: ze hangen af van de onlinediensten van RØDE of van een ander product.
