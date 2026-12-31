import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} downloads for Linux`,
	description: `Download ${NAME} for free on Fedora, Debian, Ubuntu, Arch or another Linux distribution, or build it from source. Windows and macOS: still being tested.`,
	every: 'Every file',
	released: 'Version {version}, released on {date}.',
	notes: 'Release notes',
	file: 'File',
	size: 'Size',
	groups: {
		rpm: 'Fedora and other RPM distributions',
		deb: 'Debian, Ubuntu and derivatives',
		any: 'Any Linux distribution',
		windows: 'Windows',
		macos: 'macOS',
		bsd: 'BSD',
		source: 'Source and archives',
		other: 'Other files'
	}
};
