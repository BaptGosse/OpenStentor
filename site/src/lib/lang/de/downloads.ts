import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} für Linux herunterladen`,
	description: `${NAME} kostenlos für Fedora, Debian, Ubuntu, Arch oder eine andere Distribution herunterladen oder selbst bauen. Windows und macOS: noch in Erprobung.`,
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
		bsd: 'BSD',
		source: 'Quellcode und Archive',
		other: 'Weitere Dateien'
	}
};
