import { NAME, SLUG } from '#lib/brand.ts';

/** The drawings of `assets/logo` that the kit holds, each with the widths of its pictures in pixels. The animated mark has none. */
export const DRAWINGS = {
	'horizontal-light-background': [2400],
	'horizontal-dark-background': [2400],
	'stacked-light-background': [1200],
	'stacked-dark-background': [1200],
	mark: [1024],
	'mark-small': [16, 32, 64],
	'mark-one-colour': [1024],
	'mark-greyscale': [1024],
	'horizontal-greyscale-light-background': [2400],
	'horizontal-greyscale-dark-background': [2400],
	'mark-animated': [],
	voice: [2800]
} as const satisfies Record<string, readonly number[]>;
export type Drawing = keyof typeof DRAWINGS;

/** Where the files of the kit are served, next to the page that presents them. */
export const FOLDER = 'brand';

export const svgName = (drawing: Drawing): string => `${SLUG}-${drawing}.svg`;
export const pngName = (drawing: Drawing, width: number): string => `${SLUG}-${drawing}-${width}.png`;

export const ARCHIVE = `${SLUG}-brand-kit.zip`;
export const GUIDELINES = { fr: `${NAME}-charte-graphique-fr.pdf`, en: `${NAME}-brand-guidelines-en.pdf` } as const;
export const TOKENS = ['tokens.css', 'tokens.json'] as const;

/** Every file served under `/brand/`, apart from the archive that holds them all. */
export const FILES: readonly string[] = [
	...(Object.entries(DRAWINGS) as [Drawing, readonly number[]][]).flatMap(([drawing, widths]) => [svgName(drawing), ...widths.map((width) => pngName(drawing, width))]),
	...Object.values(GUIDELINES),
	...TOKENS
];
