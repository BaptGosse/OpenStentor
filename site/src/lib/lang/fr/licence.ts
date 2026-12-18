import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licence et droits réservés',
	description: `Ce que la licence publique Mozilla 2.0 vous permet de faire du code de ${NAME}, ce qu’elle demande en retour et ce qui reste réservé, avec des exemples.`,
	heading: 'La licence, en clair',
	lead: `Le code de ${NAME} est un logiciel libre sous licence publique Mozilla 2.0. Son nom et ses signes ne sont pas sous cette licence. Voici ce que chacun permet, avec des exemples.`,
	advice: 'Cette page n’est pas un conseil juridique : seuls les textes indiqués en bas de page font foi.',
	mpl: {
		title: 'Le code : licence publique Mozilla 2.0',
		text: `Elle couvre le code source de ${NAME}. Sa règle s’applique fichier par fichier : les fichiers du projet restent libres, et ce que vous écrivez vous-même reste à vous.`,
		may: {
			title: 'Vous pouvez',
			items: [
				'L’utiliser pour n’importe quel usage, chez vous ou au travail, sans payer.',
				'Le lire, le copier, le modifier et le partager, modifié ou non.',
				'L’associer à votre propre code dans un programme plus grand, et diffuser ce programme aux conditions de votre choix, tant que les fichiers du projet gardent la MPL.',
				'Placer sous n’importe quelle licence les nouveaux fichiers que vous écrivez, s’ils ne contiennent aucun code du projet.',
				'Compter sur une licence de brevets : chaque contributeur accorde aussi ceux de ses brevets dont son code a besoin. Qui engage un procès en affirmant que le logiciel enfreint un brevet perd les droits que la licence lui donnait (section 5.2).'
			]
		},
		asks: {
			title: 'En retour, quand vous le partagez',
			text: 'L’utiliser, ou le modifier pour vous-même, ne demande rien. Ces conditions s’appliquent quand vous en donnez une copie à d’autres, en code source ou en programme.',
			items: [
				'Les fichiers du projet que vous partagez, modifiés ou non, restent sous MPL 2.0.',
				'Qui reçoit le programme de vous peut obtenir le code source de ces fichiers, pour au plus le coût de l’envoi, et vous lui dites comment.',
				'Gardez les mentions : la licence, les lignes de copyright et les clauses de non-garantie restent telles quelles (section 3.4).',
				'Ne restreignez pas les droits que la licence donne à ceux qui le reçoivent de vous.'
			]
		},
		not: {
			title: 'Ce qu’elle ne donne pas',
			items: [
				'Aucun droit sur le nom, le logo ou les autres signes du projet : la licence le dit elle-même (section 2.3).',
				'Aucune garantie : le logiciel est fourni tel quel, et ses contributeurs ne répondent pas de ce qu’il fait (sections 6 et 7).'
			]
		}
	},
	reserved: {
		title: 'Ce qui reste réservé',
		text: 'Ces éléments ne sont pas sous MPL. Ils appartiennent à {holder}, tous droits réservés. [La page du logo](brand) donne leurs fichiers et les règles pour s’en servir.',
		items: [`Le nom ${NAME}.`, 'Son logo, le bouton et ses treize barres.', 'La Voix, les cinquante barres.', 'Sa devise.', 'Les dessins de `assets/logo` et `assets/icons`, et la charte de `docs/brand`.'],
		tokens: 'Les autres fichiers de ces dossiers, `tokens.css`, `tokens.json` et les scripts, sont sous la licence du code.',
		consoles: 'Les consoles dessinées dans l’application, dans ses images et dans la charte sont des produits de RØDE. Leur apparence n’est pas à nous : rien ici, ni dans la licence du code, ne vous donne de droit sur elle.'
	},
	examples: {
		title: 'Exemples',
		text: 'Chaque réponse vient de la MPL 2.0 et de `TRADEMARKS.md`. « Demander d’abord » veut dire qu’il vous faut une autorisation écrite.',
		verdicts: { yes: 'Oui', if: 'Oui, si', ask: 'Demander d’abord' },
		cases: {
			use: { case: 'L’utiliser pour des émissions qui rapportent, ou au travail', answer: 'L’utiliser ne demande rien, quel que soit le but.' },
			package: { case: 'L’empaqueter pour une distribution Linux ou une boutique', answer: 'Avec son nom et son icône, et seulement les changements que l’empaquetage demande. Indiquez où obtenir le code source, vos correctifs compris.' },
			video: { case: 'Faire un tutoriel vidéo qui montre l’application', answer: 'La montrer, l’expliquer et la nommer ne demande aucune autorisation. Le nom et le logo peuvent apparaître tels quels.' },
			article: { case: 'Écrire un article avec le logo', answer: 'Prenez les fichiers de [la page du logo](brand) et utilisez-les tels qu’ils sont dessinés, selon ses règles.' },
			fork: {
				case: 'Publier votre propre version, sous un autre nom et une autre icône',
				answer: `Les fichiers du projet que vous avez modifiés restent sous MPL, avec leur code source disponible. Votre version prend son propre nom, sa propre icône et son propre identifiant d’application, et peut dire qu’elle est « basée sur ${NAME} ».`
			},
			file: {
				case: 'Mettre un de ses fichiers, ou une crate entière, dans un autre programme, même propriétaire',
				answer: 'Ce code reste sous MPL : gardez ses mentions, et rendez son code source, avec vos changements, disponible pour ceux qui reçoivent votre programme. Vos propres fichiers peuvent être sous la licence de votre choix.'
			},
			support: { case: 'Vendre de l’assistance ou une installation', answer: `Indiquez clairement que l’offre n’engage que vous (section 3.5), faites payer votre travail et non ${NAME} lui-même, et ne laissez pas croire que le projet vous approuve.` },
			renamed: { case: `Publier une version modifiée toujours appelée ${NAME}`, answer: 'Une version modifiée prend son propre nom, sa propre icône et son propre identifiant d’application. Seuls les changements que demande l’empaquetage gardent le nom.' },
			sell: { case: `Vendre ${NAME}, ou un produit construit dessus, sous son nom ou son logo`, answer: 'La licence du code permet la vente, mais le nom et les signes demandent une autorisation écrite.' },
			approved: { case: 'Présenter votre produit comme soutenu ou approuvé par le projet', answer: `Il faut une autorisation écrite. Dire en toutes lettres qu’il « fonctionne avec ${NAME} » n’en demande pas.` },
			signs: { case: 'Utiliser le logo, la Voix ou la devise pour votre propre projet', answer: 'Ils appartiennent à leur titulaire, tous droits réservés, et ne sont pas sous MPL.' }
		}
	},
	texts: {
		title: 'Les textes qui font foi',
		licence: 'La licence publique Mozilla 2.0, en entier',
		faq: 'Questions et réponses sur la MPL 2.0, par Mozilla',
		trademarks: '`TRADEMARKS.md`, les règles du nom et des signes',
		credits: 'Les œuvres des autres présentes dans ces pages gardent leurs propres licences : voir [les œuvres tierces](credits).'
	}
};
