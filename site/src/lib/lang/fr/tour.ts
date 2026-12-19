import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Visite d’${NAME}`,
	description: `${NAME} page par page, en images de l’application elle-même : console, canaux, pads, mixages, enregistrements, shows, ordinateur, diffusion et réglages.`,
	heading: 'Visite de l’application',
	lead: 'Voici les pages de l’application, telles qu’elles s’affichent avec la console simulée. Chaque image suit votre thème clair ou sombre.',
	simple: 'Mode simple',
	advanced: 'Mode avancé',
	advancedNote: 'Le mode avancé affiche plus de commandes et les valeurs que la console garde. Il ne déplace jamais rien tout seul.',
	pages: {
		console: {
			title: 'Console',
			text: 'La première page montre votre console telle qu’elle est : les six canaux, leurs niveaux et leurs touches. Choisissez un canal pour le régler.',
			alt: 'La page Console : un dessin de la console avec ses faders, ses niveaux et ses touches.'
		},
		channels: {
			title: 'Canaux',
			text: 'Choisissez la source, le micro et le traitement de la voix, et regardez le niveau pendant que vous parlez. La page vous prévient quand un canal sature ou qu’un micro à condensateur n’a pas son 48 V.',
			alt: 'La page Canaux : le bouton de gain cerclé de son niveau, la source, le micro et le traitement de la voix.'
		},
		pads: {
			title: 'Pads',
			text: 'Les pads sont rangés comme sur la console, avec leurs couleurs. Choisissez-en un pour couper son son, régler son gain et décider de ce que fait un appui.',
			alt: 'La page Pads : les huit pads colorés d’une banque et les réglages du son de l’un d’eux.'
		},
		mixes: {
			title: 'Mixages',
			text: 'Choisissez une sortie : casque, enceintes, ordinateur ou appel. Une ligne grise sous le titre dit qui l’entend et ce que veut dire son mode. Montez ou baissez ce qu’elle entend ; une source peut suivre son fader ou avoir un niveau à elle dans ce mixage.',
			alt: 'La page Mixages : les sorties en haut, une ligne qui dit qui entend celle qui est choisie, et un fader pour chaque source.'
		},
		recordings: {
			title: 'Enregistrements',
			text: 'Voyez les enregistrements de la carte, copiez ceux que vous cochez sur l’ordinateur, et écoutez une copie avec « Écouter sur cet ordinateur ». Pendant que la console enregistre, le temps s’affiche en grand, avec ce qu’il reste sur la carte.',
			alt: 'La page Enregistrements : la liste des enregistrements de la carte et les commandes pour les copier.'
		},
		shows: {
			title: 'Shows',
			text: 'Un show est un réglage de la console que vous avez enregistré. Comparez-le aux réglages actuels avant de le restaurer.',
			alt: 'La page Shows : les shows enregistrés et un dessin de la console telle que l’un d’eux la règlerait.'
		},
		computer: {
			title: 'Ordinateur',
			text: 'Quatre onglets. Lecture : chaque voie de la console est une bande, et chaque application une ligne avec son volume et sa touche de coupure ; glissez une ligne vers une autre bande. Canaux virtuels : un micro fait de vos voies, nettoyé pour Discord ou OBS. Micros et Vérifications complètent le tout. La lecture demande Linux avec PipeWire.',
			alt: 'La page Ordinateur, onglet Lecture : une bande pour chaque voie de la console, avec une ligne pour chaque application qui y joue.'
		},
		broadcast: {
			title: 'Diffusion',
			text: 'Tout ce qui sort de l’application, en quatre onglets : Radio, Réseau local, Mixages et Invités. La ligne du haut dit ce qui est à l’antenne, avec une touche qui l’arrête. Radio s’ouvre sur la touche pour passer à l’antenne, puis les serveurs en lignes. Juste après, la page OBS change les scènes depuis les pads et lance les compositions.',
			alt: 'La page Diffusion, onglet Radio : la touche pour passer à l’antenne, le nom de l’émission et la liste des serveurs de radio.'
		},
		settings: {
			title: 'Réglages',
			text: 'Tout ce qui concerne la console et l’application tient dans une seule liste, avec une recherche en haut. Tapez un mot comme « nuit » et le réglage qui correspond arrive en premier.',
			alt: 'La page Réglages : le champ de recherche, la liste des sections et la section ouverte.'
		}
	},
	extras: {
		network: {
			title: 'Réseau local',
			text: 'Une ligne par façon d’écouter : un interrupteur, ce que fait son activation et pour qui, son état en toutes lettres, son adresse et « Copier l’adresse ». Ses réglages s’ouvrent sur place.',
			alt: 'L’onglet Réseau local avec la première ligne activée : son adresse, la touche qui la copie et ses réglages ouverts dessous.'
		},
		desk: {
			title: 'Mixages, faits sur cet ordinateur',
			text: 'L’onglet Mixages est une table de mixage pour cet ordinateur : une tranche par voie de la console, avec sa touche, son fader, son indicateur et sa touche de coupure, et un master. Un mixage peut être ce qu’envoie la radio ou une sortie.',
			alt: 'L’onglet Mixages de Diffusion : une tranche pour chaque voie de la console, et la tranche master.'
		},
		deskAdvanced: {
			title: 'La table en mode avancé',
			text: 'Le mode avancé ajoute un panoramique sous chaque touche et le limiteur. Sous la table viennent les effets d’une voie, le retard du mixage et ses préréglages.',
			alt: 'L’onglet Mixages de Diffusion en mode avancé : le panoramique de chaque voie et, sous la table, les effets d’une voie.'
		}
	}
};
