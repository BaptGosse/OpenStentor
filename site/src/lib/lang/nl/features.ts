import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Functies van ${NAME} voor de ${COMPATIBLE}`,
	description: `De functies van de ${COMPATIBLE}: wat er vandaag werkt in ${NAME} op Linux, wat nog getest wordt en wat alleen op de console kan.`,
	heading: 'Functies',
	lead: `Een paar pagina’s van de app, daarna de lijst van alles wat de console kan en hoeveel daarvan ${NAME} dekt. ‘Simulator’ betekent dat de functie werkt met de ingebouwde gesimuleerde console en nog op een echte console moet worden bevestigd. ‘Alleen op de console’ betekent dat er voor een computer niets te doen is.`,
	looks: {
		pads: {
			title: 'De geluiden van de pads',
			text: 'Je kunt de stilte wegknippen, een fade aan het begin of het eind toevoegen, de gain aanpassen en kiezen wat er gebeurt als je drukt. De pads liggen zoals op de console, in hun eigen kleuren.',
			alt: 'De pagina Pads: de acht gekleurde pads van een bank en het geluid ‘Applause’ met de grepen voor knippen en faden, de gain en wat een druk doet.'
		},
		mixes: {
			title: 'Eén mix per uitgang',
			text: 'Kies een koptelefoon, de speakers of een gesprek en bepaal hoe hard daar wat te horen is. Heeft de faderknop alleen een omtrek, dan volgt de bron zijn fader. Is hij wit, dan heeft de bron in deze mix een eigen niveau.',
			alt: 'De pagina Mixes: bovenaan de koptelefoons, de speakers en de gesprekken, en een fader voor elke bron die de eerste koptelefoon hoort.'
		},
		recordings: {
			title: 'Opname',
			text: 'Terwijl de console opneemt, staat de tijd groot op het scherm, met het aantal uren dat nog op de kaart past. Ernaast staat de lijst met opnames: vink aan wat je naar de computer wilt kopiëren.',
			alt: 'De pagina Opnames terwijl de console opneemt: een rode ring om de tijd, met Stop en Marker, en de lijst met opnames op de kaart.'
		},
		cuts: {
			title: 'Een opname bijknippen',
			text: 'Luister je kopie terug, knip het begin, het eind of een stuk ertussen weg en exporteer het resultaat op het volume dat podcastplatforms vragen. De knipbewerkingen gelden alleen voor de export, dus de hele kopie blijft bewaard.',
			alt: 'Een aflevering open op de pagina Opnames: de golfvorm in kleur, met de markers, de stukken die al weg zijn en één die op het punt staat te verdwijnen.'
		},
		computer: {
			title: 'Eén app per fader',
			text: 'Sleep de muziek of de game naar de fader die je wilt. Elke app houdt daarnaast een eigen volume. Dit werkt alleen op Linux, met PipeWire.',
			alt: 'De pagina Computer: één strook voor elke fader, met de apps die daar spelen en het volume van elke app.'
		},
		shows: {
			title: 'Bewaarde shows',
			text: 'Een show verschijnt als een tekening van de console, met de faders op hun plek en de pads in kleur. Je kunt hem vergelijken met de huidige instellingen voordat je hem terugzet.',
			alt: 'De pagina Shows: twee opgeslagen shows en een tekening van de console zoals ‘Solo’ die zou instellen.'
		}
	},
	today: 'Wat vandaag werkt',
	point: 'De volledige lijst',
	state: 'Status',
	all: 'Alles',
	states: { available: 'Beschikbaar', partial: 'Gedeeltelijk', planned: 'Gepland', 'out-of-scope': 'Valt buiten het project', 'console-only': 'Alleen op de console' },
	search: 'Zoek in de functies',
	shown: { one: '{count} functie getoond', other: '{count} functies getoond' },
	feature: 'Functie',
	stateIn: `Status in ${NAME}`,
	notes: 'Opmerkingen',
	simulator: 'Simulator',
	where: {
		console: 'Alleen op de console',
		app: 'Alleen in de officiële app',
		both: 'Op de console en in de officiële app',
		none: 'Niet in de officiële hulpmiddelen',
		tree: 'Alleen in de status van de console',
		article: 'helpartikel'
	},
	since: {
		launch: 'vanaf de lancering',
		firmware: 'vanaf firmware {version}',
		app: 'vanaf app {version}',
		duo: 'vanaf de lancering van de Duo',
		beta: 'bèta',
		persistent: 'blijvend',
		moreControl: 'meer controle vanaf {version}',
		final: 'definitief in {version}'
	},
	nothing: 'Geen enkele functie past. Haal een woord weg of kies ‘Alles’.',
	leftOut: 'Bewust weggelaten'
};
