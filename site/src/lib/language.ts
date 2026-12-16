/** Where the visitor's choice of language is kept, written by a click on the language link. */
export const CHOICE_KEY = 'site-language';

/** The home page of each language, as paths of the site without a preview's base. English is the one at the root. */
export const HOMES: Record<string, string> = { en: '/', fr: '/fr/' };

/**
 * The whole decision, as the text of one plain function: the page carries it in its head and the tests run it.
 * It gives the home page to go to, or nothing when the visitor stays where they are.
 * A chosen language wins; without a choice, a visit from a page of the site stays in English and any other visit takes the first language of the browser that the site has.
 */
export const CHOOSE = `(path, stored, preferred, inside, homes) => {
	const codes = Object.keys(homes);
	if (path !== homes.en) return null;
	let code = codes.includes(stored) ? stored : null;
	if (!code && !inside) code = preferred.map((tag) => String(tag).split('-')[0].toLowerCase()).find((tag) => codes.includes(tag));
	return code && code !== 'en' ? homes[code] : null;
}`;

/** The script of the head of the English home page, on one line: it has no request to wait for. */
export const inline = (homes: Record<string, string>): string =>
	`(()=>{let s=null;try{s=localStorage.getItem('${CHOICE_KEY}')}catch(e){}try{const r=document.referrer;const to=(${CHOOSE.replace(/\s*\n\s*/g, ' ')})(location.pathname,s,navigator.languages||[navigator.language],!!r&&new URL(r).origin===location.origin,${JSON.stringify(homes)});if(to)location.replace(to+location.search+location.hash)}catch(e){}})()`;
