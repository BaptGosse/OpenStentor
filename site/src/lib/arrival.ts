/**
 * How the visitor came to this page: `reload`, `back_forward`, `navigate`. A neutral address leads to the page of a language by a redirection,
 * which the browser counts as a plain visit: the script of the head says what the visit was before it, in `data-arrival` of the page.
 */
export function arrival(): string | undefined {
	const [entry] = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];
	return document.documentElement.dataset['arrival'] ?? entry?.type;
}
