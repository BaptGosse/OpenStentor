import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { ROOT } from '#lib/campaign/load.ts';

export const prerender = true;

const SOURCE = join(ROOT, 'assets/icons/io.github.baptgosse.OpenCaster.svg');
const PLACEHOLDER = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect x="4" y="4" width="120" height="120" rx="26" fill="#2b2b2b"/><g fill="#dedede"><rect x="30" y="58" width="14" height="44" rx="4"/><rect x="57" y="28" width="14" height="74" rx="4"/><rect x="84" y="44" width="14" height="58" rx="4"/></g></svg>`;

export function GET() {
	const icon = existsSync(SOURCE) ? readFileSync(SOURCE, 'utf8') : PLACEHOLDER;
	return new Response(icon, { headers: { 'content-type': 'image/svg+xml' } });
}
