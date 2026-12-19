import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Rundtur i ${NAME}`,
	description: `${NAME} side for side, med billeder af selve programmet: konsol, kanaler, pads, mix, optagelser, shows, computerlyd, udsendelse og indstillinger.`,
	heading: 'Rundtur i programmet',
	lead: 'Her er programmets sider, som de ser ud med den simulerede konsol. Hvert billede følger dit lyse eller mørke tema.',
	simple: 'Enkel tilstand',
	advanced: 'Avanceret tilstand',
	advancedNote: 'Den avancerede tilstand viser flere knapper og de værdier, konsollen gemmer. Den flytter aldrig noget af sig selv.',
	pages: {
		console: {
			title: 'Konsol',
			text: 'Den første side viser din konsol, som den er lige nu: de seks kanaler, deres niveauer og deres taster. Vælg en kanal for at indstille den.',
			alt: 'Siden Konsol: en tegning af konsollen med dens faders, niveauer og taster.'
		},
		channels: {
			title: 'Kanaler',
			text: 'Vælg kilden, mikrofonen og stemmebehandlingen, og følg niveauet, mens du taler. Siden siger til, når en kanal overstyrer, eller en kondensatormikrofon mangler sine 48 V.',
			alt: 'Siden Kanaler: gain-knappen med sin niveauring, kilden, mikrofonen og stemmebehandlingen.'
		},
		pads: {
			title: 'Pads',
			text: 'Padsene ligger som på konsollen, med deres farver. Vælg et for at beskære lyden, indstille dets gain og bestemme, hvad et tryk gør.',
			alt: 'Siden Pads: de otte farvede pads i en bank og indstillingerne for lyden på et af dem.'
		},
		mixes: {
			title: 'Mix',
			text: 'Vælg en udgang: hovedtelefoner, højttalere, computeren eller et opkald. En grå linje under titlen siger, hvem der hører den, og hvad dens tilstand betyder. Hæv eller sænk det, den hører; en kilde kan følge sin fader eller have sit eget niveau i det mix.',
			alt: 'Siden Mix: udgangene øverst, en linje, der siger, hvem der hører den valgte, og en fader for hver kilde.'
		},
		recordings: {
			title: 'Optagelser',
			text: 'Se optagelserne på kortet, kopiér de afkrydsede til computeren og lyt til en kopi med »Lyt på denne computer«. Mens konsollen optager, vises tiden stor, sammen med det, der er tilbage på kortet.',
			alt: 'Siden Optagelser: listen over optagelserne på kortet og knapperne til at kopiere dem.'
		},
		shows: {
			title: 'Shows',
			text: 'Et show er en indstilling af konsollen, du har gemt. Sammenlign det med de nuværende indstillinger, før du gendanner det.',
			alt: 'Siden Shows: de gemte shows og en tegning af konsollen, som et af dem ville indstille den.'
		},
		computer: {
			title: 'Computerlyd',
			text: 'Fire faner. Afspilning: hver af konsollens kanaler er et bånd, og hvert program en linje med sin lydstyrke og sin mute-tast; træk en linje til et andet bånd. Virtuelle kanaler: én mikrofon lavet af dine kanaler, renset til Discord eller OBS. Mikrofoner og Kontrol runder det af. Afspilning kræver Linux med PipeWire.',
			alt: 'Siden Computer, fanen Afspilning: et bånd for hver af konsollens kanaler og en linje for hvert program, der spiller på det.'
		},
		broadcast: {
			title: 'Udsendelse',
			text: 'Alt det, der forlader programmet, i fire faner: Radio, Lokalt netværk, Mix og Gæster. Den øverste linje siger, hvad der er i luften, med en tast, der stopper det. Radio åbner med tasten til at gå i luften, så serverne som linjer. Lige efter skifter siden OBS scener fra padsene og kører kompositioner.',
			alt: 'Siden Udsendelse, fanen Radio: tasten til at gå i luften, programnavnet og listen over radioservere.'
		},
		settings: {
			title: 'Indstillinger',
			text: 'Alt om konsollen og programmet står i én liste med en søgning øverst. Skriv et ord som “nat”, så kommer den indstilling, der passer, først.',
			alt: 'Siden Indstillinger: søgefeltet, listen over afsnit og det åbne afsnit.'
		}
	},
	extras: {
		network: {
			title: 'Lokalt netværk',
			text: 'Én linje for hver måde at lytte på: en kontakt, hvad det gør at slå den til og for hvem, tilstanden med ord, adressen og »Kopiér adressen«. Indstillingerne åbnes på stedet.',
			alt: 'Fanen Lokalt netværk med første linje slået til: dens adresse, tasten der kopierer den og dens indstillinger åbnet nedenunder.'
		},
		desk: {
			title: 'Mix, lavet på denne computer',
			text: 'Fanen Mix er et mixerbord til denne computer: en strimmel for hver af konsollens kanaler med tast, fader, måler og mute-tast og en master. Et mix kan være det, radioen eller en udgang sender.',
			alt: 'Fanen Mix i Udsendelse: en strimmel for hver af konsollens kanaler og masterstrimlen.'
		},
		deskAdvanced: {
			title: 'Bordet i avanceret tilstand',
			text: 'Avanceret tilstand tilføjer en panorering under hver tast og limiteren. Under bordet kommer effekterne for én kanal, mixets forsinkelse og dets presets.',
			alt: 'Fanen Mix i Udsendelse i avanceret tilstand: hver kanals panorering og under bordet effekterne for én kanal.'
		}
	}
};
