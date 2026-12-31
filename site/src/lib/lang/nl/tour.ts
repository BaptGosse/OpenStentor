import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Rondleiding door ${NAME}`,
	description: `${NAME} pagina voor pagina, met beelden van de applicatie zelf: console, kanalen, pads, mixen, opnames, shows, computeraudio, uitzenden en instellingen.`,
	heading: 'Rondleiding door de applicatie',
	lead: 'Dit zijn de pagina’s van de applicatie, zoals ze eruitzien met de gesimuleerde console. Elk beeld volgt je lichte of donkere thema.',
	simple: 'Eenvoudige modus',
	advanced: 'Geavanceerde modus',
	advancedNote: 'De geavanceerde modus toont meer bediening en de waarden die de console bewaart. Hij verandert nooit zelf iets.',
	pages: {
		console: {
			title: 'Console',
			text: 'De eerste pagina toont je console zoals hij nu is: de zes kanalen, hun niveaus en hun toetsen. Kies een kanaal om het in te stellen.',
			alt: 'De pagina Console: een tekening van de console met zijn faders, niveaus en toetsen.'
		},
		channels: {
			title: 'Kanalen',
			text: 'Kies de bron, de microfoon en de stembewerking, en kijk naar het niveau terwijl je praat. De pagina waarschuwt je als een kanaal overstuurt of een condensatormicrofoon geen 48 V heeft.',
			alt: 'De pagina Kanalen: de gainknop met zijn niveauring, de bron, de microfoon en de stembewerking.'
		},
		pads: {
			title: 'Pads',
			text: 'De pads liggen zoals op de console, met hun kleuren. Kies er een om het geluid bij te snijden, de gain in te stellen en te bepalen wat een druk doet.',
			alt: 'De pagina Pads: de acht gekleurde pads van een bank en de instellingen van het geluid van een ervan.'
		},
		mixes: {
			title: 'Mixen',
			text: 'Kies een uitgang: koptelefoon, luidsprekers, de computer of een gesprek. Een grijze regel onder de titel zegt wie hem hoort en wat zijn modus betekent. Verhoog of verlaag wat hij hoort; een bron kan zijn fader volgen of in die mix een eigen niveau hebben.',
			alt: 'De pagina Mixes: bovenaan de uitgangen, een regel die zegt wie de gekozen hoort, en een fader voor elke bron.'
		},
		recordings: {
			title: 'Opnames',
			text: 'Bekijk de opnames op de kaart, kopieer de aangevinkte naar de computer en beluister een kopie met ‘Op deze computer beluisteren’. Terwijl de console opneemt, staat de tijd groot in beeld, met wat er op de kaart over is.',
			alt: 'De pagina Opnames: de lijst met opnames op de kaart en de knoppen om ze te kopiëren.'
		},
		shows: {
			title: 'Shows',
			text: 'Een show is een opgeslagen instelling van de console. Vergelijk hem met de huidige instellingen voordat je hem terugzet.',
			alt: 'De pagina Shows: de opgeslagen shows en een tekening van de console zoals een ervan hem zou instellen.'
		},
		computer: {
			title: 'Computergeluid',
			text: 'Vier tabbladen. Afspelen: elk kanaal van de console is een band en elke applicatie een regel met haar volume en dempknop; sleep een regel naar een andere band. Virtuele kanalen: één microfoon van je kanalen, opgeschoond voor Discord of OBS. Microfoons en Controles maken het af. Afspelen vraagt Linux met PipeWire.',
			alt: 'De pagina Computer, tabblad Afspelen: een band voor elk kanaal van de console, met een regel voor elke applicatie die erop speelt.'
		},
		broadcast: {
			title: 'Uitzenden',
			text: 'Alles wat de applicatie verlaat, in vier tabbladen: Radio, Lokaal netwerk, Mixes en Gasten. De bovenste regel zegt wat er in de lucht is, met een toets die het stopt. Radio opent met de toets om uit te zenden, daarna de servers als regels. Direct daarna wisselt de pagina OBS scènes met de pads en start ze composities.',
			alt: 'De pagina Uitzenden, tabblad Radio: de toets om uit te zenden, de naam van de uitzending en de lijst met radioservers.'
		},
		settings: {
			title: 'Instellingen',
			text: 'Alles over de console en de applicatie staat in één lijst, met bovenaan een zoekveld. Typ een woord als “nacht” en de passende instelling staat vooraan.',
			alt: 'De pagina Instellingen: het zoekveld, de lijst met onderdelen en het geopende onderdeel.'
		}
	},
	extras: {
		network: {
			title: 'Lokaal netwerk',
			text: 'Eén regel per manier van luisteren: een schakelaar, wat inschakelen doet en voor wie, de toestand in woorden, het adres en ‘Adres kopiëren’. De instellingen openen ter plekke.',
			alt: 'Het tabblad Lokaal netwerk met de eerste regel aan: het adres, de toets die het kopieert en de instellingen eronder geopend.'
		},
		desk: {
			title: 'Mixes, gemaakt op deze computer',
			text: 'Het tabblad Mixes is een mengtafel voor deze computer: een strip voor elk kanaal van de console, met toets, fader, meter en dempknop, en een master. Een mix kan zijn wat de radio of een uitgang verstuurt.',
			alt: 'Het tabblad Mixes van Uitzenden: een strip voor elk kanaal van de console en de masterstrip.'
		},
		deskAdvanced: {
			title: 'De tafel in de geavanceerde modus',
			text: 'De geavanceerde modus voegt onder elke toets een panorama en de limiter toe. Onder de tafel komen de effecten van één kanaal, de vertraging van de mix en zijn presets.',
			alt: 'Het tabblad Mixes van Uitzenden in de geavanceerde modus: het panorama van elk kanaal en onder de tafel de effecten van één kanaal.'
		}
	}
};
