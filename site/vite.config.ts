import { createHash } from 'node:crypto';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import { SOURCE } from './src/lib/config.ts';
import { contactProblem } from './src/lib/contact.ts';
import { inline } from './src/lib/language.ts';
import { PUBLISHER } from './src/lib/legal/publisher.ts';

/** Path under which the site is served: empty on its own domain. `SITE_BASE=/preview bun run build` tries it under a path. */
const BASE = (process.env['SITE_BASE'] ?? '') as '' | `/${string}`;

/** `SITE_PRODUCTION=true` is the build that goes online: it stops where the legal notice would give no means of contact. */
const PROBLEM = process.env['SITE_PRODUCTION'] === 'true' ? contactProblem(SOURCE, PUBLISHER) : null;
if (PROBLEM) throw new Error(PROBLEM);

/** The hash that lets the page carry its language script, for the path the site is served under. */
const LANGUAGE_HASH = `sha256-${createHash('sha256').update(inline({ en: `${BASE}/`, fr: `${BASE}/fr/` })).digest('base64')}` as const;

export default defineConfig({
	plugins: [
		sveltekit({
			adapter: adapter(),
			paths: { base: process.argv.includes('dev') ? '' : BASE, relative: false },
			csp: {
				mode: 'hash',
				directives: {
					'default-src': ['self'],
					'img-src': ['self', 'data:'],
					'style-src': ['self', 'unsafe-inline'],
					'script-src': ['self', LANGUAGE_HASH],
					'base-uri': ['self'],
					'form-action': ['self']
				}
			}
		})
	]
});
