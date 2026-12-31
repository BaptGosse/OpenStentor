/**
 * Takes the pictures of the application that the site and the README show, in every language, with the simulated console.
 * The application runs in a home of its own, so that nothing of this computer is in a picture: needs Linux, bubblewrap and a
 * display at 200 %, since the size asked is in points. The pictures of the README are the same at half their size.
 * Usage: bun campaign/screens.ts BINARY [LANGUAGE...]
 */
import { mkdirSync, rmSync } from 'node:fs';
import { resolve } from 'node:path';
import { LANGUAGES } from '../src/lib/lang/languages.ts';
import { PICTURES, type Picture } from '../src/lib/screenshots.ts';

const [given, ...asked] = process.argv.slice(2);
if (!given) throw new Error('Usage: bun campaign/screens.ts BINARY [LANGUAGE...]');
const binary = resolve(given);
const codes = LANGUAGES.map(({ code }) => code).filter((code) => code !== 'qps' && (!asked.length || asked.includes(code)));

const PAGES: Record<Picture, string[]> = {
	channels: ['--page=channels'],
	'channels-advanced': ['--page=channels', '--advanced'],
	pads: ['--page=pads'],
	mixes: ['--page=mixes'],
	recordings: ['--page=recordings', '--busy'],
	cuts: ['--page=recordings'],
	computer: ['--page=computer'],
	shows: ['--page=shows', '--shows-state=library']
};
const README = { console: ['--page=console'], channels: PAGES.channels, pads: PAGES.pads, mixes: PAGES.mixes, recordings: PAGES.recordings, cuts: PAGES.cuts, shows: PAGES.shows, computer: PAGES.computer, settings: ['--page=settings'] };

function take(args: string[], lang: string, file: string, cuts = false): void {
	const command = ['bwrap', '--dev-bind', '/', '/', '--tmpfs', '/home', '--dir', '/home/ada', '--ro-bind', binary, '/home/ada/openstentor', '--tmpfs', '/usr/share/icons', '--tmpfs', '/usr/share/pixmaps', '--tmpfs', '/mnt', '--bind', resolve('screenshots'), '/home/ada/out'];
	const environment = { HOME: '/home/ada', XDG_DATA_HOME: '/home/ada/.local/share', XDG_CONFIG_HOME: '/home/ada/.config', XDG_CACHE_HOME: '/home/ada/.cache', XDG_STATE_HOME: '/home/ada/.local/state', XDG_DATA_DIRS: '/usr/share', ...(cuts ? { OPENSTENTOR_RECORDINGS_STATE: 'cuts' } : {}) };
	for (const [name, value] of Object.entries(environment)) command.push('--setenv', name, value);
	command.push('--chdir', '/home/ada', '/home/ada/openstentor', '--demo', '--theme=dark', '--language', lang, ...args, '--size', '1280x800', '--screenshot', '/home/ada/out/shot.png');
	const { exitCode, stderr } = Bun.spawnSync(command, { stdout: 'ignore', stderr: 'pipe', timeout: 60_000 });
	if (exitCode !== 0) throw new Error(`${file}: ${stderr.toString().trim().split('\n').pop()}`);
	if (Bun.spawnSync(['cp', 'screenshots/shot.png', file]).exitCode) throw new Error(file);
}

for (const code of codes) {
	mkdirSync(`screenshots/${code}`, { recursive: true });
	for (const [name, args] of Object.entries(PAGES)) {
		take(args, code, 'screenshots/taken.png', name === 'cuts');
		const { width, height } = await new Bun.Image('screenshots/taken.png').metadata();
		if (width !== 2560 || height !== 1600) throw new Error(`${code}/${name} is ${width}x${height}: the display has to be at 200 %`);
		const bytes = await new Bun.Image('screenshots/taken.png').webp({ quality: 88 }).bytes();
		await Bun.write(`screenshots/${code}/${name}.webp`, bytes);
		console.log(`${code}/${name} ${Math.round(bytes.length / 1000)} kB`);
	}
	if (code === 'en') for (const [name, args] of Object.entries(README)) {
		take(args, code, 'screenshots/taken.png', name === 'cuts');
		await Bun.write(`../assets/screenshots/dark/${name}.png`, await new Bun.Image('screenshots/taken.png').resize(1280, 800).png().bytes());
	}
}
for (const name of ['shot', 'taken']) rmSync(`screenshots/${name}.png`, { force: true });
