import { NAME, SLUG } from '#lib/brand.ts';
import type { ReleaseState } from '#lib/server/releases.ts';

const file = (name: string, size: number) => ({
	name,
	url: `#${name}`,
	size,
	sha256: [...name].reduce((hash, letter) => (hash * 33 + letter.charCodeAt(0)) >>> 0, 5381).toString(16).padStart(8, '0').repeat(8)
});

/** A release that does not exist, to look at the page once there is one. Only used while developing. */
export const SAMPLE: ReleaseState = {
	status: 'released',
	release: {
		version: '0.1.0',
		date: '2026-12-20T10:00:00Z',
		url: '#release',
		assets: [
			file(`${SLUG}-0.1.0-1.fc44.x86_64.rpm`, 18_420_000),
			file(`${SLUG}-0.1.0-1.fc44.aarch64.rpm`, 17_310_000),
			file(`${SLUG}_0.1.0_amd64.deb`, 18_150_000),
			file(`${SLUG}_0.1.0_arm64.deb`, 17_040_000),
			file(`${NAME}-0.1.0-x86_64.AppImage`, 24_900_000),
			file(`${NAME}-0.1.0-aarch64.AppImage`, 23_600_000),
			file('SHA256SUMS', 900)
		]
	}
};
