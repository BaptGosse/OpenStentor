import { readFileSync } from 'node:fs';
import { expect, test } from 'bun:test';
import { archiveFor, BSDS, FAMILIES, fileFor, madeFor, portableFor, setupFor, storeFor, SYSTEMS, type Choice } from '../src/lib/downloads.ts';
import { fromRepository } from '../src/lib/install.ts';

const asset = (name: string) => ({ name, url: name, size: 1, sha256: null });
const assets = ['a-1.x86_64.rpm', 'a-1.aarch64.rpm', 'a_1_amd64.deb', 'a_1_i386.deb', 'A-1-x86_64.AppImage', 'a-1-x64.msi', 'a-1-x86.msi', 'A-1.dmg', 'a-1-linux-x86_64.tar.gz', 'a-1-1-x86_64.pkg.tar.zst', 'a-1-freebsd14-amd64.pkg', 'a-1-freebsd14-aarch64.pkg', 'a-1-freebsd15-amd64.pkg', 'a-1-openbsd-x86_64.tar.gz', 'a-1-netbsd-x86_64.tar.gz', 'a-1-dragonfly-x86_64.tar.gz'].map(asset);
const pick = (choice: Partial<Choice>) => fileFor(assets, { system: 'linux', family: 'fedora', processor: 'x86-64', bsd: 'freebsd14', ...choice })?.name;

test('gives each machine its own file', () => {
	expect(pick({})).toBe('a-1.x86_64.rpm');
	expect(pick({ processor: 'arm64' })).toBe('a-1.aarch64.rpm');
	expect(pick({ family: 'debian' })).toBe('a_1_amd64.deb');
	expect(pick({ family: 'debian', processor: 'x86' })).toBe('a_1_i386.deb');
	expect(pick({ family: 'other' })).toBe('A-1-x86_64.AppImage');
	expect(pick({ system: 'windows' })).toBe('a-1-x64.msi');
	expect(pick({ system: 'windows', processor: 'x86' })).toBe('a-1-x86.msi');
	expect(pick({ system: 'macos' })).toBe('A-1.dmg');
	expect(pick({ family: 'arch' })).toBe('a-1-1-x86_64.pkg.tar.zst');
});

test('gives each BSD its own file, never the archive of Linux in place of one', () => {
	expect(pick({ system: 'bsd' })).toBe('a-1-freebsd14-amd64.pkg');
	expect(pick({ system: 'bsd', processor: 'arm64' })).toBe('a-1-freebsd14-aarch64.pkg');
	expect(pick({ system: 'bsd', bsd: 'freebsd15' })).toBe('a-1-freebsd15-amd64.pkg');
	expect(pick({ system: 'bsd', bsd: 'freebsd15', processor: 'arm64' })).toBeUndefined();
	expect(pick({ system: 'bsd', bsd: 'openbsd' })).toBe('a-1-openbsd-x86_64.tar.gz');
	expect(pick({ system: 'bsd', bsd: 'netbsd' })).toBe('a-1-netbsd-x86_64.tar.gz');
	expect(pick({ system: 'bsd', bsd: 'dragonfly' })).toBe('a-1-dragonfly-x86_64.tar.gz');
	expect(pick({ system: 'bsd', bsd: 'openbsd', processor: 'riscv64' })).toBeUndefined();
	const linuxOnly = ['a-1-linux-x86_64.tar.gz', 'A-1.dmg'].map(asset);
	for (const bsd of BSDS) expect(fileFor(linuxOnly, { system: 'bsd', family: 'other', processor: 'x86-64', bsd })).toBeNull();
});

test('never gives a file made for another processor', () => {
	expect(pick({ processor: 'riscv64' })).toBeUndefined();
	expect(pick({ family: 'debian', processor: 'arm64' })).toBeUndefined();
	expect(pick({ family: 'arch', processor: 'arm64' })).toBeUndefined();
});

test('shows the Microsoft Store only on Windows and only once the listing exists', () => {
	expect(storeFor('windows')).toBeNull();
	expect(storeFor('windows', 'https://apps.microsoft.com/detail/x')).toBe('https://apps.microsoft.com/detail/x');
	expect(storeFor('linux', 'https://apps.microsoft.com/detail/x')).toBeNull();
	expect(storeFor('macos', 'https://apps.microsoft.com/detail/x')).toBeNull();
});

