import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funktioner i ${NAME} til ${COMPATIBLE}`,
	description: `Alle funktioner i ${COMPATIBLE}, med det, som ${NAME} dækker i dag, det, der kun virker i tests, og det, der bliver på konsollen.`,
	heading: 'Funktioner',
	lead: `Hvad konsollen kan, og hvor ${NAME} står på hvert punkt. »Simulator« betyder, at funktionen virker med den indbyggede, simulerede konsol og endnu ikke er bekræftet på en rigtig. »Kun på konsollen« betyder, at der ikke er noget for en computer at gøre.`,
	looks: {
		pads: {
			title: 'Form hver lyd.',
			text: 'Klip stilheden væk, fade ind, fade ud, og bestem, hvad et tryk gør. Padsene sidder, hvor fingrene venter dem, med konsollens farver.',
			alt: 'Siden Pads: de otte farvede pads i en bank og lyden »Applause« med håndtag til klip og fades, dens gain og det, et tryk gør.'
		},
		mixes: {
			title: 'Bestem, hvem der hører hvad.',
			text: 'Vælg en udgang, og indstil så dens mix. En faderknap, der kun er et omrids, følger sin fader. En hvid har sit eget niveau, kun til de ører.',
			alt: 'Siden Mix: hovedtelefoner, højttalere og opkald øverst og én fader til hver kilde, som de første hovedtelefoner hører.'
		},
		recordings: {
			title: 'Se, at der bliver optaget.',
			text: 'Tiden i stor skrift, i en ring, der tæller sekunderne, og hvor mange timer der stadig er plads til på kortet. Sæt kryds ved de optagelser, du vil have, og kopier dem.',
			alt: 'Siden Optagelser, mens konsollen optager: en rød ring om tiden, med Stop og Markør, og listen over optagelserne på kortet.'
		},
		cuts: {
			title: 'Fjern det, der gik galt.',
			text: 'Lyt til din kopi, klip starten, slutningen eller et stykke væk, og eksportér den med den lydstyrke, podcasts kræver. Selve kopien ændres aldrig.',
			alt: 'Et afsnit åbent på siden Optagelser: dets bølgeform i farver, med markørerne, de stykker, der allerede er klippet væk, og et, der er på vej ud.'
		},
		computer: {
			title: 'Læg hvert program på en fader.',
			text: 'Træk musikken, spillet eller opkaldet hen på den fader, du vil have det på. Hvert program beholder sin egen lydstyrke. Til Linux, med PipeWire.',
			alt: 'Siden Computer: én kolonne til hver fader, med de programmer, der spiller der, og lydstyrken for hvert af dem.'
		},
		shows: {
			title: 'Se et show, før du henter det tilbage.',
			text: 'Hvert show er tegnet, sådan som konsollen ville stå. Sammenlign det med det, du har nu, og gendan det så.',
			alt: 'Siden Shows: to gemte shows og en tegning af konsollen, som »Solo« ville indstille den.'
		}
	},
	today: 'Det, der virker i dag',
	point: 'Punkt for punkt',
	state: 'Status',
	all: 'Alle',
	states: { available: 'Tilgængelig', partial: 'Delvis', planned: 'Planlagt', 'out-of-scope': 'Uden for projektet', 'console-only': 'Kun på konsollen' },
	search: 'Søg i funktionerne',
	shown: { one: '{count} funktion vist', other: '{count} funktioner vist' },
	feature: 'Funktion',
	stateIn: `Status i ${NAME}`,
	notes: 'Noter',
	simulator: 'Simulator',
	where: {
		console: 'Kun på konsollen',
		app: 'Kun i den officielle app',
		both: 'På konsollen og i den officielle app',
		none: 'Ikke i de officielle værktøjer',
		tree: 'Kun i konsollens tilstand',
		article: 'hjælpeartikel'
	},
	since: {
		launch: 'fra lanceringen',
		firmware: 'fra firmware {version}',
		app: 'fra appen {version}',
		duo: 'fra lanceringen af Duo',
		beta: 'beta',
		persistent: 'vedvarende',
		moreControl: 'mere kontrol fra {version}',
		final: 'endelig i {version}'
	},
	nothing: 'Ingen funktion passer. Fjern et ord, eller vælg »Alle«.',
	leftOut: 'Udeladt med vilje'
};
