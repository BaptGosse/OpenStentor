import { expect, test } from 'bun:test';
import { detect, fileFor, isBeta, type Choice } from '../src/lib/downloads.ts';
import { pretended } from '../src/lib/server/releases.ts';

const state = pretended('tests/fixtures/release-0.1.0.json', false);
const assets = state?.status === 'released' ? state.release.assets : [];
const pick = (choice: Partial<Choice>) => fileFor(assets, { system: 'linux', family: 'fedora', processor: 'x86-64', bsd: 'freebsd14', ...choice })?.name;

test('reads a pretended release with the real names of the packaging', () => {
	expect(state?.status).toBe('released');
	if (state?.status === 'released') expect(state.release.version).toBe('0.1.0');
	expect(assets.length).toBeGreaterThan(20);
	expect(assets.every((a) => a.sha256?.length === 64)).toBe(true);
});

test('refuses a pretended release on the machines that publish the site', () => {
	expect(() => pretended('tests/fixtures/release-0.1.0.json', true)).toThrow();
	expect(pretended(undefined, false)).toBeNull();
});

test('picks the right file for each family of Linux', () => {
	expect(pick({})).toBe('openstentor-0.1.0-1.fc44.x86_64.rpm');
	expect(pick({ processor: 'arm64' })).toBe('openstentor-0.1.0-1.fc44.aarch64.rpm');
	expect(pick({ family: 'debian' })).toBe('openstentor_0.1.0_amd64.deb');
	expect(pick({ family: 'debian', processor: 'armv7' })).toBe('openstentor_0.1.0_armhf.deb');
	expect(pick({ family: 'debian', processor: 'riscv64' })).toBe('openstentor_0.1.0_riscv64.deb');
	expect(pick({ family: 'debian', processor: 'x86' })).toBe('openstentor_0.1.0_i386.deb');
	expect(pick({ family: 'other' })).toBe('OpenStentor-0.1.0-x86_64.AppImage');
	expect(pick({ family: 'other', processor: 'arm64' })).toBe('OpenStentor-0.1.0-aarch64.AppImage');
	expect(pick({ family: 'other', processor: 'riscv64' })).toBe('openstentor-0.1.0-linux-riscv64.tar.gz');
	expect(pick({ family: 'other', processor: 'x86' })).toBe('openstentor-0.1.0-linux-i686.tar.gz');
	expect(pick({ family: 'arch' })).toBe('openstentor-0.1.0-1-x86_64.pkg.tar.zst');
	expect(pick({ family: 'arch', processor: 'arm64' })).toBe('openstentor-0.1.0-1-aarch64.pkg.tar.zst');
	expect(pick({ family: 'arch', processor: 'riscv64' })).toBeUndefined();
	expect(pick({ processor: 'x86' })).toBeUndefined();
});

test('picks the right file for Windows and macOS', () => {
	expect(pick({ system: 'windows' })).toBe('openstentor-0.1.0-windows-x86_64.msi');
	expect(pick({ system: 'windows', processor: 'arm64' })).toBe('openstentor-0.1.0-windows-aarch64.msi');
	expect(pick({ system: 'windows', processor: 'x86' })).toBe('openstentor-0.1.0-windows-i686.msi');
	expect(pick({ system: 'macos' })).toBe('openstentor-0.1.0-macos-universal.dmg');
});

test('a phone gets no file of its own', async () => {
	const phone = (agent: string) => {
		Object.defineProperty(globalThis, 'navigator', { value: { userAgent: agent }, configurable: true });
		return detect();
	};
	expect(await phone('Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/126 Mobile Safari/537.36')).toEqual({});
	expect(await phone('Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148')).toEqual({});
});

test('detects a computer from what the browser says', async () => {
	const look = (agent: string) => {
		Object.defineProperty(globalThis, 'navigator', { value: { userAgent: agent }, configurable: true });
		return detect();
	};
	expect(await look('Mozilla/5.0 (X11; Fedora; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0')).toMatchObject({ system: 'linux', family: 'fedora', processor: 'x86-64' });
	expect(await look('Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0')).toMatchObject({ system: 'linux', family: 'debian' });
	expect(await look('Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/537.36 Chrome/126 Safari/537.36')).toMatchObject({ system: 'linux', processor: 'arm64' });
	expect(await look('Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/126 Safari/537.36')).toMatchObject({ system: 'windows', processor: 'x86-64' });
	expect(await look('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17 Safari/605.1.15')).toMatchObject({ system: 'macos' });
	expect(await look('Mozilla/5.0 (X11; FreeBSD amd64; rv:128.0) Gecko/20100101 Firefox/128.0')).toMatchObject({ system: 'bsd', bsd: 'freebsd14', processor: 'x86-64' });
	expect(await look('Mozilla/5.0 (X11; OpenBSD amd64; rv:128.0) Gecko/20100101 Firefox/128.0')).toMatchObject({ system: 'bsd', bsd: 'openbsd' });
	expect(await look('Mozilla/5.0 (X11; NetBSD amd64; rv:128.0) Gecko/20100101 Firefox/128.0')).toMatchObject({ system: 'bsd', bsd: 'netbsd' });
});

test('a version below 1.0 is a beta', () => {
	expect(isBeta('0.1.0')).toBe(true);
	expect(isBeta('1.0.0')).toBe(false);
});
