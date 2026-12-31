import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import { SOURCE } from './src/lib/config.ts';
import { contactProblem } from './src/lib/contact.ts';
import { PUBLISHER } from './src/lib/legal/publisher.ts';

/** Path under which the site is served: empty on its own domain. `SITE_BASE=/preview bun run build` tries it under a path. */
const BASE = (process.env['SITE_BASE'] ?? '') as '' | `/${string}`;

/** `SITE_PRODUCTION=true` is the build that goes online: it stops where the legal notice would give no means of contact. */
const PROBLEM = process.env['SITE_PRODUCTION'] === 'true' ? contactProblem(SOURCE, PUBLISHER) : null;
if (PROBLEM) throw new Error(PROBLEM);

/** The hash that lets every page carry the script of its head, for the theme and the language: the file made by `campaign/language.ts`, word for word. */
const HEAD_HASH = `sha256-${createHash('sha256').update(readFileSync('src/lib/lang/inline.txt', 'utf8')).digest('base64')}` as const;

export default defineConfig({
	define: { 'process.env.PSEUDO': JSON.stringify(process.env['PSEUDO'] ?? '') },
	/* The drawings of the brand page are files of the repository, next to the site. */
	server: { fs: { allow: ['../assets'] } },
	plugins: [
		sveltekit({
			adapter: adapter(),
			prerender: { handleUnseenRoutes: 'warn' },
			paths: { base: process.argv.includes('dev') ? '' : BASE, relative: false },
			csp: {
				mode: 'hash',
				directives: {
					'default-src': ['self'],
					'img-src': ['self', 'data:'],
					'style-src': ['self', 'unsafe-inline'],
					'script-src': ['self', HEAD_HASH],
					'base-uri': ['self'],
					'form-action': ['self']
				}
			}
		})
	]
});
