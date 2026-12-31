import { NAME } from '#lib/brand.ts';
import { LICENCE_URL } from '#lib/config.ts';
import { HOST, mailto } from '#lib/legal/publisher.ts';
import type { Block, Write } from '#lib/legal/types.ts';
import type { LegalCopy } from '../types.ts';
import { WORDS } from './guides.ts';

const write: Write = (publisher, held, source) => {
	const named = publisher.form === 'named' ? publisher : undefined;
	const complete = Boolean(named?.address && named.telephone);
	const mail = named?.email;

	const identity: Block[] = named
		? [
				{
					facts: [
						['Éditeur', `${named.name}, particulier, à titre non professionnel`],
						['Directeur de la publication', named.name],
						...(named.address ? ([['Adresse', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Téléphone', named.telephone]] as [string, string][]) : []),
						['Contact', mail ? `${mailto(mail)}, ou voir [Écrire et signaler](#contact)` : `${source.issues ? 'Par GitHub : voir' : 'Voir'} [Écrire et signaler](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'L’hébergeur connaît son adresse et son numéro de téléphone, comme la loi le prévoit pour une personne qui publie sans en faire son activité professionnelle (loi du 21 juin 2004, article 1-1, II).' }]
					: [])
			]
		: [
				{
					p: `Ce site est publié à titre non professionnel par un particulier, qui garde l’anonymat comme la loi le lui permet (loi du 21 juin 2004, article 1-1, II).${held ? ' L’hébergeur connaît son identité et ses coordonnées.' : ''}`
				}
			];

	return {
		title: 'Mentions légales',
		seoTitle: 'Mentions légales et données personnelles',
		description: `Qui publie le site ${NAME}, qui l’héberge, ce que deviennent vos données, la licence du code, les marques citées et comment écrire au projet.`,
		lead: 'Qui publie ce site, qui l’héberge et ce que devient votre visite. Ensuite, la licence, les marques, les garanties et la façon d’écrire au projet.',
		home: 'Accueil',
		onThisPage: 'Sur cette page',
		updated: 'Dernière mise à jour : {date}.',
		languages: 'Cette page est écrite en français et traduite dans d’autres langues. En cas de différence, le texte français l’emporte.',
		sections: [
			{
				id: 'publisher',
				title: 'L’éditeur',
				blocks: [...identity, { p: `Le site présente ${NAME}, un logiciel libre et gratuit. Il ne vend rien et n’affiche aucune publicité.` }]
			},
			{
				id: 'host',
				title: 'L’hébergeur',
				blocks: [
					{ p: 'GitHub héberge les pages, les dépôts de paquets et les fichiers à télécharger.' },
					{
						facts: [
							['Hébergeur', HOST.name],
							['Adresse', `${HOST.street}, États-Unis`],
							['Téléphone', 'GitHub indique ne pas proposer d’assistance téléphonique'],
							['Contact', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Vos données personnelles',
				blocks: [
					{ p: 'Le site ne vous demande rien et ne vous suit pas : ni compte, ni formulaire, ni cookie, ni mesure d’audience. Ses pages ne chargent rien depuis un autre service.' },
					{
						p: 'Il reste une trace, celle de l’hébergeur. GitHub enregistre l’adresse IP de chaque visiteur pour la sécurité de son service, que vous ayez un compte chez lui ou non. Les dépôts de paquets sont à la même adresse : votre gestionnaire de paquets y laisse la même trace quand il cherche une mise à jour. L’éditeur du site n’a pas accès à ces journaux. Il voit seulement des totaux, comme le nombre de téléchargements d’un fichier.'
					},
					{
						facts: [
							['Responsable', `GitHub, Inc. (États-Unis) ou GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Pays-Bas), selon sa [déclaration de confidentialité](${HOST.privacy})`],
							['Données', 'L’adresse IP et les informations techniques que votre navigateur envoie avec elle'],
							['But', 'La sécurité du service'],
							['Base légale', 'L’intérêt légitime de GitHub à protéger son service'],
							['Destinataires', 'GitHub et ses sous-traitants'],
							['Durée', 'GitHub n’annonce pas de durée précise pour ces journaux'],
							['Hors d’Europe', 'Transfert possible aux États-Unis, dans le cadre du Data Privacy Framework, auquel GitHub déclare adhérer, ou des clauses types de la Commission européenne'],
							['Vos droits', `Accès, rectification, effacement, limitation et opposition. Pour ces journaux, la demande s’adresse à GitHub, qui détient les données : privacy@github.com. Pour tout ce que vous écrivez au projet, elle s’adresse à l’éditeur : voir [Écrire et signaler](#contact).`]
						]
					},
					{ p: 'Si la réponse ne vous convient pas, vous pouvez [adresser une plainte à la CNIL](https://www.cnil.fr/fr/plaintes) ou à l’autorité de votre pays.' },
					{
						p: `Ce que vous écrivez au projet ${mail ? `par e-mail reste entre vous et l’éditeur, qui s’en sert pour vous répondre et améliorer le logiciel, dans son intérêt légitime à faire vivre le projet. Pour y accéder, le corriger, le faire effacer ou vous opposer à cet usage, écrivez à ${mailto(mail)}. Aucun compte n’est nécessaire.` : 'sert à vous répondre et à améliorer le logiciel, dans l’intérêt légitime de l’éditeur à faire vivre le projet.'}${source.issues ? ' Ce que vous écrivez sur GitHub est public et porte le nom de votre compte ; vous pouvez modifier vos messages ou demander qu’un message soit retiré.' : ''}`
					},
					{ p: 'L’application travaille sur votre ordinateur. Elle n’envoie à l’éditeur ni statistiques d’usage, ni rapports d’erreur.' },
					{ p: 'L’application ne contacte le site que si vous le lui demandez : le bouton « Chercher une nouvelle version » le fait une fois, et l’interrupteur « Chercher une fois par jour », désactivé tant que vous ne l’activez pas, le fait une fois par jour au plus pendant que l’application tourne. Une recherche est une requête ordinaire vers openstentor.baptgosse.eu pour le fichier `version.json`, qui nomme la dernière version. Elle porte le nom OpenStentor et rien d’autre : ni version, ni système, ni identifiant. Comme toute visite du site, elle laisse la trace de l’hébergeur décrite plus haut, votre adresse IP dans les journaux de GitHub. Rien n’est téléchargé ni installé.' }
				]
			},
			{
				id: 'browser',
				title: 'Ce qui reste dans votre navigateur',
				blocks: [
					{ p: 'Le site n’utilise aucun cookie. Il garde trois choses dans votre navigateur, qui n’en sortent pas et ne permettent pas de vous reconnaître. Elles servent seulement à faire ce que vous demandez : la loi n’exige donc pas votre accord, et aucun bandeau ne s’affiche.' },
					{
						ul: [
							'**La langue choisie**, quand vous choisissez une langue dans le menu. Elle reste jusqu’à ce que vous effaciez les données du site dans votre navigateur (`site-language`, dans le stockage local).',
							'**Le thème choisi**, quand vous choisissez système, clair ou sombre dans le menu. Il reste aussi longtemps (`site-theme`, dans le stockage local).',
							'**Votre place dans les pages**, pour la retrouver quand vous revenez en arrière. Elle disparaît avec l’onglet (clés `sveltekit`, dans le stockage de session).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Le droit de réponse',
				blocks: [
					{
						p: `Si ce site vous nomme ou vous désigne, vous pouvez y répondre gratuitement. Faites-en la demande dans les trois mois qui suivent la publication, ${named ? `auprès du directeur de la publication, ${mail ? `à ${mailto(mail)}` : 'par les moyens indiqués dans [Écrire et signaler](#contact)'}` : `auprès de [l’hébergeur](${HOST.support}), qui la transmet à l’éditeur`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'La licence, le nom et le logo',
				blocks: [
					{
						p: `Le code d’${NAME} et de ce site est libre, sous [licence publique Mozilla 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Vous pouvez l’utiliser, l’étudier, le modifier et le partager. Si vous distribuez des fichiers que vous avez modifiés, ils restent sous cette licence.`
					},
					{
						p: `Le nom ${NAME}, le logo, le dessin aux cinquante barres et la devise ne font pas partie de cette licence : tous droits réservés. Vous pouvez partager le logiciel tel qu’il est publié, l’empaqueter pour une distribution et en parler. Une version modifiée prend un autre nom et un autre logo. ${source.file('TRADEMARKS.md') ? `[Ce qui est permis, en détail](${source.file('TRADEMARKS.md')}).` : 'Le détail de ce qui est permis sera publié avec le code source.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE et RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**La console et son écran.** La RØDECaster Pro II et la RØDECaster Duo sont conçues et fabriquées par RØDE. OpenStentor les dessine, sans logo, pour que chacun reconnaisse l’appareil de RØDE qu’il commande. L’écran affiché n’est pas celui de RØDE : le projet a composé le sien. La licence d’OpenStentor ne donne aucun droit sur l’apparence de ces appareils.' },
					{ p: '**Parler à la console.** Nous voulions utiliser notre propre console sous Linux. Nous avons étudié la façon dont elle communique, dans le seul but de rendre un logiciel compatible avec elle.' },
					{ p: '**Ce que contient le projet.** OpenStentor ne contient ni code, ni image, ni son de l’application de RØDE. Les noms et les valeurs que la console utilise pour communiquer y figurent, car elle n’en comprend pas d’autres.' },
					{ p: `**Vous détenez un droit ?** ${mail ? `Écrivez à ${mailto(mail)}` : 'Écrivez au projet ([Écrire et signaler](#contact))'} en précisant la page ou le fichier. Nous vous répondrons, et nous retirerons ce qui doit l’être.` }
				]
			},
			{
				id: 'components',
				title: 'Les logiciels et la police utilisés',
				blocks: [
					{ p: 'Les pages contiennent three.js, Svelte, SvelteKit, devalue et clsx, sous licence MIT, et la police Radio Canada, sous licence SIL Open Font License 1.1. Merci à leurs auteurs. [Lire le texte de ces licences](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Garanties et responsabilité',
				blocks: [
					{ p: `${NAME} est donné gratuitement et en l’état, sans garantie, dans les conditions des articles 6 et 7 de la licence Mozilla.` },
					{
						p: 'Il pilote un appareil fabriqué par quelqu’un d’autre. Il est jeune, certaines fonctions n’ont pas encore été essayées sur une vraie console, et une mise à jour de la console peut changer ce qui marche. Avant un enregistrement qui compte, gardez une copie de vos réglages et faites un essai. La [liste des fonctions](features) dit où en est chaque point, et le guide explique [comment éviter que la console se fige](guide:linux#blocage).'
					},
					{ p: 'Les pages de ce site peuvent contenir des erreurs, corrigées quand elles sont connues. Les liens vers d’autres sites mènent à des pages que l’éditeur ne contrôle pas.' },
					{ p: 'Rien ici ne réduit les droits que la loi vous donne, ni la responsabilité que l’éditeur ne peut pas écarter, en particulier pour une faute lourde ou volontaire, ou pour un dommage corporel.' }
				]
			},
			{
				id: 'contact',
				title: 'Écrire et signaler',
				blocks: [
					{
						ul: [
							...(mail ? [`**Une question, un défaut, une erreur dans une page** : écrivez à ${mailto(mail)}. Aucun compte n’est nécessaire.`] : []),
							...(source.issues
								? [`**En public** : [ouvrez une demande sur GitHub](${source.issues}). Il faut un compte, et tout le monde peut la lire : n’y mettez ni mot de passe, ni donnée personnelle.`]
								: mail
									? []
									: ['**Une question, un défaut, une erreur dans une page** : l’adresse de contact du projet sera donnée ici avant l’ouverture du site.']),
							...(mail
								? ['**Une faille de sécurité ou un sujet privé** : écrivez à la même adresse, sans détail de la faille dans l’objet.']
								: source.issues
									? ['**Une faille de sécurité ou un sujet privé** : ouvrez une demande qui dit seulement que vous voulez un échange privé, sans donner de détail.']
									: []),
							`**Un contenu qui vous paraît illicite, ou qui touche à vos droits** : signalez-le ${mail ? 'à la même adresse' : source.issues ? 'de la même façon' : 'à l’éditeur'}, ou [directement à l’hébergeur](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Accessibilité',
				blocks: [
					{
						p: `Le site est conçu pour être parcouru au clavier et avec un lecteur d’écran. Il se passe d’animation si votre système le demande, et toutes ses pages suivent le thème clair ou sombre de votre système, ou celui que vous choisissez dans le menu. Aucun audit n’a encore été fait : si quelque chose vous arrête, ${mail ? `écrivez à ${mailto(mail)}` : '[dites-le](#contact)'}, ce sera traité comme un défaut du logiciel.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'mentions-legales', write };
