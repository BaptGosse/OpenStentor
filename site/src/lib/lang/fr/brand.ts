import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo et charte graphique d’${NAME}`,
	description: `L’histoire du logo d’${NAME}, de la première esquisse aux cinquante barres de la Voix, et ses fichiers à télécharger : SVG, PNG, couleurs et charte.`,
	heading: 'Le logo et\nla charte',
	lead: `Le logo est un potard entouré de barres de son. Sur une console, on tourne un bouton et on entend le résultat, et ${NAME} permet de faire la même chose depuis un ordinateur.`,
	kit: 'Télécharger le kit',
	choose: 'Choisir un fichier',
	steps: {
		knob: {
			title: 'Le premier dessin',
			text: 'C’était un bouton noir avec un repère blanc, dans un anneau ouvert à l’endroit où pointe le repère. Tous les dessins suivants ont gardé cette ouverture, qui rappelle que le code est ouvert.'
		},
		colours: {
			title: 'Les couleurs des pads',
			text: 'Une autre esquisse montrait huit pads, chacun dans sa couleur. Le potard a repris leurs couleurs, et son anneau a été découpé en morceaux.'
		},
		sound: {
			title: 'Les barres de son',
			text: 'Il y avait aussi un anneau de barres qui représentait le son, vide au milieu. Le potard a été posé au centre, et les barres ont remplacé son anneau.'
		},
		bars: {
			title: 'Treize barres',
			text: 'Treize, c’est le nombre de notes d’une octave, d’un do au suivant : douze demi-tons, puis la première note à nouveau, une octave plus haut. L’anneau suit cette octave. Sa première et sa dernière barre ont la même longueur, comme les deux do. La plus longue fait deux fois la plus courte, comme une note une octave plus haut vibre deux fois plus vite. Les couleurs des pads font une fois le tour du cercle des couleurs, de l’orange jusqu’au rouge, et l’ouverture suit le repère, à 45° en haut à droite.'
		},
		voice: {
			title: 'La Voix',
			text: 'C’est l’anneau mis à plat, avec cinquante barres. Le nombre vient de l’Iliade, où Stentor, le héraut des Grecs, crie aussi fort que cinquante hommes réunis. Le logiciel porte son nom, avec « Open » devant parce que le code est ouvert et que chacun peut y prendre part.'
		}
	},
	colours: {
		title: 'Les couleurs',
		lead: 'Le blanc, le gris clair et l’encre occupent les neuf dixièmes de la surface. Les couleurs vives servent à ce qui fait du son, à ce qui s’allume et à ce qu’on peut toucher.',
		text: 'Le premier projet d’interface ressemblait à beaucoup d’applications audio sombres, avec un fond presque noir, un accent violet et des cartes arrondies. Rien n’y faisait penser à une table de mixage. L’accent a donc été remplacé par les couleurs des canaux, et le violet ne sert plus que pour le bouton principal et les liens.',
		press: 'Appuyez sur une couleur pour copier sa valeur.',
		copied: '{value} copié',
		names: { paper: 'Papier', mist: 'Brume', ink: 'Encre', graphite: 'Graphite', violet: 'Violet', blue: 'Bleu', teal: 'Turquoise', green: 'Vert', sun: 'Soleil', coral: 'Corail', raspberry: 'Framboise' },
		roles: {
			ground: 'Le fond',
			second: 'Le deuxième fond',
			text: 'Le texte, et le fond sombre',
			soft: 'Le texte secondaire',
			action: 'Le bouton principal et les liens',
			titles: 'Grands titres sur papier, texte sur encre',
			shapes: 'Formes sur papier, texte sur encre'
		}
	},
	typeface: {
		title: 'La police',
		text: 'Radio Canada a été dessinée pour les écrans d’une radio publique. Ses lettres ont des formes ouvertes et elle a tous les accents du français. Comme ses chiffres font tous la même largeur, un chrono ou un niveau peut défiler sans que le texte bouge.',
		others: 'Il lui manque le russe et le chinois. Dans ces deux langues, le site utilise aussi Onest et Noto Sans SC.',
		licence: 'Elle est libre, sous [licence SIL Open Font](https://openfontlicense.org/). Vous la trouverez sur [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) ou dans [son dépôt](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Les fichiers à télécharger',
		text: 'Les SVG restent nets à toutes les tailles, et les PNG ont un fond transparent.',
		light: 'Fond clair',
		dark: 'Fond sombre',
		everything: { name: 'Tout le kit', use: 'Les logos en SVG et en PNG, les couleurs, et la charte en français et en anglais.' },
		guidelines: { name: 'La charte graphique', fr: 'En français', en: 'En anglais' },
		tokens: 'Les couleurs, les tailles et les durées, pour votre code',
		again: 'Rejouer',
		items: {
			horizontal: { name: 'Logo horizontal', use: 'Celui à utiliser en priorité, tant qu’il y a la place pour le nom.' },
			stacked: { name: 'Logo vertical', use: 'Affiches, autocollants, formats carrés.' },
			mark: { name: 'Insigne seul', use: 'Icône, avatar, favicon. À partir de 40 px.' },
			small: { name: 'Insigne, petites tailles', use: 'Sous 40 px, un dessin à part : neuf barres, plus épaisses.' },
			oneColour: { name: 'Une seule couleur', use: 'Gravure, tampon, impression en une couleur.' },
			greyscale: { name: 'Logo en nuances de gris', use: 'Impression en noir et blanc, document ou journal sans couleur. Chaque barre garde sa propre nuance.' },
			greyMark: { name: 'Insigne en nuances de gris', use: 'L’insigne seul, pour les mêmes usages, à partir de 40 px.' },
			animated: { name: 'Insigne animé', use: 'Ouverture d’une application ou d’une vidéo, en 1,2 s.' },
			voice: { name: 'La Voix', use: 'À utiliser entière et sans l’étirer, avec les barres dans cet ordre. Elle ne remplace pas le logo.' }
		}
	},
	rules: {
		title: 'Comment l’utiliser',
		space: { title: 'L’espace libre', text: 'Laissez au moins un rayon de potard de chaque côté.' },
		size: { title: 'La plus petite taille', text: 'Logo horizontal : 120 px ou 30 mm de large. Insigne : 16 px ou 5 mm.' },
		name: { title: 'Le nom', text: `${NAME}, en un mot, avec deux capitales. Jamais « Open Stentor », « OPENSTENTOR » ni « OS ».` },
		never: {
			title: 'À ne pas faire',
			items: { recolour: 'Changer ses couleurs', tilt: 'Le pencher', stretch: 'L’étirer', shadow: 'Lui ajouter une ombre', close: 'Fermer le cercle', busy: 'Le poser sur un fond chargé' }
		}
	},
	rights: {
		title: 'Ce que vous pouvez en faire',
		text: 'Le code est un logiciel libre, sous licence MPL 2.0. Le nom, le logo, la Voix, la devise et la charte n’en font pas partie : ils appartiennent à leur auteur, tous droits réservés. Les fichiers tokens.css et tokens.json, eux, suivent la licence du code.',
		may: {
			title: 'Sans rien demander',
			items: [
				`Utiliser et partager ${NAME} tel qu’il est publié ici, avec son nom et son logo, gratuitement.`,
				'L’empaqueter pour une distribution ou une boutique d’applications, avec les changements que cela demande.',
				`En parler, l’enseigner, le montrer, et dire en toutes lettres que votre travail est « basé sur ${NAME} » ou « fonctionne avec ${NAME} ».`
			]
		},
		ask: {
			title: 'Seulement avec une autorisation écrite',
			items: [
				'Publier une version modifiée sous ce nom, sous un nom qui prête à confusion, ou avec ces signes. Une version modifiée prend son propre nom, sa propre icône et son propre identifiant d’application.',
				`Vendre ${NAME}, ou un produit construit dessus, sous ce nom ou avec ces signes.`,
				'Laisser croire que le projet soutient ou approuve votre produit.'
			]
		},
		more: 'Lire le texte complet',
		licence: 'La licence en clair, avec des exemples'
	}
};
