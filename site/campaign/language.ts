/**
 * Writes `src/lib/lang/inline.txt`, the script that every page carries in its head: it puts the theme on before anything is painted, and
 * leads a neutral address (the English one) to the page of the visitor's language, with the query and the anchor, handing over to the next
 * page how the visit began. It is made from `src/lib/keep.ts`, `src/lib/theme.ts`, `src/lib/lang/choose.ts`, `src/lib/lang/neutral.ts` and the
 * list of languages, so that the first picture waits for no request. It is minified: it weighs on every page. `vite.config.ts` gives its hash to the policy.
 * `bun campaign/language.ts` writes it, `bun campaign/language.ts --check` says whether the file is up to date.
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEFAULT, LANGUAGES } from '../src/lib/lang/languages.ts';

const root = join(import.meta.dir, '..');

/** What the script takes from each file, in plain JavaScript: what it does not use would weigh on every page. */
const SOURCES: Record<string, string[]> = {
	'src/lib/keep.ts': ['kept'],
	'src/lib/theme.ts': ['THEME_KEY', 'NIGHT', 'BAR', 'chooseTheme', 'isDark', 'nightly', 'wear'],
	'src/lib/lang/choose.ts': ['LANGUAGE_KEY', 'matches', 'chooseLanguage'],
	'src/lib/lang/neutral.ts': ['named', 'addressIn']
};

function taken(file: string, names: string[]): string {
	const plain = new Bun.Transpiler({ loader: 'ts' }).transformSync(readFileSync(join(root, file), 'utf8')).replace(/^export /gm, '');
	return names
		.map((name) => {
			const [found] = new RegExp(`^(?:const ${name} = .*;|function ${name}\\([\\s\\S]*?^})$`, 'm').exec(plain) ?? [];
			if (!found) throw new Error(`${file} has no ${name} that the script of the head can take.`);
			return found;
		})
		.join('\n');
}

export function script(): string {
	const known = LANGUAGES.filter(({ code }) => code !== 'qps').map(({ code, tag }) => ({ code, tag }));
	const parts = Object.entries(SOURCES).map(([file, names]) => taken(file, names));
	const source = `(() => {
${parts.join('\n')}
const ARRIVAL = 'site-arrival';
const { base = '', offered = '', opening, missing } = document.currentScript?.dataset ?? {};
const LANGUAGES = ${JSON.stringify(known)};
const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
let dark = false;
try {
  const theme = chooseTheme(kept(THEME_KEY));
  dark = isDark(theme, matchMedia(NIGHT).matches);
  if (theme !== 'system') {
    wear(theme);
    const reader = new MutationObserver((changes) => {
      for (const { addedNodes } of changes) for (const node of addedNodes) if (node.nodeName === 'SOURCE' && node.dataset.night !== undefined) node.media = nightly(theme, node.dataset.night);
    });
    reader.observe(document, { childList: true, subtree: true });
    addEventListener('DOMContentLoaded', () => reader.disconnect());
  }
} catch {}
try {
  const [at, type, state, when] = JSON.parse(sessionStorage.getItem(ARRIVAL));
  sessionStorage.removeItem(ARRIVAL);
  if (at === location.pathname && Date.now() - when < 9e3) {
    document.documentElement.dataset.arrival = type;
    if (state) history.replaceState(state, '');
  }
} catch {}
try {
  const live = named(offered);
  if (missing !== undefined) {
    const first = location.pathname.slice(base.length).split('/')[1];
    const asked = LANGUAGES.find((language) => language.code === first && live.includes(language.code));
    const code = asked ? asked.code : chooseLanguage(preferences, live, kept(LANGUAGE_KEY), LANGUAGES, '${DEFAULT}');
    document.documentElement.dataset['reader'] = code;
    document.documentElement.lang = LANGUAGES.find((language) => language.code === code)?.tag ?? '${DEFAULT}';
    addEventListener('DOMContentLoaded', () => {
      const title = document.querySelector(\`.miss[data-code="\${code}"]\`)?.dataset.title;
      if (title) document.title = title;
    });
  } else if (live.length) {
    const code = chooseLanguage(preferences, live, kept(LANGUAGE_KEY), LANGUAGES, '${DEFAULT}');
    if (code !== '${DEFAULT}') {
      const to = new URL(\`\${base}\${addressIn(offered, code, location.pathname.slice(base.length + 1))}\${location.search}\${location.hash}\`, location);
      try {
        sessionStorage.setItem(ARRIVAL, JSON.stringify([to.pathname, performance.getEntriesByType('navigation')[0]?.type, history.state, Date.now()]));
      } catch {}
      return location.replace(to);
    }
  }
} catch {}
if (opening) document.head.append(Object.assign(document.createElement('link'), { rel: 'preload', as: 'image', fetchPriority: 'high', href: dark ? opening.replace('.webp', '-dark.webp') : opening }));
})();
`;
	const options = { loader: 'js', minify: { whitespace: true, syntax: true, identifiers: true } } as const;
	return new Bun.Transpiler(options).transformSync(source);
}

if (import.meta.main) {
	const file = join(root, 'src/lib/lang/inline.txt');
	if (process.argv.includes('--check')) {
		process.exit(readFileSync(file, 'utf8') === script() ? 0 : 1);
	}
	writeFileSync(file, script());
}
