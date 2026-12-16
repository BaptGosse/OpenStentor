import { NAME } from '#lib/brand.ts';
import type { Lang } from './copy.ts';

interface Chrome {
	features: string;
	docs: string;
	guides: string;
	linux: string;
	tests: string;
	download: string;
	main: string;
	more: string;
	motto: [string, string];
	story: string;
	skip: string;
	other: string;
	otherCode: Lang;
	legal: string;
	/** The link to the page that names the publisher and the host. */
	notice: string;
	/** The sentence about the licence, then its name, which is the link. */
	licence: [string, string];
	reserved: string;
	source: string;
	/** Said in the place of the link to the source code while it is not published. */
	sourceSoon: string;
}

/** The words around every page. */
export const CHROME: Record<Lang, Chrome> = {
	en: {
		features: 'Features',
		docs: 'Help',
		guides: 'Guides',
		linux: 'Use the RØDECaster Pro II on Linux',
		tests: 'Tests',
		download: 'Download',
		main: 'Main',
		more: 'Footer',
		motto: ['Loud, clear', 'and free as the air'],
		story: 'In the Iliad, Stentor had the voice of fifty men. Fifty bars, one voice.',
		skip: 'Skip to the content',
		other: 'Français',
		otherCode: 'fr',
		legal:
			`${NAME} is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner.`,
		notice: 'Legal notice',
		licence: ['Free software under the', 'Mozilla Public License 2.0'],
		reserved: 'The name and the logo are reserved.',
		source: 'Source code',
		sourceSoon: 'The source code will be published with the first version.'
	},
	fr: {
		features: 'Fonctions',
		docs: 'Aide',
		guides: 'Guides',
		linux: 'Utiliser la RØDECaster Pro II sous Linux',
		tests: 'Tests',
		download: 'Télécharger',
		main: 'Navigation principale',
		more: 'Pied de page',
		motto: ['Haut, fort', 'et libre comme l’air'],
		story: 'Dans l’Iliade, Stentor avait la voix de cinquante hommes. Cinquante barres, une seule voix.',
		skip: 'Aller au contenu',
		other: 'English',
		otherCode: 'en',
		legal:
			`${NAME} est un projet indépendant. Il n’est ni affilié à RØDE Microphones, ni approuvé ou pris en charge par cette société. RØDE et RØDECaster sont des marques de leur propriétaire.`,
		notice: 'Mentions légales',
		licence: ['Logiciel libre sous', 'licence publique Mozilla 2.0'],
		reserved: 'Le nom et le logo sont réservés.',
		source: 'Code source',
		sourceSoon: 'Le code source sera publié avec la première version.'
	}
};
