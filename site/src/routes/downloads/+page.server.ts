import { REPOSITORY_URL } from '#lib/config.ts';
import { installOptions } from '#lib/install.ts';
import { docs } from '#lib/server/docs.ts';
import { latestRelease, type Asset } from '#lib/server/releases.ts';

const FAMILIES: [string, RegExp][] = [
	['Fedora and other RPM distributions', /\.rpm$/],
	['Debian, Ubuntu and derivatives', /\.deb$/],
	['Any distribution', /\.(AppImage|flatpak)$/],
	['Source', /\.(tar\.\w+|zip)$/]
];

function grouped(assets: Asset[]) {
	const rest = new Set(assets.filter((a) => !/\.(sha256|sig|asc|json|jsonl)$/.test(a.name)));
	const groups = FAMILIES.map(([title, pattern]) => {
		const found = [...rest].filter((a) => pattern.test(a.name));
		for (const asset of found) rest.delete(asset);
		return { title, assets: found };
	});
	groups.push({ title: 'Other files', assets: [...rest] });
	return groups.filter((g) => g.assets.length);
}

export async function load() {
	const state = await latestRelease();
	const release = state.status === 'released' ? state.release : null;
	return {
		status: state.status,
		release: release && { version: release.version, date: release.date, url: release.url, groups: grouped(release.assets) },
		source: installOptions(null, REPOSITORY_URL),
		installDoc: docs().some((d) => d.slug === 'install') ? 'install' : 'overview'
	};
}
