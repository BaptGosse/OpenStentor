try {
	const key = 'site-language';
	const chosen = localStorage.getItem(key) ?? (/^fr\b/i.test(navigator.language) ? 'fr' : 'en');
	if (chosen === 'fr') location.replace(`${location.pathname.replace(/\/?$/, '/')}fr${location.search}${location.hash}`);
} catch {
	/* Without storage, the visitor keeps the language of the address. */
}
