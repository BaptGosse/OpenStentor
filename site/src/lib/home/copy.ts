import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { Scene } from '#lib/studio/scenes.ts';

export type Lang = 'en' | 'fr';

interface Chapter {
	above: string;
	title: string;
	text: string;
}

export interface Copy {
	title: string;
	description: string;
	note: string;
	/** Whose design the console is, said where it first appears. */
	pictured: string;
	/** What the software is, in plain words. */
	plain: string;
	console: string;
	/** What the picture of the application shows. */
	screen: string;
	/** From one end of the film to the other. */
	film: { skip: string; again: string };
	scenes: Record<Scene, Chapter>;
	/** Names of the six channels that have a fader. */
	channels: string[];
}

/* Each language is written for itself: neither is the translation of the other. */
export const COPY: Record<Lang, Copy> = {
	en: {
		title: `${NAME}, free software for your console`,
		description: `${NAME} shows and sets up your console from your computer: voices, faders, mixes, pads, recordings and shows. Free and open source, for the ${COMPATIBLE}. Independent project, not affiliated with RØDE.`,
		note: 'Independent project, not affiliated with RØDE.',
		pictured: `Console pictured: ${COMPATIBLE}, designed and made by RØDE. ${NAME} is an independent project with no link to RØDE.`,
		plain: `${NAME} is a free and open-source application to control your ${COMPATIBLE}.`,
		console: 'Simulated console',
		screen: `The page of a channel in ${NAME}: a large gain knob set to 39 dB, ringed by the level of the voice, then the source, the microphone and the voice preset.`,
		film: { skip: 'Skip the film', again: 'Watch the film again' },
		scenes: {
			opening: { above: 'Free software for your console', title: 'Sounds like\na plan.', text: '' },
			voice: {
				above: 'Microphones',
				title: 'Say it like you mean it.',
				text: `Pick your microphone, start talking, and ${NAME} tells you how much gain it needs. Phantom power, filters and compressor are right there, under the names the console gives them.`
			},
			faders: {
				above: 'Faders',
				title: 'They keep in touch.',
				text: 'Push a fader on the console and it moves on screen. Push it on screen and the sound follows. All nine channels are there, including the three you cannot reach by hand.'
			},
			mixes: {
				above: 'Mixes',
				title: 'To each their own.',
				text: 'Four pairs of headphones, the speakers, the stream, the call: every output has its own mix. Take a caller out of what they hear, and the echo goes too.'
			},
			pads: {
				above: 'Sixty-four pads',
				title: 'Hit after hit.',
				text: `Give a pad a file, trim it, pick its colour and decide what a press does. Most audio formats will do: ${NAME} converts them for the console.`
			},
			record: {
				above: 'Recording',
				title: 'For the record.',
				text: 'Start and pause from either side, then bring your recordings to the computer. The card stays where it is.'
			},
			app: {
				above: 'The application',
				title: 'The bigger picture.',
				text: 'Each channel gets a whole page, with its gain in the middle. Simple on the first day: flip one switch when you want the EQ and everything else.'
			},
			setup: {
				above: 'Shows',
				title: 'Right where you left it.',
				text: 'The whole console fits in one file. Try everything, change everything, then bring it all back. Passwords are left out unless you ask.'
			},
			apps: {
				above: 'Computer sound',
				title: 'Turn down the game, not your friends.',
				text: `On Linux, ${NAME} sends each application to the fader you choose: the music on one, the game on another, the chat on a third.`
			},
			download: { above: '', title: 'Over to you.', text: '' }
		},
		channels: ['Voice', 'Guest', 'Web', 'Chat', 'Game', 'Music']
	},
	fr: {
		title: `${NAME}, le logiciel libre pour votre console`,
		description: `${NAME} affiche et règle votre console depuis l’ordinateur : voix, faders, mixages, pads, enregistrements et sauvegardes. Gratuit et libre, pour la ${COMPATIBLE}. Projet indépendant, non affilié à RØDE.`,
		note: 'Projet indépendant, non affilié à RØDE.',
		pictured: `Console représentée : ${COMPATIBLE}, conçue et fabriquée par RØDE. ${NAME} est un projet indépendant, sans lien avec RØDE.`,
		plain: `${NAME} est une application libre et gratuite pour contrôler votre ${COMPATIBLE}.`,
		console: 'Console simulée',
		screen: `La page d’une voie dans ${NAME} : un grand bouton de gain réglé sur 39 dB, entouré du niveau de la voix, puis la source, le micro et le préréglage de la voix.`,
		film: { skip: 'Passer l’animation', again: 'Revoir le film' },
		scenes: {
			opening: { above: 'Le logiciel libre pour votre console', title: 'Ça va\ns’entendre.', text: '' },
			voice: {
				above: 'Micros',
				title: 'Haut la voix.',
				text: `Choisissez votre micro, parlez : ${NAME} vous dit où placer le gain. L’alimentation fantôme, les filtres et le compresseur sont juste à côté, avec les mots de la console.`
			},
			faders: {
				above: 'Faders',
				title: 'Au doigt et à l’œil.',
				text: 'Poussez un fader sur la console, il bouge à l’écran. Poussez-le à l’écran, le son suit. Les neuf voies sont là, même les trois que la main n’atteint pas.'
			},
			mixes: {
				above: 'Mixages',
				title: 'À chacun son son.',
				text: 'Quatre casques, les enceintes, le direct, l’appel en cours : chaque sortie a son propre mélange. Retirez votre invité de ce qu’il entend, et son écho disparaît.'
			},
			pads: {
				above: 'Soixante-quatre pads',
				title: 'Tapez dans le mille.',
				text: `Donnez un fichier à un pad, coupez ce qui dépasse, choisissez sa couleur et ce que fait l’appui. Le format importe peu : ${NAME} le convertit pour la console.`
			},
			record: {
				above: 'Enregistrement',
				title: 'C’est dans la boîte.',
				text: 'Lancez l’enregistrement d’un côté ou de l’autre, puis rapatriez vos prises sur l’ordinateur. La carte reste à sa place.'
			},
			app: {
				above: 'L’application',
				title: 'Voyez plus grand.',
				text: 'Chaque voie a sa page, et le gain y tient la première place. Simple le premier jour ; un clic ouvre l’égaliseur et tout le reste quand l’envie vous prend.'
			},
			setup: {
				above: 'Shows',
				title: 'Comme si de rien n’était.',
				text: 'Toute la console tient dans un fichier. Essayez tout, changez tout, puis retrouvez-la telle quelle. Les mots de passe n’y figurent que si vous le demandez.'
			},
			apps: {
				above: 'Son de l’ordinateur',
				title: 'Baissez le jeu, pas les copains.',
				text: `Sous Linux, ${NAME} envoie chaque application sur le fader de votre choix : la musique sur l’un, le jeu sur un autre, la discussion sur un troisième.`
			},
			download: { above: '', title: 'À vous le son.', text: '' }
		},
		channels: ['Voix', 'Invité', 'Web', 'Discussion', 'Jeu', 'Musique']
	}
};
