/**
 * Commands to add the package repository of a Linux distribution, for the download page. It is the one that the
 * programs of BaptGosse share: https://github.com/BaptGosse/linux-packages.
 *
 * The address and the fingerprint below are rewritten by packaging/repository/set-setting.sh: do not edit
 * them by hand. The commands are the ones of docs/install.md.
 *
 * Use: `repositoryGuide(choice.family)` returns null for a family without a repository (the AppImage
 * and the source build stay as they are), else the two commands to show, how to check the key and how
 * to remove everything.
 */
export const REPOSITORY_BASE_URL = 'https://packages.baptgosse.eu';
export const REPOSITORY_KEY_FINGERPRINT = '81F9713FF802032E525D7450016A27829811841F';
/** Name of the repository on the systems; its package ends in -release and carries the address and the key. */
export const REPOSITORY_ID = 'baptgosse';
export const REPOSITORY_PACKAGE = 'openstentor';

export type RepositoryFamily = 'fedora' | 'debian' | 'arch' | 'suse' | 'rhel';

export interface RepositoryGuide {
	family: RepositoryFamily;
	/** The two commands, to run one after the other. */
	steps: [add: string, install: string];
	/** Prints the fingerprint of the key, to compare with REPOSITORY_KEY_FINGERPRINT. */
	check: string;
	remove: string;
	/** Processors the repository has, in the vocabulary of the download page. */
	processors: string[];
	/** Where the same commands and the other variants are explained. */
	guide: string;
}

const base = REPOSITORY_BASE_URL;
const id = REPOSITORY_ID;
const release = `${id}-release`;
const fingerprint = REPOSITORY_KEY_FINGERPRINT;

const GUIDES: Record<RepositoryFamily, RepositoryGuide> = {
	fedora: {
		family: 'fedora',
		steps: [
			`sudo dnf config-manager addrepo --from-repofile=${base}/rpm/${id}.repo`,
			`sudo dnf install ${release} ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/rpm/${id}.asc | gpg --show-keys --fingerprint`,
		remove: `sudo dnf remove ${REPOSITORY_PACKAGE} ${release}`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	},
	debian: {
		family: 'debian',
		steps: [
			`sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/${id}.gpg ${base}/deb/${id}.gpg -o /etc/apt/sources.list.d/${id}.sources ${base}/deb/${id}.sources`,
			`sudo apt update && sudo apt install ${release} ${REPOSITORY_PACKAGE}`
		],
		check: `gpg --show-keys --fingerprint /etc/apt/keyrings/${id}.gpg`,
		remove: `sudo apt purge ${REPOSITORY_PACKAGE} ${release}`,
		processors: ['x86-64', 'arm64', 'armv7', 'riscv64', 'x86'],
		guide: 'install#repositories'
	},
	arch: {
		family: 'arch',
		steps: [
			`curl -fsSL ${base}/arch/${id}.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key ${fingerprint} && sudo pacman -U ${base}/arch/${release}.pkg.tar.zst`,
			`printf '\\n[${id}]\\nInclude = /etc/pacman.d/${id}-mirrorlist\\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/arch/${id}.asc | gpg --show-keys --fingerprint`,
		remove: `sudo pacman -Rns ${REPOSITORY_PACKAGE} ${release}`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	},
	suse: {
		family: 'suse',
		steps: [
			`sudo zypper addrepo ${base}/rpm-suse/${id}.repo`,
			`sudo zypper install ${release} ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/rpm-suse/${id}.asc | gpg --show-keys --fingerprint`,
		remove: `sudo zypper remove ${REPOSITORY_PACKAGE} ${release}`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	},
	rhel: {
		family: 'rhel',
		steps: [
			`sudo dnf config-manager --add-repo ${base}/rpm-el10/${id}.repo`,
			`sudo dnf install ${release} ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/rpm-el10/${id}.asc | gpg --show-keys --fingerprint`,
		remove: `sudo dnf remove ${REPOSITORY_PACKAGE} ${release}`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	}
};

/** The repository of a distribution family, or null when it has none. */
export function repositoryGuide(family: string): RepositoryGuide | null {
	return family in GUIDES ? GUIDES[family as RepositoryFamily] : null;
}
