import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Fonctions de ${NAME} pour la ${COMPATIBLE}`,
	description: `Toutes les fonctions de la ${COMPATIBLE}, avec ce que ${NAME} couvre aujourd’hui, ce qu’il ne fait encore qu’en test et ce qui reste sur la console.`,
	heading: 'Fonctions',
	lead: `Ce que la console sait faire, et où en est ${NAME} sur chaque point. « Simulateur » veut dire que la fonction marche avec la console simulée intégrée et reste à confirmer sur une vraie. « Console seulement » veut dire qu’il n’y a rien à faire depuis un ordinateur.`,
	looks: {
		pads: {
			title: 'Façonnez chaque son.',
			text: 'Coupez le silence, faites entrer et sortir le son en fondu, et choisissez ce que fait un appui. Les pads sont là où vos doigts les attendent, aux couleurs de la console.',
			alt: 'La page Pads : les huit pads colorés d’une banque, et le son « Applause » avec ses poignées de découpe et de fondu, son gain et ce que fait un appui.'
		},
		mixes: {
			title: 'Décidez ce qu’ils doivent entendre.',
			text: 'Choisissez une sortie, puis réglez son mixage. Un bouton cerclé suit son fader. Un bouton blanc a son propre niveau, pour ces oreilles-là seulement.',
			alt: 'La page Mixages : les casques, les enceintes et les appels en haut, et un fader pour chaque source qu’entend le premier casque.'
		},
		recordings: {
			title: 'Voyez que ça enregistre.',
			text: 'Le temps, en grand, dans un anneau qui compte les secondes, et le nombre d’heures qu’il reste sur la carte. Cochez les enregistrements voulus et copiez-les.',
			alt: 'La page Enregistrements pendant que la console enregistre : un anneau rouge autour du temps, avec Stop et Marqueur, et la liste des enregistrements de la carte.'
		},
		cuts: {
			title: 'Retirez ce qui est de trop.',
			text: 'Écoutez votre copie, coupez le début, la fin ou un passage, puis exportez-la au volume que demandent les podcasts. La copie, elle, ne change jamais.',
			alt: 'Un épisode ouvert dans la page Enregistrements : sa forme d’onde en couleurs, avec les marqueurs, les passages déjà coupés et un autre sur le point de l’être.'
		},
		computer: {
			title: 'Mettez chaque application sur un fader.',
			text: 'Glissez la musique, le jeu ou l’appel sur le fader voulu. Chacun garde son propre volume. Pour Linux, avec PipeWire.',
			alt: 'La page Ordinateur : une tranche par fader, avec les applications qui y jouent et le volume de chacune.'
		},
		shows: {
			title: 'Regardez un show avant de le rappeler.',
			text: 'Chaque show est dessiné comme le serait la console. Comparez-le à l’état actuel, puis restaurez-le.',
			alt: 'La page Shows : deux shows enregistrés, et un dessin de la console telle que « Solo » la règlerait.'
		}
	},
	today: 'Ce qui marche aujourd’hui',
	point: 'Point par point',
	state: 'État',
	all: 'Toutes',
	states: { available: 'Disponible', partial: 'Partielle', planned: 'Prévue', 'out-of-scope': 'Hors périmètre', 'console-only': 'Console seulement' },
	search: 'Rechercher une fonction',
	shown: { one: '{count} fonction affichée', other: '{count} fonctions affichées' },
	feature: 'Fonction',
	stateIn: `État dans ${NAME}`,
	notes: 'Notes',
	simulator: 'Simulateur',
	where: {
		console: 'Sur la console seulement',
		app: 'Dans l’application officielle seulement',
		both: 'Sur la console et dans l’application officielle',
		none: 'Absent des outils officiels',
		tree: 'Dans l’état de la console seulement',
		article: 'article d’aide'
	},
	since: {
		launch: 'dès le lancement',
		firmware: 'depuis le micrologiciel {version}',
		app: 'depuis l’application {version}',
		duo: 'dès le lancement de la Duo',
		beta: 'bêta',
		persistent: 'persistant',
		moreControl: 'plus de contrôle depuis {version}',
		final: 'définitif en {version}'
	},
	nothing: 'Aucune fonction ne correspond. Retirez un mot ou choisissez « Toutes ».',
	leftOut: 'Laissé de côté volontairement'
};
