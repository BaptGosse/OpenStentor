import { expect, test } from 'bun:test';
import { fileFor, storeFor, type Choice } from '../src/lib/downloads.ts';

const asset = (name: string) => ({ name, url: name, size: 1, sha256: null });
const assets = ['a-1.x86_64.rpm', 'a-1.aarch64.rpm', 'a_1_amd64.deb', 'a_1_i386.deb', 'A-1-x86_64.AppImage', 'a-1-x64.msi', 'a-1-x86.msi', 'A-1.dmg', 'a-1-linux-x86_64.tar.gz', 'a-1-1-x86_64.pkg.tar.zst'].map(asset);
const pick = (choice: Partial<Choice>) => fileFor(assets, { system: 'linux', family: 'fedora', processor: 'x86-64', ...choice })?.name;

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
	expect(fileFor(files, { system: 'windows', family: 'fedora', processor: 'x86-64' })?.name).toBe('a-1-windows-x86_64.msi');
	expect(fileFor(files, { system: 'windows', family: 'fedora', processor: 'arm64' })).toBeNull();
});
