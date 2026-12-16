/**
 * A browser, on a phone above all, can show a page it remembers from before a publication: the scripts this page asks
 * for may be gone, and the router would then put an error in place of a page that was there. The page is loaded again
 * from the site, once.
 */
addEventListener('vite:preloadError', (event) => {
	const [visit] = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];
	const page = /\/nodes\//.test(String((event as Event & { payload?: Error }).payload?.message));
	if (!page || visit?.type === 'reload') return;
	event.preventDefault();
	location.reload();
});
