/**
 * Writes `src/lib/lang/inline.txt`, the script that every page carries in its head: it puts the theme on before anything is painted, and
 * leads a first visit to the root address to the language of the browser. It is made from `src/lib/keep.ts`, `src/lib/theme.ts`,
 * `src/lib/lang/choose.ts` and the list of languages, so that the first picture waits for no request. `vite.config.ts` gives its hash to the policy.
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
	'src/lib/lang/choose.ts': ['LANGUAGE_KEY', 'matches', 'chooseLanguage']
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
	return `/* Made by campaign/language.ts: do not edit by hand. */
(() => {
${parts.join('\n')}
const { base = '', offered = '', opening, missing } = document.currentScript?.dataset ?? {};
const LANGUAGES = ${JSON.stringify(known)};
let dark = false;
try {
  const theme = chooseTheme(kept(THEME_KEY));
  dark = isDark(theme, matchMedia(NIGHT).matches);
  if (theme !== 'system') {
    wear(theme);
    /* The pictures of the page follow the choice as they are read, before any of them is asked for. */
    const reader = new MutationObserver((changes) => {
      for (const { addedNodes } of changes) for (const node of addedNodes) if (node.nodeName === 'SOURCE' && node.dataset.night !== undefined) node.media = nightly(theme, node.dataset.night);
    });
    reader.observe(document, { childList: true, subtree: true });
    addEventListener('DOMContentLoaded', () => reader.disconnect());
  }
} catch {}
try {
  if (location.pathname === \`\${base}/\`) {
    const remembered = kept(LANGUAGE_KEY);
    const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
    const inside = document.referrer && new URL(document.referrer).origin === location.origin;
    const code = !remembered && inside ? '${DEFAULT}' : chooseLanguage(preferences, offered.split(',').filter(Boolean), remembered, LANGUAGES, '${DEFAULT}');
    if (code !== '${DEFAULT}') return location.replace(\`\${base}/\${code}/\${location.search}\${location.hash}\`);
  }
} catch {}
try {
  if (missing !== undefined) {
    const live = offered.split(',').filter(Boolean);
    const first = location.pathname.slice(base.length).split('/')[1];
    const asked = LANGUAGES.find((language) => language.code === first && live.includes(language.code));
    const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
    const code = asked ? asked.code : chooseLanguage(preferences, live, kept(LANGUAGE_KEY), LANGUAGES, '${DEFAULT}');
    document.documentElement.dataset['reader'] = code;
    document.documentElement.lang = LANGUAGES.find((language) => language.code === code)?.tag ?? '${DEFAULT}';
    addEventListener('DOMContentLoaded', () => {
      const title = document.querySelector(\`.miss[data-code="\${code}"]\`)?.dataset.title;
      if (title) document.title = title;
    });
  }
} catch {}
if (opening) document.head.append(Object.assign(document.createElement('link'), { rel: 'preload', as: 'image', fetchPriority: 'high', href: dark ? opening.replace('.webp', '-dark.webp') : opening }));
})();
`;
}

if (import.meta.main) {
	const file = join(root, 'src/lib/lang/inline.txt');
	if (process.argv.includes('--check')) {
		process.exit(readFileSync(file, 'utf8') === script() ? 0 : 1);
	}
	writeFileSync(file, script());
}
