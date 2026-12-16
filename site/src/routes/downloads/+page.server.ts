import { latestRelease, type Asset } from '#lib/server/releases.ts';

const FAMILIES: [string, RegExp][] = [
	['Fedora and other RPM distributions', /\.rpm$/],
	['Debian, Ubuntu and derivatives', /\.deb$/],
	['Any Linux distribution', /\.(AppImage|flatpak)$/],
	['Windows', /\.(msi|exe)$/],
	['macOS', /\.dmg$/],
	['Source and archives', /\.(tar\.\w+|zip)$/]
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
	const release = await latestRelease();
	return { release, groups: release.status === 'released' ? grouped(release.release.assets) : [] };
}
