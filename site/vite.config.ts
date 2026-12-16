import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import { NAME } from './src/lib/brand.ts';

export default defineConfig({
	plugins: [
		sveltekit({
			adapter: adapter(),
			paths: { base: process.argv.includes('dev') ? '' : `/${NAME}`, relative: false },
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
