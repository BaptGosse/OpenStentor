import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

/** Path under which the site is served: empty on its own domain. `SITE_BASE=/preview bun run build` tries it under a path. */
const BASE = (process.env['SITE_BASE'] ?? '') as '' | `/${string}`;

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
					'script-src': ['self'],
					'base-uri': ['self'],
					'form-action': ['self']
				}
			}
		})
	]
});
