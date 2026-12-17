/* This file stands alone: the script of the head is made from it. */

/** What the browser keeps of a choice, with a cautious way out when storage is refused: the name of the window lasts as long as the tab. */
export function kept(key: string): string | null {
	for (const store of ['localStorage', 'sessionStorage'] as const) {
		try {
			const value = window[store].getItem(key);
			if (value) return value;
		} catch {
			continue;
		}
	}
	return new RegExp(`(?:^|;)${key}=([a-z-]+)`).exec(window.name)?.[1] ?? null;
}

export function keep(key: string, value: string): void {
	let done = false;
	for (const store of ['localStorage', 'sessionStorage'] as const) {
		try {
			window[store].setItem(key, value);
			done = true;
			break;
		} catch {
			continue;
		}
	}
	if (!done) window.name = `${window.name.replace(new RegExp(`(?:^|;)${key}=[a-z-]+`), '')};${key}=${value}`;
}
