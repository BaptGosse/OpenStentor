import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Téléchargements de ${NAME} : paquets Linux et sources`,
	description: `Téléchargez ${NAME} gratuitement pour Fedora, Debian, Ubuntu, Arch ou une autre distribution Linux, ou compilez son code. Windows et macOS en essai.`,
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
		bsd: 'BSD',
		source: 'Sources et archives',
		other: 'Autres fichiers'
	}
};
