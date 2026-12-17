import { MediaQuery } from 'svelte/reactivity';
import { browser } from '$app/env';
import { keep, kept } from './keep.ts';
import { chooseTheme, isDark, NIGHT, THEME_KEY, wear, type Theme } from './theme.ts';

/** The theme of the page, which the script of the head has already put on. */
class Wardrobe {
	#choice = $state<Theme>(browser ? chooseTheme(document.documentElement.dataset['theme']) : 'system');
	readonly #asked = new MediaQuery(NIGHT, false);

	/** Whether the page is dark now. It follows the computer as long as nothing else is chosen. */
	readonly dark = $derived(isDark(this.#choice, this.#asked.current));

	get choice(): Theme {
		return this.#choice;
	}

	set choice(theme: Theme) {
		keep(THEME_KEY, theme);
		this.#put(theme);
	}

	#put(theme: Theme) {
		this.#choice = theme;
		wear(theme);
	}

	/** Another tab of the site has made a choice. */
	readonly listen = () => {
		const follow = ({ key }: StorageEvent) => {
			if (key === THEME_KEY || key === null) this.#put(chooseTheme(kept(THEME_KEY)));
		};
		addEventListener('storage', follow);
		return () => removeEventListener('storage', follow);
	};
}

export const theme = new Wardrobe();
