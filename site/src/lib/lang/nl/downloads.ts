import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} downloaden voor Linux`,
	description: `Download ${NAME}, gratis en opensource, voor elke Linux-distributie en processor, met checksums. Windows en macOS zijn nooit op een echte machine geprobeerd.`,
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
		source: 'Broncode en archieven',
		other: 'Overige bestanden'
	}
};
