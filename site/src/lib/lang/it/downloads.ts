import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Scarica ${NAME} per Linux`,
	description: `Scarica ${NAME}, gratuito e open source, per ogni distribuzione Linux e ogni processore, con le somme di controllo. Windows e macOS non sono mai stati provati su una macchina vera.`,
	every: 'Tutti i file',
	released: 'Versione {version}, pubblicata il {date}.',
	notes: 'Note di versione',
	file: 'File',
	size: 'Dimensione',
	groups: {
		rpm: 'Fedora e altre distribuzioni RPM',
		deb: 'Debian, Ubuntu e derivate',
		any: 'Qualsiasi distribuzione Linux',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Sorgenti e archivi',
		other: 'Altri file'
	}
};
