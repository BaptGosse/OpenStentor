import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: 'Œuvres tierces',
	description: 'Les polices, bibliothèques et images d’autres auteurs que contiennent ces pages, chacune avec sa version, ses auteurs, sa licence et sa provenance.',
	heading: 'Les œuvres des autres dans ces pages',
	lead: 'Ces pages contiennent des polices, des bibliothèques et des images que d’autres ont choisi de partager. Voici chacune, avec sa licence. Merci à leurs auteurs.',
	download: 'Télécharger en fichier texte',
	downloadText: 'Les mêmes mentions en un seul fichier, comme leurs licences demandent de les garder.',
	kinds: { typeface: 'Polices', library: 'Bibliothèques', picture: 'Images' },
	uses: {
		radioCanada: 'La police de toutes les pages.',
		onest: 'Les lettres cyrilliques des pages en russe.',
		notoSansSC: 'Les caractères des pages en chinois, réduits à ceux qu’elles utilisent.',
		three: 'Dessine la console en trois dimensions sur la page d’accueil.',
		svelte: 'Construit les pages et les fait réagir.',
		kit: 'Fait des pages un site : adresses, liens et chargement.',
		devalue: 'Transmet les données de chaque page de la construction au navigateur.',
		clsx: 'Assemble les noms des styles d’un élément, pour Svelte.',
		twemoji: 'Les drapeaux du menu des langues.'
	},
	version: 'Version',
	author: 'Auteurs',
	licence: 'Licence',
	source: 'Source',
	read: 'Lire la licence',
	app: 'L’application remercie les projets sur lesquels elle s’appuie dans sa propre liste :'
};
