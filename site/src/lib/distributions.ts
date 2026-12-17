import type { Family } from './downloads.ts';
import { FLAKE } from './install.ts';

/**
 * Every distribution the site and the guide name, written once. The download page finds a visitor's distribution here
 * by its name, and docs/install.md shows the same table (tests/downloads.test.ts compares the two).
 *
 * One package serves a whole family: Debian, Ubuntu, Zorin OS and Pop!_OS take the same deb. `way` says when the system
 * installs a file in another way than its family: an image-based Fedora layers it with rpm-ostree, openSUSE MicroOS
 * puts it in the next snapshot, and SteamOS has a system that a package manager cannot change for good.
 */
export type Way = 'standard' | 'ostree' | 'transactional' | 'readonly';

export interface Distribution {
	name: string;
	family: Family;
	way?: Way;
	/** The oldest base the file of the family installs on, when the family has files for no older one. */
	needs?: { base: string; from: string };
	/** Other names a visitor may type. */
	aliases?: readonly string[];
	/** The file was installed and run in a container of this system on GitHub, without a console. */
	tried?: boolean;
	/** What the table says of the package when it is not the one of the family. */
	label?: string;
}

const DEBIAN = { base: 'Debian', from: '12' };
const UBUNTU = { base: 'Ubuntu', from: '22.04' };
const FEDORA = { base: 'Fedora', from: '44' };
const RHEL = { base: 'RHEL', from: '10' };

export const DISTRIBUTIONS: readonly Distribution[] = [
	{ name: 'Debian', family: 'debian', needs: DEBIAN },
	{ name: 'Ubuntu', family: 'debian', needs: UBUNTU, aliases: ['Kubuntu', 'Xubuntu', 'Lubuntu', 'Ubuntu Studio', 'Ubuntu MATE', 'Ubuntu Budgie'] },
	{ name: 'Linux Mint', family: 'debian', needs: { base: 'Linux Mint', from: '21' }, aliases: ['Mint', 'LMDE'] },
	{ name: 'Zorin OS', family: 'debian', needs: { base: 'Zorin OS', from: '17' }, aliases: ['Zorin'] },
	{ name: 'Pop!_OS', family: 'debian', needs: UBUNTU, aliases: ['Pop'] },
	{ name: 'elementary OS', family: 'debian', needs: { base: 'elementary OS', from: '7' }, aliases: ['elementary'] },
	{ name: 'KDE neon', family: 'debian', aliases: ['neon'] },
	{ name: 'MX Linux', family: 'debian', needs: { base: 'MX Linux', from: '23' }, aliases: ['MX'] },
	{ name: 'Kali Linux', family: 'debian', aliases: ['Kali'] },
	{ name: 'Raspberry Pi OS', family: 'debian', needs: { base: 'Raspberry Pi OS', from: '12 (Bookworm)' }, aliases: ['Raspbian'] },
	{ name: 'Deepin', family: 'debian', needs: { base: 'Deepin', from: '23' } },
	{ name: 'Fedora', family: 'fedora', needs: FEDORA, aliases: ['Fedora Workstation'] },
	{ name: 'Nobara', family: 'fedora', needs: FEDORA },
	{ name: 'Ultramarine', family: 'fedora', needs: FEDORA, aliases: ['Ultramarine Linux'] },
	{ name: 'Mageia', family: 'fedora', needs: { base: 'Mageia', from: '10' }, tried: true },
	{ name: 'OpenMandriva', family: 'fedora', aliases: ['OpenMandriva Lx'] },
	{ name: 'Bazzite', family: 'fedora', way: 'ostree', needs: FEDORA },
	{ name: 'Fedora Silverblue', family: 'fedora', way: 'ostree', needs: FEDORA, aliases: ['Silverblue'] },
	{ name: 'Fedora Kinoite', family: 'fedora', way: 'ostree', needs: FEDORA, aliases: ['Kinoite'] },
	{ name: 'Bluefin', family: 'fedora', way: 'ostree', needs: FEDORA },
	{ name: 'Aurora', family: 'fedora', way: 'ostree', needs: FEDORA },
	{ name: 'AlmaLinux', family: 'rhel', needs: RHEL, aliases: ['Alma'], tried: true },
	{ name: 'Rocky Linux', family: 'rhel', needs: RHEL, aliases: ['Rocky'], tried: true },
	{ name: 'RHEL', family: 'rhel', needs: RHEL, aliases: ['Red Hat Enterprise Linux', 'Red Hat'] },
	{ name: 'CentOS Stream', family: 'rhel', needs: RHEL, aliases: ['CentOS'], tried: true },
	{ name: 'openSUSE Tumbleweed', family: 'suse', aliases: ['Tumbleweed', 'openSUSE Slowroll', 'Slowroll'], tried: true },
	{ name: 'openSUSE Leap', family: 'suse', needs: { base: 'openSUSE Leap', from: '16.0' }, aliases: ['Leap'], tried: true },
	{ name: 'openSUSE MicroOS', family: 'suse', way: 'transactional', aliases: ['MicroOS', 'Aeon', 'Kalpa', 'openSUSE Aeon', 'openSUSE Kalpa'] },
	{ name: 'Arch Linux', family: 'arch', aliases: ['Arch'] },
	{ name: 'Manjaro', family: 'arch' },
	{ name: 'EndeavourOS', family: 'arch', aliases: ['Endeavour'] },
	{ name: 'CachyOS', family: 'arch', aliases: ['Cachy'] },
	{ name: 'Garuda Linux', family: 'arch', aliases: ['Garuda'] },
	{ name: 'SteamOS', family: 'other', way: 'readonly', aliases: ['Steam Deck'] },
	{ name: 'Alpine Linux', family: 'alpine', needs: { base: 'Alpine', from: '3.24' }, aliases: ['Alpine'], tried: true },
	{ name: 'postmarketOS', family: 'alpine', needs: { base: 'Alpine', from: '3.24' }, aliases: ['pmOS'] },
	{ name: 'NixOS', family: 'nix', aliases: ['Nix'], tried: true },
	{ name: 'Void Linux', family: 'void', aliases: ['Void'], tried: true },
	{ name: 'Gentoo', family: 'other', aliases: ['Funtoo'], label: 'AppImage, overlay' },
	{ name: 'Slackware', family: 'slackware', needs: { base: 'Slackware', from: '-current' } }
];

