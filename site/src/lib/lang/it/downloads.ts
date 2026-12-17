import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Scarica ${NAME} per Linux`,
	description: `Scarica ${NAME} gratis per Fedora, Debian, Ubuntu, Arch o un’altra distribuzione Linux, oppure compilalo dal sorgente. Windows e macOS: ancora in prova.`,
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
		bsd: 'BSD',
		source: 'Sorgenti e archivi',
		other: 'Altri file'
	}
};
