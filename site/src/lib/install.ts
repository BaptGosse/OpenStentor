import { SLUG } from './brand.ts';
import { SOURCE, type Source } from './config.ts';
import type { Family, System } from './downloads.ts';
import { repositoryGuide } from './repositories.ts';

const LIBRARIES: Record<Family, string | null> = {
	debian: 'sudo apt install cargo libfontconfig1-dev libxkbcommon-dev',
	fedora: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	rhel: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	suse: 'sudo zypper install cargo fontconfig-devel libxkbcommon-devel',
	arch: 'sudo pacman -S --needed rust fontconfig libxkbcommon',
	alpine: 'sudo apk add cargo fontconfig-dev libxkbcommon-dev',
	void: 'sudo xbps-install cargo pkg-config fontconfig-devel libxkbcommon-devel',
	slackware: null,
	nix: null,
	other: '# First install Rust and the development files of fontconfig and xkbcommon'
};

/** Nix builds the program from the flake of the source and needs nothing else. */
export const FLAKE = 'nix run github:BaptGosse/OpenStentor';

/** The shortest way to build and run the application on each system; nothing while the source is private. */
export function fromSource(family: Family, source: Source = SOURCE, system: System = 'linux'): string | null {
	if (!source.url) return null;
	const build = `cargo install --locked --git ${source.url} ${SLUG}`;
	if (system !== 'linux') return build;
	const libraries = LIBRARIES[family];
	return libraries === null ? null : `${libraries}\n${build}`;
}

/** The commands that add the signed repository, the same as in docs/install.md. */
export const fromRepository = (family: Family): string | null => repositoryGuide(family)?.steps.join('\n') ?? null;
