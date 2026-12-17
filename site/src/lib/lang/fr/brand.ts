import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo et charte graphique d’${NAME}`,
	description: `L’histoire du logo d’${NAME}, de la première esquisse aux cinquante barres de la Voix, et ses fichiers à télécharger : SVG, PNG, couleurs et charte.`,
	heading: 'Un potard\net son son.',
	lead: `${NAME} met une console entière entre les mains de tout le monde. Son logo montre ce geste : on tourne un bouton, et le son répond.`,
	kit: 'Télécharger le kit',
	choose: 'Choisir un fichier',
	steps: {
		knob: {
			title: 'D’abord, un potard.',
			text: 'Un bouton noir, un repère blanc, et un anneau qui s’ouvre là où pointe le repère. Cette ouverture est restée dans tous les dessins suivants. Le cercle n’est jamais fermé, le code non plus.'
		},
		colours: {
			title: 'Puis les couleurs des pads.',
			text: 'Une autre esquisse montrait huit pads, chacun dans sa couleur. Le potard les leur a prises, et son anneau s’est découpé.'
		},
		sound: {
			title: 'Puis le son.',
			text: 'À côté, un anneau de barres montrait le son tout seul, sans rien au milieu. Les deux idées n’en ont plus fait qu’une : un potard au centre, et le son qui lui répond tout autour.'
		},
		bars: {
			title: 'Quinze, treize ou onze ?',
			text: 'Le dessin a été essayé avec quinze barres, treize et onze. Treize sont restées, dans les couleurs des pads. La plus longue fait deux fois la plus courte, et l’ouverture suit le repère : 45°, en haut à droite.'
		},
		voice: {
			title: 'Déroulez l’anneau.',
			text: 'Et voilà la Voix. Dans l’Iliade, Stentor est le héraut des Grecs, et il crie aussi fort que cinquante hommes réunis : cinquante barres, une seule voix. Open dit le reste : le code est ouvert, et chacun peut y prendre part.'
		}
	},
	aside: {
		title: 'Restées sur la feuille.',
		text: 'D’autres idées ont été dessinées, sur du blanc, sur du noir, et aussi petites que dans un onglet. En voici six, à côté de celle qui est restée.',
		kept: 'Un potard et treize barres',
		names: {
			onAir: 'À l’antenne',
			capOnChannels: 'Un fader sur ses canaux',
			threeFaders: 'Trois faders',
			padOnAir: 'Un pad à l’antenne',
			padsAndKnob: 'Huit pads autour d’un potard',
			lamps: 'Un potard et ses voyants'
		}
	},
	colours: {
		title: 'La couleur est du son.',
		lead: 'Blanc, gris clair et encre occupent les neuf dixièmes de la surface. La couleur arrive quand quelque chose sonne, s’allume ou se touche.',
		text: 'Le premier projet d’interface avait ce qu’ont toutes les applications audio sombres : un fond presque noir, un accent violet, des cartes arrondies. Il ne disait rien d’une table de mixage. Les couleurs des canaux ont pris la place de l’accent, et le violet ne sert plus qu’au bouton principal et aux liens.',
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
		title: 'Une lettre venue de la radio.',
		text: 'Radio Canada a été dessinée pour les écrans d’une radio publique. Ses formes sont ouvertes, tous les accents du français y sont, et ses chiffres ont la même largeur : un chrono ou un niveau change sans trembler.',
		others: 'Elle n’écrit ni le russe ni le chinois : sur ces pages, le site lui ajoute Onest et Noto Sans SC.',
		licence: 'Elle est libre, sous [licence SIL Open Font](https://openfontlicense.org/). Prenez-la chez [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) ou dans [son dépôt](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Prenez ce qu’il vous faut.',
		text: 'Un SVG reste net à toutes les tailles. Les PNG ont un fond transparent.',
		light: 'Fond clair',
		dark: 'Fond sombre',
		everything: { name: 'Tout le kit', use: 'Les logos en SVG et en PNG, les couleurs, et la charte en français et en anglais.' },
		guidelines: { name: 'La charte graphique', fr: 'En français', en: 'En anglais' },
		tokens: 'Les couleurs, les tailles et les durées, pour votre code',
		again: 'Tourner encore',
		items: {
			horizontal: { name: 'Logo horizontal', use: 'Le premier à utiliser : l’insigne et le nom voyagent ensemble tant qu’il y a la place.' },
			stacked: { name: 'Logo vertical', use: 'Affiches, autocollants, formats carrés.' },
			mark: { name: 'Insigne seul', use: 'Icône, avatar, favicon. À partir de 40 px.' },
			small: { name: 'Insigne, petites tailles', use: 'Sous 40 px, un dessin à part : neuf barres, plus épaisses.' },
			oneColour: { name: 'Une seule couleur', use: 'Gravure, tampon, impression en une couleur.' },
			animated: { name: 'Insigne animé', use: 'Ouverture d’une application ou d’une vidéo, en 1,2 s.' },
			voice: { name: 'La Voix', use: 'Toujours entière, toujours dans cet ordre, jamais étirée, et jamais à la place du logo.' }
		}
	},
	rules: {
		title: 'De l’air autour.',
		space: { title: 'L’espace libre', text: 'Au moins un rayon de potard, de chaque côté.' },
		size: { title: 'La plus petite taille', text: 'Logo horizontal : 120 px ou 30 mm de large. Insigne : 16 px ou 5 mm.' },
		name: { title: 'Le nom', text: `${NAME}, en un mot, avec deux capitales. Jamais « Open Stentor », « OPENSTENTOR » ni « OS ».` },
		never: {
			title: 'Ce qu’on ne lui fait pas.',
			items: { recolour: 'Changer ses couleurs', tilt: 'Le pencher', stretch: 'L’étirer', shadow: 'Lui ajouter une ombre', close: 'Fermer le cercle', busy: 'Le poser sur un fond chargé' }
		}
	},
	rights: {
		title: 'Ce que vous pouvez en faire.',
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
		more: 'Lire le texte complet'
	}
};
