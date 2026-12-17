import { STORE_URL } from './config.ts';
import type { Asset } from './server/releases.ts';

export const SYSTEMS = ['linux', 'windows', 'macos', 'bsd'] as const;
export type System = (typeof SYSTEMS)[number];

export const PROCESSORS = ['x86-64', 'arm64', 'armv7', 'riscv64', 'x86'] as const;
export type Processor = (typeof PROCESSORS)[number];

export const FAMILIES = ['debian', 'fedora', 'rhel', 'suse', 'arch', 'alpine', 'void', 'slackware', 'nix', 'other'] as const;
export type Family = (typeof FAMILIES)[number];

const COMMON: readonly Processor[] = ['x86-64', 'arm64'];
const PACKAGED: Record<Family, readonly Processor[]> = { debian: PROCESSORS, fedora: COMMON, rhel: COMMON, suse: COMMON, arch: COMMON, alpine: COMMON, void: COMMON, slackware: ['x86-64'], nix: COMMON, other: PROCESSORS };

/** Families that have no file to download: Nix builds the program from the flake of the source. */
export const FILELESS: readonly Family[] = ['nix'];

/** The BSD systems that have a file: a package of FreeBSD for each of its two versions, an archive for the others. */
export const BSDS = ['freebsd14', 'freebsd15', 'openbsd', 'netbsd', 'dragonfly'] as const;
export type Bsd = (typeof BSDS)[number];

const BSD_PROCESSORS: Record<Bsd, readonly Processor[]> = { freebsd14: COMMON, freebsd15: ['x86-64'], openbsd: ['x86-64'], netbsd: ['x86-64'], dragonfly: ['x86-64'] };
const BSD_FILES: Record<Bsd, RegExp> = {
	freebsd14: /-freebsd14-[^/]*\.pkg$/i,
	freebsd15: /-freebsd15-[^/]*\.pkg$/i,
	openbsd: /-openbsd-[^/]*\.tar\.gz$/i,
	netbsd: /-netbsd-[^/]*\.tar\.gz$/i,
	dragonfly: /-dragonfly-[^/]*\.tar\.gz$/i
};

/** The processors a file is made for. A Mac has a single application for both of its own. */
export const madeFor = (system: System, family: Family, bsd: Bsd = 'freebsd14'): readonly Processor[] =>
	system === 'linux' ? PACKAGED[family] : system === 'windows' ? ['x86-64', 'arm64', 'x86'] : system === 'bsd' ? BSD_PROCESSORS[bsd] : [];

export interface Choice {
	system: System;
	family: Family;
	processor: Processor;
	/** Which BSD, when the system is one. */
	bsd: Bsd;
	/** The name a visitor gave, when it is one of src/lib/distributions.ts. */
	distribution?: string;
}

const NAMES: Record<Processor, RegExp> = {
	'x86-64': /(x86[_-]64|amd64|x64)/i,
	arm64: /(aarch64|arm64)/i,
	armv7: /(armv7|armhf)/i,
	riscv64: /riscv64/i,
	x86: /(i[3-6]86|x86(?![_-]64)|win32)/i
};

const KINDS: Record<Family, RegExp | null> = {
	debian: /\.deb$/i,
	fedora: /\.fc\d+\.[^/]*\.rpm$/i,
	rhel: /\.el\d+\.[^/]*\.rpm$/i,
	suse: /\.suse\.[^/]*\.rpm$/i,
	arch: /\.pkg\.tar\.zst$/i,
	alpine: /^openstentor-\d[^/]*\.apk$/i,
	void: /\.(x86_64|aarch64)\.xbps$/i,
	slackware: /\.txz$/i,
	nix: null,
	other: /\.AppImage$/i
};

/** Other files that suit the same machine, listed after the preferred one: the Flatpak bundle, the snap and the archive, or the musl package of Void. */
export function moreFor(assets: Asset[], { system, family, processor }: Choice): Asset[] {
	if (system !== 'linux') return [];
	if (family === 'void') return assets.filter((a) => /-musl\.xbps$/i.test(a.name) && NAMES[processor].test(a.name));
	if (family !== 'other') return [];
	const kinds = [/\.flatpak$/i, /\.snap$/i, /-linux-(?!musl)[^/]*\.tar\.gz$/i];
	return kinds.flatMap((kind) => assets.filter((a) => kind.test(a.name) && NAMES[processor].test(a.name)));
}

/** A version below 1.0 is a beta: the site says so beside every file. */
export const isBeta = (version: string) => /^0\./.test(version);

