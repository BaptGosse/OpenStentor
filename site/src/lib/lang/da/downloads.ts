import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} downloads til Linux`,
	description: `Download ${NAME} gratis til Fedora, Debian, Ubuntu, Arch eller en anden distribution, eller byg det selv. Windows og macOS: stadig under afprøvning.`,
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
		bsd: 'BSD',
		source: 'Kildekode og arkiver',
		other: 'Andre filer'
	}
};
