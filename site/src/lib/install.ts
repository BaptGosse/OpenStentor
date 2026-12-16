import { SLUG } from './brand.ts';
import { SOURCE, type Source } from './config.ts';
import type { Family } from './downloads.ts';

const LIBRARIES: Record<Family, string> = {
	fedora: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	debian: 'sudo apt install cargo libfontconfig1-dev libxkbcommon-dev',
	arch: 'sudo pacman -S --needed rust fontconfig libxkbcommon',
	other: '# First install Rust and the development files of fontconfig and xkbcommon'
};

const build = (libraries: string, url: string) => `${libraries}\ncargo install --locked --git ${url} ${SLUG}`;

/** The shortest way to build and run the application, for each family of distributions; nothing while the source is private. */
export const fromSource = (family: Family, source: Source = SOURCE): string | null => (source.url ? build(LIBRARIES[family], source.url) : null);
