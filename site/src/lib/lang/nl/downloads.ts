import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} downloaden voor Linux`,
	description: `${NAME} gratis downloaden voor Fedora, Debian, Ubuntu, Arch of een andere distributie, of zelf bouwen. Windows en macOS: nog in test.`,
	every: 'Alle bestanden',
	released: 'Versie {version}, uitgebracht op {date}.',
	notes: 'Wijzigingen in deze versie',
	file: 'Bestand',
	size: 'Grootte',
	groups: {
		rpm: 'Fedora en andere RPM-distributies',
		deb: 'Debian, Ubuntu en afgeleiden',
		any: 'Elke Linux-distributie',
		windows: 'Windows',
		macos: 'macOS',
		bsd: 'BSD',
		source: 'Broncode en archieven',
		other: 'Overige bestanden'
	}
};
