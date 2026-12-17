import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Fonctions de ${NAME} pour la ${COMPATIBLE}`,
	description: `La liste des fonctions de la ${COMPATIBLE}, avec ce qui marche aujourd’hui dans ${NAME} sous Linux, ce qui est en test et ce qui reste sur la console.`,
	heading: 'Fonctions',
	lead: `Quelques pages de l’application, puis la liste de tout ce que fait la console, avec ce qu’${NAME} en couvre. « Simulateur » veut dire que la fonction marche avec la console simulée intégrée et qu’il reste à la confirmer sur une vraie. « Console seulement » veut dire qu’un ordinateur n’a rien à y faire.`,
	looks: {
		pads: {
			title: 'Les sons des pads',
			text: 'Vous pouvez couper les silences, ajouter un fondu au début ou à la fin, changer le gain et choisir ce qui se passe quand on appuie. Les pads sont rangés comme sur la console, avec leurs couleurs.',
			alt: 'La page Pads : les huit pads colorés d’une banque, et le son « Applause » avec ses poignées de découpe et de fondu, son gain et ce que fait un appui.'
		},
		mixes: {
			title: 'Un mixage par sortie',
			text: 'Choisissez un casque, les enceintes ou un appel, puis montez ou baissez ce qu’on y entend. Quand le bouton est seulement cerclé, la source suit son fader. Quand il est blanc, elle a un niveau à part dans ce mixage.',
			alt: 'La page Mixages : les casques, les enceintes et les appels en haut, et un fader pour chaque source qu’entend le premier casque.'
		},
		recordings: {
			title: 'Enregistrer',
			text: 'Pendant l’enregistrement, le temps s’affiche en grand, avec le nombre d’heures qu’il reste sur la carte. La liste des enregistrements est à côté : cochez ceux que vous voulez copier sur l’ordinateur.',
			alt: 'La page Enregistrements pendant que la console enregistre : un anneau rouge autour du temps, avec Stop et Marqueur, et la liste des enregistrements de la carte.'
		},
		cuts: {
			title: 'Couper un enregistrement',
			text: 'Écoutez votre copie, coupez le début, la fin ou un passage, puis exportez le résultat au volume demandé par les plateformes de podcast. Les coupes ne s’appliquent qu’à l’export, vous gardez donc la copie entière.',
			alt: 'Un épisode ouvert dans la page Enregistrements : sa forme d’onde en couleurs, avec les marqueurs, les passages déjà coupés et un autre sur le point de l’être.'
		},
		computer: {
			title: 'Une application par fader',
			text: 'Glissez la musique ou le jeu vers le fader que vous voulez. Chaque application garde aussi un volume à elle. Il faut être sous Linux, avec PipeWire.',
			alt: 'La page Ordinateur : une tranche par fader, avec les applications qui y jouent et le volume de chacune.'
		},
		shows: {
			title: 'Les shows enregistrés',
			text: 'Un show s’affiche sous la forme d’une console dessinée, avec la place de ses faders et la couleur de ses pads. Vous pouvez le comparer aux réglages actuels avant de le restaurer.',
			alt: 'La page Shows : deux shows enregistrés, et un dessin de la console telle que « Solo » la règlerait.'
		}
	},
	today: 'Ce qui marche aujourd’hui',
	point: 'La liste complète',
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
