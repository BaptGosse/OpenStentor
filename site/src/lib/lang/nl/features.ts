import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Functies van ${NAME} voor de ${COMPATIBLE}`,
	description: `Alle functies van de ${COMPATIBLE}, met wat ${NAME} nu al kan, wat het alleen in tests doet en wat op de console zelf blijft.`,
	heading: 'Functies',
	lead: `Wat de console kan en hoe ver ${NAME} er per punt mee is. ‘Simulator’ betekent dat de functie werkt met de ingebouwde gesimuleerde console en nog op een echte console moet worden bevestigd. ‘Alleen op de console’ betekent dat er voor een computer niets te doen is.`,
	looks: {
		pads: {
			title: 'Geef elk geluid vorm.',
			text: 'Knip de stilte weg, fade in, fade uit en kies wat een druk op de pad doet. De pads zitten waar je vingers ze verwachten, met de kleuren van de console.',
			alt: 'De pagina Pads: de acht gekleurde pads van een bank en het geluid ‘Applause’ met de grepen voor knippen en faden, de gain en wat een druk doet.'
		},
		mixes: {
			title: 'Bepaal wie wat hoort.',
			text: 'Kies een uitgang en stel dan de mix in. Een faderknop met alleen een omtrek volgt zijn fader. Een witte heeft een eigen niveau, alleen voor deze oren.',
			alt: 'De pagina Mixes: bovenaan de koptelefoons, de speakers en de gesprekken, en een fader voor elke bron die de eerste koptelefoon hoort.'
		},
		recordings: {
			title: 'Zie dat de opname loopt.',
			text: 'De tijd, groot, in een ring die de seconden telt, en hoeveel uur er nog op de kaart past. Vink de opnames aan die je wilt hebben en kopieer ze.',
			alt: 'De pagina Opnames terwijl de console opneemt: een rode ring om de tijd, met Stop en Marker, en de lijst met opnames op de kaart.'
		},
		cuts: {
			title: 'Haal eruit wat misging.',
			text: 'Luister je kopie terug, knip het begin, het eind of een stuk ertussen weg en exporteer haar op het volume dat podcasts vragen. De kopie zelf verandert nooit.',
			alt: 'Een aflevering open op de pagina Opnames: de golfvorm in kleur, met de markers, de stukken die al weg zijn en één die op het punt staat te verdwijnen.'
		},
		computer: {
			title: 'Zet elke app op een fader.',
			text: 'Sleep de muziek, de game of het gesprek naar de fader die je wilt. Elke app houdt een eigen volume. Voor Linux, met PipeWire.',
			alt: 'De pagina Computer: één strook voor elke fader, met de apps die daar spelen en het volume van elke app.'
		},
		shows: {
			title: 'Bekijk een show voordat je hem terugzet.',
			text: 'Elke show wordt getekend zoals de console er dan bij staat. Vergelijk hem met wat je nu hebt en zet hem dan terug.',
			alt: 'De pagina Shows: twee opgeslagen shows en een tekening van de console zoals ‘Solo’ die zou instellen.'
		}
	},
	today: 'Wat vandaag werkt',
	point: 'Punt voor punt',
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
