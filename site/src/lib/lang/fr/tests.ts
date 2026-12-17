import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Tests et résultats de ${NAME}`,
	description: `Chaque vérification prévue pour ${NAME}, avec le résultat de la dernière campagne de tests sur une console simulée et sur du vrai matériel.`,
	heading: 'Tests',
	none: { one: '{count} vérification est écrite et aucune n’a encore été exécutée.', other: '{count} vérifications sont écrites et aucune n’a encore été exécutée.' },
	overall: { one: '{passed} vérification sur {count} a réussi, {failed} ont échoué et {notRun} n’a pas été exécutée.', other: '{passed} vérifications sur {count} ont réussi, {failed} ont échoué et {notRun} n’ont pas été exécutées.' },
	last: 'Dernière campagne le {date}, commit {commit}.',
	log: 'Journal complet',
	areas: {
		'01': 'Connaître chaque valeur de la console',
		'02': 'Une connexion qui ne casse jamais',
		'03': 'Système de design et cadre de l’application',
		'04': 'Page Console',
		'05': 'Entrées et microphones',
		'06': 'Traitement de la voix',
		'07': 'Pads et soundboard',
		'08': 'Enregistrements',
		'09': 'Shows et sauvegardes',
		'10': 'Mixages, routage et écoute',
		'11': 'Réglages de la console, réseau et appels',
		'12': 'Intégration du son de l’ordinateur',
		'13': 'Automatisation et télécommande',
		'14': 'Paquets Linux',
		'15': 'Tous les systèmes, tous les processeurs',
		'16': 'Langues de l’application',
		'19': 'Site web et résultats des tests',
		'20': 'RØDECaster Duo',
		'21': 'Deux consoles en même temps'
	},
	area: 'Domaine',
	table: 'Vérifications par domaine et par type',
	kinds: { static: 'Statique', unit: 'Unitaire', e2e: 'De bout en bout', hardware: 'Matériel' },
	states: { passed: 'Réussi', failed: 'Échoué', 'not-run': 'Pas encore exécuté' },
	count: { passed: '{count} réussies', failed: '{count} échouées', 'not-run': '{count} pas encore exécutées' },
	key: 'Légende',
	noCheck: 'Aucune vérification',
	total: 'Total',
	ofTotal: '{passed} sur {total}',
	book: 'Cahier de tests',
	byKind: 'Tous les domaines',
	campaigns: {
		title: 'Campagnes automatisées',
		date: 'Date',
		commit: 'Commit',
		passed: 'Réussies',
		failed: 'Échouées',
		notRun: 'Non exécutées',
		share: 'Répartition',
		empty: 'La première campagne sera listée ici, avec ses chiffres et un lien vers son journal.'
	},
	hardware: {
		title: `Séances sur une vraie ${COMPATIBLE}`,
		text: 'Chaque séance, c’est une personne devant une vraie console, qui suit les manipulations du cahier de tests et note le résultat de chacune.',
		date: 'Date',
		console: 'Console',
		firmware: 'Micrologiciel',
		passed: 'Réussies',
		failed: 'Échouées',
		skipped: 'Ignorées',
		empty: 'Aucune séance sur une vraie console n’est encore enregistrée.'
	},
	coverage: {
		title: 'Couverture',
		crate: 'Crate',
		lines: 'Lignes exécutées par les tests',
		of: '{percent} % de {total}',
		empty: 'Mesurée avec les tests unitaires : il n’y a pas encore de chiffre.'
	}
};
