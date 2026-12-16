/** Gives a path of the site its final slash, which every page address has, and leaves the files as they are. */
export function slashed(path: string): string {
	const cut = path.search(/[?#]/);
	const name = cut === -1 ? path : path.slice(0, cut);
	const rest = cut === -1 ? '' : path.slice(cut);
	if (name.endsWith('/') || /\.[a-z0-9]+$/i.test(name.slice(name.lastIndexOf('/') + 1))) return path;
	return `${name}/${rest}`;
}
