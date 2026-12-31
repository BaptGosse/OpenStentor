import tokens from '../../../../assets/logo/tokens.json';

/** The colours that have a name, calm first. Their values are those of `tokens.json`. */
export const CALM = ['paper', 'mist', 'ink', 'graphite'] as const;
export const SOUND = ['violet', 'blue', 'teal', 'green', 'sun', 'coral', 'raspberry'] as const;
export type ColourId = (typeof CALM)[number] | (typeof SOUND)[number];

/** What a colour is for. The last two are the limits of the guidelines: a colour that cannot be read on paper is for large titles there, or for shapes. */
export type RoleId = 'ground' | 'second' | 'text' | 'soft' | 'action' | 'titles' | 'shapes';
export const ROLES: Record<ColourId, RoleId> = {
	paper: 'ground',
	mist: 'second',
	ink: 'text',
	graphite: 'soft',
	violet: 'action',
	blue: 'titles',
	teal: 'shapes',
	green: 'shapes',
	sun: 'shapes',
	coral: 'titles',
	raspberry: 'titles'
};

export const valueOf = (id: ColourId): string => tokens.color[id].toUpperCase();
