import { error } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { downloadsPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import { latestRelease, type Asset } from '#lib/server/releases.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

type Group = 'rpm' | 'deb' | 'any' | 'windows' | 'macos' | 'bsd' | 'source';

const FAMILIES: [Group, RegExp][] = [
	['rpm', /\.rpm$/],
	['deb', /\.deb$/],
	['any', /\.(AppImage|flatpak)$/],
	['windows', /\.(msi|exe)$/],
	['macos', /\.dmg$/],
	['bsd', /-(freebsd|openbsd|netbsd|dragonfly)[^/]*\.(pkg|tar\.gz)$/],
	['source', /\.(tar\.\w+|zip)$/]
];

function grouped(assets: Asset[]) {
	const rest = new Set(assets.filter((a) => !/\.(sha256|sig|asc|json|jsonl)$/.test(a.name)));
	const groups: { id: Group | 'other'; assets: Asset[] }[] = FAMILIES.map(([id, pattern]) => {
		const found = [...rest].filter((a) => pattern.test(a.name));
		for (const asset of found) rest.delete(asset);
		return { id, assets: found };
	});
	groups.push({ id: 'other', assets: [...rest] });
	return groups.filter((g) => g.assets.length);
}

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'downloads')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'downloads'))) error(404, 'No such page');
	const { home, downloads } = await messagesOf(lang);
	const release = await latestRelease();
	return {
		release,
		groups: release.status === 'released' ? grouped(release.release.assets) : [],
		download: home.download,
		downloads,
		alternates: await alternates('downloads', downloadsPath)
	};
};
