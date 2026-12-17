import { SLUG } from './brand.ts';
import { SOURCE, type Source } from './config.ts';
import type { Family, System } from './downloads.ts';
import { repositoryGuide } from './repositories.ts';

const LIBRARIES: Record<Family, string> = {
	fedora: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	debian: 'sudo apt install cargo libfontconfig1-dev libxkbcommon-dev',
	arch: 'sudo pacman -S --needed rust fontconfig libxkbcommon',
	other: '# First install Rust and the development files of fontconfig and xkbcommon'
};

/** The shortest way to build and run the application on each system; nothing while the source is private. */
export function fromSource(family: Family, source: Source = SOURCE, system: System = 'linux'): string | null {
	if (!source.url) return null;
	const build = `cargo install --locked --git ${source.url} ${SLUG}`;
	return system === 'linux' ? `${LIBRARIES[family]}\n${build}` : build;
}

/** The commands that add the signed repository, the same as in docs/install.md. */
export const fromRepository = (family: Family): string | null => repositoryGuide(family)?.steps.join('\n') ?? null;
