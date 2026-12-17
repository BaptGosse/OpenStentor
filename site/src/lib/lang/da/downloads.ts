import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} downloads til Linux`,
	description: `Download ${NAME}, gratis og open source, til de enkelte Linux-distributioner og processorer, med kontrolsummer. Windows og macOS er aldrig prøvet på en rigtig maskine.`,
	every: 'Alle filer',
	released: 'Version {version}, udgivet den {date}.',
	notes: 'Udgivelsesnoter',
	file: 'Fil',
	size: 'Størrelse',
	groups: {
		rpm: 'Fedora og andre RPM-distributioner',
		deb: 'Debian, Ubuntu og afledte distributioner',
		any: 'Enhver Linux-distribution',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Kildekode og arkiver',
		other: 'Andre filer'
	}
};
