import { STORE_URL } from './config.ts';
import type { Asset } from './server/releases.ts';

export const SYSTEMS = ['linux', 'windows', 'macos'] as const;
export type System = (typeof SYSTEMS)[number];

export const PROCESSORS = ['x86-64', 'arm64', 'armv7', 'riscv64', 'x86'] as const;
export type Processor = (typeof PROCESSORS)[number];

export const FAMILIES = ['fedora', 'debian', 'arch', 'other'] as const;
export type Family = (typeof FAMILIES)[number];

const COMMON: readonly Processor[] = ['x86-64', 'arm64'];
const PACKAGED: Record<Family, readonly Processor[]> = { fedora: COMMON, debian: PROCESSORS, arch: COMMON, other: PROCESSORS };

/** The processors a file is made for. A Mac has a single application for both of its own. */
export const madeFor = (system: System, family: Family): readonly Processor[] =>
	system === 'linux' ? PACKAGED[family] : system === 'windows' ? ['x86-64', 'arm64', 'x86'] : [];

export interface Choice {
	system: System;
	family: Family;
	processor: Processor;
}

const NAMES: Record<Processor, RegExp> = {
	'x86-64': /(x86[_-]64|amd64|x64)/i,
	arm64: /(aarch64|arm64)/i,
	armv7: /(armv7|armhf)/i,
	riscv64: /riscv64/i,
	x86: /(i[3-6]86|x86(?![_-]64)|win32)/i
};

const KINDS: Record<Family, RegExp | null> = { fedora: /\.rpm$/i, debian: /\.deb$/i, arch: /\.pkg\.tar\.zst$/i, other: /\.AppImage$/i };

/** A version below 1.0 is a beta: the site says so beside every file. */
export const isBeta = (version: string) => /^0\./.test(version);

/** The file of a release for a machine, or nothing while it is in preparation. */
export function fileFor(assets: Asset[], { system, family, processor }: Choice): Asset | null {
	if (system === 'macos') return assets.find((a) => /\.dmg$/i.test(a.name)) ?? null;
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
	if (/Win/i.test(platform)) machine.system = 'windows';
	else if (/Mac/i.test(platform)) machine.system = 'macos';
	else if (/Linux|X11/i.test(platform)) machine.system = 'linux';
	if (/Fedora|Nobara|Red Hat/i.test(agent)) machine.family = 'fedora';
	else if (/Ubuntu|Debian/i.test(agent)) machine.family = 'debian';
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
