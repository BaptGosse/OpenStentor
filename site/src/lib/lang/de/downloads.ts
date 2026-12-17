import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} für Linux herunterladen`,
	description: `${NAME} herunterladen, kostenlos und Open Source: Dateien für jede Linux-Distribution und jeden Prozessor, mit Prüfsummen. Windows und macOS: noch nie auf einem echten Rechner erprobt.`,
	every: 'Alle Dateien',
	released: 'Version {version}, veröffentlicht am {date}.',
	notes: 'Versionshinweise',
	file: 'Datei',
	size: 'Größe',
	groups: {
		rpm: 'Fedora und andere RPM-Distributionen',
		deb: 'Debian, Ubuntu und Ableger',
		any: 'Jede Linux-Distribution',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Quellcode und Archive',
		other: 'Weitere Dateien'
	}
};