/** The file of a release for a machine, or nothing while it is in preparation. */
export function fileFor(assets: Asset[], { system, family, processor, bsd }: Choice): Asset | null {
	if (system === 'macos') return assets.find((a) => /\.dmg$/i.test(a.name)) ?? null;
	if (system === 'bsd') return assets.find((a) => BSD_FILES[bsd].test(a.name) && NAMES[processor].test(a.name)) ?? null;
	const kind = system === 'windows' ? /(?<!-portable)\.(msi|exe)$/i : KINDS[family];
	const found = kind && assets.find((a) => kind.test(a.name) && NAMES[processor].test(a.name));
	if (found) return found;
	if (system === 'linux' && family === 'other') return assets.find((a) => /-linux-(?!musl)[^/]*\.tar\.gz$/i.test(a.name) && NAMES[processor].test(a.name)) ?? null;
	return null;
}

/** The setup program of Windows, one file for every processor. */
export const setupFor = (assets: Asset[], system: System): Asset | null => (system === 'windows' ? (assets.find((a) => /-windows-setup\.exe$/i.test(a.name)) ?? null) : null);

/** The portable program of Windows: one file for a processor, that keeps its settings beside itself. */
export const portableFor = (assets: Asset[], { system, processor }: Pick<Choice, 'system' | 'processor'>): Asset | null =>
	system === 'windows' ? (assets.find((a) => /-windows-[^/]*-portable\.exe$/i.test(a.name) && NAMES[processor].test(a.name)) ?? null) : null;

/** The archive of Windows, with the program, the command line program and nothing to install. */
export const archiveFor = (assets: Asset[], { system, processor }: Pick<Choice, 'system' | 'processor'>): Asset | null =>
	system === 'windows' ? (assets.find((a) => /-windows-[^/]*\.zip$/i.test(a.name) && NAMES[processor].test(a.name)) ?? null) : null;

/** The Microsoft Store page, for a Windows machine, once the listing exists. */
export const storeFor = (system: System, url: string | null = STORE_URL): string | null => (system === 'windows' ? url : null);

/** What the browser says of the machine. Anything it keeps to itself is left out. */
export interface Machine {
	system?: System;
	family?: Family;
	processor?: Processor;
	bsd?: Bsd;
}

interface Brand {
	platform?: string;
	mobile?: boolean;
	getHighEntropyValues?(hints: string[]): Promise<{ architecture?: string; bitness?: string }>;
}

export async function detect(): Promise<Machine> {
	const agent = navigator.userAgent;
	const data = (navigator as Navigator & { userAgentData?: Brand }).userAgentData;
	const platform = data?.platform ?? agent;
	const machine: Machine = {};
	if (data?.mobile || /Android|iPhone|iPad/i.test(agent)) return machine;
	const bsd = /(Free|Open|Net)BSD|DragonFly/i.exec(agent)?.[0].toLowerCase();
	if (bsd) {
		machine.system = 'bsd';
		machine.bsd = bsd === 'openbsd' ? 'openbsd' : bsd === 'netbsd' ? 'netbsd' : bsd === 'dragonfly' ? 'dragonfly' : 'freebsd14';
	} else if (/Win/i.test(platform)) machine.system = 'windows';
	else if (/Mac/i.test(platform)) machine.system = 'macos';
	else if (/Linux|X11/i.test(platform)) machine.system = 'linux';
	if (/Fedora|Nobara/i.test(agent)) machine.family = 'fedora';
	else if (/Red Hat|CentOS|AlmaLinux|Rocky/i.test(agent)) machine.family = 'rhel';
	else if (/Ubuntu|Debian/i.test(agent)) machine.family = 'debian';
	else if (/SUSE/i.test(agent)) machine.family = 'suse';
	const known = PROCESSORS.find((p) => NAMES[p].test(agent));
	if (known) machine.processor = known;
	try {
		const more = await data?.getHighEntropyValues?.(['architecture', 'bitness']);
		if (more?.architecture === 'x86') machine.processor = more.bitness === '32' ? 'x86' : 'x86-64';
		if (more?.architecture === 'arm') machine.processor = more.bitness === '32' ? 'armv7' : 'arm64';
	} catch {
		// The browser keeps it to itself.
	}
	// A rare processor on a system that has no package for it: the archive of any Linux is made for it.
	if (machine.family && machine.processor && !madeFor('linux', machine.family).includes(machine.processor)) machine.family = 'other';
	return machine;
}