test('never offers the MSIX bundle or the setup program in place of the installer of a processor', () => {
	const files = ['a-1-windows-x86_64.msi', 'a-1-windows-setup.exe', 'a-1-windows.msixbundle', 'a-1-windows.appinstaller'].map(asset);
	expect(fileFor(files, { system: 'windows', family: 'fedora', processor: 'x86-64', bsd: 'freebsd14' })?.name).toBe('a-1-windows-x86_64.msi');
	expect(fileFor(files, { system: 'windows', family: 'fedora', processor: 'arm64', bsd: 'freebsd14' })).toBeNull();
});

test('never offers a processor that the release has no file for', () => {
	const files = [
		'openstentor-0.3.0-1.fc44.x86_64.rpm', 'openstentor-0.3.0-1.fc44.aarch64.rpm', 'openstentor-0.3.0-1-x86_64.pkg.tar.zst', 'openstentor-0.3.0-1-aarch64.pkg.tar.zst',
		...['amd64', 'arm64', 'armhf', 'riscv64', 'i386'].map((name) => `openstentor_0.3.0_${name}.deb`),
		'OpenStentor-0.3.0-x86_64.AppImage', 'OpenStentor-0.3.0-aarch64.AppImage',
		...['x86_64', 'aarch64', 'armv7', 'riscv64', 'i686'].map((name) => `openstentor-0.3.0-linux-${name}.tar.gz`),
		...['x86_64', 'aarch64', 'i686'].map((name) => `openstentor-0.3.0-windows-${name}.msi`),
		'openstentor-0.3.0-freebsd14-amd64.pkg', 'openstentor-0.3.0-freebsd14-arm64.pkg', 'openstentor-0.3.0-freebsd15-amd64.pkg',
		...['openbsd', 'netbsd', 'dragonfly'].map((name) => `openstentor-0.3.0-${name}-x86_64.tar.gz`)
	].map(asset);
	for (const system of SYSTEMS) for (const family of FAMILIES) for (const bsd of BSDS) for (const processor of madeFor(system, family, bsd)) {
		expect([system, family, bsd, processor, fileFor(files, { system, family, processor, bsd })?.name]).not.toContain(undefined);
	}
});

test('gives the commands of the guide for each repository', () => {
	const guide = readFileSync(new URL('../../docs/install.md', import.meta.url), 'utf8');
	for (const family of ['fedora', 'debian', 'arch'] as const) expect(guide).toContain(`\`\`\`\n${fromRepository(family)}\n\`\`\``);
	expect(fromRepository('other')).toBeNull();
});

test('offers the setup program on Windows only', () => {
	const files = ['a-1-windows-x86_64.msi', 'a-1-windows-setup.exe'].map(asset);
	expect(setupFor(files, 'windows')?.name).toBe('a-1-windows-setup.exe');
	expect(setupFor(files, 'linux')).toBeNull();
	expect(setupFor([], 'windows')).toBeNull();
});

const WINDOWS = ['x86_64', 'aarch64', 'i686'];
const windowsFiles = WINDOWS.flatMap((name) => ['msi', 'zip', 'exe'].map((kind) => `openstentor-0.4.0-windows-${name}${kind === 'exe' ? '-portable' : ''}.${kind}`)).concat('openstentor-0.4.0-windows-setup.exe').map(asset);

test('offers the portable program and the archive for each processor of Windows, after the installer', () => {
	const each: [Choice['processor'], string][] = [['x86-64', 'x86_64'], ['arm64', 'aarch64'], ['x86', 'i686']];
	for (const [processor, name] of each) {
		const choice = { system: 'windows', family: 'fedora', processor, bsd: 'freebsd14' } as const;
		expect(fileFor(windowsFiles, choice)?.name).toBe(`openstentor-0.4.0-windows-${name}.msi`);
		expect(portableFor(windowsFiles, choice)?.name).toBe(`openstentor-0.4.0-windows-${name}-portable.exe`);
		expect(archiveFor(windowsFiles, choice)?.name).toBe(`openstentor-0.4.0-windows-${name}.zip`);
	}
});

test('offers the portable program and the archive on Windows only, and only when they exist', () => {
	const linux = { system: 'linux', family: 'fedora', processor: 'x86-64' } as const;
	const windows = { system: 'windows', family: 'fedora', processor: 'x86-64', bsd: 'freebsd14' } as const;
	expect(portableFor(windowsFiles, linux)).toBeNull();
	expect(archiveFor(windowsFiles, linux)).toBeNull();
	expect(portableFor([], windows)).toBeNull();
	expect(archiveFor([asset('openstentor-0.4.0-windows-aarch64.zip')], windows)).toBeNull();
	expect(fileFor([asset('openstentor-0.4.0-windows-x86_64-portable.exe')], windows)).toBeNull();
});
