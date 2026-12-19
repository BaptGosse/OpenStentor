/**
 * Draws one picture of each scene of the home page with headless Chrome, in `static/stills`. They
 * are shown before the film starts, with reduced motion, without WebGL and without JavaScript.
 */
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createServer } from 'vite';
import { liveCodes, messagesOf } from '../src/lib/server/messages.ts';
import { SCENES } from '../src/lib/studio/scenes.ts';

const OUT = 'static/stills';
const DEBUG = 9247;
/** `STILLS=light`, `dark` or `social` (the pictures that go with a link) draws one set and leaves the others as they are. */
const ONLY = process.env['STILLS'];
/** `STILLS_SCENE=<scene>` draws the pictures of that scene alone. */
const SCENE = process.env['STILLS_SCENE'];
const browser = process.env['CHROME'] ?? Bun.which('google-chrome') ?? Bun.which('chromium') ?? Bun.which('chromium-browser');
if (!browser) throw new Error('Chrome or Chromium is needed. Give its path in CHROME.');

process.argv.push('dev');
const server = await createServer({ server: { port: 4747, strictPort: true, hmr: false }, logLevel: 'error' });
await server.listen();
const chrome = spawn(
	browser,
	['--headless=new', '--no-first-run', '--no-sandbox', '--enable-unsafe-swiftshader', `--remote-debugging-port=${DEBUG}`, `--user-data-dir=${mkdtempSync(join(process.env['STILLS_PROFILE'] ?? tmpdir(), 'openstentor-stills-'))}`, 'about:blank'],
	{ stdio: 'ignore' }
);

interface Target {
	type: string;
	webSocketDebuggerUrl: string;
}

interface Answer {
	id?: number;
	result?: { result?: { value?: unknown } };
}

async function page(): Promise<Target> {
	for (let attempt = 0; attempt < 100; attempt++) {
		const list = await fetch(`http://127.0.0.1:${DEBUG}/json`).then((r) => r.json() as Promise<Target[]>, () => []);
		const found = list.find((t) => t.type === 'page');
		if (found) return found;
		await Bun.sleep(200);
	}
	throw new Error('Chrome did not start.');
}

try {
	const socket = new WebSocket((await page()).webSocketDebuggerUrl);
	await new Promise((done) => socket.addEventListener('open', done));
	let last = 0;
	const send = (method: string, params: object) =>
		new Promise<Answer>((done) => {
			const id = ++last;
			const listen = (event: MessageEvent) => {
				const message = JSON.parse(String(event.data)) as Answer;
				if (message.id !== id) return;
				socket.removeEventListener('message', listen);
				done(message);
			};
			socket.addEventListener('message', listen);
			socket.send(JSON.stringify({ id, method, params }));
		});
	await send('Page.enable', {});
	await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
	await send('Page.navigate', { url: 'http://localhost:4747/fr' });
	await Bun.sleep(3000);
	mkdirSync(OUT, { recursive: true });
	const draw = async (call: string, file: string) => {
		const expression = `import('/src/lib/studio/still.ts').then((m) => m.${call})`;
		let value: unknown;
		for (let attempt = 0; attempt < 3 && typeof value !== 'string'; attempt++) {
			value = (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.result?.value;
			if (typeof value !== 'string') await Bun.sleep(2000);
		}
		if (typeof value !== 'string' || !value.startsWith('data:image/')) throw new Error(`${file} could not be drawn.`);
		const bytes = Buffer.from(value.slice(value.indexOf(',') + 1), 'base64');
		writeFileSync(join(OUT, file), bytes);
		console.log(`${file.padEnd(24)}${Math.round(bytes.length / 1000)} kB`);
	};
	for (const set of ['light', 'dark']) {
		if (ONLY && ONLY !== set) continue;
		const night = set === 'dark';
		const end = night ? '-dark.webp' : '.webp';
		if (!SCENE) {
			await draw(`rear(1600, ${night})`, `opening${end}`);
			await draw(`ring(1, ${night})`, `ring${end}`);
			await draw(`ring(0, ${night})`, `ring-bare${end}`);
		}
		for (const scene of SCENES) {
			if (scene === 'opening' || scene === 'app' || (SCENE && scene !== SCENE)) continue;
			await draw(`still('${scene}', false, ${night})`, `${scene}${end}`);
			await draw(`still('${scene}', true, ${night})`, `${scene}-narrow${end}`);
		}
	}
	if (!SCENE && (!ONLY || ONLY === 'social')) for (const code of await liveCodes()) {
		if (existsSync(`static/fonts/${code}.css`)) {
			await send('Runtime.evaluate', { expression: `document.head.append(Object.assign(document.createElement('link'), { rel: 'stylesheet', href: '/fonts/${code}.css' }))` });
			await Bun.sleep(500);
		}
		await draw(`social(${JSON.stringify((await messagesOf(code)).chrome.byline)})`, `social-${code}.jpg`);
	}
	await send('Browser.close', {});
} finally {
	chrome.kill();
	await server.close();
}
process.exit(0);
