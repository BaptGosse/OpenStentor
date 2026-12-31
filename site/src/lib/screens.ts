/** The pages of the application that the tour shows, in the order of the tour, and the ones that also have a picture in advanced mode. */
export const TOUR = ['console', 'channels', 'pads', 'mixes', 'recordings', 'shows', 'computer', 'broadcast', 'settings'] as const;
export type TourId = (typeof TOUR)[number];
export const ADVANCED: readonly TourId[] = ['channels', 'pads', 'mixes', 'recordings', 'broadcast', 'settings'];

/** More pictures of one page: its id in the tour, and the name the integration workflow gives the picture after the theme. */
export const EXTRAS = {
	broadcast: [
		{ id: 'network', source: 'broadcast-network-on' },
		{ id: 'desk', source: 'broadcast-desk-1280' },
		{ id: 'deskAdvanced', source: 'broadcast-desk-1280-adv' }
	]
} as const satisfies Partial<Record<string, readonly { id: string; source: string }[]>>;
export type ExtraId = (typeof EXTRAS)[keyof typeof EXTRAS][number]['id'];

export const THEMES = ['light', 'dark'] as const;
export type TourTheme = (typeof THEMES)[number];

/** Widths of the files the site serves, and the width of the pictures the application takes. */
export const WIDTHS = [960, 1280] as const;
export const SOURCE_WIDTH = 1280;

/** Where the script puts its files, under `static/`. */
export const FOLDER = 'screens';
export const MANIFEST = `${FOLDER}/manifest.json`;

export interface Shot {
	width: number;
	height: number;
	/** The files under `static/`, by width. */
	files: { width: number; file: string }[];
}

export type Variants = Partial<Record<TourTheme, Shot>>;
export type Manifest = Partial<Record<TourId, { simple?: Variants; advanced?: Variants; more?: Partial<Record<ExtraId, Variants>> }>>;

/** The name of a picture the application takes: `light-channels-1280` or `dark-pads-1280-adv`. */
export const sourceName = (theme: TourTheme, page: TourId, advanced: boolean): string => `${theme}-${page}-${SOURCE_WIDTH}${advanced ? '-adv' : ''}`;

export const extraFile = (theme: TourTheme, page: TourId, id: ExtraId, width: number): string => `${FOLDER}/${theme}-${page}-${id}-${width}.webp`;

export const fileOf = (theme: TourTheme, page: TourId, advanced: boolean, width: number): string => `${FOLDER}/${theme}-${page}${advanced ? '-adv' : ''}-${width}.webp`;

/** What the tour must try to make: every page in simple mode, and the chosen ones in advanced mode, in both themes. */
export function wanted(): { theme: TourTheme; page: TourId; advanced: boolean }[] {
	return TOUR.flatMap((page) => [false, true].filter((advanced) => !advanced || ADVANCED.includes(page)).flatMap((advanced) => THEMES.map((theme) => ({ theme, page, advanced }))));
}

/** The extra pictures to make, for each page that has some, in both themes. */
export function wantedExtras(): { theme: TourTheme; page: TourId; id: ExtraId; source: string }[] {
	return (Object.entries(EXTRAS) as [TourId, readonly { id: ExtraId; source: string }[]][]).flatMap(([page, list]) => list.flatMap(({ id, source }) => THEMES.map((theme) => ({ theme, page, id, source: `${theme}-${source}` }))));
}
