/** Data that the route of a page always gives, typed as optional because the data of every page share one type. */
export function needed<T>(value: T | undefined): T {
	if (value === undefined) throw new Error('The texts of this page were not loaded.');
	return value;
}