const plain = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '');

/** The distribution a visitor typed: its name or another name of it, whatever the case, spaces and dashes. */
export function find(query: string): Distribution | null {
	const wanted = plain(query);
	if (!wanted) return null;
	return DISTRIBUTIONS.find((d) => plain(d.name) === wanted || d.aliases?.some((alias) => plain(alias) === wanted)) ?? null;
}

/** The distributions of a family, in the order of the table. */
export const named = (family: Family): Distribution[] => DISTRIBUTIONS.filter((d) => d.family === family);

/** The command that installs a downloaded file on a distribution, or null when its family has no file to install. */
export function installFile(distribution: Pick<Distribution, 'family' | 'way'> | { family: Family; way?: undefined }, file: string): string | null {
	const way = distribution.way ?? 'standard';
	switch (distribution.family) {
		case 'debian':
			return `sudo apt install ./${file}`;
		case 'fedora':
			return way === 'ostree' ? `rpm-ostree install ./${file}` : `sudo dnf install ./${file}`;
		case 'rhel':
			return `sudo dnf install ./${file}`;
		case 'suse':
			return way === 'transactional' ? `sudo transactional-update pkg install --allow-unsigned-rpm ./${file}` : `sudo zypper install --allow-unsigned-rpm ./${file}`;
		case 'arch':
			return `sudo pacman -U ./${file}`;
		case 'alpine':
			return `sudo apk add --allow-untrusted ./${file}`;
		case 'void':
			return `xbps-rindex -a ./${file} && sudo xbps-install --repository=. openstentor`;
		case 'slackware':
			return `sudo upgradepkg --install-new ./${file}`;
		case 'other':
			return /\.AppImage$/i.test(file) ? `chmod +x ./${file} && ./${file}` : null;
		default:
			return null;
	}
}

const FAMILY_NAMES: Record<Family, string> = {
	debian: 'Debian',
	fedora: 'Fedora',
	rhel: 'RHEL',
	suse: 'openSUSE',
	arch: 'Arch',
	alpine: 'Alpine',
	void: 'Void',
	slackware: 'Slackware',
	nix: 'Nix',
	other: 'AppImage'
};

/** The table of docs/install.md, between its two markers. */
export function table(): string {
	const rows = DISTRIBUTIONS.map((d) => {
		const needs = d.needs ? `${d.needs.base} ${d.needs.from}+` : '';
		return `| ${d.name} | ${d.label ?? FAMILY_NAMES[d.family]} | \`${installFile(d, d.family === 'other' ? '<file>.AppImage' : d.family === 'void' ? '<file>.xbps' : '<file>') ?? FLAKE}\` | ${needs} |`;
	});
	return ['| Distribution | Package | Install the file | Based on |', '|--------------|---------|------------------|----------|', ...rows].join('\n');
}
