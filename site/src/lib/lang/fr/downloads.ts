import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Téléchargements de ${NAME} : paquets Linux et sources`,
	description: `Téléchargez ${NAME}, libre, pour chaque distribution Linux et processeur, avec sommes de contrôle, ou compilez-le. Windows et macOS : pas encore essayés avec une console.`,
	every: 'Tous les fichiers',
	released: 'Version {version}, publiée le {date}.',
	notes: 'Notes de version',
	file: 'Fichier',
	size: 'Taille',
	groups: {
		rpm: 'Fedora et autres distributions rpm',
		deb: 'Debian, Ubuntu et dérivées',
		any: 'Toute distribution Linux',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Sources et archives',
		other: 'Autres fichiers'
	}
};
