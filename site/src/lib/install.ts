import { SLUG } from './brand.ts';
import { REPOSITORY_URL } from './config.ts';
import type { Family } from './downloads.ts';

const LIBRARIES: Record<Family, string> = {
	fedora: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	debian: 'sudo apt install cargo libfontconfig1-dev libxkbcommon-dev',
	arch: 'sudo pacman -S --needed rust fontconfig libxkbcommon',
	other: '# First install Rust and the development files of fontconfig and xkbcommon'
};

const build = (libraries: string) => `${libraries}\ncargo install --locked --git ${REPOSITORY_URL} ${SLUG}`;

/** The shortest way to build and run the application, for each family of distributions. */
export const SOURCE: Record<Family, string> = { fedora: build(LIBRARIES.fedora), debian: build(LIBRARIES.debian), arch: build(LIBRARIES.arch), other: build(LIBRARIES.other) };
