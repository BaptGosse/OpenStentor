/**
 * Commands to add the package repository of a Linux distribution, for the download page.
 *
 * The address and the fingerprint below are rewritten by packaging/repository/set-setting.sh: do not edit
 * them by hand. The commands are the ones of docs/install.md.
 *
 * Use: `repositoryGuide(choice.family)` returns null for a family without a repository (the AppImage
 * and the source build stay as they are), else the two commands to show, how to check the key and how
 * to remove everything.
 */
export const REPOSITORY_BASE_URL = 'https://openstentor.baptgosse.eu';
export const REPOSITORY_KEY_FINGERPRINT = '81F9713FF802032E525D7450016A27829811841F';
export const REPOSITORY_PACKAGE = 'openstentor';

export type RepositoryFamily = 'fedora' | 'debian' | 'arch';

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
const fingerprint = REPOSITORY_KEY_FINGERPRINT;

const GUIDES: Record<RepositoryFamily, RepositoryGuide> = {
	fedora: {
		family: 'fedora',
		steps: [
			`sudo dnf config-manager addrepo --from-repofile=${base}/rpm/openstentor.repo`,
			`sudo dnf install ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/rpm/openstentor.asc | gpg --show-keys --fingerprint`,
		remove: `sudo dnf remove ${REPOSITORY_PACKAGE} openstentor-release`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	},
	debian: {
		family: 'debian',
		steps: [
			`sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg ${base}/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources ${base}/deb/openstentor.sources`,
			`sudo apt update && sudo apt install ${REPOSITORY_PACKAGE}`
		],
		check: 'gpg --show-keys --fingerprint /etc/apt/keyrings/openstentor.gpg',
		remove: `sudo apt purge ${REPOSITORY_PACKAGE} openstentor-release`,
		processors: ['x86-64', 'arm64', 'armv7', 'riscv64', 'x86'],
		guide: 'install#repositories'
	},
	arch: {
		family: 'arch',
		steps: [
			`curl -fsSL ${base}/arch/openstentor.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key ${fingerprint} && sudo pacman -U ${base}/arch/openstentor-release.pkg.tar.zst`,
			`printf '\\n[openstentor]\\nInclude = /etc/pacman.d/openstentor-mirrorlist\\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu ${REPOSITORY_PACKAGE}`
		],
		check: `curl -fsSL ${base}/arch/openstentor.asc | gpg --show-keys --fingerprint`,
		remove: `sudo pacman -Rns ${REPOSITORY_PACKAGE} openstentor-release`,
		processors: ['x86-64', 'arm64'],
		guide: 'install#repositories'
	}
};

/** The repository of a distribution family, or null when it has none. */
export function repositoryGuide(family: string): RepositoryGuide | null {
	return family in GUIDES ? GUIDES[family as RepositoryFamily] : null;
}
