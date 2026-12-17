/** Pictures of the application that the pages show, in the language of the page, and the widths they are served at. */
const WIDTHS = [1280, 1920, 2560] as const;
export const PICTURES = {
	channels: WIDTHS,
	'channels-advanced': WIDTHS,
	pads: WIDTHS,
	mixes: WIDTHS,
	recordings: WIDTHS,
	cuts: WIDTHS,
	computer: WIDTHS,
	shows: WIDTHS
} as const;
export type Picture = keyof typeof PICTURES;

export const pictureFile = (name: Picture, width: number, lang: string) => `screenshots/${lang}/${name}-${width}.webp`;
