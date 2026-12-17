import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funktioner i ${NAME} til ${COMPATIBLE}`,
	description: `Funktionerne i ${COMPATIBLE}: hvad der virker i ${NAME} på Linux i dag, hvad der stadig prøves af, og hvad der kun kan gøres på konsollen.`,
	heading: 'Funktioner',
	lead: `Nogle få sider fra programmet, og så listen over alt, hvad konsollen kan, og hvor meget af det ${NAME} dækker. »Simulator« betyder, at funktionen virker med den indbyggede, simulerede konsol og endnu ikke er bekræftet på en rigtig. »Kun på konsollen« betyder, at der ikke er noget for en computer at gøre.`,
	looks: {
		pads: {
			title: 'Padsenes lyde',
			text: 'Du kan klippe stilheden væk, lægge en fade på starten eller slutningen, ændre gainet og vælge, hvad der sker, når du trykker. Padsene sidder som på konsollen, i deres egne farver.',
			alt: 'Siden Pads: de otte farvede pads i en bank og lyden »Applause« med håndtag til klip og fades, dens gain og det, et tryk gør.'
		},
		mixes: {
			title: 'Et mix til hver udgang',
			text: 'Vælg et par hovedtelefoner, højttalerne eller et opkald, og juster, hvor meget der høres dér. Er faderknappen kun et omrids, følger kilden sin fader. Er den hvid, har kilden sit eget niveau i dette mix.',
			alt: 'Siden Mix: hovedtelefoner, højttalere og opkald øverst og én fader til hver kilde, som de første hovedtelefoner hører.'
		},
		recordings: {
			title: 'Optagelse',
			text: 'Mens konsollen optager, står tiden stort på skærmen, sammen med antallet af timer, der er plads til på kortet. Listen over optagelser ligger ved siden af: Sæt kryds ved dem, du vil kopiere til computeren.',
			alt: 'Siden Optagelser, mens konsollen optager: en rød ring om tiden, med Stop og Markør, og listen over optagelserne på kortet.'
		},
		cuts: {
			title: 'Klip en optagelse',
			text: 'Lyt til din kopi, klip starten, slutningen eller et stykke væk, og eksportér resultatet med den lydstyrke, podcastplatforme kræver. Klippene gælder kun eksporten, så du beholder hele kopien.',
			alt: 'Et afsnit åbent på siden Optagelser: dets bølgeform i farver, med markørerne, de stykker, der allerede er klippet væk, og et, der er på vej ud.'
		},
		computer: {
			title: 'Et program på hver fader',
			text: 'Træk musikken eller spillet hen på den fader, du vil have. Hvert program beholder desuden sin egen lydstyrke. Det kræver Linux med PipeWire.',
			alt: 'Siden Computer: én kolonne til hver fader, med de programmer, der spiller der, og lydstyrken for hvert af dem.'
		},
		shows: {
			title: 'Gemte shows',
			text: 'Et show vises som en tegning af konsollen, med faderne på plads og padsene i farver. Du kan sammenligne det med de nuværende indstillinger, før du gendanner det.',
			alt: 'Siden Shows: to gemte shows og en tegning af konsollen, som »Solo« ville indstille den.'
		}
	},
	today: 'Det, der virker i dag',
	point: 'Hele listen',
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
