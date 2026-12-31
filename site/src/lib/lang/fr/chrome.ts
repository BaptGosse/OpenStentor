import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Fonctions',
	tour: 'Visite',
	docs: 'Aide',
	guides: 'Guides',
	linux: 'Utiliser la RØDECaster Pro II sous Linux',
	tests: 'Tests',
	download: 'Télécharger',
	main: 'Navigation principale',
	more: 'Pied de page',
	motto: ['Haut, fort', 'et libre comme l’air'],
	story: 'Dans l’Iliade, Stentor crie aussi fort que cinquante hommes. Le dessin a donc cinquante barres.',
	brandStory: 'L’histoire du logo',
	brand: 'Logo et charte graphique',
	skip: 'Aller au contenu',
	legal:
		`${NAME} est un projet indépendant. Il n’est ni affilié à RØDE Microphones, ni approuvé ou pris en charge par cette société. RØDE et RØDECaster sont des marques de leur propriétaire. La console montrée sur ce site est la RØDECaster Pro II, conçue et fabriquée par RØDE.`,
	licence: ['Logiciel libre sous', 'licence publique Mozilla 2.0'],
	reserved: 'Le nom et le logo sont réservés.',
	source: 'Code source',
	sourceSoon: 'Le code source sera publié avec la première version.',
	thirdParty: 'Œuvres tierces',
	licencePage: 'Licence',
	footer: { app: 'Logiciel', docs: 'Documentation', project: 'Projet', legal: 'Juridique' },
	language: 'Langue',
	languages: 'Langues',
	theme: 'Thème',
	themes: { system: 'Système', light: 'Clair', dark: 'Sombre' },
	breadcrumb: 'Fil d’Ariane',
	legalNotice: 'Mentions légales',
	english: 'en anglais',
	social: `${NAME}, un logiciel indépendant pour la RØDECaster Pro II, une console conçue et fabriquée par RØDE.`,
	byline: 'Pour la RØDECaster Pro II de RØDE. Projet indépendant.',
	errors: {
		missing: {
			title: 'Cette page n’existe pas',
			seo: 'Page introuvable',
			text: 'Elle a pu changer d’adresse avec une mise à jour de la documentation. Cherchez-la dans l’[aide](docs), ou repartez de l’[accueil](home).'
		},
		failed: 'Cette page n’a pas pu s’afficher',
		home: 'Aller à l’accueil'
	}
};
