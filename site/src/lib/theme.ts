/* This file stands alone: the script of the head is made from it. */

/** The three positions of the switch. Without a choice, the site follows the computer. */
export const THEMES = ['system', 'light', 'dark'] as const;
export type Theme = (typeof THEMES)[number];

/** Where the choice is kept. */
export const THEME_KEY = 'site-theme';
/** The computer asks for dark pages. One that asks for nothing gets light ones. */
export const NIGHT = '(prefers-color-scheme: dark)';
/** The bar of the site in each theme: the browser gives its own the same colour. */
const BAR = { light: '#ffffff', dark: '#17171b' };

/** What was kept, if it can still be read. */
export const chooseTheme = (value: string | null | undefined): Theme => (value === 'light' || value === 'dark' ? value : 'system');

/** Whether the page is dark, for a choice and what the computer asks for. */
export const isDark = (theme: Theme, asked: boolean): boolean => (theme === 'system' ? asked : theme === 'dark');

/** When a picture made for the dark pages is the one to load. `own` is the other condition of the picture. */
export const nightly = (theme: Theme, own = ''): string => [{ system: NIGHT, light: '(max-width: 0)', dark: '(min-width: 0)' }[theme], own].filter(Boolean).join(' and ');

/** Gives the whole page a theme: its colours, its controls and the bar of the browser. */
export function wear(theme: Theme): void {
	const { documentElement: root } = document;
	if (theme === 'system') root.removeAttribute('data-theme');
	else root.dataset['theme'] = theme;
	document.querySelector('meta[name=color-scheme]')?.setAttribute('content', theme === 'system' ? 'light dark' : theme);
	for (const bar of document.querySelectorAll('meta[name=theme-color]')) bar.setAttribute('content', BAR[isDark(theme, bar.getAttribute('media') === NIGHT) ? 'dark' : 'light']);
}
